# Записи 2006001–2007000

[По модулям](README.md) · [Предыдущий том](symbols-2006.md) · [Следующий том](symbols-2008.md)

<a id="sym-2006001"></a>

## webrtc::test::AcmReceiveTestOldApi::Run

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receive_test.h, строка 58 · prototype

```
void webrtc::test::AcmReceiveTestOldApi::Run()
```

Комментарий исходника

```
Runs the test and returns true if successful.
```

<a id="sym-2006002"></a>

## webrtc::test::AcmReceiveTestOldApi::get_acm

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receive_test.h, строка 60 · function

```
AudioCodingModule * webrtc::test::AcmReceiveTestOldApi::get_acm()
```

Возвращает результат acm_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает acm_.get()
```

<a id="sym-2006003"></a>

## webrtc::test::AcmReceiveTestOldApi::AfterGetAudio

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receive_test.h, строка 64 · function

```
void webrtc::test::AcmReceiveTestOldApi::AfterGetAudio()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-2006004"></a>

## webrtc::test::AcmReceiveTestToggleOutputFreqOldApi::AcmReceiveTestToggleOutputFreqOldApi

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receive_test.h, строка 79 · prototype

```
webrtc::test::AcmReceiveTestToggleOutputFreqOldApi::AcmReceiveTestToggleOutputFreqOldApi(PacketSource * packet_source,AudioSink * audio_sink,int output_freq_hz_1,int output_freq_hz_2,int toggle_period_ms,NumOutputChannels exptected_output_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006005"></a>

## webrtc::test::AcmReceiveTestToggleOutputFreqOldApi::AfterGetAudio

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receive_test.h, строка 88 · prototype

```
void webrtc::test::AcmReceiveTestToggleOutputFreqOldApi::AfterGetAudio()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006006"></a>

## webrtc::acm2::AcmReceiver::AcmReceiver

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 43 · prototype

```
webrtc::acm2::AcmReceiver::AcmReceiver(const AudioCodingModule::Config & config)
```

Комментарий исходника

```
Constructor of the class
```

<a id="sym-2006007"></a>

## webrtc::acm2::AcmReceiver::~AcmReceiver

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 46 · prototype

```
webrtc::acm2::AcmReceiver::~AcmReceiver()
```

Комментарий исходника

```
Destructor of the class.
```

<a id="sym-2006008"></a>

## webrtc::acm2::AcmReceiver::InsertPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 61 · prototype

```
int webrtc::acm2::AcmReceiver::InsertPacket(const RTPHeader & rtp_header,rtc::ArrayView<const uint8_t> incoming_payload)
```

Комментарий исходника

```

Inserts a payload with its associated RTP-header into NetEq.

Input:
- rtp_header           : RTP header for the incoming payload containing
information about payload type, sequence number,
timestamp, SSRC and marker bit.
- incoming_payload     : Incoming audio payload.
- length_payload       : Length of incoming audio payload in bytes.

Return value             : 0 if OK.
<0 if NetEq returned an error.
```

<a id="sym-2006009"></a>

## webrtc::acm2::AcmReceiver::GetAudio

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 82 · prototype

```
int webrtc::acm2::AcmReceiver::GetAudio(int desired_freq_hz,AudioFrame * audio_frame,bool * muted)
```

Комментарий исходника

```

Asks NetEq for 10 milliseconds of decoded audio.

Input:
-desired_freq_hz       : specifies the sampling rate [Hz] of the output
audio. If set -1 indicates to resampling is
is required and the audio returned at the
sampling rate of the decoder.

Output:
-audio_frame           : an audio frame were output data and
associated parameters are written to.
-muted                 : if true, the sample data in audio_frame is not
populated, and must be interpreted as all zero.

Return value             : 0 if OK.
-1 if NetEq returned an error.
```

<a id="sym-2006010"></a>

## webrtc::acm2::AcmReceiver::SetCodecs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 85 · prototype

```
void webrtc::acm2::AcmReceiver::SetCodecs(const std::map<int,SdpAudioFormat> & codecs)
```

Комментарий исходника

```
Replace the current set of decoders with the specified set.
```

<a id="sym-2006011"></a>

## webrtc::acm2::AcmReceiver::SetMinimumDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 97 · prototype

```
int webrtc::acm2::AcmReceiver::SetMinimumDelay(int delay_ms)
```

Комментарий исходника

```

Sets a minimum delay for packet buffer. The given delay is maintained,
unless channel condition dictates a higher delay.

Input:
- delay_ms             : minimum delay in milliseconds.

Return value             : 0 if OK.
<0 if NetEq returned an error.
```

<a id="sym-2006012"></a>

## webrtc::acm2::AcmReceiver::SetMaximumDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 109 · prototype

```
int webrtc::acm2::AcmReceiver::SetMaximumDelay(int delay_ms)
```

Комментарий исходника

```

Sets a maximum delay [ms] for the packet buffer. The target delay does not
exceed the given value, even if channel condition requires so.

Input:
- delay_ms             : maximum delay in milliseconds.

Return value             : 0 if OK.
<0 if NetEq returned an error.
```

<a id="sym-2006013"></a>

## webrtc::acm2::AcmReceiver::SetBaseMinimumDelayMs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 116 · prototype

```
bool webrtc::acm2::AcmReceiver::SetBaseMinimumDelayMs(int delay_ms)
```

Комментарий исходника

```
Sets a base minimum delay in milliseconds for the packet buffer.
Base minimum delay sets lower bound minimum delay value which
is set via SetMinimumDelay.

Returns true if value was successfully set, false overwise.
```

<a id="sym-2006014"></a>

## webrtc::acm2::AcmReceiver::GetBaseMinimumDelayMs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 119 · prototype

```
int webrtc::acm2::AcmReceiver::GetBaseMinimumDelayMs() const
```

Комментарий исходника

```
Returns current value of base minimum delay in milliseconds.
```

<a id="sym-2006015"></a>

## webrtc::acm2::AcmReceiver::ResetInitialDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 124 · prototype

```
void webrtc::acm2::AcmReceiver::ResetInitialDelay()
```

Комментарий исходника

```

Resets the initial delay to zero.
```

<a id="sym-2006016"></a>

## webrtc::acm2::AcmReceiver::last_packet_sample_rate_hz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 130 · prototype

```
absl::optional<int> webrtc::acm2::AcmReceiver::last_packet_sample_rate_hz() const
```

Комментарий исходника

```
Returns the sample rate of the decoder associated with the last incoming
packet. If no packet of a registered non-CNG codec has been received, the
return value is empty. Also, if the decoder was unregistered since the last
packet was inserted, the return value is empty.
```

<a id="sym-2006017"></a>

## webrtc::acm2::AcmReceiver::last_output_sample_rate_hz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 133 · prototype

```
int webrtc::acm2::AcmReceiver::last_output_sample_rate_hz() const
```

Комментарий исходника

```
Returns last_output_sample_rate_hz from the NetEq instance.
```

<a id="sym-2006018"></a>

## webrtc::acm2::AcmReceiver::GetNetworkStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 141 · prototype

```
void webrtc::acm2::AcmReceiver::GetNetworkStatistics(NetworkStatistics * statistics,bool get_and_clear_legacy_stats=true) const
```

Комментарий исходника

```

Get the current network statistics from NetEq.

Output:
- statistics           : The current network statistics.
```

<a id="sym-2006019"></a>

## webrtc::acm2::AcmReceiver::FlushBuffers

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 147 · prototype

```
void webrtc::acm2::AcmReceiver::FlushBuffers()
```

Комментарий исходника

```

Flushes the NetEq packet and speech buffers.
```

<a id="sym-2006020"></a>

## webrtc::acm2::AcmReceiver::RemoveAllCodecs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 152 · prototype

```
void webrtc::acm2::AcmReceiver::RemoveAllCodecs()
```

Комментарий исходника

```

Remove all registered codecs.
```

<a id="sym-2006021"></a>

## webrtc::acm2::AcmReceiver::GetPlayoutTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 156 · prototype

```
absl::optional<uint32_t> webrtc::acm2::AcmReceiver::GetPlayoutTimestamp()
```

Комментарий исходника

```
Returns the RTP timestamp for the last sample delivered by GetAudio().
The return value will be empty if no valid timestamp is available.
```

<a id="sym-2006022"></a>

## webrtc::acm2::AcmReceiver::FilteredCurrentDelayMs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 163 · prototype

```
int webrtc::acm2::AcmReceiver::FilteredCurrentDelayMs() const
```

Комментарий исходника

```
Returns the current total delay from NetEq (packet buffer and sync buffer)
in ms, with smoothing applied to even out short-time fluctuations due to
jitter. The packet buffer part of the delay is not updated during DTX/CNG
periods.
```

<a id="sym-2006023"></a>

## webrtc::acm2::AcmReceiver::TargetDelayMs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 167 · prototype

```
int webrtc::acm2::AcmReceiver::TargetDelayMs() const
```

Комментарий исходника

```
Returns the current target delay for NetEq in ms.
```

<a id="sym-2006024"></a>

## webrtc::acm2::AcmReceiver::LastDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 173 · prototype

```
absl::optional<std::pair<int,SdpAudioFormat>> webrtc::acm2::AcmReceiver::LastDecoder() const
```

Комментарий исходника

```

Get payload type and format of the last non-CNG/non-DTMF received payload.
If no non-CNG/non-DTMF packet is received absl::nullopt is returned.
```

<a id="sym-2006025"></a>

## webrtc::acm2::AcmReceiver::EnableNack

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 186 · prototype

```
int webrtc::acm2::AcmReceiver::EnableNack(size_t max_nack_list_size)
```

Комментарий исходника

```

Enable NACK and set the maximum size of the NACK list. If NACK is already
enabled then the maximum NACK list size is modified accordingly.

If the sequence number of last received packet is N, the sequence numbers
of NACK list are in the range of [N - `max_nack_list_size`, N).

`max_nack_list_size` should be positive (none zero) and less than or
equal to `Nack::kNackListSizeLimit`. Otherwise, No change is applied and -1
is returned. 0 is returned at success.
```

<a id="sym-2006026"></a>

## webrtc::acm2::AcmReceiver::DisableNack

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 189 · prototype

```
void webrtc::acm2::AcmReceiver::DisableNack()
```

Комментарий исходника

```
Disable NACK.
```

<a id="sym-2006027"></a>

## webrtc::acm2::AcmReceiver::GetNackList

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 200 · prototype

```
std::vector<uint16_t> webrtc::acm2::AcmReceiver::GetNackList(int64_t round_trip_time_ms) const
```

Комментарий исходника

```

Get a list of packets to be retransmitted. `round_trip_time_ms` is an
estimate of the round-trip-time (in milliseconds). Missing packets which
will be playout in a shorter time than the round-trip-time (with respect
to the time this API is called) will not be included in the list.

Negative `round_trip_time_ms` results is an error message and empty list
is returned.
```

<a id="sym-2006028"></a>

## webrtc::acm2::AcmReceiver::GetDecodingCallStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 204 · prototype

```
void webrtc::acm2::AcmReceiver::GetDecodingCallStatistics(AudioDecodingCallStats * stats) const
```

Комментарий исходника

```

Get statistics of calls to GetAudio().
```

<a id="sym-2006029"></a>

## webrtc::acm2::AcmReceiver::NowInTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 214 · prototype

```
uint32_t webrtc::acm2::AcmReceiver::NowInTimestamp(int decoder_sampling_rate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006030"></a>

## webrtc::acm2::AcmReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 217 · prototype

```
absl::optional<DecoderInfo> last_decoder_ webrtc::acm2::AcmReceiver::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2006031"></a>

## webrtc::acm2::AcmReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 218 · prototype

```
ACMResampler resampler_ webrtc::acm2::AcmReceiver::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2006032"></a>

## webrtc::acm2::AcmReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 219 · prototype

```
std::unique_ptr<int16_t[]> last_audio_buffer_ webrtc::acm2::AcmReceiver::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2006033"></a>

## webrtc::acm2::AcmReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 220 · prototype

```
CallStatistics call_stats_ webrtc::acm2::AcmReceiver::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2006034"></a>

## webrtc::acm2::AcmReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_receiver.h, строка 223 · prototype

```
bool resampled_last_output_frame_ webrtc::acm2::AcmReceiver::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2006035"></a>

## webrtc::DownMixFrame

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_remixing.h, строка 22 · prototype

```
void webrtc::DownMixFrame(const AudioFrame & input,rtc::ArrayView<int16_t> output)
```

Комментарий исходника

```
Stereo-to-mono downmixing. The length of the output must equal to the number
of samples per channel in the input.
```

<a id="sym-2006036"></a>

## webrtc::ReMixFrame

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_remixing.h, строка 28 · prototype

```
void webrtc::ReMixFrame(const AudioFrame & input,size_t num_output_channels,std::vector<int16_t> * output)
```

Комментарий исходника

```
Remixes the interleaved input frame to an interleaved output data vector. The
remixed data replaces the data in the output vector which is resized if
needed. The remixing supports any combination of input and output channels,
as well as any number of samples per channel.
```

<a id="sym-2006037"></a>

## webrtc::acm2::ACMResampler::ACMResampler

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_resampler.h, строка 24 · prototype

```
webrtc::acm2::ACMResampler::ACMResampler()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006038"></a>

## webrtc::acm2::ACMResampler::~ACMResampler

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_resampler.h, строка 25 · prototype

```
webrtc::acm2::ACMResampler::~ACMResampler()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006039"></a>

## webrtc::acm2::ACMResampler::Resample10Msec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_resampler.h, строка 27 · prototype

```
int webrtc::acm2::ACMResampler::Resample10Msec(const int16_t * in_audio,int in_freq_hz,int out_freq_hz,size_t num_audio_channels,size_t out_capacity_samples,int16_t * out_audio)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006040"></a>

## webrtc::test::AcmSendTestOldApi::AcmSendTestOldApi

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_send_test.h, строка 33 · prototype

```
webrtc::test::AcmSendTestOldApi::AcmSendTestOldApi(InputAudioFile * audio_source,int source_rate_hz,int test_duration_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006041"></a>

## webrtc::test::AcmSendTestOldApi::AcmSendTestOldApi

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_send_test.h, строка 38 · prototype

```
webrtc::test::AcmSendTestOldApi::AcmSendTestOldApi(const AcmSendTestOldApi &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006042"></a>

## webrtc::test::AcmSendTestOldApi::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_send_test.h, строка 39 · prototype

```
AcmSendTestOldApi & webrtc::test::AcmSendTestOldApi::operator =(const AcmSendTestOldApi &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006043"></a>

## webrtc::test::AcmSendTestOldApi::RegisterCodec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_send_test.h, строка 42 · prototype

```
bool webrtc::test::AcmSendTestOldApi::RegisterCodec(absl::string_view payload_name,int sampling_freq_hz,int channels,int payload_type,int frame_size_samples)
```

Комментарий исходника

```
Registers the send codec. Returns true on success, false otherwise.
```

<a id="sym-2006044"></a>

## webrtc::test::AcmSendTestOldApi::RegisterExternalCodec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_send_test.h, строка 49 · prototype

```
void webrtc::test::AcmSendTestOldApi::RegisterExternalCodec(std::unique_ptr<AudioEncoder> external_speech_encoder)
```

Комментарий исходника

```
Registers an external send codec.
```

<a id="sym-2006045"></a>

## webrtc::test::AcmSendTestOldApi::NextPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_send_test.h, строка 53 · prototype

```
std::unique_ptr<Packet> webrtc::test::AcmSendTestOldApi::NextPacket()
```

Комментарий исходника

```
Inherited from PacketSource.
```

<a id="sym-2006046"></a>

## webrtc::test::AcmSendTestOldApi::SendData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_send_test.h, строка 56 · prototype

```
int32_t webrtc::test::AcmSendTestOldApi::SendData(AudioFrameType frame_type,uint8_t payload_type,uint32_t timestamp,const uint8_t * payload_data,size_t payload_len_bytes,int64_t absolute_capture_timestamp_ms)
```

Комментарий исходника

```
Inherited from AudioPacketizationCallback.
```

<a id="sym-2006047"></a>

## webrtc::test::AcmSendTestOldApi::acm

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_send_test.h, строка 63 · function

```
AudioCodingModule * webrtc::test::AcmSendTestOldApi::acm()
```

Возвращает результат acm_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает acm_.get()
```

<a id="sym-2006048"></a>

## webrtc::test::AcmSendTestOldApi::CreatePacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/acm_send_test.h, строка 70 · prototype

```
std::unique_ptr<Packet> webrtc::test::AcmSendTestOldApi::CreatePacket()
```

Комментарий исходника

```
Creates a Packet object from the last packet produced by ACM (and received
through the SendData method as a callback).
```

<a id="sym-2006049"></a>

## webrtc::acm2::CallStatistics::CallStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/call_statistics.h, строка 36 · function

```
webrtc::acm2::CallStatistics::CallStatistics()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-2006050"></a>

## webrtc::acm2::CallStatistics::~CallStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/call_statistics.h, строка 37 · function

```
webrtc::acm2::CallStatistics::~CallStatistics()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-2006051"></a>

## webrtc::acm2::CallStatistics::DecodedByNetEq

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/call_statistics.h, строка 42 · prototype

```
void webrtc::acm2::CallStatistics::DecodedByNetEq(AudioFrame::SpeechType speech_type,bool muted)
```

Комментарий исходника

```
Call this method to indicate that NetEq engaged in decoding. `speech_type`
is the audio-type according to NetEq, and `muted` indicates if the decoded
frame was produced in muted state.
```

<a id="sym-2006052"></a>

## webrtc::acm2::CallStatistics::DecodedBySilenceGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/call_statistics.h, строка 46 · prototype

```
void webrtc::acm2::CallStatistics::DecodedBySilenceGenerator()
```

Комментарий исходника

```
Call this method to indicate that a decoding call resulted in generating
silence, i.e. call to NetEq is bypassed and the output audio is zero.
```

<a id="sym-2006053"></a>

## webrtc::acm2::CallStatistics::GetDecodingStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/call_statistics.h, строка 51 · prototype

```
const AudioDecodingCallStats & webrtc::acm2::CallStatistics::GetDecodingStatistics() const
```

Комментарий исходника

```
Get statistics for decoding. The statistics include the number of calls to
NetEq and silence generator, as well as the type of speech pulled of off
NetEq, c.f. declaration of AudioDecodingCallStats for detailed description.
```

<a id="sym-2006054"></a>

## webrtc::acm2::CallStatistics::ResetDecodingStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/acm2/call_statistics.h, строка 55 · prototype

```
void webrtc::acm2::CallStatistics::ResetDecodingStatistics()
```

Комментарий исходника

```
Reset the decoding statistics.
```

<a id="sym-2006055"></a>

## webrtc::AudioNetworkAdaptorImpl::Config::Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/audio_network_adaptor_impl.h, строка 34 · prototype

```
webrtc::AudioNetworkAdaptorImpl::Config::Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006056"></a>

## webrtc::AudioNetworkAdaptorImpl::Config::~Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/audio_network_adaptor_impl.h, строка 35 · prototype

```
webrtc::AudioNetworkAdaptorImpl::Config::~Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006057"></a>

## webrtc::AudioNetworkAdaptorImpl::AudioNetworkAdaptorImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/audio_network_adaptor_impl.h, строка 39 · prototype

```
webrtc::AudioNetworkAdaptorImpl::AudioNetworkAdaptorImpl(const Config & config,std::unique_ptr<ControllerManager> controller_manager,std::unique_ptr<DebugDumpWriter> debug_dump_writer=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006058"></a>

## webrtc::AudioNetworkAdaptorImpl::AudioNetworkAdaptorImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/audio_network_adaptor_impl.h, строка 46 · prototype

```
webrtc::AudioNetworkAdaptorImpl::AudioNetworkAdaptorImpl(const AudioNetworkAdaptorImpl &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006059"></a>

## webrtc::AudioNetworkAdaptorImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/audio_network_adaptor_impl.h, строка 47 · prototype

```
AudioNetworkAdaptorImpl & webrtc::AudioNetworkAdaptorImpl::operator =(const AudioNetworkAdaptorImpl &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006060"></a>

## webrtc::AudioNetworkAdaptorImpl::SetUplinkBandwidth

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/audio_network_adaptor_impl.h, строка 49 · prototype

```
void webrtc::AudioNetworkAdaptorImpl::SetUplinkBandwidth(int uplink_bandwidth_bps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006061"></a>

## webrtc::AudioNetworkAdaptorImpl::SetUplinkPacketLossFraction

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/audio_network_adaptor_impl.h, строка 51 · prototype

```
void webrtc::AudioNetworkAdaptorImpl::SetUplinkPacketLossFraction(float uplink_packet_loss_fraction)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006062"></a>

## webrtc::AudioNetworkAdaptorImpl::SetRtt

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/audio_network_adaptor_impl.h, строка 53 · prototype

```
void webrtc::AudioNetworkAdaptorImpl::SetRtt(int rtt_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006063"></a>

## webrtc::AudioNetworkAdaptorImpl::SetTargetAudioBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/audio_network_adaptor_impl.h, строка 55 · prototype

```
void webrtc::AudioNetworkAdaptorImpl::SetTargetAudioBitrate(int target_audio_bitrate_bps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006064"></a>

## webrtc::AudioNetworkAdaptorImpl::SetOverhead

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/audio_network_adaptor_impl.h, строка 57 · prototype

```
void webrtc::AudioNetworkAdaptorImpl::SetOverhead(size_t overhead_bytes_per_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006065"></a>

## webrtc::AudioNetworkAdaptorImpl::GetEncoderRuntimeConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/audio_network_adaptor_impl.h, строка 59 · prototype

```
AudioEncoderRuntimeConfig webrtc::AudioNetworkAdaptorImpl::GetEncoderRuntimeConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006066"></a>

## webrtc::AudioNetworkAdaptorImpl::StartDebugDump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/audio_network_adaptor_impl.h, строка 61 · prototype

```
void webrtc::AudioNetworkAdaptorImpl::StartDebugDump(FILE * file_handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006067"></a>

## webrtc::AudioNetworkAdaptorImpl::StopDebugDump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/audio_network_adaptor_impl.h, строка 63 · prototype

```
void webrtc::AudioNetworkAdaptorImpl::StopDebugDump()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006068"></a>

## webrtc::AudioNetworkAdaptorImpl::GetStats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/audio_network_adaptor_impl.h, строка 65 · prototype

```
ANAStats webrtc::AudioNetworkAdaptorImpl::GetStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006069"></a>

## webrtc::AudioNetworkAdaptorImpl::DumpNetworkMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/audio_network_adaptor_impl.h, строка 68 · prototype

```
void webrtc::AudioNetworkAdaptorImpl::DumpNetworkMetrics()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006070"></a>

## webrtc::AudioNetworkAdaptorImpl::UpdateNetworkMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/audio_network_adaptor_impl.h, строка 70 · prototype

```
void webrtc::AudioNetworkAdaptorImpl::UpdateNetworkMetrics(const Controller::NetworkMetrics & network_metrics)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006071"></a>

## webrtc::audio_network_adaptor::BitrateController::Config::Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/bitrate_controller.h, строка 26 · prototype

```
webrtc::audio_network_adaptor::BitrateController::Config::Config(int initial_bitrate_bps,int initial_frame_length_ms,int fl_increase_overhead_offset,int fl_decrease_overhead_offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006072"></a>

## webrtc::audio_network_adaptor::BitrateController::Config::~Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/bitrate_controller.h, строка 30 · prototype

```
webrtc::audio_network_adaptor::BitrateController::Config::~Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006073"></a>

## webrtc::audio_network_adaptor::BitrateController::BitrateController

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/bitrate_controller.h, строка 37 · prototype

```
webrtc::audio_network_adaptor::BitrateController::BitrateController(const Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006074"></a>

## webrtc::audio_network_adaptor::BitrateController::BitrateController

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/bitrate_controller.h, строка 41 · prototype

```
webrtc::audio_network_adaptor::BitrateController::BitrateController(const BitrateController &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006075"></a>

## webrtc::audio_network_adaptor::BitrateController::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/bitrate_controller.h, строка 42 · prototype

```
BitrateController & webrtc::audio_network_adaptor::BitrateController::operator =(const BitrateController &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006076"></a>

## webrtc::audio_network_adaptor::BitrateController::UpdateNetworkMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/bitrate_controller.h, строка 44 · prototype

```
void webrtc::audio_network_adaptor::BitrateController::UpdateNetworkMetrics(const NetworkMetrics & network_metrics)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006077"></a>

## webrtc::audio_network_adaptor::BitrateController::MakeDecision

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/bitrate_controller.h, строка 46 · prototype

```
void webrtc::audio_network_adaptor::BitrateController::MakeDecision(AudioEncoderRuntimeConfig * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006078"></a>

## webrtc::ChannelController::Config::Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/channel_controller.h, строка 25 · prototype

```
webrtc::ChannelController::Config::Config(size_t num_encoder_channels,size_t intial_channels_to_encode,int channel_1_to_2_bandwidth_bps,int channel_2_to_1_bandwidth_bps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006079"></a>

## webrtc::ChannelController::ChannelController

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/channel_controller.h, строка 39 · prototype

```
webrtc::ChannelController::ChannelController(const Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006080"></a>

## webrtc::ChannelController::ChannelController

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/channel_controller.h, строка 43 · prototype

```
webrtc::ChannelController::ChannelController(const ChannelController &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006081"></a>

## webrtc::ChannelController::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/channel_controller.h, строка 44 · prototype

```
ChannelController & webrtc::ChannelController::operator =(const ChannelController &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006082"></a>

## webrtc::ChannelController::UpdateNetworkMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/channel_controller.h, строка 46 · prototype

```
void webrtc::ChannelController::UpdateNetworkMetrics(const NetworkMetrics & network_metrics)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006083"></a>

## webrtc::ChannelController::MakeDecision

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/channel_controller.h, строка 48 · prototype

```
void webrtc::ChannelController::MakeDecision(AudioEncoderRuntimeConfig * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006084"></a>

## webrtc::Controller::NetworkMetrics::NetworkMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/controller.h, строка 22 · prototype

```
webrtc::Controller::NetworkMetrics::NetworkMetrics()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006085"></a>

## webrtc::Controller::NetworkMetrics::~NetworkMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/controller.h, строка 23 · prototype

```
webrtc::Controller::NetworkMetrics::~NetworkMetrics()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006086"></a>

## webrtc::Controller::~Controller

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/controller.h, строка 31 · prototype

```
webrtc::Controller::~Controller()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2006087"></a>

## webrtc::Controller::UpdateNetworkMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/controller.h, строка 35 · prototype

```
void webrtc::Controller::UpdateNetworkMetrics(const NetworkMetrics & network_metrics)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006088"></a>

## webrtc::Controller::MakeDecision

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/controller.h, строка 37 · prototype

```
void webrtc::Controller::MakeDecision(AudioEncoderRuntimeConfig * config)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006089"></a>

## webrtc::ControllerManager::~ControllerManager

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/controller_manager.h, строка 28 · prototype

```
webrtc::ControllerManager::~ControllerManager()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2006090"></a>

## webrtc::ControllerManager::GetSortedControllers

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/controller_manager.h, строка 31 · prototype

```
std::vector<Controller * > webrtc::ControllerManager::GetSortedControllers(const Controller::NetworkMetrics & metrics)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006091"></a>

## webrtc::ControllerManager::GetControllers

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/controller_manager.h, строка 34 · prototype

```
std::vector<Controller * > webrtc::ControllerManager::GetControllers() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006092"></a>

## webrtc::ControllerManagerImpl::Config::Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/controller_manager.h, строка 40 · prototype

```
webrtc::ControllerManagerImpl::Config::Config(int min_reordering_time_ms,float min_reordering_squared_distance)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006093"></a>

## webrtc::ControllerManagerImpl::Config::~Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/controller_manager.h, строка 41 · prototype

```
webrtc::ControllerManagerImpl::Config::~Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006094"></a>

## webrtc::ControllerManagerImpl::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/controller_manager.h, строка 49 · prototype

```
std::unique_ptr<ControllerManager> webrtc::ControllerManagerImpl::Create(absl::string_view config_string,size_t num_encoder_channels,rtc::ArrayView<const int> encoder_frame_lengths_ms,int min_encoder_bitrate_bps,size_t intial_channels_to_encode,int initial_frame_length_ms,int initial_bitrate_bps,bool initial_fec_enabled,bool initial_dtx_enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006095"></a>

## webrtc::ControllerManagerImpl::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/controller_manager.h, строка 60 · prototype

```
std::unique_ptr<ControllerManager> webrtc::ControllerManagerImpl::Create(absl::string_view config_string,size_t num_encoder_channels,rtc::ArrayView<const int> encoder_frame_lengths_ms,int min_encoder_bitrate_bps,size_t intial_channels_to_encode,int initial_frame_length_ms,int initial_bitrate_bps,bool initial_fec_enabled,bool initial_dtx_enabled,DebugDumpWriter * debug_dump_writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006096"></a>

## webrtc::ControllerManagerImpl::ControllerManagerImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/controller_manager.h, строка 72 · prototype

```
webrtc::ControllerManagerImpl::ControllerManagerImpl(const Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006097"></a>

## webrtc::ControllerManagerImpl::ControllerManagerImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/controller_manager.h, строка 75 · prototype

```
webrtc::ControllerManagerImpl::ControllerManagerImpl(const Config & config,std::vector<std::unique_ptr<Controller>> controllers,const std::map<const Controller *,std::pair<int,float>> & chracteristic_points)
```

Комментарий исходника

```
Dependency injection for testing.
```

<a id="sym-2006098"></a>

## webrtc::ControllerManagerImpl::ControllerManagerImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/controller_manager.h, строка 83 · prototype

```
webrtc::ControllerManagerImpl::ControllerManagerImpl(const ControllerManagerImpl &)
```

Явное объявление · строки 83–83

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006099"></a>

## webrtc::ControllerManagerImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/controller_manager.h, строка 84 · prototype

```
ControllerManagerImpl & webrtc::ControllerManagerImpl::operator =(const ControllerManagerImpl &)
```

Явное объявление · строки 84–84

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006100"></a>

## webrtc::ControllerManagerImpl::GetSortedControllers

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/controller_manager.h, строка 87 · prototype

```
std::vector<Controller * > webrtc::ControllerManagerImpl::GetSortedControllers(const Controller::NetworkMetrics & metrics)
```

Комментарий исходника

```
Sort controllers based on their significance.
```

<a id="sym-2006101"></a>

## webrtc::ControllerManagerImpl::GetControllers

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/controller_manager.h, строка 90 · prototype

```
std::vector<Controller * > webrtc::ControllerManagerImpl::GetControllers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006102"></a>

## webrtc::ControllerManagerImpl::ScoringPoint::ScoringPoint

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/controller_manager.h, строка 97 · prototype

```
webrtc::ControllerManagerImpl::ScoringPoint::ScoringPoint(int uplink_bandwidth_bps,float uplink_packet_loss_fraction)
```

Комментарий исходника

```
TODO(eladalon): Do we want to experiment with RPLR-based scoring?
```

<a id="sym-2006103"></a>

## webrtc::ControllerManagerImpl::ScoringPoint::SquaredDistanceTo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/controller_manager.h, строка 100 · prototype

```
float webrtc::ControllerManagerImpl::ScoringPoint::SquaredDistanceTo(const ScoringPoint & scoring_point) const
```

Комментарий исходника

```
Calculate the normalized [0,1] distance between two scoring points.
```

<a id="sym-2006104"></a>

## webrtc::DebugDumpWriter::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/debug_dump_writer.h, строка 34 · prototype

```
std::unique_ptr<DebugDumpWriter> webrtc::DebugDumpWriter::Create(FILE * file_handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006105"></a>

## webrtc::DebugDumpWriter::~DebugDumpWriter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/debug_dump_writer.h, строка 36 · prototype

```
webrtc::DebugDumpWriter::~DebugDumpWriter()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2006106"></a>

## webrtc::DebugDumpWriter::DumpEncoderRuntimeConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/debug_dump_writer.h, строка 38 · prototype

```
void webrtc::DebugDumpWriter::DumpEncoderRuntimeConfig(const AudioEncoderRuntimeConfig & config,int64_t timestamp)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006107"></a>

## webrtc::DebugDumpWriter::DumpNetworkMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/debug_dump_writer.h, строка 41 · prototype

```
void webrtc::DebugDumpWriter::DumpNetworkMetrics(const Controller::NetworkMetrics & metrics,int64_t timestamp)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006108"></a>

## webrtc::DebugDumpWriter::DumpControllerManagerConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/debug_dump_writer.h, строка 45 · prototype

```
void webrtc::DebugDumpWriter::DumpControllerManagerConfig(const audio_network_adaptor::config::ControllerManager & controller_manager_config,int64_t timestamp)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006109"></a>

## webrtc::DtxController::Config::Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/dtx_controller.h, строка 23 · prototype

```
webrtc::DtxController::Config::Config(bool initial_dtx_enabled,int dtx_enabling_bandwidth_bps,int dtx_disabling_bandwidth_bps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006110"></a>

## webrtc::DtxController::DtxController

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/dtx_controller.h, строка 33 · prototype

```
webrtc::DtxController::DtxController(const Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006111"></a>

## webrtc::DtxController::DtxController

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/dtx_controller.h, строка 37 · prototype

```
webrtc::DtxController::DtxController(const DtxController &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006112"></a>

## webrtc::DtxController::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/dtx_controller.h, строка 38 · prototype

```
DtxController & webrtc::DtxController::operator =(const DtxController &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006113"></a>

## webrtc::DtxController::UpdateNetworkMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/dtx_controller.h, строка 40 · prototype

```
void webrtc::DtxController::UpdateNetworkMetrics(const NetworkMetrics & network_metrics)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006114"></a>

## webrtc::DtxController::MakeDecision

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/dtx_controller.h, строка 42 · prototype

```
void webrtc::DtxController::MakeDecision(AudioEncoderRuntimeConfig * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006115"></a>

## webrtc::EventLogWriter::EventLogWriter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/event_log_writer.h, строка 21 · prototype

```
webrtc::EventLogWriter::EventLogWriter(RtcEventLog * event_log,int min_bitrate_change_bps,float min_bitrate_change_fraction,float min_packet_loss_change_fraction)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006116"></a>

## webrtc::EventLogWriter::~EventLogWriter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/event_log_writer.h, строка 25 · prototype

```
webrtc::EventLogWriter::~EventLogWriter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006117"></a>

## webrtc::EventLogWriter::EventLogWriter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/event_log_writer.h, строка 27 · prototype

```
webrtc::EventLogWriter::EventLogWriter(const EventLogWriter &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006118"></a>

## webrtc::EventLogWriter::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/event_log_writer.h, строка 28 · prototype

```
EventLogWriter & webrtc::EventLogWriter::operator =(const EventLogWriter &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006119"></a>

## webrtc::EventLogWriter::MaybeLogEncoderConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/event_log_writer.h, строка 30 · prototype

```
void webrtc::EventLogWriter::MaybeLogEncoderConfig(const AudioEncoderRuntimeConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006120"></a>

## webrtc::EventLogWriter::LogEncoderConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/event_log_writer.h, строка 33 · prototype

```
void webrtc::EventLogWriter::LogEncoderConfig(const AudioEncoderRuntimeConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006121"></a>

## webrtc::FecControllerPlrBased::Config::Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/fec_controller_plr_based.h, строка 37 · prototype

```
webrtc::FecControllerPlrBased::Config::Config(bool initial_fec_enabled,const ThresholdCurve & fec_enabling_threshold,const ThresholdCurve & fec_disabling_threshold,int time_constant_ms)
```

Комментарий исходника

```
`fec_enabling_threshold` defines a curve, above which FEC should be
enabled. `fec_disabling_threshold` defines a curve, under which FEC
should be disabled. See below

packet-loss ^   |  |
|   |  |   FEC
|    \  \   ON
| FEC \  \_______ fec_enabling_threshold
| OFF  \_________ fec_disabling_threshold
|-----------------> bandwidth
```

<a id="sym-2006122"></a>

## webrtc::FecControllerPlrBased::FecControllerPlrBased

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/fec_controller_plr_based.h, строка 48 · prototype

```
webrtc::FecControllerPlrBased::FecControllerPlrBased(const Config & config,std::unique_ptr<SmoothingFilter> smoothing_filter)
```

Комментарий исходника

```
Dependency injection for testing.
```

<a id="sym-2006123"></a>

## webrtc::FecControllerPlrBased::FecControllerPlrBased

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/fec_controller_plr_based.h, строка 51 · prototype

```
webrtc::FecControllerPlrBased::FecControllerPlrBased(const Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006124"></a>

## webrtc::FecControllerPlrBased::FecControllerPlrBased

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/fec_controller_plr_based.h, строка 55 · prototype

```
webrtc::FecControllerPlrBased::FecControllerPlrBased(const FecControllerPlrBased &)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006125"></a>

## webrtc::FecControllerPlrBased::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/fec_controller_plr_based.h, строка 56 · prototype

```
FecControllerPlrBased & webrtc::FecControllerPlrBased::operator =(const FecControllerPlrBased &)
```

Явное объявление · строки 56–56

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006126"></a>

## webrtc::FecControllerPlrBased::UpdateNetworkMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/fec_controller_plr_based.h, строка 58 · prototype

```
void webrtc::FecControllerPlrBased::UpdateNetworkMetrics(const NetworkMetrics & network_metrics)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006127"></a>

## webrtc::FecControllerPlrBased::MakeDecision

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/fec_controller_plr_based.h, строка 60 · prototype

```
void webrtc::FecControllerPlrBased::MakeDecision(AudioEncoderRuntimeConfig * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006128"></a>

## webrtc::FecControllerPlrBased::FecEnablingDecision

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/fec_controller_plr_based.h, строка 63 · prototype

```
bool webrtc::FecControllerPlrBased::FecEnablingDecision(const absl::optional<float> & packet_loss) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006129"></a>

## webrtc::FecControllerPlrBased::FecDisablingDecision

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/fec_controller_plr_based.h, строка 64 · prototype

```
bool webrtc::FecControllerPlrBased::FecDisablingDecision(const absl::optional<float> & packet_loss) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006130"></a>

## webrtc::FrameLengthController::Config::FrameLengthChange::FrameLengthChange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/frame_length_controller.h, строка 31 · prototype

```
webrtc::FrameLengthController::Config::FrameLengthChange::FrameLengthChange(int from_frame_length_ms,int to_frame_length_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006131"></a>

## webrtc::FrameLengthController::Config::FrameLengthChange::operator <

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/frame_length_controller.h, строка 32 · prototype

```
bool webrtc::FrameLengthController::Config::FrameLengthChange::operator <(const FrameLengthChange & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006132"></a>

## webrtc::FrameLengthController::Config::Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/frame_length_controller.h, строка 36 · prototype

```
webrtc::FrameLengthController::Config::Config(const std::set<int> & encoder_frame_lengths_ms,int initial_frame_length_ms,int min_encoder_bitrate_bps,float fl_increasing_packet_loss_fraction,float fl_decreasing_packet_loss_fraction,int fl_increase_overhead_offset,int fl_decrease_overhead_offset,std::map<FrameLengthChange,int> fl_changing_bandwidths_bps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006133"></a>

## webrtc::FrameLengthController::Config::Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/frame_length_controller.h, строка 44 · prototype

```
webrtc::FrameLengthController::Config::Config(const Config & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006134"></a>

## webrtc::FrameLengthController::Config::~Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/frame_length_controller.h, строка 45 · prototype

```
webrtc::FrameLengthController::Config::~Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006135"></a>

## webrtc::FrameLengthController::FrameLengthController

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/frame_length_controller.h, строка 60 · prototype

```
webrtc::FrameLengthController::FrameLengthController(const Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006136"></a>

## webrtc::FrameLengthController::FrameLengthController

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/frame_length_controller.h, строка 64 · prototype

```
webrtc::FrameLengthController::FrameLengthController(const FrameLengthController &)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006137"></a>

## webrtc::FrameLengthController::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/frame_length_controller.h, строка 65 · prototype

```
FrameLengthController & webrtc::FrameLengthController::operator =(const FrameLengthController &)
```

Явное объявление · строки 65–65

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006138"></a>

## webrtc::FrameLengthController::UpdateNetworkMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/frame_length_controller.h, строка 67 · prototype

```
void webrtc::FrameLengthController::UpdateNetworkMetrics(const NetworkMetrics & network_metrics)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006139"></a>

## webrtc::FrameLengthController::MakeDecision

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/frame_length_controller.h, строка 69 · prototype

```
void webrtc::FrameLengthController::MakeDecision(AudioEncoderRuntimeConfig * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006140"></a>

## webrtc::FrameLengthController::FrameLengthIncreasingDecision

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/frame_length_controller.h, строка 72 · prototype

```
bool webrtc::FrameLengthController::FrameLengthIncreasingDecision(const AudioEncoderRuntimeConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006141"></a>

## webrtc::FrameLengthController::FrameLengthDecreasingDecision

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/frame_length_controller.h, строка 74 · prototype

```
bool webrtc::FrameLengthController::FrameLengthDecreasingDecision(const AudioEncoderRuntimeConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006142"></a>

## webrtc::FrameLengthControllerV2::FrameLengthControllerV2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/frame_length_controller_v2.h, строка 24 · prototype

```
webrtc::FrameLengthControllerV2::FrameLengthControllerV2(rtc::ArrayView<const int> encoder_frame_lengths_ms,int min_payload_bitrate_bps,bool use_slow_adaptation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006143"></a>

## webrtc::FrameLengthControllerV2::UpdateNetworkMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/frame_length_controller_v2.h, строка 28 · prototype

```
void webrtc::FrameLengthControllerV2::UpdateNetworkMetrics(const NetworkMetrics & network_metrics)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006144"></a>

## webrtc::FrameLengthControllerV2::MakeDecision

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/frame_length_controller_v2.h, строка 30 · prototype

```
void webrtc::FrameLengthControllerV2::MakeDecision(AudioEncoderRuntimeConfig * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006145"></a>

## webrtc::AudioNetworkAdaptor::~AudioNetworkAdaptor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/include/audio_network_adaptor.h, строка 25 · prototype

```
webrtc::AudioNetworkAdaptor::~AudioNetworkAdaptor()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2006146"></a>

## webrtc::AudioNetworkAdaptor::SetUplinkBandwidth

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/include/audio_network_adaptor.h, строка 27 · prototype

```
void webrtc::AudioNetworkAdaptor::SetUplinkBandwidth(int uplink_bandwidth_bps)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006147"></a>

## webrtc::AudioNetworkAdaptor::SetUplinkPacketLossFraction

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/include/audio_network_adaptor.h, строка 29 · prototype

```
void webrtc::AudioNetworkAdaptor::SetUplinkPacketLossFraction(float uplink_packet_loss_fraction)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006148"></a>

## webrtc::AudioNetworkAdaptor::SetRtt

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/include/audio_network_adaptor.h, строка 32 · prototype

```
void webrtc::AudioNetworkAdaptor::SetRtt(int rtt_ms)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006149"></a>

## webrtc::AudioNetworkAdaptor::SetTargetAudioBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/include/audio_network_adaptor.h, строка 34 · prototype

```
void webrtc::AudioNetworkAdaptor::SetTargetAudioBitrate(int target_audio_bitrate_bps)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006150"></a>

## webrtc::AudioNetworkAdaptor::SetOverhead

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/include/audio_network_adaptor.h, строка 36 · prototype

```
void webrtc::AudioNetworkAdaptor::SetOverhead(size_t overhead_bytes_per_packet)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006151"></a>

## webrtc::AudioNetworkAdaptor::GetEncoderRuntimeConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/include/audio_network_adaptor.h, строка 38 · prototype

```
AudioEncoderRuntimeConfig webrtc::AudioNetworkAdaptor::GetEncoderRuntimeConfig()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006152"></a>

## webrtc::AudioNetworkAdaptor::StartDebugDump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/include/audio_network_adaptor.h, строка 40 · prototype

```
void webrtc::AudioNetworkAdaptor::StartDebugDump(FILE * file_handle)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006153"></a>

## webrtc::AudioNetworkAdaptor::StopDebugDump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/include/audio_network_adaptor.h, строка 42 · prototype

```
void webrtc::AudioNetworkAdaptor::StopDebugDump()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006154"></a>

## webrtc::AudioNetworkAdaptor::GetStats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/include/audio_network_adaptor.h, строка 44 · prototype

```
ANAStats webrtc::AudioNetworkAdaptor::GetStats() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006155"></a>

## webrtc::AudioEncoderRuntimeConfig::AudioEncoderRuntimeConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/include/audio_network_adaptor_config.h, строка 21 · prototype

```
webrtc::AudioEncoderRuntimeConfig::AudioEncoderRuntimeConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006156"></a>

## webrtc::AudioEncoderRuntimeConfig::AudioEncoderRuntimeConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/include/audio_network_adaptor_config.h, строка 22 · prototype

```
webrtc::AudioEncoderRuntimeConfig::AudioEncoderRuntimeConfig(const AudioEncoderRuntimeConfig & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006157"></a>

## webrtc::AudioEncoderRuntimeConfig::~AudioEncoderRuntimeConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/include/audio_network_adaptor_config.h, строка 23 · prototype

```
webrtc::AudioEncoderRuntimeConfig::~AudioEncoderRuntimeConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006158"></a>

## webrtc::AudioEncoderRuntimeConfig::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/include/audio_network_adaptor_config.h, строка 24 · prototype

```
AudioEncoderRuntimeConfig & webrtc::AudioEncoderRuntimeConfig::operator =(const AudioEncoderRuntimeConfig & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006159"></a>

## webrtc::AudioEncoderRuntimeConfig::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/include/audio_network_adaptor_config.h, строка 25 · prototype

```
bool webrtc::AudioEncoderRuntimeConfig::operator ==(const AudioEncoderRuntimeConfig & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006160"></a>

## webrtc::MockAudioNetworkAdaptor::~MockAudioNetworkAdaptor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/mock/mock_audio_network_adaptor.h, строка 21 · function

```
webrtc::MockAudioNetworkAdaptor::~MockAudioNetworkAdaptor()
```

Передаёт управление Die без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–21

```
21 Вызывает Die()
```

<a id="sym-2006161"></a>

## webrtc::MockController::~MockController

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/mock/mock_controller.h, строка 21 · function

```
webrtc::MockController::~MockController()
```

Передаёт управление Die без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–21

```
21 Вызывает Die()
```

<a id="sym-2006162"></a>

## webrtc::MockControllerManager::~MockControllerManager

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/mock/mock_controller_manager.h, строка 23 · function

```
webrtc::MockControllerManager::~MockControllerManager()
```

Передаёт управление Die без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–23

```
23 Вызывает Die()
```

<a id="sym-2006163"></a>

## webrtc::MockDebugDumpWriter::~MockDebugDumpWriter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/mock/mock_debug_dump_writer.h, строка 21 · function

```
webrtc::MockDebugDumpWriter::~MockDebugDumpWriter()
```

Передаёт управление Die без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–21

```
21 Вызывает Die()
```

<a id="sym-2006164"></a>

## webrtc::ThresholdCurve::Point::Point

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/util/threshold_curve.h, строка 21 · function

```
webrtc::ThresholdCurve::Point::Point(float x,float y)
```

AST · строки 21–21

```
21 Инициализирует — : x(x), y(y)
21 Пустое тело функции.
```

<a id="sym-2006165"></a>

## webrtc::ThresholdCurve::ThresholdCurve

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/util/threshold_curve.h, строка 47 · function

```
webrtc::ThresholdCurve::ThresholdCurve(const Point & left,const Point & right)
```

AST · строки 47–53

```
48 Инициализирует — : a(GetPoint(left, right, true)), b(GetPoint(left, right, false)), slope(b.x - a.x == 0.0f ? 0.0f : (b.y - a.y) / (b.x - a.x)), offset(a.y - slope * a.x)
51 Пустое тело функции.
```

<a id="sym-2006166"></a>

## webrtc::ThresholdCurve::ThresholdCurve

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/util/threshold_curve.h, строка 55 · function

```
webrtc::ThresholdCurve::ThresholdCurve(float a_x,float a_y,float b_x,float b_y)
```

AST · строки 55–56

```
56 Инициализирует — : ThresholdCurve(Point{a_x, a_y}, Point{b_x, b_y})
56 Пустое тело функции.
```

<a id="sym-2006167"></a>

## webrtc::ThresholdCurve::IsBelowCurve

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/util/threshold_curve.h, строка 59 · function

```
bool webrtc::ThresholdCurve::IsBelowCurve(const Point & p) const
```

AST · строки 59–71

```
60 Если (p.x < a.x)
61   Возвращает true
62 Иначе
62   Если (p.x == a.x)
65     Возвращает p.y < a.y
66   Иначе
66     Если (a.x < p.x && p.x < b.x)
67       Возвращает p.y < offset + slope * p.x
68     Иначе
69       Возвращает p.y < b.y
```

<a id="sym-2006168"></a>

## webrtc::ThresholdCurve::IsAboveCurve

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/util/threshold_curve.h, строка 74 · function

```
bool webrtc::ThresholdCurve::IsAboveCurve(const Point & p) const
```

AST · строки 74–82

```
75 Если (p.x <= a.x)
76   Возвращает false
77 Иначе
77   Если (a.x < p.x && p.x < b.x)
78     Возвращает p.y > offset + slope * p.x
79   Иначе
80     Возвращает p.y > b.y
```

<a id="sym-2006169"></a>

## webrtc::ThresholdCurve::operator <=

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/util/threshold_curve.h, строка 84 · function

```
bool webrtc::ThresholdCurve::operator <=(const ThresholdCurve & rhs) const
```

AST · строки 84–89

```
87 Возвращает !IsBelowCurve(rhs.a) && !IsBelowCurve(rhs.b) && !rhs.IsAboveCurve(a) && !rhs.IsAboveCurve(b)
```

<a id="sym-2006170"></a>

## webrtc::ThresholdCurve::GetPoint

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/audio_network_adaptor/util/threshold_curve.h, строка 92 · function

```
const Point & webrtc::ThresholdCurve::GetPoint(const Point & left,const Point & right,bool is_for_left)
```

Границы Ctags · строки 92–108

```
95 Вызывает RTC_DCHECK_LE(left.x, right.x)
96 Вызывает RTC_DCHECK_GE(left.y, right.y)
100 Если (left.x == right.x)
101   Возвращает right
102 Иначе
102   Если (left.y == right.y)
103     Возвращает left
107 Возвращает is_for_left ? left : right
```

<a id="sym-2006171"></a>

## webrtc::AudioEncoderCngConfig::AudioEncoderCngConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/cng/audio_encoder_cng.h, строка 25 · prototype

```
webrtc::AudioEncoderCngConfig::AudioEncoderCngConfig()
```

Комментарий исходника

```
Moveable, not copyable.
```

<a id="sym-2006172"></a>

## webrtc::AudioEncoderCngConfig::AudioEncoderCngConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/cng/audio_encoder_cng.h, строка 26 · prototype

```
webrtc::AudioEncoderCngConfig::AudioEncoderCngConfig(AudioEncoderCngConfig &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006173"></a>

## webrtc::AudioEncoderCngConfig::~AudioEncoderCngConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/cng/audio_encoder_cng.h, строка 27 · prototype

```
webrtc::AudioEncoderCngConfig::~AudioEncoderCngConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006174"></a>

## webrtc::AudioEncoderCngConfig::IsOk

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/cng/audio_encoder_cng.h, строка 29 · prototype

```
bool webrtc::AudioEncoderCngConfig::IsOk() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006175"></a>

## webrtc::CreateComfortNoiseEncoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/cng/audio_encoder_cng.h, строка 44 · prototype

```
std::unique_ptr<AudioEncoder> webrtc::CreateComfortNoiseEncoder(AudioEncoderCngConfig && config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006176"></a>

## webrtc::ComfortNoiseDecoder::ComfortNoiseDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/cng/webrtc_cng.h, строка 27 · prototype

```
webrtc::ComfortNoiseDecoder::ComfortNoiseDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006177"></a>

## webrtc::ComfortNoiseDecoder::~ComfortNoiseDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/cng/webrtc_cng.h, строка 28 · prototype

```
webrtc::ComfortNoiseDecoder::~ComfortNoiseDecoder()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2006178"></a>

## webrtc::ComfortNoiseDecoder::ComfortNoiseDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/cng/webrtc_cng.h, строка 30 · prototype

```
webrtc::ComfortNoiseDecoder::ComfortNoiseDecoder(const ComfortNoiseDecoder &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006179"></a>

## webrtc::ComfortNoiseDecoder::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/cng/webrtc_cng.h, строка 31 · prototype

```
ComfortNoiseDecoder & webrtc::ComfortNoiseDecoder::operator =(const ComfortNoiseDecoder &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006180"></a>

## webrtc::ComfortNoiseDecoder::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/cng/webrtc_cng.h, строка 33 · prototype

```
void webrtc::ComfortNoiseDecoder::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006181"></a>

## webrtc::ComfortNoiseDecoder::UpdateSid

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/cng/webrtc_cng.h, строка 37 · prototype

```
void webrtc::ComfortNoiseDecoder::UpdateSid(rtc::ArrayView<const uint8_t> sid)
```

Комментарий исходника

```
Updates the CN state when a new SID packet arrives.
`sid` is a view of the SID packet without the headers.
```

<a id="sym-2006182"></a>

## webrtc::ComfortNoiseDecoder::Generate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/cng/webrtc_cng.h, строка 46 · prototype

```
bool webrtc::ComfortNoiseDecoder::Generate(rtc::ArrayView<int16_t> out_data,bool new_period)
```

Комментарий исходника

```
Generates comfort noise.
`out_data` will be filled with samples - its size determines the number of
samples generated. When `new_period` is true, CNG history will be reset
before any audio is generated.  Returns `false` if outData is too large -
currently 640 bytes (equalling 10ms at 64kHz).
TODO(ossu): Specify better limits for the size of out_data. Either let it
be unbounded or limit to 10ms in the current sample rate.
```

<a id="sym-2006183"></a>

## webrtc::ComfortNoiseEncoder::ComfortNoiseEncoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/cng/webrtc_cng.h, строка 67 · prototype

```
webrtc::ComfortNoiseEncoder::ComfortNoiseEncoder(int fs,int interval,int quality)
```

Комментарий исходника

```
Creates a comfort noise encoder.
`fs` selects sample rate: 8000 for narrowband or 16000 for wideband.
`interval` sets the interval at which to generate SID data (in ms).
`quality` selects the number of refl. coeffs. Maximum allowed is 12.
```

<a id="sym-2006184"></a>

## webrtc::ComfortNoiseEncoder::~ComfortNoiseEncoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/cng/webrtc_cng.h, строка 68 · prototype

```
webrtc::ComfortNoiseEncoder::~ComfortNoiseEncoder()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2006185"></a>

## webrtc::ComfortNoiseEncoder::ComfortNoiseEncoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/cng/webrtc_cng.h, строка 70 · prototype

```
webrtc::ComfortNoiseEncoder::ComfortNoiseEncoder(const ComfortNoiseEncoder &)
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006186"></a>

## webrtc::ComfortNoiseEncoder::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/cng/webrtc_cng.h, строка 71 · prototype

```
ComfortNoiseEncoder & webrtc::ComfortNoiseEncoder::operator =(const ComfortNoiseEncoder &)
```

Явное объявление · строки 71–71

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006187"></a>

## webrtc::ComfortNoiseEncoder::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/cng/webrtc_cng.h, строка 75 · prototype

```
void webrtc::ComfortNoiseEncoder::Reset(int fs,int interval,int quality)
```

Комментарий исходника

```
Resets the comfort noise encoder to its initial state.
Parameters are set as during construction.
```

<a id="sym-2006188"></a>

## webrtc::ComfortNoiseEncoder::Encode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/cng/webrtc_cng.h, строка 82 · prototype

```
size_t webrtc::ComfortNoiseEncoder::Encode(rtc::ArrayView<const int16_t> speech,bool force_sid,rtc::Buffer * output)
```

Комментарий исходника

```
Analyzes background noise from `speech` and appends coefficients to
`output`.  Returns the number of coefficients generated.  If `force_sid` is
true, a SID frame is forced and the internal sid interval counter is reset.
Will fail if the input size is too large (> 640 samples, see
ComfortNoiseDecoder::Generate).
```

<a id="sym-2006189"></a>

## webrtc::AudioDecoderPcmU::AudioDecoderPcmU

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_decoder_pcm.h, строка 27 · function

```
webrtc::AudioDecoderPcmU::AudioDecoderPcmU(size_t num_channels)
```

AST · строки 27–29

```
27 Инициализирует — : num_channels_(num_channels)
28 Вызывает RTC_DCHECK_GE(num_channels, 1)
```

<a id="sym-2006190"></a>

## webrtc::AudioDecoderPcmU::AudioDecoderPcmU

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_decoder_pcm.h, строка 31 · prototype

```
webrtc::AudioDecoderPcmU::AudioDecoderPcmU(const AudioDecoderPcmU &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006191"></a>

## webrtc::AudioDecoderPcmU::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_decoder_pcm.h, строка 32 · prototype

```
AudioDecoderPcmU & webrtc::AudioDecoderPcmU::operator =(const AudioDecoderPcmU &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006192"></a>

## webrtc::AudioDecoderPcmU::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_decoder_pcm.h, строка 34 · prototype

```
void webrtc::AudioDecoderPcmU::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006193"></a>

## webrtc::AudioDecoderPcmU::ParsePayload

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_decoder_pcm.h, строка 35 · prototype

```
std::vector<ParseResult> webrtc::AudioDecoderPcmU::ParsePayload(rtc::Buffer && payload,uint32_t timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006194"></a>

## webrtc::AudioDecoderPcmU::PacketDuration

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_decoder_pcm.h, строка 37 · prototype

```
int webrtc::AudioDecoderPcmU::PacketDuration(const uint8_t * encoded,size_t encoded_len) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006195"></a>

## webrtc::AudioDecoderPcmU::SampleRateHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_decoder_pcm.h, строка 38 · prototype

```
int webrtc::AudioDecoderPcmU::SampleRateHz() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006196"></a>

## webrtc::AudioDecoderPcmU::Channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_decoder_pcm.h, строка 39 · prototype

```
size_t webrtc::AudioDecoderPcmU::Channels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006197"></a>

## webrtc::AudioDecoderPcmU::DecodeInternal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_decoder_pcm.h, строка 42 · prototype

```
int webrtc::AudioDecoderPcmU::DecodeInternal(const uint8_t * encoded,size_t encoded_len,int sample_rate_hz,int16_t * decoded,SpeechType * speech_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006198"></a>

## webrtc::AudioDecoderPcmA::AudioDecoderPcmA

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_decoder_pcm.h, строка 54 · function

```
webrtc::AudioDecoderPcmA::AudioDecoderPcmA(size_t num_channels)
```

AST · строки 54–56

```
54 Инициализирует — : num_channels_(num_channels)
55 Вызывает RTC_DCHECK_GE(num_channels, 1)
```

<a id="sym-2006199"></a>

## webrtc::AudioDecoderPcmA::AudioDecoderPcmA

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_decoder_pcm.h, строка 58 · prototype

```
webrtc::AudioDecoderPcmA::AudioDecoderPcmA(const AudioDecoderPcmA &)
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006200"></a>

## webrtc::AudioDecoderPcmA::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_decoder_pcm.h, строка 59 · prototype

```
AudioDecoderPcmA & webrtc::AudioDecoderPcmA::operator =(const AudioDecoderPcmA &)
```

Явное объявление · строки 59–59

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006201"></a>

## webrtc::AudioDecoderPcmA::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_decoder_pcm.h, строка 61 · prototype

```
void webrtc::AudioDecoderPcmA::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006202"></a>

## webrtc::AudioDecoderPcmA::ParsePayload

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_decoder_pcm.h, строка 62 · prototype

```
std::vector<ParseResult> webrtc::AudioDecoderPcmA::ParsePayload(rtc::Buffer && payload,uint32_t timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006203"></a>

## webrtc::AudioDecoderPcmA::PacketDuration

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_decoder_pcm.h, строка 64 · prototype

```
int webrtc::AudioDecoderPcmA::PacketDuration(const uint8_t * encoded,size_t encoded_len) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006204"></a>

## webrtc::AudioDecoderPcmA::SampleRateHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_decoder_pcm.h, строка 65 · prototype

```
int webrtc::AudioDecoderPcmA::SampleRateHz() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006205"></a>

## webrtc::AudioDecoderPcmA::Channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_decoder_pcm.h, строка 66 · prototype

```
size_t webrtc::AudioDecoderPcmA::Channels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006206"></a>

## webrtc::AudioDecoderPcmA::DecodeInternal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_decoder_pcm.h, строка 69 · prototype

```
int webrtc::AudioDecoderPcmA::DecodeInternal(const uint8_t * encoded,size_t encoded_len,int sample_rate_hz,int16_t * decoded,SpeechType * speech_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006207"></a>

## webrtc::AudioEncoderPcm::Config::IsOk

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 27 · prototype

```
bool webrtc::AudioEncoderPcm::Config::IsOk() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006208"></a>

## webrtc::AudioEncoderPcm::Config::Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 34 · function

```
webrtc::AudioEncoderPcm::Config::Config(int pt)
```

AST · строки 34–35

```
35 Инициализирует — : frame_size_ms(20), num_channels(1), payload_type(pt)
35 Пустое тело функции.
```

<a id="sym-2006209"></a>

## webrtc::AudioEncoderPcm::SampleRateHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 40 · prototype

```
int webrtc::AudioEncoderPcm::SampleRateHz() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006210"></a>

## webrtc::AudioEncoderPcm::NumChannels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 41 · prototype

```
size_t webrtc::AudioEncoderPcm::NumChannels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006211"></a>

## webrtc::AudioEncoderPcm::Num10MsFramesInNextPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 42 · prototype

```
size_t webrtc::AudioEncoderPcm::Num10MsFramesInNextPacket() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006212"></a>

## webrtc::AudioEncoderPcm::Max10MsFramesInAPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 43 · prototype

```
size_t webrtc::AudioEncoderPcm::Max10MsFramesInAPacket() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006213"></a>

## webrtc::AudioEncoderPcm::GetTargetBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 44 · prototype

```
int webrtc::AudioEncoderPcm::GetTargetBitrate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006214"></a>

## webrtc::AudioEncoderPcm::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 45 · prototype

```
void webrtc::AudioEncoderPcm::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006215"></a>

## webrtc::AudioEncoderPcm::GetFrameLengthRange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 46 · prototype

```
absl::optional<std::pair<TimeDelta,TimeDelta>> webrtc::AudioEncoderPcm::GetFrameLengthRange() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006216"></a>

## webrtc::AudioEncoderPcm::AudioEncoderPcm

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 50 · prototype

```
webrtc::AudioEncoderPcm::AudioEncoderPcm(const Config & config,int sample_rate_hz)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006217"></a>

## webrtc::AudioEncoderPcm::EncodeImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 52 · prototype

```
EncodedInfo webrtc::AudioEncoderPcm::EncodeImpl(uint32_t rtp_timestamp,rtc::ArrayView<const int16_t> audio,rtc::Buffer * encoded)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006218"></a>

## webrtc::AudioEncoderPcm::EncodeCall

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 56 · prototype

```
size_t webrtc::AudioEncoderPcm::EncodeCall(const int16_t * audio,size_t input_len,uint8_t * encoded)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006219"></a>

## webrtc::AudioEncoderPcm::BytesPerSample

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 60 · prototype

```
size_t webrtc::AudioEncoderPcm::BytesPerSample() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006220"></a>

## webrtc::AudioEncoderPcm::GetCodecType

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 64 · prototype

```
AudioEncoder::CodecType webrtc::AudioEncoderPcm::GetCodecType() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006221"></a>

## webrtc::AudioEncoderPcmA::Config::Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 79 · function

```
webrtc::AudioEncoderPcmA::Config::Config()
```

AST · строки 79–79

```
79 Инициализирует — : AudioEncoderPcm::Config(8)
79 Пустое тело функции.
```

<a id="sym-2006222"></a>

## webrtc::AudioEncoderPcmA::AudioEncoderPcmA

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 82 · function

```
webrtc::AudioEncoderPcmA::AudioEncoderPcmA(const Config & config)
```

AST · строки 82–83

```
83 Инициализирует — : AudioEncoderPcm(config, kSampleRateHz)
83 Пустое тело функции.
```

<a id="sym-2006223"></a>

## webrtc::AudioEncoderPcmA::AudioEncoderPcmA

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 85 · prototype

```
webrtc::AudioEncoderPcmA::AudioEncoderPcmA(const AudioEncoderPcmA &)
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006224"></a>

## webrtc::AudioEncoderPcmA::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 86 · prototype

```
AudioEncoderPcmA & webrtc::AudioEncoderPcmA::operator =(const AudioEncoderPcmA &)
```

Явное объявление · строки 86–86

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006225"></a>

## webrtc::AudioEncoderPcmA::EncodeCall

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 89 · prototype

```
size_t webrtc::AudioEncoderPcmA::EncodeCall(const int16_t * audio,size_t input_len,uint8_t * encoded)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006226"></a>

## webrtc::AudioEncoderPcmA::BytesPerSample

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 93 · prototype

```
size_t webrtc::AudioEncoderPcmA::BytesPerSample() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006227"></a>

## webrtc::AudioEncoderPcmA::GetCodecType

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 95 · prototype

```
AudioEncoder::CodecType webrtc::AudioEncoderPcmA::GetCodecType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006228"></a>

## webrtc::AudioEncoderPcmU::Config::Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 104 · function

```
webrtc::AudioEncoderPcmU::Config::Config()
```

AST · строки 104–104

```
104 Инициализирует — : AudioEncoderPcm::Config(0)
104 Пустое тело функции.
```

<a id="sym-2006229"></a>

## webrtc::AudioEncoderPcmU::AudioEncoderPcmU

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 107 · function

```
webrtc::AudioEncoderPcmU::AudioEncoderPcmU(const Config & config)
```

AST · строки 107–108

```
108 Инициализирует — : AudioEncoderPcm(config, kSampleRateHz)
108 Пустое тело функции.
```

<a id="sym-2006230"></a>

## webrtc::AudioEncoderPcmU::AudioEncoderPcmU

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 110 · prototype

```
webrtc::AudioEncoderPcmU::AudioEncoderPcmU(const AudioEncoderPcmU &)
```

Явное объявление · строки 110–110

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006231"></a>

## webrtc::AudioEncoderPcmU::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 111 · prototype

```
AudioEncoderPcmU & webrtc::AudioEncoderPcmU::operator =(const AudioEncoderPcmU &)
```

Явное объявление · строки 111–111

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006232"></a>

## webrtc::AudioEncoderPcmU::EncodeCall

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 114 · prototype

```
size_t webrtc::AudioEncoderPcmU::EncodeCall(const int16_t * audio,size_t input_len,uint8_t * encoded)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006233"></a>

## webrtc::AudioEncoderPcmU::BytesPerSample

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 118 · prototype

```
size_t webrtc::AudioEncoderPcmU::BytesPerSample() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006234"></a>

## webrtc::AudioEncoderPcmU::GetCodecType

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/audio_encoder_pcm.h, строка 120 · prototype

```
AudioEncoder::CodecType webrtc::AudioEncoderPcmU::GetCodecType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006235"></a>

## WebRtcG711_EncodeA

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/g711_interface.h, строка 42 · prototype

```
size_t WebRtcG711_EncodeA(const int16_t * speechIn,size_t len,uint8_t * encoded)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006236"></a>

## WebRtcG711_EncodeU

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/g711_interface.h, строка 63 · prototype

```
size_t WebRtcG711_EncodeU(const int16_t * speechIn,size_t len,uint8_t * encoded)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006237"></a>

## WebRtcG711_DecodeA

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/g711_interface.h, строка 86 · prototype

```
size_t WebRtcG711_DecodeA(const uint8_t * encoded,size_t len,int16_t * decoded,int16_t * speechType)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006238"></a>

## WebRtcG711_DecodeU

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/g711_interface.h, строка 110 · prototype

```
size_t WebRtcG711_DecodeU(const uint8_t * encoded,size_t len,int16_t * decoded,int16_t * speechType)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006239"></a>

## WebRtcG711_Version

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g711/g711_interface.h, строка 130 · prototype

```
int16_t WebRtcG711_Version(char * version,int16_t lenBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006240"></a>

## webrtc::AudioDecoderG722Impl::AudioDecoderG722Impl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_decoder_g722.h, строка 22 · prototype

```
webrtc::AudioDecoderG722Impl::AudioDecoderG722Impl()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006241"></a>

## webrtc::AudioDecoderG722Impl::AudioDecoderG722Impl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_decoder_g722.h, строка 25 · prototype

```
webrtc::AudioDecoderG722Impl::AudioDecoderG722Impl(const AudioDecoderG722Impl &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006242"></a>

## webrtc::AudioDecoderG722Impl::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_decoder_g722.h, строка 26 · prototype

```
AudioDecoderG722Impl & webrtc::AudioDecoderG722Impl::operator =(const AudioDecoderG722Impl &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006243"></a>

## webrtc::AudioDecoderG722Impl::HasDecodePlc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_decoder_g722.h, строка 28 · prototype

```
bool webrtc::AudioDecoderG722Impl::HasDecodePlc() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006244"></a>

## webrtc::AudioDecoderG722Impl::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_decoder_g722.h, строка 29 · prototype

```
void webrtc::AudioDecoderG722Impl::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006245"></a>

## webrtc::AudioDecoderG722Impl::ParsePayload

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_decoder_g722.h, строка 30 · prototype

```
std::vector<ParseResult> webrtc::AudioDecoderG722Impl::ParsePayload(rtc::Buffer && payload,uint32_t timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006246"></a>

## webrtc::AudioDecoderG722Impl::PacketDuration

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_decoder_g722.h, строка 32 · prototype

```
int webrtc::AudioDecoderG722Impl::PacketDuration(const uint8_t * encoded,size_t encoded_len) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006247"></a>

## webrtc::AudioDecoderG722Impl::SampleRateHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_decoder_g722.h, строка 33 · prototype

```
int webrtc::AudioDecoderG722Impl::SampleRateHz() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006248"></a>

## webrtc::AudioDecoderG722Impl::Channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_decoder_g722.h, строка 34 · prototype

```
size_t webrtc::AudioDecoderG722Impl::Channels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006249"></a>

## webrtc::AudioDecoderG722Impl::DecodeInternal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_decoder_g722.h, строка 37 · prototype

```
int webrtc::AudioDecoderG722Impl::DecodeInternal(const uint8_t * encoded,size_t encoded_len,int sample_rate_hz,int16_t * decoded,SpeechType * speech_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006250"></a>

## webrtc::AudioDecoderG722StereoImpl::AudioDecoderG722StereoImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_decoder_g722.h, строка 49 · prototype

```
webrtc::AudioDecoderG722StereoImpl::AudioDecoderG722StereoImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006251"></a>

## webrtc::AudioDecoderG722StereoImpl::AudioDecoderG722StereoImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_decoder_g722.h, строка 52 · prototype

```
webrtc::AudioDecoderG722StereoImpl::AudioDecoderG722StereoImpl(const AudioDecoderG722StereoImpl &)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006252"></a>

## webrtc::AudioDecoderG722StereoImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_decoder_g722.h, строка 53 · prototype

```
AudioDecoderG722StereoImpl & webrtc::AudioDecoderG722StereoImpl::operator =(const AudioDecoderG722StereoImpl &)
```

Явное объявление · строки 53–53

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006253"></a>

## webrtc::AudioDecoderG722StereoImpl::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_decoder_g722.h, строка 56 · prototype

```
void webrtc::AudioDecoderG722StereoImpl::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006254"></a>

## webrtc::AudioDecoderG722StereoImpl::ParsePayload

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_decoder_g722.h, строка 57 · prototype

```
std::vector<ParseResult> webrtc::AudioDecoderG722StereoImpl::ParsePayload(rtc::Buffer && payload,uint32_t timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006255"></a>

## webrtc::AudioDecoderG722StereoImpl::SampleRateHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_decoder_g722.h, строка 59 · prototype

```
int webrtc::AudioDecoderG722StereoImpl::SampleRateHz() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006256"></a>

## webrtc::AudioDecoderG722StereoImpl::PacketDuration

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_decoder_g722.h, строка 60 · prototype

```
int webrtc::AudioDecoderG722StereoImpl::PacketDuration(const uint8_t * encoded,size_t encoded_len) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006257"></a>

## webrtc::AudioDecoderG722StereoImpl::Channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_decoder_g722.h, строка 61 · prototype

```
size_t webrtc::AudioDecoderG722StereoImpl::Channels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006258"></a>

## webrtc::AudioDecoderG722StereoImpl::DecodeInternal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_decoder_g722.h, строка 64 · prototype

```
int webrtc::AudioDecoderG722StereoImpl::DecodeInternal(const uint8_t * encoded,size_t encoded_len,int sample_rate_hz,int16_t * decoded,SpeechType * speech_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006259"></a>

## webrtc::AudioDecoderG722StereoImpl::SplitStereoPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_decoder_g722.h, строка 76 · prototype

```
void webrtc::AudioDecoderG722StereoImpl::SplitStereoPacket(const uint8_t * encoded,size_t encoded_len,uint8_t * encoded_deinterleaved)
```

Комментарий исходника

```
Splits the stereo-interleaved payload in `encoded` into separate payloads
for left and right channels. The separated payloads are written to
`encoded_deinterleaved`, which must hold at least `encoded_len` samples.
The left channel starts at offset 0, while the right channel starts at
offset encoded_len / 2 into `encoded_deinterleaved`.
```

<a id="sym-2006260"></a>

## webrtc::AudioEncoderG722Impl::AudioEncoderG722Impl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_encoder_g722.h, строка 28 · prototype

```
webrtc::AudioEncoderG722Impl::AudioEncoderG722Impl(const AudioEncoderG722Config & config,int payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006261"></a>

## webrtc::AudioEncoderG722Impl::AudioEncoderG722Impl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_encoder_g722.h, строка 31 · prototype

```
webrtc::AudioEncoderG722Impl::AudioEncoderG722Impl(const AudioEncoderG722Impl &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006262"></a>

## webrtc::AudioEncoderG722Impl::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_encoder_g722.h, строка 32 · prototype

```
AudioEncoderG722Impl & webrtc::AudioEncoderG722Impl::operator =(const AudioEncoderG722Impl &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006263"></a>

## webrtc::AudioEncoderG722Impl::SampleRateHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_encoder_g722.h, строка 34 · prototype

```
int webrtc::AudioEncoderG722Impl::SampleRateHz() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006264"></a>

## webrtc::AudioEncoderG722Impl::NumChannels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_encoder_g722.h, строка 35 · prototype

```
size_t webrtc::AudioEncoderG722Impl::NumChannels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006265"></a>

## webrtc::AudioEncoderG722Impl::RtpTimestampRateHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_encoder_g722.h, строка 36 · prototype

```
int webrtc::AudioEncoderG722Impl::RtpTimestampRateHz() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006266"></a>

## webrtc::AudioEncoderG722Impl::Num10MsFramesInNextPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_encoder_g722.h, строка 37 · prototype

```
size_t webrtc::AudioEncoderG722Impl::Num10MsFramesInNextPacket() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006267"></a>

## webrtc::AudioEncoderG722Impl::Max10MsFramesInAPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_encoder_g722.h, строка 38 · prototype

```
size_t webrtc::AudioEncoderG722Impl::Max10MsFramesInAPacket() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006268"></a>

## webrtc::AudioEncoderG722Impl::GetTargetBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_encoder_g722.h, строка 39 · prototype

```
int webrtc::AudioEncoderG722Impl::GetTargetBitrate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006269"></a>

## webrtc::AudioEncoderG722Impl::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_encoder_g722.h, строка 40 · prototype

```
void webrtc::AudioEncoderG722Impl::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006270"></a>

## webrtc::AudioEncoderG722Impl::GetFrameLengthRange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_encoder_g722.h, строка 41 · prototype

```
absl::optional<std::pair<TimeDelta,TimeDelta>> webrtc::AudioEncoderG722Impl::GetFrameLengthRange() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006271"></a>

## webrtc::AudioEncoderG722Impl::EncodeImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_encoder_g722.h, строка 45 · prototype

```
EncodedInfo webrtc::AudioEncoderG722Impl::EncodeImpl(uint32_t rtp_timestamp,rtc::ArrayView<const int16_t> audio,rtc::Buffer * encoded)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006272"></a>

## webrtc::AudioEncoderG722Impl::EncoderState::EncoderState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_encoder_g722.h, строка 55 · prototype

```
webrtc::AudioEncoderG722Impl::EncoderState::EncoderState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006273"></a>

## webrtc::AudioEncoderG722Impl::EncoderState::~EncoderState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_encoder_g722.h, строка 56 · prototype

```
webrtc::AudioEncoderG722Impl::EncoderState::~EncoderState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006274"></a>

## webrtc::AudioEncoderG722Impl::SamplesPerChannel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/audio_encoder_g722.h, строка 59 · prototype

```
size_t webrtc::AudioEncoderG722Impl::SamplesPerChannel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006275"></a>

## WebRtcG722_CreateEncoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/g722_interface.h, строка 46 · prototype

```
int16_t WebRtcG722_CreateEncoder(G722EncInst ** G722enc_inst)
```

Комментарий исходника

```
**************************************************************************
WebRtcG722_CreateEncoder(...)

Create memory used for G722 encoder

Input:
    - G722enc_inst         : G722 instance for encoder

Return value               :  0 - Ok
                             -1 - Error
```

<a id="sym-2006276"></a>

## WebRtcG722_EncoderInit

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/g722_interface.h, строка 61 · prototype

```
int16_t WebRtcG722_EncoderInit(G722EncInst * G722enc_inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006277"></a>

## WebRtcG722_FreeEncoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/g722_interface.h, строка 74 · prototype

```
int WebRtcG722_FreeEncoder(G722EncInst * G722enc_inst)
```

Комментарий исходника

```
**************************************************************************
WebRtcG722_FreeEncoder(...)

Free the memory used for G722 encoder

Input:
    - G722enc_inst         : G722 instance for encoder

Return value               :  0 - Ok
                             -1 - Error
```

<a id="sym-2006278"></a>

## WebRtcG722_Encode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/g722_interface.h, строка 93 · prototype

```
size_t WebRtcG722_Encode(G722EncInst * G722enc_inst,const int16_t * speechIn,size_t len,uint8_t * encoded)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006279"></a>

## WebRtcG722_CreateDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/g722_interface.h, строка 109 · prototype

```
int16_t WebRtcG722_CreateDecoder(G722DecInst ** G722dec_inst)
```

Комментарий исходника

```
**************************************************************************
WebRtcG722_CreateDecoder(...)

Create memory used for G722 encoder

Input:
    - G722dec_inst         : G722 instance for decoder

Return value               :  0 - Ok
                             -1 - Error
```

<a id="sym-2006280"></a>

## WebRtcG722_DecoderInit

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/g722_interface.h, строка 120 · prototype

```
void WebRtcG722_DecoderInit(G722DecInst * inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006281"></a>

## WebRtcG722_FreeDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/g722_interface.h, строка 134 · prototype

```
int WebRtcG722_FreeDecoder(G722DecInst * G722dec_inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006282"></a>

## WebRtcG722_Decode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/g722_interface.h, строка 156 · prototype

```
size_t WebRtcG722_Decode(G722DecInst * G722dec_inst,const uint8_t * encoded,size_t len,int16_t * decoded,int16_t * speechType)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006283"></a>

## WebRtcG722_Version

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/g722/g722_interface.h, строка 168 · prototype

```
int16_t WebRtcG722_Version(char * versionStr,short len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006284"></a>

## WebRtcIlbcfix_AbsQuant

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/abs_quant.h, строка 32 · prototype

```
void WebRtcIlbcfix_AbsQuant(IlbcEncoder * iLBCenc_inst,iLBC_bits * iLBC_encbits,int16_t * in,int16_t * weightDenum)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006285"></a>

## WebRtcIlbcfix_AbsQuantLoop

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/abs_quant_loop.h, строка 30 · prototype

```
void WebRtcIlbcfix_AbsQuantLoop(int16_t * syntOutIN,int16_t * in_weightedIN,int16_t * weightDenumIN,size_t * quantLenIN,int16_t * idxVecIN)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006286"></a>

## webrtc::AudioDecoderIlbcImpl::AudioDecoderIlbcImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/audio_decoder_ilbc.h, строка 28 · prototype

```
webrtc::AudioDecoderIlbcImpl::AudioDecoderIlbcImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006287"></a>

## webrtc::AudioDecoderIlbcImpl::AudioDecoderIlbcImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/audio_decoder_ilbc.h, строка 31 · prototype

```
webrtc::AudioDecoderIlbcImpl::AudioDecoderIlbcImpl(const AudioDecoderIlbcImpl &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006288"></a>

## webrtc::AudioDecoderIlbcImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/audio_decoder_ilbc.h, строка 32 · prototype

```
AudioDecoderIlbcImpl & webrtc::AudioDecoderIlbcImpl::operator =(const AudioDecoderIlbcImpl &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006289"></a>

## webrtc::AudioDecoderIlbcImpl::HasDecodePlc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/audio_decoder_ilbc.h, строка 34 · prototype

```
bool webrtc::AudioDecoderIlbcImpl::HasDecodePlc() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006290"></a>

## webrtc::AudioDecoderIlbcImpl::DecodePlc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/audio_decoder_ilbc.h, строка 35 · prototype

```
size_t webrtc::AudioDecoderIlbcImpl::DecodePlc(size_t num_frames,int16_t * decoded)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006291"></a>

## webrtc::AudioDecoderIlbcImpl::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/audio_decoder_ilbc.h, строка 36 · prototype

```
void webrtc::AudioDecoderIlbcImpl::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006292"></a>

## webrtc::AudioDecoderIlbcImpl::ParsePayload

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/audio_decoder_ilbc.h, строка 37 · prototype

```
std::vector<ParseResult> webrtc::AudioDecoderIlbcImpl::ParsePayload(rtc::Buffer && payload,uint32_t timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006293"></a>

## webrtc::AudioDecoderIlbcImpl::SampleRateHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/audio_decoder_ilbc.h, строка 39 · prototype

```
int webrtc::AudioDecoderIlbcImpl::SampleRateHz() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006294"></a>

## webrtc::AudioDecoderIlbcImpl::Channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/audio_decoder_ilbc.h, строка 40 · prototype

```
size_t webrtc::AudioDecoderIlbcImpl::Channels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006295"></a>

## webrtc::AudioDecoderIlbcImpl::DecodeInternal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/audio_decoder_ilbc.h, строка 43 · prototype

```
int webrtc::AudioDecoderIlbcImpl::DecodeInternal(const uint8_t * encoded,size_t encoded_len,int sample_rate_hz,int16_t * decoded,SpeechType * speech_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006296"></a>

## webrtc::AudioEncoderIlbcImpl::AudioEncoderIlbcImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/audio_encoder_ilbc.h, строка 29 · prototype

```
webrtc::AudioEncoderIlbcImpl::AudioEncoderIlbcImpl(const AudioEncoderIlbcConfig & config,int payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006297"></a>

## webrtc::AudioEncoderIlbcImpl::AudioEncoderIlbcImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/audio_encoder_ilbc.h, строка 32 · prototype

```
webrtc::AudioEncoderIlbcImpl::AudioEncoderIlbcImpl(const AudioEncoderIlbcImpl &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006298"></a>

## webrtc::AudioEncoderIlbcImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/audio_encoder_ilbc.h, строка 33 · prototype

```
AudioEncoderIlbcImpl & webrtc::AudioEncoderIlbcImpl::operator =(const AudioEncoderIlbcImpl &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006299"></a>

## webrtc::AudioEncoderIlbcImpl::SampleRateHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/audio_encoder_ilbc.h, строка 35 · prototype

```
int webrtc::AudioEncoderIlbcImpl::SampleRateHz() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006300"></a>

## webrtc::AudioEncoderIlbcImpl::NumChannels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/audio_encoder_ilbc.h, строка 36 · prototype

```
size_t webrtc::AudioEncoderIlbcImpl::NumChannels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006301"></a>

## webrtc::AudioEncoderIlbcImpl::Num10MsFramesInNextPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/audio_encoder_ilbc.h, строка 37 · prototype

```
size_t webrtc::AudioEncoderIlbcImpl::Num10MsFramesInNextPacket() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006302"></a>

## webrtc::AudioEncoderIlbcImpl::Max10MsFramesInAPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/audio_encoder_ilbc.h, строка 38 · prototype

```
size_t webrtc::AudioEncoderIlbcImpl::Max10MsFramesInAPacket() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006303"></a>

## webrtc::AudioEncoderIlbcImpl::GetTargetBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/audio_encoder_ilbc.h, строка 39 · prototype

```
int webrtc::AudioEncoderIlbcImpl::GetTargetBitrate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006304"></a>

## webrtc::AudioEncoderIlbcImpl::EncodeImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/audio_encoder_ilbc.h, строка 40 · prototype

```
EncodedInfo webrtc::AudioEncoderIlbcImpl::EncodeImpl(uint32_t rtp_timestamp,rtc::ArrayView<const int16_t> audio,rtc::Buffer * encoded)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006305"></a>

## webrtc::AudioEncoderIlbcImpl::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/audio_encoder_ilbc.h, строка 43 · prototype

```
void webrtc::AudioEncoderIlbcImpl::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006306"></a>

## webrtc::AudioEncoderIlbcImpl::GetFrameLengthRange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/audio_encoder_ilbc.h, строка 44 · prototype

```
absl::optional<std::pair<TimeDelta,TimeDelta>> webrtc::AudioEncoderIlbcImpl::GetFrameLengthRange() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006307"></a>

## webrtc::AudioEncoderIlbcImpl::RequiredOutputSizeBytes

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/audio_encoder_ilbc.h, строка 48 · prototype

```
size_t webrtc::AudioEncoderIlbcImpl::RequiredOutputSizeBytes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006308"></a>

## WebRtcIlbcfix_AugmentedCbCorr

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/augmented_cb_corr.h, строка 29 · prototype

```
void WebRtcIlbcfix_AugmentedCbCorr(int16_t * target,int16_t * buffer,int16_t * interpSamples,int32_t * crossDot,size_t low,size_t high,int scale)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006309"></a>

## WebRtcIlbcfix_BwExpand

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/bw_expand.h, строка 29 · prototype

```
void WebRtcIlbcfix_BwExpand(int16_t * out,int16_t * in,int16_t * coef,int16_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006310"></a>

## WebRtcIlbcfix_CbConstruct

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/cb_construct.h, строка 35 · prototype

```
ABSL_MUST_USE_RESULT bool WebRtcIlbcfix_CbConstruct(int16_t * decvector,const int16_t * index,const int16_t * gain_index,int16_t * mem,size_t lMem,size_t veclen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006311"></a>

## WebRtcIlbcfix_CbMemEnergy

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/cb_mem_energy.h, строка 25 · prototype

```
void WebRtcIlbcfix_CbMemEnergy(size_t range,int16_t * CB,int16_t * filteredCB,size_t lMem,size_t lTarget,int16_t * energyW16,int16_t * energyShifts,int scale,size_t base_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006312"></a>

## WebRtcIlbcfix_CbMemEnergyAugmentation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/cb_mem_energy_augmentation.h, строка 25 · prototype

```
void WebRtcIlbcfix_CbMemEnergyAugmentation(int16_t * interpSamples,int16_t * CBmem,int scale,size_t base_size,int16_t * energyW16,int16_t * energyShifts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006313"></a>

## WebRtcIlbcfix_CbMemEnergyCalc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/cb_mem_energy_calc.h, строка 25 · prototype

```
void WebRtcIlbcfix_CbMemEnergyCalc(int32_t energy,size_t range,int16_t * ppi,int16_t * ppo,int16_t * energyW16,int16_t * energyShifts,int scale,size_t base_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006314"></a>

## WebRtcIlbcfix_CbSearch

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/cb_search.h, строка 27 · prototype

```
void WebRtcIlbcfix_CbSearch(IlbcEncoder * iLBCenc_inst,int16_t * index,int16_t * gain_index,int16_t * intarget,int16_t * decResidual,size_t lMem,size_t lTarget,int16_t * weightDenum,size_t block)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006315"></a>

## WebRtcIlbcfix_CbSearchCore

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/cb_search_core.h, строка 25 · prototype

```
void WebRtcIlbcfix_CbSearchCore(int32_t * cDot,size_t range,int16_t stage,int16_t * inverseEnergy,int16_t * inverseEnergyShift,int32_t * Crit,size_t * bestIndex,int32_t * bestCrit,int16_t * bestCritSh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006316"></a>

## WebRtcIlbcfix_CbUpdateBestIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/cb_update_best_index.h, строка 25 · prototype

```
void WebRtcIlbcfix_CbUpdateBestIndex(int32_t CritNew,int16_t CritNewSh,size_t IndexNew,int32_t cDotNew,int16_t invEnergyNew,int16_t energyShiftNew,int32_t * CritMax,int16_t * shTotMax,size_t * bestIndex,int16_t * bestGain)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006317"></a>

## WebRtcIlbcfix_Chebyshev

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/chebyshev.h, строка 32 · prototype

```
int16_t WebRtcIlbcfix_Chebyshev(int16_t x,int16_t * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006318"></a>

## WebRtcIlbcfix_CompCorr

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/comp_corr.h, строка 30 · prototype

```
void WebRtcIlbcfix_CompCorr(int32_t * corr,int32_t * ener,int16_t * buffer,size_t lag,size_t bLen,size_t sRange,int16_t scale)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006319"></a>

## WebRtcIlbcfix_CreateAugmentedVec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/create_augmented_vec.h, строка 30 · prototype

```
void WebRtcIlbcfix_CreateAugmentedVec(size_t index,const int16_t * buffer,int16_t * cbVec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006320"></a>

## WebRtcIlbcfix_DecodeImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/decode.h, строка 33 · prototype

```
ABSL_MUST_USE_RESULT int WebRtcIlbcfix_DecodeImpl(int16_t * decblock,const uint16_t * bytes,IlbcDecoder * iLBCdec_inst,int16_t mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006321"></a>

## WebRtcIlbcfix_DecodeResidual

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/decode_residual.h, строка 36 · prototype

```
ABSL_MUST_USE_RESULT bool WebRtcIlbcfix_DecodeResidual(IlbcDecoder * iLBCdec_inst,iLBC_bits * iLBC_encbits,int16_t * decresidual,int16_t * syntdenum)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006322"></a>

## WebRtcIlbcfix_DecoderInterpolateLsp

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/decoder_interpolate_lsf.h, строка 31 · prototype

```
void WebRtcIlbcfix_DecoderInterpolateLsp(int16_t * syntdenum,int16_t * weightdenum,int16_t * lsfdeq,int16_t length,IlbcDecoder * iLBCdec_inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006323"></a>

## WebRtcIlbcfix_DoThePlc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/do_plc.h, строка 32 · prototype

```
void WebRtcIlbcfix_DoThePlc(int16_t * PLCresidual,int16_t * PLClpc,int16_t PLI,int16_t * decresidual,int16_t * lpc,size_t inlag,IlbcDecoder * iLBCdec_inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006324"></a>

## WebRtcIlbcfix_EncodeImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/encode.h, строка 31 · prototype

```
void WebRtcIlbcfix_EncodeImpl(uint16_t * bytes,const int16_t * block,IlbcEncoder * iLBCenc_inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006325"></a>

## WebRtcIlbcfix_EnergyInverse

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/energy_inverse.h, строка 29 · prototype

```
void WebRtcIlbcfix_EnergyInverse(int16_t * energy,size_t noOfEnergies)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006326"></a>

## WebRtcIlbcfix_EnhUpsample

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/enh_upsample.h, строка 28 · prototype

```
void WebRtcIlbcfix_EnhUpsample(int32_t * useq1,int16_t * seq1)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006327"></a>

## WebRtcIlbcfix_Enhancer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/enhancer.h, строка 30 · prototype

```
void WebRtcIlbcfix_Enhancer(int16_t * odata,int16_t * idata,size_t idatal,size_t centerStartPos,size_t * period,const size_t * plocs,size_t periodl)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006328"></a>

## WebRtcIlbcfix_EnhancerInterface

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/enhancer_interface.h, строка 32 · prototype

```
size_t WebRtcIlbcfix_EnhancerInterface(int16_t * out,const int16_t * in,IlbcDecoder * iLBCdec_inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006329"></a>

## WebRtcIlbcfix_FilteredCbVecs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/filtered_cb_vecs.h, строка 31 · prototype

```
void WebRtcIlbcfix_FilteredCbVecs(int16_t * cbvectors,int16_t * CBmem,size_t lMem,size_t samples)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006330"></a>

## WebRtcIlbcfix_FrameClassify

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/frame_classify.h, строка 27 · prototype

```
size_t WebRtcIlbcfix_FrameClassify(IlbcEncoder * iLBCenc_inst,int16_t * residualFIX)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006331"></a>

## WebRtcIlbcfix_GainDequant

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/gain_dequant.h, строка 29 · prototype

```
int16_t WebRtcIlbcfix_GainDequant(int16_t index,int16_t maxIn,int16_t stage)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006332"></a>

## WebRtcIlbcfix_GainQuant

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/gain_quant.h, строка 29 · prototype

```
int16_t WebRtcIlbcfix_GainQuant(int16_t gain,int16_t maxIn,int16_t stage,int16_t * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006333"></a>

## WebRtcIlbcfix_GetCbVec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/get_cd_vec.h, строка 32 · prototype

```
ABSL_MUST_USE_RESULT bool WebRtcIlbcfix_GetCbVec(int16_t * cbvec,int16_t * mem,size_t index,size_t lMem,size_t cbveclen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006334"></a>

## WebRtcIlbcfix_GetLspPoly

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/get_lsp_poly.h, строка 43 · prototype

```
void WebRtcIlbcfix_GetLspPoly(int16_t * lsp,int32_t * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006335"></a>

## WebRtcIlbcfix_GetSyncSeq

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/get_sync_seq.h, строка 29 · prototype

```
void WebRtcIlbcfix_GetSyncSeq(int16_t * idata,size_t idatal,size_t centerStartPos,size_t * period,const size_t * plocs,size_t periodl,size_t hl,int16_t * surround)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006336"></a>

## WebRtcIlbcfix_HpInput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/hp_input.h, строка 27 · prototype

```
void WebRtcIlbcfix_HpInput(int16_t * signal,int16_t * ba,int16_t * y,int16_t * x,size_t len)
```

Комментарий исходника

```
clang-format off
Bad job here. https://bugs.llvm.org/show_bug.cgi?id=34274
```

<a id="sym-2006337"></a>

## WebRtcIlbcfix_HpOutput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/hp_output.h, строка 27 · prototype

```
void WebRtcIlbcfix_HpOutput(int16_t * signal,int16_t * ba,int16_t * y,int16_t * x,size_t len)
```

Комментарий исходника

```
clang-format off
Bad job here. https://bugs.llvm.org/show_bug.cgi?id=34274
```

<a id="sym-2006338"></a>

## WebRtcIlbcfix_EncoderAssign

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/ilbc.h, строка 60 · prototype

```
int16_t WebRtcIlbcfix_EncoderAssign(IlbcEncoderInstance ** iLBC_encinst,int16_t * ILBCENC_inst_Addr,int16_t * size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006339"></a>

## WebRtcIlbcfix_DecoderAssign

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/ilbc.h, строка 63 · prototype

```
int16_t WebRtcIlbcfix_DecoderAssign(IlbcDecoderInstance ** iLBC_decinst,int16_t * ILBCDEC_inst_Addr,int16_t * size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006340"></a>

## WebRtcIlbcfix_EncoderCreate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/ilbc.h, строка 79 · prototype

```
int16_t WebRtcIlbcfix_EncoderCreate(IlbcEncoderInstance ** iLBC_encinst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006341"></a>

## WebRtcIlbcfix_DecoderCreate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/ilbc.h, строка 80 · prototype

```
int16_t WebRtcIlbcfix_DecoderCreate(IlbcDecoderInstance ** iLBC_decinst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006342"></a>

## WebRtcIlbcfix_EncoderFree

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/ilbc.h, строка 94 · prototype

```
int16_t WebRtcIlbcfix_EncoderFree(IlbcEncoderInstance * iLBC_encinst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006343"></a>

## WebRtcIlbcfix_DecoderFree

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/ilbc.h, строка 95 · prototype

```
int16_t WebRtcIlbcfix_DecoderFree(IlbcDecoderInstance * iLBC_decinst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006344"></a>

## WebRtcIlbcfix_EncoderInit

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/ilbc.h, строка 111 · prototype

```
int16_t WebRtcIlbcfix_EncoderInit(IlbcEncoderInstance * iLBCenc_inst,int16_t frameLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006345"></a>

## WebRtcIlbcfix_Encode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/ilbc.h, строка 133 · prototype

```
int WebRtcIlbcfix_Encode(IlbcEncoderInstance * iLBCenc_inst,const int16_t * speechIn,size_t len,uint8_t * encoded)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006346"></a>

## WebRtcIlbcfix_DecoderInit

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/ilbc.h, строка 153 · prototype

```
int16_t WebRtcIlbcfix_DecoderInit(IlbcDecoderInstance * iLBCdec_inst,int16_t frameLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006347"></a>

## WebRtcIlbcfix_DecoderInit20Ms

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/ilbc.h, строка 155 · prototype

```
void WebRtcIlbcfix_DecoderInit20Ms(IlbcDecoderInstance * iLBCdec_inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006348"></a>

## WebRtcIlbcfix_Decoderinit30Ms

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/ilbc.h, строка 156 · prototype

```
void WebRtcIlbcfix_Decoderinit30Ms(IlbcDecoderInstance * iLBCdec_inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006349"></a>

## WebRtcIlbcfix_Decode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/ilbc.h, строка 178 · prototype

```
int WebRtcIlbcfix_Decode(IlbcDecoderInstance * iLBCdec_inst,const uint8_t * encoded,size_t len,int16_t * decoded,int16_t * speechType)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006350"></a>

## WebRtcIlbcfix_Decode20Ms

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/ilbc.h, строка 183 · prototype

```
int WebRtcIlbcfix_Decode20Ms(IlbcDecoderInstance * iLBCdec_inst,const uint8_t * encoded,size_t len,int16_t * decoded,int16_t * speechType)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006351"></a>

## WebRtcIlbcfix_Decode30Ms

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/ilbc.h, строка 188 · prototype

```
int WebRtcIlbcfix_Decode30Ms(IlbcDecoderInstance * iLBCdec_inst,const uint8_t * encoded,size_t len,int16_t * decoded,int16_t * speechType)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006352"></a>

## WebRtcIlbcfix_DecodePlc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/ilbc.h, строка 211 · prototype

```
size_t WebRtcIlbcfix_DecodePlc(IlbcDecoderInstance * iLBCdec_inst,int16_t * decoded,size_t noOfLostFrames)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006353"></a>

## WebRtcIlbcfix_NetEqPlc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/ilbc.h, строка 232 · prototype

```
size_t WebRtcIlbcfix_NetEqPlc(IlbcDecoderInstance * iLBCdec_inst,int16_t * decoded,size_t noOfLostFrames)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006354"></a>

## WebRtcIlbcfix_version

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/ilbc.h, строка 245 · prototype

```
void WebRtcIlbcfix_version(char * version)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006355"></a>

## WebRtcIlbcfix_IndexConvDec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/index_conv_dec.h, строка 24 · prototype

```
void WebRtcIlbcfix_IndexConvDec(int16_t * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006356"></a>

## WebRtcIlbcfix_IndexConvEnc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/index_conv_enc.h, строка 28 · prototype

```
void WebRtcIlbcfix_IndexConvEnc(int16_t * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006357"></a>

## WebRtcIlbcfix_InitDecode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/init_decode.h, строка 30 · prototype

```
int WebRtcIlbcfix_InitDecode(IlbcDecoder * iLBCdec_inst,int16_t mode,int use_enhancer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006358"></a>

## WebRtcIlbcfix_InitEncode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/init_encode.h, строка 30 · prototype

```
int WebRtcIlbcfix_InitEncode(IlbcEncoder * iLBCenc_inst,int16_t mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006359"></a>

## WebRtcIlbcfix_Interpolate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/interpolate.h, строка 28 · prototype

```
void WebRtcIlbcfix_Interpolate(int16_t * out,int16_t * in1,int16_t * in2,int16_t coef,int16_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006360"></a>

## WebRtcIlbcfix_InterpolateSamples

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/interpolate_samples.h, строка 29 · prototype

```
void WebRtcIlbcfix_InterpolateSamples(int16_t * interpSamples,int16_t * CBmem,size_t lMem)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006361"></a>

## WebRtcIlbcfix_LpcEncode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/lpc_encode.h, строка 31 · prototype

```
void WebRtcIlbcfix_LpcEncode(int16_t * syntdenum,int16_t * weightdenum,int16_t * lsf_index,int16_t * data,IlbcEncoder * iLBCenc_inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006362"></a>

## WebRtcIlbcfix_LsfCheck

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/lsf_check.h, строка 28 · prototype

```
int WebRtcIlbcfix_LsfCheck(int16_t * lsf,int dim,int NoAn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006363"></a>

## WebRtcIlbcfix_LspInterpolate2PolyDec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/lsf_interpolate_to_poly_dec.h, строка 28 · prototype

```
void WebRtcIlbcfix_LspInterpolate2PolyDec(int16_t * a,int16_t * lsf1,int16_t * lsf2,int16_t coef,int16_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006364"></a>

## WebRtcIlbcfix_LsfInterpolate2PloyEnc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/lsf_interpolate_to_poly_enc.h, строка 29 · prototype

```
void WebRtcIlbcfix_LsfInterpolate2PloyEnc(int16_t * a,int16_t * lsf1,int16_t * lsf2,int16_t coef,int16_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006365"></a>

## WebRtcIlbcfix_Lsf2Lsp

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/lsf_to_lsp.h, строка 28 · prototype

```
void WebRtcIlbcfix_Lsf2Lsp(int16_t * lsf,int16_t * lsp,int16_t m)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006366"></a>

## WebRtcIlbcfix_Lsf2Poly

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/lsf_to_poly.h, строка 28 · prototype

```
void WebRtcIlbcfix_Lsf2Poly(int16_t * a,int16_t * lsf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006367"></a>

## WebRtcIlbcfix_Lsp2Lsf

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/lsp_to_lsf.h, строка 28 · prototype

```
void WebRtcIlbcfix_Lsp2Lsf(int16_t * lsp,int16_t * lsf,int16_t m)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006368"></a>

## WebRtcIlbcfix_MyCorr

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/my_corr.h, строка 29 · prototype

```
void WebRtcIlbcfix_MyCorr(int32_t * corr,const int16_t * seq1,size_t dim1,const int16_t * seq2,size_t dim2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006369"></a>

## WebRtcIlbcfix_NearestNeighbor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/nearest_neighbor.h, строка 30 · prototype

```
void WebRtcIlbcfix_NearestNeighbor(size_t * index,const size_t * array,size_t value,size_t arlength)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006370"></a>

## WebRtcIlbcfix_PackBits

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/pack_bits.h, строка 28 · prototype

```
void WebRtcIlbcfix_PackBits(uint16_t * bitstream,iLBC_bits * enc_bits,int16_t mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006371"></a>

## WebRtcIlbcfix_Poly2Lsf

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/poly_to_lsf.h, строка 28 · prototype

```
void WebRtcIlbcfix_Poly2Lsf(int16_t * lsf,int16_t * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006372"></a>

## WebRtcIlbcfix_Poly2Lsp

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/poly_to_lsp.h, строка 29 · prototype

```
void WebRtcIlbcfix_Poly2Lsp(int16_t * a,int16_t * lsp,int16_t * old_lsp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006373"></a>

## WebRtcIlbcfix_Refiner

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/refiner.h, строка 33 · prototype

```
void WebRtcIlbcfix_Refiner(size_t * updStartPos,int16_t * idata,size_t idatal,size_t centerStartPos,size_t estSegPos,int16_t * surround,int16_t gain)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006374"></a>

## WebRtcIlbcfix_SimpleInterpolateLsf

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/simple_interpolate_lsf.h, строка 30 · prototype

```
void WebRtcIlbcfix_SimpleInterpolateLsf(int16_t * syntdenum,int16_t * weightdenum,int16_t * lsf,int16_t * lsfdeq,int16_t * lsfold,int16_t * lsfdeqold,int16_t length,IlbcEncoder * iLBCenc_inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006375"></a>

## WebRtcIlbcfix_SimpleLpcAnalysis

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/simple_lpc_analysis.h, строка 30 · prototype

```
void WebRtcIlbcfix_SimpleLpcAnalysis(int16_t * lsf,int16_t * data,IlbcEncoder * iLBCenc_inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006376"></a>

## WebRtcIlbcfix_SimpleLsfDeQ

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/simple_lsf_dequant.h, строка 28 · prototype

```
void WebRtcIlbcfix_SimpleLsfDeQ(int16_t * lsfdeq,int16_t * index,int16_t lpc_n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006377"></a>

## WebRtcIlbcfix_SimpleLsfQ

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/simple_lsf_quant.h, строка 28 · prototype

```
void WebRtcIlbcfix_SimpleLsfQ(int16_t * lsfdeq,int16_t * index,int16_t * lsf,int16_t lpc_n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006378"></a>

## WebRtcIlbcfix_Smooth

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/smooth.h, строка 28 · prototype

```
void WebRtcIlbcfix_Smooth(int16_t * odata,int16_t * current,int16_t * surround)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006379"></a>

## WebRtcIlbcfix_Smooth_odata

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/smooth_out_data.h, строка 28 · prototype

```
int32_t WebRtcIlbcfix_Smooth_odata(int16_t * odata,int16_t * psseq,int16_t * surround,int16_t C)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006380"></a>

## WebRtcIlbcfix_SortSq

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/sort_sq.h, строка 28 · prototype

```
void WebRtcIlbcfix_SortSq(int16_t * xq,int16_t * index,int16_t x,const int16_t * cb,int16_t cb_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006381"></a>

## WebRtcIlbcfix_SplitVq

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/split_vq.h, строка 28 · prototype

```
void WebRtcIlbcfix_SplitVq(int16_t * qX,int16_t * index,int16_t * X,int16_t * CB,int16_t * dim,int16_t * cbsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006382"></a>

## WebRtcIlbcfix_StateConstruct

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/state_construct.h, строка 29 · prototype

```
void WebRtcIlbcfix_StateConstruct(size_t idxForMax,int16_t * idxVec,int16_t * syntDenum,int16_t * Out_fix,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006383"></a>

## WebRtcIlbcfix_StateSearch

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/state_search.h, строка 31 · prototype

```
void WebRtcIlbcfix_StateSearch(IlbcEncoder * iLBCenc_inst,iLBC_bits * iLBC_encbits,int16_t * residual,int16_t * syntDenum,int16_t * weightDenum)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006384"></a>

## WebRtcIlbcfix_SwapBytes

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/swap_bytes.h, строка 29 · prototype

```
void WebRtcIlbcfix_SwapBytes(const uint16_t * input,size_t wordLength,uint16_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006385"></a>

## WebRtcIlbcfix_UnpackBits

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/unpack_bits.h, строка 31 · prototype

```
int16_t WebRtcIlbcfix_UnpackBits(const uint16_t * bitstream,iLBC_bits * enc_bits,int16_t mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006386"></a>

## WebRtcIlbcfix_Vq3

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/vq3.h, строка 28 · prototype

```
void WebRtcIlbcfix_Vq3(int16_t * Xq,int16_t * index,int16_t * CB,int16_t * X,int16_t n_cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006387"></a>

## WebRtcIlbcfix_Vq4

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/vq4.h, строка 28 · prototype

```
void WebRtcIlbcfix_Vq4(int16_t * Xq,int16_t * index,int16_t * CB,int16_t * X,int16_t n_cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006388"></a>

## WebRtcIlbcfix_Window32W32

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/window32_w32.h, строка 29 · prototype

```
void WebRtcIlbcfix_Window32W32(int32_t * z,int32_t * x,const int32_t * y,size_t N)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006389"></a>

## WebRtcIlbcfix_XcorrCoef

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/ilbc/xcorr_coef.h, строка 30 · prototype

```
size_t WebRtcIlbcfix_XcorrCoef(int16_t * target,int16_t * regressor,size_t subl,size_t searchLen,size_t offset,int16_t step)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006390"></a>

## webrtc::AudioDecoderIsacT::Config::IsOk

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_decoder_isac_t.h, строка 26 · prototype

```
bool webrtc::AudioDecoderIsacT::Config::IsOk() const
```

[Разбор связанной реализации](symbols-2007.md#sym-2006401)

<a id="sym-2006391"></a>

## webrtc::AudioDecoderIsacT::AudioDecoderIsacT

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_decoder_isac_t.h, строка 29 · prototype

```
webrtc::AudioDecoderIsacT::AudioDecoderIsacT(const Config & config)
```

[Разбор связанной реализации](symbols-2007.md#sym-2006402)

<a id="sym-2006392"></a>

## webrtc::AudioDecoderIsacT::AudioDecoderIsacT

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_decoder_isac_t.h, строка 32 · prototype

```
webrtc::AudioDecoderIsacT::AudioDecoderIsacT(const AudioDecoderIsacT &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006393"></a>

## webrtc::AudioDecoderIsacT::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_decoder_isac_t.h, строка 33 · prototype

```
AudioDecoderIsacT & webrtc::AudioDecoderIsacT::operator =(const AudioDecoderIsacT &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006394"></a>

## webrtc::AudioDecoderIsacT::HasDecodePlc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_decoder_isac_t.h, строка 35 · prototype

```
bool webrtc::AudioDecoderIsacT::HasDecodePlc() const
```

[Разбор связанной реализации](symbols-2007.md#sym-2006405)

<a id="sym-2006395"></a>

## webrtc::AudioDecoderIsacT::DecodePlc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_decoder_isac_t.h, строка 36 · prototype

```
size_t webrtc::AudioDecoderIsacT::DecodePlc(size_t num_frames,int16_t * decoded)
```

[Разбор связанной реализации](symbols-2007.md#sym-2006406)

<a id="sym-2006396"></a>

## webrtc::AudioDecoderIsacT::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_decoder_isac_t.h, строка 37 · prototype

```
void webrtc::AudioDecoderIsacT::Reset()
```

[Разбор связанной реализации](symbols-2007.md#sym-2006407)

<a id="sym-2006397"></a>

## webrtc::AudioDecoderIsacT::ErrorCode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_decoder_isac_t.h, строка 38 · prototype

```
int webrtc::AudioDecoderIsacT::ErrorCode()
```

[Разбор связанной реализации](symbols-2007.md#sym-2006408)

<a id="sym-2006398"></a>

## webrtc::AudioDecoderIsacT::SampleRateHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_decoder_isac_t.h, строка 39 · prototype

```
int webrtc::AudioDecoderIsacT::SampleRateHz() const
```

[Разбор связанной реализации](symbols-2007.md#sym-2006409)

<a id="sym-2006399"></a>

## webrtc::AudioDecoderIsacT::Channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_decoder_isac_t.h, строка 40 · prototype

```
size_t webrtc::AudioDecoderIsacT::Channels() const
```

[Разбор связанной реализации](symbols-2007.md#sym-2006410)

<a id="sym-2006400"></a>

## webrtc::AudioDecoderIsacT::DecodeInternal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_decoder_isac_t.h, строка 41 · prototype

```
int webrtc::AudioDecoderIsacT::DecodeInternal(const uint8_t * encoded,size_t encoded_len,int sample_rate_hz,int16_t * decoded,SpeechType * speech_type)
```

[Разбор связанной реализации](symbols-2007.md#sym-2006404)

<a id="sym-2006401"></a>

## webrtc::AudioDecoderIsacT::Config::IsOk

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_decoder_isac_t_impl.h, строка 20 · function

```
bool webrtc::AudioDecoderIsacT::Config::IsOk() const
```

Границы Ctags · строки 20–22

```
21 Возвращает (sample_rate_hz == 16000 || sample_rate_hz == 32000)
```

<a id="sym-2006402"></a>

## webrtc::AudioDecoderIsacT::AudioDecoderIsacT

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_decoder_isac_t_impl.h, строка 25 · function

```
webrtc::AudioDecoderIsacT::AudioDecoderIsacT(const Config & config)
```

AST · строки 25–32

```
26 Инициализирует — : sample_rate_hz_(config.sample_rate_hz)
27 Операция — RTC_CHECK(config.IsOk()) << "Unsupported sample rate " << config.sample_rate_hz
29 Вызывает RTC_CHECK_EQ(0, T::Create(&isac_state_))
30 Вызывает T::DecoderInit(isac_state_)
31 Вызывает RTC_CHECK_EQ(0, T::SetDecSampRate(isac_state_, sample_rate_hz_))
```

<a id="sym-2006403"></a>

## webrtc::AudioDecoderIsacT::~AudioDecoderIsacT

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_decoder_isac_t_impl.h, строка 35 · function

```
webrtc::AudioDecoderIsacT::~AudioDecoderIsacT()
```

AST · строки 35–37

```
36 Вызывает RTC_CHECK_EQ(0, T::Free(isac_state_))
```

<a id="sym-2006404"></a>

## webrtc::AudioDecoderIsacT::DecodeInternal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_decoder_isac_t_impl.h, строка 40 · function

```
int webrtc::AudioDecoderIsacT::DecodeInternal(const uint8_t * encoded,size_t encoded_len,int sample_rate_hz,int16_t * decoded,SpeechType * speech_type)
```

AST · строки 40–51

```
45 Вызывает RTC_CHECK_EQ(sample_rate_hz_, sample_rate_hz)
46 Объявляет — int16_t temp_type = 1;
47 Объявляет — int ret = T::DecodeInternal(isac_state_, encoded, encoded_len, decoded, &temp_type);
49 Записывает в *speech_type значение ConvertSpeechType(temp_type)
50 Возвращает ret
```

<a id="sym-2006405"></a>

## webrtc::AudioDecoderIsacT::HasDecodePlc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_decoder_isac_t_impl.h, строка 54 · function

```
bool webrtc::AudioDecoderIsacT::HasDecodePlc() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–56

```
55 Возвращает false
```

<a id="sym-2006406"></a>

## webrtc::AudioDecoderIsacT::DecodePlc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_decoder_isac_t_impl.h, строка 59 · function

```
size_t webrtc::AudioDecoderIsacT::DecodePlc(size_t num_frames,int16_t * decoded)
```

Возвращает результат T::DecodePlc с аргументами isac_state_, decoded, num_frames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–61

```
60 Возвращает T::DecodePlc(isac_state_, decoded, num_frames)
```

<a id="sym-2006407"></a>

## webrtc::AudioDecoderIsacT::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_decoder_isac_t_impl.h, строка 64 · function

```
void webrtc::AudioDecoderIsacT::Reset()
```

Передаёт управление T::DecoderInit с аргументами isac_state_. Сам вызов записан как отдельная инструкция.

AST · строки 64–66

```
65 Вызывает T::DecoderInit(isac_state_)
```

<a id="sym-2006408"></a>

## webrtc::AudioDecoderIsacT::ErrorCode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_decoder_isac_t_impl.h, строка 69 · function

```
int webrtc::AudioDecoderIsacT::ErrorCode()
```

Возвращает результат T::GetErrorCode с аргументами isac_state_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–71

```
70 Возвращает T::GetErrorCode(isac_state_)
```

<a id="sym-2006409"></a>

## webrtc::AudioDecoderIsacT::SampleRateHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_decoder_isac_t_impl.h, строка 74 · function

```
int webrtc::AudioDecoderIsacT::SampleRateHz() const
```

AST · строки 74–76

```
75 Возвращает sample_rate_hz_
```

<a id="sym-2006410"></a>

## webrtc::AudioDecoderIsacT::Channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_decoder_isac_t_impl.h, строка 79 · function

```
size_t webrtc::AudioDecoderIsacT::Channels() const
```

AST · строки 79–81

```
80 Возвращает 1
```

<a id="sym-2006411"></a>

## webrtc::AudioEncoderIsacT::Config::IsOk

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t.h, строка 33 · prototype

```
bool webrtc::AudioEncoderIsacT::Config::IsOk() const
```

[Разбор связанной реализации](symbols-2007.md#sym-2006431)

<a id="sym-2006412"></a>

## webrtc::AudioEncoderIsacT::AudioEncoderIsacT

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t.h, строка 43 · prototype

```
webrtc::AudioEncoderIsacT::AudioEncoderIsacT(const Config & config)
```

[Разбор связанной реализации](symbols-2007.md#sym-2006432)

<a id="sym-2006413"></a>

## webrtc::AudioEncoderIsacT::AudioEncoderIsacT

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t.h, строка 46 · prototype

```
webrtc::AudioEncoderIsacT::AudioEncoderIsacT(const AudioEncoderIsacT &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006414"></a>

## webrtc::AudioEncoderIsacT::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t.h, строка 47 · prototype

```
AudioEncoderIsacT & webrtc::AudioEncoderIsacT::operator =(const AudioEncoderIsacT &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006415"></a>

## webrtc::AudioEncoderIsacT::SampleRateHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t.h, строка 49 · prototype

```
int webrtc::AudioEncoderIsacT::SampleRateHz() const
```

[Разбор связанной реализации](symbols-2007.md#sym-2006434)

<a id="sym-2006416"></a>

## webrtc::AudioEncoderIsacT::NumChannels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t.h, строка 50 · prototype

```
size_t webrtc::AudioEncoderIsacT::NumChannels() const
```

[Разбор связанной реализации](symbols-2007.md#sym-2006435)

<a id="sym-2006417"></a>

## webrtc::AudioEncoderIsacT::Num10MsFramesInNextPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t.h, строка 51 · prototype

```
size_t webrtc::AudioEncoderIsacT::Num10MsFramesInNextPacket() const
```

[Разбор связанной реализации](symbols-2007.md#sym-2006436)

<a id="sym-2006418"></a>

## webrtc::AudioEncoderIsacT::Max10MsFramesInAPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t.h, строка 52 · prototype

```
size_t webrtc::AudioEncoderIsacT::Max10MsFramesInAPacket() const
```

[Разбор связанной реализации](symbols-2007.md#sym-2006437)

<a id="sym-2006419"></a>

## webrtc::AudioEncoderIsacT::GetTargetBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t.h, строка 53 · prototype

```
int webrtc::AudioEncoderIsacT::GetTargetBitrate() const
```

[Разбор связанной реализации](symbols-2007.md#sym-2006438)

<a id="sym-2006420"></a>

## webrtc::AudioEncoderIsacT::SetTargetBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t.h, строка 54 · prototype

```
void webrtc::AudioEncoderIsacT::SetTargetBitrate(int target_bps)
```

[Разбор связанной реализации](symbols-2007.md#sym-2006439)

<a id="sym-2006421"></a>

## webrtc::AudioEncoderIsacT::OnReceivedTargetAudioBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t.h, строка 55 · prototype

```
void webrtc::AudioEncoderIsacT::OnReceivedTargetAudioBitrate(int target_bps)
```

[Разбор связанной реализации](symbols-2007.md#sym-2006440)

<a id="sym-2006422"></a>

## webrtc::AudioEncoderIsacT::OnReceivedUplinkBandwidth

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t.h, строка 56 · prototype

```
void webrtc::AudioEncoderIsacT::OnReceivedUplinkBandwidth(int target_audio_bitrate_bps,absl::optional<int64_t> bwe_period_ms)
```

[Разбор связанной реализации](symbols-2007.md#sym-2006441)

<a id="sym-2006423"></a>

## webrtc::AudioEncoderIsacT::OnReceivedUplinkAllocation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t.h, строка 59 · prototype

```
void webrtc::AudioEncoderIsacT::OnReceivedUplinkAllocation(BitrateAllocationUpdate update)
```

[Разбор связанной реализации](symbols-2007.md#sym-2006442)

<a id="sym-2006424"></a>

## webrtc::AudioEncoderIsacT::OnReceivedOverhead

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t.h, строка 60 · prototype

```
void webrtc::AudioEncoderIsacT::OnReceivedOverhead(size_t overhead_bytes_per_packet)
```

[Разбор связанной реализации](symbols-2007.md#sym-2006443)

<a id="sym-2006425"></a>

## webrtc::AudioEncoderIsacT::EncodeImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t.h, строка 61 · prototype

```
EncodedInfo webrtc::AudioEncoderIsacT::EncodeImpl(uint32_t rtp_timestamp,rtc::ArrayView<const int16_t> audio,rtc::Buffer * encoded)
```

[Разбор связанной реализации](symbols-2007.md#sym-2006444)

<a id="sym-2006426"></a>

## webrtc::AudioEncoderIsacT::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t.h, строка 64 · prototype

```
void webrtc::AudioEncoderIsacT::Reset()
```

[Разбор связанной реализации](symbols-2007.md#sym-2006446)

<a id="sym-2006427"></a>

## webrtc::AudioEncoderIsacT::GetFrameLengthRange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t.h, строка 65 · prototype

```
absl::optional<std::pair<TimeDelta,TimeDelta>> webrtc::AudioEncoderIsacT::GetFrameLengthRange() const
```

[Разбор связанной реализации](symbols-2007.md#sym-2006447)

<a id="sym-2006428"></a>

## webrtc::AudioEncoderIsacT::MaxBitrateBps

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t.h, строка 75 · function

```
int webrtc::AudioEncoderIsacT::MaxBitrateBps(int sample_rate_hz)
```

AST · строки 75–77

```
76 Возвращает sample_rate_hz == 32000 ? 56000 : 32000
```

<a id="sym-2006429"></a>

## webrtc::AudioEncoderIsacT::SetTargetBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t.h, строка 79 · prototype

```
void webrtc::AudioEncoderIsacT::SetTargetBitrate(int target_bps,bool subtract_per_packet_overhead)
```

[Разбор связанной реализации](symbols-2007.md#sym-2006448)

<a id="sym-2006430"></a>

## webrtc::AudioEncoderIsacT::RecreateEncoderInstance

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t.h, строка 82 · prototype

```
void webrtc::AudioEncoderIsacT::RecreateEncoderInstance(const Config & config)
```

[Разбор связанной реализации](symbols-2007.md#sym-2006449)

Комментарий исходника

```
Recreate the iSAC encoder instance with the given settings, and save them.
```

<a id="sym-2006431"></a>

## webrtc::AudioEncoderIsacT::Config::IsOk

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t_impl.h, строка 21 · function

```
bool webrtc::AudioEncoderIsacT::Config::IsOk() const
```

Границы Ctags · строки 21–46

```
22 Если (max_bit_rate < 32000 && max_bit_rate != -1)
23   Возвращает false
24 Если (max_payload_size_bytes < 120 && max_payload_size_bytes != -1)
25   Возвращает false
27 Выбор ветви — switch (sample_rate_hz)
28   Ветка 16000
29     Если (max_bit_rate > 53400)
30       Возвращает false
31     Если (max_payload_size_bytes > 400)
32       Возвращает false
33     Возвращает (frame_size_ms == 30 || frame_size_ms == 60) && (bit_rate == 0 || (bit_rate >= 10000 && bit_rate <= 32000))
35   Ветка 32000
36     Если (max_bit_rate > 160000)
37       Возвращает false
38     Если (max_payload_size_bytes > 600)
39       Возвращает false
40     Возвращает T::has_swb && (frame_size_ms == 30 && (bit_rate == 0 || (bit_rate >= 10000 && bit_rate <= 56000)))
43   Ветка default
44     Возвращает false
```

<a id="sym-2006432"></a>

## webrtc::AudioEncoderIsacT::AudioEncoderIsacT

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t_impl.h, строка 49 · function

```
webrtc::AudioEncoderIsacT::AudioEncoderIsacT(const Config & config)
```

Передаёт управление RecreateEncoderInstance с аргументами config. Сам вызов записан как отдельная инструкция.

AST · строки 49–51

```
50 Вызывает RecreateEncoderInstance(config)
```

<a id="sym-2006433"></a>

## webrtc::AudioEncoderIsacT::~AudioEncoderIsacT

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t_impl.h, строка 54 · function

```
webrtc::AudioEncoderIsacT::~AudioEncoderIsacT()
```

AST · строки 54–56

```
55 Вызывает RTC_CHECK_EQ(0, T::Free(isac_state_))
```

<a id="sym-2006434"></a>

## webrtc::AudioEncoderIsacT::SampleRateHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t_impl.h, строка 59 · function

```
int webrtc::AudioEncoderIsacT::SampleRateHz() const
```

Возвращает результат T::EncSampRate с аргументами isac_state_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–61

```
60 Возвращает T::EncSampRate(isac_state_)
```

<a id="sym-2006435"></a>

## webrtc::AudioEncoderIsacT::NumChannels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t_impl.h, строка 64 · function

```
size_t webrtc::AudioEncoderIsacT::NumChannels() const
```

AST · строки 64–66

```
65 Возвращает 1
```

<a id="sym-2006436"></a>

## webrtc::AudioEncoderIsacT::Num10MsFramesInNextPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t_impl.h, строка 69 · function

```
size_t webrtc::AudioEncoderIsacT::Num10MsFramesInNextPacket() const
```

AST · строки 69–73

```
70 Объявляет — const int samples_in_next_packet = T::GetNewFrameLen(isac_state_);
71 Возвращает static_cast<size_t>(rtc::CheckedDivExact( samples_in_next_packet, rtc::CheckedDivExact(SampleRateHz(), 100)))
```

<a id="sym-2006437"></a>

## webrtc::AudioEncoderIsacT::Max10MsFramesInAPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t_impl.h, строка 76 · function

```
size_t webrtc::AudioEncoderIsacT::Max10MsFramesInAPacket() const
```

AST · строки 76–78

```
77 Возвращает 6
```

<a id="sym-2006438"></a>

## webrtc::AudioEncoderIsacT::GetTargetBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t_impl.h, строка 81 · function

```
int webrtc::AudioEncoderIsacT::GetTargetBitrate() const
```

AST · строки 81–83

```
82 Возвращает config_.bit_rate == 0 ? kDefaultBitRate : config_.bit_rate
```

<a id="sym-2006439"></a>

## webrtc::AudioEncoderIsacT::SetTargetBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t_impl.h, строка 86 · function

```
void webrtc::AudioEncoderIsacT::SetTargetBitrate(int target_bps)
```

Передаёт управление SetTargetBitrate с аргументами target_bps, /*subtract_per_packet_overhead=*/false. Сам вызов записан как отдельная инструкция.

AST · строки 86–91

```
89 Вызывает SetTargetBitrate(target_bps, /*subtract_per_packet_overhead=*/false)
```

<a id="sym-2006440"></a>

## webrtc::AudioEncoderIsacT::OnReceivedTargetAudioBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t_impl.h, строка 94 · function

```
void webrtc::AudioEncoderIsacT::OnReceivedTargetAudioBitrate(int target_bps)
```

Передаёт управление SetTargetBitrate с аргументами target_bps, /*subtract_per_packet_overhead=*/false. Сам вызов записан как отдельная инструкция.

AST · строки 94–99

```
97 Вызывает SetTargetBitrate(target_bps, /*subtract_per_packet_overhead=*/false)
```

<a id="sym-2006441"></a>

## webrtc::AudioEncoderIsacT::OnReceivedUplinkBandwidth

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t_impl.h, строка 102 · function

```
void webrtc::AudioEncoderIsacT::OnReceivedUplinkBandwidth(int target_audio_bitrate_bps,absl::optional<int64_t>)
```

Передаёт управление SetTargetBitrate с аргументами  target_audio_bitrate_bps, /*subtract_per_packet_overhead=*/send_side_bwe_with_overhead_. Сам вызов записан как отдельная инструкция.

AST · строки 102–111

```
108 Вызывает SetTargetBitrate( target_audio_bitrate_bps, /*subtract_per_packet_overhead=*/send_side_bwe_with_overhead_)
```

<a id="sym-2006442"></a>

## webrtc::AudioEncoderIsacT::OnReceivedUplinkAllocation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t_impl.h, строка 114 · function

```
void webrtc::AudioEncoderIsacT::OnReceivedUplinkAllocation(BitrateAllocationUpdate update)
```

AST · строки 114–122

```
119 Вызывает SetTargetBitrate( update.target_bitrate.bps<int>(), /*subtract_per_packet_overhead=*/send_side_bwe_with_overhead_)
```

<a id="sym-2006443"></a>

## webrtc::AudioEncoderIsacT::OnReceivedOverhead

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t_impl.h, строка 125 · function

```
void webrtc::AudioEncoderIsacT::OnReceivedOverhead(size_t overhead_bytes_per_packet)
```

AST · строки 125–128

```
127 Записывает в overhead_per_packet_ значение DataSize::Bytes(overhead_bytes_per_packet)
```

<a id="sym-2006444"></a>

## webrtc::AudioEncoderIsacT::EncodeImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t_impl.h, строка 131 · function

```
AudioEncoder::EncodedInfo webrtc::AudioEncoderIsacT::EncodeImpl(uint32_t rtp_timestamp,rtc::ArrayView<const int16_t> audio,rtc::Buffer * encoded)
```

AST · строки 131–167

```
135 Если (!packet_in_progress_)
137   Записывает в packet_in_progress_ значение true
138   Записывает в packet_timestamp_ значение rtp_timestamp
140 Объявляет — size_t encoded_bytes = encoded->AppendData( kSufficientEncodeBufferSizeBytes, [&](rtc::ArrayView<uint8_t> encoded) { int r = T::Encode(isac_state_, audio.data(), encoded.data()); if (T::GetErrorCode(isac_state_) == 6450) { // Isac is not able to effectively compress all types of signals. This // is a limitation of the codec that cannot be easily fixed. r = 0; } RTC_CHECK_GE(r, 0) << "Encode failed (error code " << T::GetErrorCode(isac_state_) << ")"; return static_cast<size_t>(r); });
155 Если (encoded_bytes == 0)
156   Возвращает EncodedInfo()
160 Записывает в packet_in_progress_ значение false
161 Объявляет — EncodedInfo info;
162 Записывает в info.encoded_bytes значение encoded_bytes
163 Записывает в info.encoded_timestamp значение packet_timestamp_
164 Записывает в info.payload_type значение config_.payload_type
165 Записывает в info.encoder_type значение CodecType::kIsac
166 Возвращает info
```

<a id="sym-2006445"></a>

## webrtc::AudioEncoderIsacT::EncodeImpl::__anonb6a2ef7a0102

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t_impl.h, строка 141 · function

```
webrtc::AudioEncoderIsacT::EncodeImpl::__anonb6a2ef7a0102(rtc::ArrayView<uint8_t> encoded)
```

Лямбда AST · строки 141–153

```
141 Захват лямбды — [&]
142 Объявляет — int r = T::Encode(isac_state_, audio.data(), encoded.data());
144 Если (T::GetErrorCode(isac_state_) == 6450)
147   Записывает в r значение 0
149 Операция — RTC_CHECK_GE(r, 0) << "Encode failed (error code " << T::GetErrorCode(isac_state_) << ")"
152 Возвращает static_cast<size_t>(r)
```

<a id="sym-2006446"></a>

## webrtc::AudioEncoderIsacT::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t_impl.h, строка 170 · function

```
void webrtc::AudioEncoderIsacT::Reset()
```

Передаёт управление RecreateEncoderInstance с аргументами config_. Сам вызов записан как отдельная инструкция.

AST · строки 170–172

```
171 Вызывает RecreateEncoderInstance(config_)
```

<a id="sym-2006447"></a>

## webrtc::AudioEncoderIsacT::GetFrameLengthRange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t_impl.h, строка 176 · function

```
absl::optional<std::pair<TimeDelta,TimeDelta>> webrtc::AudioEncoderIsacT::GetFrameLengthRange() const
```

AST · строки 176–179

```
177 Возвращает {{TimeDelta::Millis(config_.frame_size_ms), TimeDelta::Millis(config_.frame_size_ms)}}
```

<a id="sym-2006448"></a>

## webrtc::AudioEncoderIsacT::SetTargetBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t_impl.h, строка 182 · function

```
void webrtc::AudioEncoderIsacT::SetTargetBitrate(int target_bps,bool subtract_per_packet_overhead)
```

AST · строки 182–194

```
184 Если (subtract_per_packet_overhead)
185   Объявляет — const DataRate overhead_rate = overhead_per_packet_ / TimeDelta::Millis(config_.frame_size_ms);
187   Обновляет target_bps операцией -= с overhead_rate.bps()
189 Записывает в target_bps значение rtc::SafeClamp(target_bps, kMinBitrateBps, MaxBitrateBps(config_.sample_rate_hz))
191 Объявляет — int result = T::Control(isac_state_, target_bps, config_.frame_size_ms);
192 Вызывает RTC_DCHECK_EQ(result, 0)
193 Записывает в config_.bit_rate значение target_bps
```

<a id="sym-2006449"></a>

## webrtc::AudioEncoderIsacT::RecreateEncoderInstance

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/audio_encoder_isac_t_impl.h, строка 197 · function

```
void webrtc::AudioEncoderIsacT::RecreateEncoderInstance(const Config & config)
```

AST · строки 197–221

```
198 Вызывает RTC_CHECK(config.IsOk())
199 Записывает в packet_in_progress_ значение false
200 Если (isac_state_)
201   Вызывает RTC_CHECK_EQ(0, T::Free(isac_state_))
202 Вызывает RTC_CHECK_EQ(0, T::Create(&isac_state_))
203 Вызывает RTC_CHECK_EQ(0, T::EncoderInit(isac_state_, /*coding_mode=*/1))
204 Вызывает RTC_CHECK_EQ(0, T::SetEncSampRate(isac_state_, config.sample_rate_hz))
205 Объявляет — const int bit_rate = config.bit_rate == 0 ? kDefaultBitRate : config.bit_rate;
206 Вызывает RTC_CHECK_EQ(0, T::Control(isac_state_, bit_rate, config.frame_size_ms))
208 Если (config.max_payload_size_bytes != -1)
209   Вызывает RTC_CHECK_EQ( 0, T::SetMaxPayloadSize(isac_state_, config.max_payload_size_bytes))
211 Если (config.max_bit_rate != -1)
212   Вызывает RTC_CHECK_EQ(0, T::SetMaxRate(isac_state_, config.max_bit_rate))
218 Вызывает RTC_CHECK_EQ(0, T::SetDecSampRate(isac_state_, config.sample_rate_hz))
220 Записывает в config_ значение config
```

<a id="sym-2006450"></a>

## WebRtcIsacfix_Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/include/isacfix.h, строка 39 · prototype

```
int16_t WebRtcIsacfix_Create(ISACFIX_MainStruct ** ISAC_main_inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006451"></a>

## WebRtcIsacfix_Free

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/include/isacfix.h, строка 53 · prototype

```
int16_t WebRtcIsacfix_Free(ISACFIX_MainStruct * ISAC_main_inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006452"></a>

## WebRtcIsacfix_EncoderInit

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/include/isacfix.h, строка 73 · prototype

```
int16_t WebRtcIsacfix_EncoderInit(ISACFIX_MainStruct * ISAC_main_inst,int16_t CodingMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006453"></a>

## WebRtcIsacfix_Encode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/include/isacfix.h, строка 97 · prototype

```
int WebRtcIsacfix_Encode(ISACFIX_MainStruct * ISAC_main_inst,const int16_t * speechIn,uint8_t * encoded)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006454"></a>

## WebRtcIsacfix_DecoderInit

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/include/isacfix.h, строка 110 · prototype

```
void WebRtcIsacfix_DecoderInit(ISACFIX_MainStruct * ISAC_main_inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006455"></a>

## WebRtcIsacfix_UpdateBwEstimate1

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/include/isacfix.h, строка 129 · prototype

```
int16_t WebRtcIsacfix_UpdateBwEstimate1(ISACFIX_MainStruct * ISAC_main_inst,const uint8_t * encoded,size_t packet_size,uint16_t rtp_seq_number,uint32_t arr_ts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006456"></a>

## WebRtcIsacfix_UpdateBwEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/include/isacfix.h, строка 154 · prototype

```
int16_t WebRtcIsacfix_UpdateBwEstimate(ISACFIX_MainStruct * ISAC_main_inst,const uint8_t * encoded,size_t packet_size,uint16_t rtp_seq_number,uint32_t send_ts,uint32_t arr_ts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006457"></a>

## WebRtcIsacfix_Decode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/include/isacfix.h, строка 180 · prototype

```
int WebRtcIsacfix_Decode(ISACFIX_MainStruct * ISAC_main_inst,const uint8_t * encoded,size_t len,int16_t * decoded,int16_t * speechType)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006458"></a>

## WebRtcIsacfix_DecodePlc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/include/isacfix.h, строка 205 · prototype

```
size_t WebRtcIsacfix_DecodePlc(ISACFIX_MainStruct * ISAC_main_inst,int16_t * decoded,size_t noOfLostFrames)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006459"></a>

## WebRtcIsacfix_ReadFrameLen

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/include/isacfix.h, строка 223 · prototype

```
int16_t WebRtcIsacfix_ReadFrameLen(const uint8_t * encoded,size_t encoded_len_bytes,size_t * frameLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006460"></a>

## WebRtcIsacfix_Control

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/include/isacfix.h, строка 243 · prototype

```
int16_t WebRtcIsacfix_Control(ISACFIX_MainStruct * ISAC_main_inst,int16_t rate,int framesize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006461"></a>

## WebRtcIsacfix_SetInitialBweBottleneck

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/include/isacfix.h, строка 247 · prototype

```
void WebRtcIsacfix_SetInitialBweBottleneck(ISACFIX_MainStruct * ISAC_main_inst,int bottleneck_bits_per_second)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006462"></a>

## WebRtcIsacfix_ControlBwe

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/include/isacfix.h, строка 272 · prototype

```
int16_t WebRtcIsacfix_ControlBwe(ISACFIX_MainStruct * ISAC_main_inst,int16_t rateBPS,int frameSizeMs,int16_t enforceFrameSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006463"></a>

## WebRtcIsacfix_version

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/include/isacfix.h, строка 287 · prototype

```
void WebRtcIsacfix_version(char * version)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006464"></a>

## WebRtcIsacfix_GetErrorCode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/include/isacfix.h, строка 303 · prototype

```
int16_t WebRtcIsacfix_GetErrorCode(ISACFIX_MainStruct * ISAC_main_inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006465"></a>

## WebRtcIsacfix_GetUplinkBw

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/include/isacfix.h, строка 317 · prototype

```
int32_t WebRtcIsacfix_GetUplinkBw(ISACFIX_MainStruct * ISAC_main_inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006466"></a>

## WebRtcIsacfix_SetMaxPayloadSize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/include/isacfix.h, строка 337 · prototype

```
int16_t WebRtcIsacfix_SetMaxPayloadSize(ISACFIX_MainStruct * ISAC_main_inst,int16_t maxPayloadBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006467"></a>

## WebRtcIsacfix_SetMaxRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/include/isacfix.h, строка 363 · prototype

```
int16_t WebRtcIsacfix_SetMaxRate(ISACFIX_MainStruct * ISAC_main_inst,int32_t maxRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006468"></a>

## WebRtcIsacfix_CreateInternal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/include/isacfix.h, строка 378 · prototype

```
int16_t WebRtcIsacfix_CreateInternal(ISACFIX_MainStruct * ISAC_main_inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006469"></a>

## WebRtcIsacfix_FreeInternal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/include/isacfix.h, строка 392 · prototype

```
int16_t WebRtcIsacfix_FreeInternal(ISACFIX_MainStruct * ISAC_main_inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006470"></a>

## WebRtcIsacfix_GetNewBitStream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/include/isacfix.h, строка 414 · prototype

```
int16_t WebRtcIsacfix_GetNewBitStream(ISACFIX_MainStruct * ISAC_main_inst,int16_t bweIndex,float scale,uint8_t * encoded)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006471"></a>

## WebRtcIsacfix_GetDownLinkBwIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/include/isacfix.h, строка 433 · prototype

```
int16_t WebRtcIsacfix_GetDownLinkBwIndex(ISACFIX_MainStruct * ISAC_main_inst,int16_t * rateIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006472"></a>

## WebRtcIsacfix_UpdateUplinkBw

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/include/isacfix.h, строка 448 · prototype

```
int16_t WebRtcIsacfix_UpdateUplinkBw(ISACFIX_MainStruct * ISAC_main_inst,int16_t rateIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006473"></a>

## WebRtcIsacfix_ReadBwIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/include/isacfix.h, строка 465 · prototype

```
int16_t WebRtcIsacfix_ReadBwIndex(const uint8_t * encoded,size_t encoded_len_bytes,int16_t * rateIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006474"></a>

## WebRtcIsacfix_GetNewFrameLen

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/include/isacfix.h, строка 480 · prototype

```
int16_t WebRtcIsacfix_GetNewFrameLen(ISACFIX_MainStruct * ISAC_main_inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006475"></a>

## WebRtcIsacfix_EncLogisticMulti2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/arith_routins.h, строка 38 · prototype

```
int WebRtcIsacfix_EncLogisticMulti2(Bitstr_enc * streamData,int16_t * dataQ7,const uint16_t * env,int16_t lenData)
```

Комментарий исходника

```
**************************************************************************
WebRtcIsacfix_EncLogisticMulti2(...)

Arithmetic coding of spectrum.

Input:
     - streamData        : in-/output struct containing bitstream
     - dataQ7            : data vector in Q7
     - envQ8             : side info vector defining the width of the pdf
                           in Q8
     - lenData           : data vector length

Return value             :  0 if ok,
                            <0 otherwise.
```

<a id="sym-2006476"></a>

## WebRtcIsacfix_EncTerminate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/arith_routins.h, строка 54 · prototype

```
int16_t WebRtcIsacfix_EncTerminate(Bitstr_enc * streamData)
```

Комментарий исходника

```
**************************************************************************
WebRtcIsacfix_EncTerminate(...)

Final call to the arithmetic coder for an encoder call. This function
terminates and return byte stream.

Input:
     - streamData        : in-/output struct containing bitstream

Return value             : number of bytes in the stream
```

<a id="sym-2006477"></a>

## WebRtcIsacfix_DecLogisticMulti2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/arith_routins.h, строка 73 · prototype

```
int WebRtcIsacfix_DecLogisticMulti2(int16_t * data,Bitstr_dec * streamData,const int32_t * env,int16_t lenData)
```

Комментарий исходника

```
**************************************************************************
WebRtcIsacfix_DecLogisticMulti2(...)

Arithmetic decoding of spectrum.

Input:
     - streamData        : in-/output struct containing bitstream
     - envQ8             : side info vector defining the width of the pdf
                           in Q8
     - lenData           : data vector length

Input/Output:
     - dataQ7            : input: dither vector, output: data vector, in Q7

Return value             : number of bytes in the stream so far
                           <0 if error detected
```

<a id="sym-2006478"></a>

## WebRtcIsacfix_EncHistMulti

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/arith_routins.h, строка 92 · prototype

```
int WebRtcIsacfix_EncHistMulti(Bitstr_enc * streamData,const int16_t * data,const uint16_t * const * cdf,int16_t lenData)
```

Комментарий исходника

```
**************************************************************************
WebRtcIsacfix_EncHistMulti(...)

Encode the histogram interval

Input:
     - streamData        : in-/output struct containing bitstream
     - data              : data vector
     - cdf               : array of cdf arrays
     - lenData           : data vector length

Return value             : 0 if ok
                           <0 if error detected
```

<a id="sym-2006479"></a>

## WebRtcIsacfix_DecHistBisectMulti

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/arith_routins.h, строка 117 · prototype

```
int16_t WebRtcIsacfix_DecHistBisectMulti(int16_t * data,Bitstr_dec * streamData,const uint16_t * const * cdf,const uint16_t * cdfSize,int16_t lenData)
```

Комментарий исходника

```
**************************************************************************
WebRtcIsacfix_DecHistBisectMulti(...)

Function to decode more symbols from the arithmetic bytestream, using
method of bisection.
C df tables should be of size 2^k-1 (which corresponds to an
alphabet size of 2^k-2)

Input:
     - streamData        : in-/output struct containing bitstream
     - cdf               : array of cdf arrays
     - cdfSize           : array of cdf table sizes+1 (power of two: 2^k)
     - lenData           : data vector length

Output:
     - data              : data vector

Return value             : number of bytes in the stream
                           <0 if error detected
```

<a id="sym-2006480"></a>

## WebRtcIsacfix_DecHistOneStepMulti

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/arith_routins.h, строка 143 · prototype

```
int16_t WebRtcIsacfix_DecHistOneStepMulti(int16_t * data,Bitstr_dec * streamData,const uint16_t * const * cdf,const uint16_t * initIndex,int16_t lenData)
```

Комментарий исходника

```
**************************************************************************
WebRtcIsacfix_DecHistOneStepMulti(...)

Function to decode more symbols from the arithmetic bytestream, taking
single step up or down at a time.
cdf tables can be of arbitrary size, but large tables may take a lot of
iterations.

Input:
     - streamData        : in-/output struct containing bitstream
     - cdf               : array of cdf arrays
     - initIndex         : vector of initial cdf table search entries
     - lenData           : data vector length

Output:
     - data              : data vector

Return value             : number of bytes in original stream
                           <0 if error detected
```

<a id="sym-2006481"></a>

## WebRtcIsacfix_InitBandwidthEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/bandwidth_estimator.h, строка 35 · prototype

```
int32_t WebRtcIsacfix_InitBandwidthEstimator(BwEstimatorstr * bwest_str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006482"></a>

## WebRtcIsacfix_UpdateUplinkBwImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/bandwidth_estimator.h, строка 58 · prototype

```
int32_t WebRtcIsacfix_UpdateUplinkBwImpl(BwEstimatorstr * bwest_str,uint16_t rtp_number,int16_t frameSize,uint32_t send_ts,uint32_t arr_ts,size_t pksize,uint16_t Index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006483"></a>

## WebRtcIsacfix_UpdateUplinkBwRec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/bandwidth_estimator.h, строка 68 · prototype

```
int16_t WebRtcIsacfix_UpdateUplinkBwRec(BwEstimatorstr * bwest_str,int16_t Index)
```

Комментарий исходника

```
Update receiving estimates. Used when we only receive BWE index, no iSAC data
packet.
```

<a id="sym-2006484"></a>

## WebRtcIsacfix_GetDownlinkBwIndexImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/bandwidth_estimator.h, строка 83 · prototype

```
uint16_t WebRtcIsacfix_GetDownlinkBwIndexImpl(BwEstimatorstr * bwest_str)
```

Комментарий исходника

```
**************************************************************************
WebRtcIsacfix_GetDownlinkBwIndexImpl(...)

This function calculates and returns the bandwidth/jitter estimation code
(integer 0...23) to put in the sending iSAC payload.

Input:
     - bweStr       : BWE struct

Return:
     bandwith and jitter index (0..23)
```

<a id="sym-2006485"></a>

## WebRtcIsacfix_GetDownlinkBandwidth

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/bandwidth_estimator.h, строка 86 · prototype

```
uint16_t WebRtcIsacfix_GetDownlinkBandwidth(const BwEstimatorstr * bwest_str)
```

Комментарий исходника

```
Returns the bandwidth estimation (in bps)
```

<a id="sym-2006486"></a>

## WebRtcIsacfix_GetUplinkBandwidth

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/bandwidth_estimator.h, строка 89 · prototype

```
int16_t WebRtcIsacfix_GetUplinkBandwidth(const BwEstimatorstr * bwest_str)
```

Комментарий исходника

```
Returns the bandwidth that iSAC should send with in bps
```

<a id="sym-2006487"></a>

## WebRtcIsacfix_GetDownlinkMaxDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/bandwidth_estimator.h, строка 92 · prototype

```
int16_t WebRtcIsacfix_GetDownlinkMaxDelay(const BwEstimatorstr * bwest_str)
```

Комментарий исходника

```
Returns the max delay (in ms)
```

<a id="sym-2006488"></a>

## WebRtcIsacfix_GetUplinkMaxDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/bandwidth_estimator.h, строка 95 · prototype

```
int16_t WebRtcIsacfix_GetUplinkMaxDelay(const BwEstimatorstr * bwest_str)
```

Комментарий исходника

```
Returns the max delay value from the other side in ms
```

<a id="sym-2006489"></a>

## WebRtcIsacfix_GetMinBytes

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/bandwidth_estimator.h, строка 101 · prototype

```
uint16_t WebRtcIsacfix_GetMinBytes(RateModel * State,int16_t StreamSize,int16_t FrameLen,int16_t BottleNeck,int16_t DelayBuildUp)
```

Комментарий исходника

```
update amount of data in bottle neck buffer and burst handling
returns minimum payload size (bytes)
```

<a id="sym-2006490"></a>

## WebRtcIsacfix_UpdateRateModel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/bandwidth_estimator.h, строка 111 · prototype

```
void WebRtcIsacfix_UpdateRateModel(RateModel * State,int16_t StreamSize,int16_t FrameSamples,int16_t BottleNeck)
```

Комментарий исходника

```
update long-term average bitrate and amount of data in buffer
```

<a id="sym-2006491"></a>

## WebRtcIsacfix_InitRateModel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/bandwidth_estimator.h, строка 117 · prototype

```
void WebRtcIsacfix_InitRateModel(RateModel * State)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006492"></a>

## WebRtcIsacfix_GetNewFrameLength

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/bandwidth_estimator.h, строка 120 · prototype

```
int16_t WebRtcIsacfix_GetNewFrameLength(int16_t bottle_neck,int16_t current_framelength)
```

Комментарий исходника

```
Returns the new framelength value (input argument: bottle_neck)
```

<a id="sym-2006493"></a>

## WebRtcIsacfix_GetSnr

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/bandwidth_estimator.h, строка 125 · prototype

```
int16_t WebRtcIsacfix_GetSnr(int16_t bottle_neck,int16_t framesamples)
```

Комментарий исходника

```
returns snr in Q10
```

<a id="sym-2006494"></a>

## WebRtcIsacfix_EstimateBandwidth

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 28 · prototype

```
int WebRtcIsacfix_EstimateBandwidth(BwEstimatorstr * bwest_str,Bitstr_dec * streamdata,size_t packet_size,uint16_t rtp_seq_number,uint32_t send_ts,uint32_t arr_ts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006495"></a>

## WebRtcIsacfix_DecodeImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 35 · prototype

```
int WebRtcIsacfix_DecodeImpl(int16_t * signal_out16,IsacFixDecoderInstance * ISACdec_obj,size_t * current_framesamples)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006496"></a>

## WebRtcIsacfix_DecodePlcImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 39 · prototype

```
void WebRtcIsacfix_DecodePlcImpl(int16_t * decoded,IsacFixDecoderInstance * ISACdec_obj,size_t * current_framesample)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006497"></a>

## WebRtcIsacfix_EncodeImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 43 · prototype

```
int WebRtcIsacfix_EncodeImpl(int16_t * in,IsacFixEncoderInstance * ISACenc_obj,BwEstimatorstr * bw_estimatordata,int16_t CodingMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006498"></a>

## WebRtcIsacfix_EncodeStoredData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 48 · prototype

```
int WebRtcIsacfix_EncodeStoredData(IsacFixEncoderInstance * ISACenc_obj,int BWnumber,float scale)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006499"></a>

## WebRtcIsacfix_InitMaskingEnc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 54 · prototype

```
void WebRtcIsacfix_InitMaskingEnc(MaskFiltstr_enc * maskdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006500"></a>

## WebRtcIsacfix_InitMaskingDec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 55 · prototype

```
void WebRtcIsacfix_InitMaskingDec(MaskFiltstr_dec * maskdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006501"></a>

## WebRtcIsacfix_InitPreFilterbank

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 57 · prototype

```
void WebRtcIsacfix_InitPreFilterbank(PreFiltBankstr * prefiltdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006502"></a>

## WebRtcIsacfix_InitPostFilterbank

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 59 · prototype

```
void WebRtcIsacfix_InitPostFilterbank(PostFiltBankstr * postfiltdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006503"></a>

## WebRtcIsacfix_InitPitchFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 61 · prototype

```
void WebRtcIsacfix_InitPitchFilter(PitchFiltstr * pitchfiltdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006504"></a>

## WebRtcIsacfix_InitPitchAnalysis

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 63 · prototype

```
void WebRtcIsacfix_InitPitchAnalysis(PitchAnalysisStruct * State)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006505"></a>

## WebRtcIsacfix_InitPlc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 65 · prototype

```
void WebRtcIsacfix_InitPlc(PLCstr * State)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006506"></a>

## WebRtcIsacfix_InitTransform

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 69 · prototype

```
void WebRtcIsacfix_InitTransform(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006507"></a>

## WebRtcIsacfix_Time2SpecC

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 83 · prototype

```
void WebRtcIsacfix_Time2SpecC(int16_t * inre1Q9,int16_t * inre2Q9,int16_t * outre,int16_t * outim)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006508"></a>

## WebRtcIsacfix_Spec2TimeC

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 87 · prototype

```
void WebRtcIsacfix_Spec2TimeC(int16_t * inreQ7,int16_t * inimQ7,int32_t * outre1Q16,int32_t * outre2Q16)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006509"></a>

## WebRtcIsacfix_Time2SpecNeon

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 93 · prototype

```
void WebRtcIsacfix_Time2SpecNeon(int16_t * inre1Q9,int16_t * inre2Q9,int16_t * outre,int16_t * outim)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006510"></a>

## WebRtcIsacfix_Spec2TimeNeon

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 97 · prototype

```
void WebRtcIsacfix_Spec2TimeNeon(int16_t * inreQ7,int16_t * inimQ7,int32_t * outre1Q16,int32_t * outre2Q16)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006511"></a>

## WebRtcIsacfix_Time2SpecMIPS

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 104 · prototype

```
void WebRtcIsacfix_Time2SpecMIPS(int16_t * inre1Q9,int16_t * inre2Q9,int16_t * outre,int16_t * outim)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006512"></a>

## WebRtcIsacfix_Spec2TimeMIPS

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 108 · prototype

```
void WebRtcIsacfix_Spec2TimeMIPS(int16_t * inreQ7,int16_t * inimQ7,int32_t * outre1Q16,int32_t * outre2Q16)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006513"></a>

## WebRtcIsacfix_SplitAndFilter1

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 116 · prototype

```
void WebRtcIsacfix_SplitAndFilter1(int16_t * in,int16_t * LP16,int16_t * HP16,PreFiltBankstr * prefiltdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006514"></a>

## WebRtcIsacfix_FilterAndCombine1

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 121 · prototype

```
void WebRtcIsacfix_FilterAndCombine1(int16_t * tempin_ch1,int16_t * tempin_ch2,int16_t * out16,PostFiltBankstr * postfiltdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006515"></a>

## WebRtcIsacfix_NormLatticeFilterMa

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 128 · prototype

```
void WebRtcIsacfix_NormLatticeFilterMa(size_t orderCoef,int32_t * stateGQ15,int16_t * lat_inQ0,int16_t * filt_coefQ15,int32_t * gain_lo_hiQ17,int16_t lo_hi,int16_t * lat_outQ9)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006516"></a>

## WebRtcIsacfix_NormLatticeFilterAr

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 136 · prototype

```
void WebRtcIsacfix_NormLatticeFilterAr(size_t orderCoef,int16_t * stateGQ0,int32_t * lat_inQ25,int16_t * filt_coefQ15,int32_t * gain_lo_hiQ17,int16_t lo_hi,int16_t * lat_outQ0)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006517"></a>

## WebRtcIsacfix_AutocorrC

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 148 · prototype

```
int WebRtcIsacfix_AutocorrC(int32_t * __restrict r,const int16_t * __restrict x,int16_t N,int16_t order,int16_t * __restrict scale)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006518"></a>

## WebRtcIsacfix_FilterMaLoopC

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 154 · prototype

```
void WebRtcIsacfix_FilterMaLoopC(int16_t input0,int16_t input1,int32_t input2,int32_t * ptr0,int32_t * ptr1,int32_t * ptr2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006519"></a>

## WebRtcIsacfix_AutocorrNeon

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 162 · prototype

```
int WebRtcIsacfix_AutocorrNeon(int32_t * __restrict r,const int16_t * __restrict x,int16_t N,int16_t order,int16_t * __restrict scale)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006520"></a>

## WebRtcIsacfix_FilterMaLoopNeon

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 168 · prototype

```
void WebRtcIsacfix_FilterMaLoopNeon(int16_t input0,int16_t input1,int32_t input2,int32_t * ptr0,int32_t * ptr1,int32_t * ptr2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006521"></a>

## WebRtcIsacfix_AutocorrMIPS

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 177 · prototype

```
int WebRtcIsacfix_AutocorrMIPS(int32_t * __restrict r,const int16_t * __restrict x,int16_t N,int16_t order,int16_t * __restrict scale)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006522"></a>

## WebRtcIsacfix_FilterMaLoopMIPS

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/codec.h, строка 183 · prototype

```
void WebRtcIsacfix_FilterMaLoopMIPS(int16_t input0,int16_t input1,int32_t input2,int32_t * ptr0,int32_t * ptr1,int32_t * ptr2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006523"></a>

## WebRtcIsacfix_DecodeSpec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/entropy_coding.h, строка 25 · prototype

```
int WebRtcIsacfix_DecodeSpec(Bitstr_dec * streamdata,int16_t * frQ7,int16_t * fiQ7,int16_t AvgPitchGain_Q12)
```

Комментарий исходника

```
decode complex spectrum (return number of bytes in stream)
```

<a id="sym-2006524"></a>

## WebRtcIsacfix_EncodeSpec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/entropy_coding.h, строка 31 · prototype

```
int WebRtcIsacfix_EncodeSpec(const int16_t * fr,const int16_t * fi,Bitstr_enc * streamdata,int16_t AvgPitchGain_Q12)
```

Комментарий исходника

```
encode complex spectrum
```

<a id="sym-2006525"></a>

## WebRtcIsacfix_DecodeLpcCoef

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/entropy_coding.h, строка 37 · prototype

```
int WebRtcIsacfix_DecodeLpcCoef(Bitstr_dec * streamdata,int32_t * LPCCoefQ17,int32_t * gain_lo_hiQ17,int16_t * outmodel)
```

Комментарий исходника

```
decode & dequantize LPC Coef
```

<a id="sym-2006526"></a>

## WebRtcIsacfix_DecodeLpc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/entropy_coding.h, строка 42 · prototype

```
int WebRtcIsacfix_DecodeLpc(int32_t * gain_lo_hiQ17,int16_t * LPCCoef_loQ15,int16_t * LPCCoef_hiQ15,Bitstr_dec * streamdata,int16_t * outmodel)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006527"></a>

## WebRtcIsacfix_EncodeLpc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/entropy_coding.h, строка 49 · prototype

```
int WebRtcIsacfix_EncodeLpc(int32_t * gain_lo_hiQ17,int16_t * LPCCoef_loQ15,int16_t * LPCCoef_hiQ15,int16_t * model,int32_t * sizeQ11,Bitstr_enc * streamdata,IsacSaveEncoderData * encData,transcode_obj * transcodeParam)
```

Комментарий исходника

```
quantize & code LPC Coef
```

<a id="sym-2006528"></a>

## WebRtcIsacfix_EstCodeLpcGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/entropy_coding.h, строка 58 · prototype

```
int WebRtcIsacfix_EstCodeLpcGain(int32_t * gain_lo_hiQ17,Bitstr_enc * streamdata,IsacSaveEncoderData * encData)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006529"></a>

## WebRtcIsacfix_DecodeRcCoef

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/entropy_coding.h, строка 62 · prototype

```
int WebRtcIsacfix_DecodeRcCoef(Bitstr_dec * streamdata,int16_t * RCQ15)
```

Комментарий исходника

```
decode & dequantize RC
```

<a id="sym-2006530"></a>

## WebRtcIsacfix_EncodeRcCoef

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/entropy_coding.h, строка 65 · prototype

```
int WebRtcIsacfix_EncodeRcCoef(int16_t * RCQ15,Bitstr_enc * streamdata)
```

Комментарий исходника

```
quantize & code RC
```

<a id="sym-2006531"></a>

## WebRtcIsacfix_DecodeGain2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/entropy_coding.h, строка 68 · prototype

```
int WebRtcIsacfix_DecodeGain2(Bitstr_dec * streamdata,int32_t * Gain2)
```

Комментарий исходника

```
decode & dequantize squared Gain
```

<a id="sym-2006532"></a>

## WebRtcIsacfix_EncodeGain2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/entropy_coding.h, строка 71 · prototype

```
int WebRtcIsacfix_EncodeGain2(int32_t * gain2,Bitstr_enc * streamdata)
```

Комментарий исходника

```
quantize & code squared Gain (input is squared gain)
```

<a id="sym-2006533"></a>

## WebRtcIsacfix_EncodePitchGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/entropy_coding.h, строка 73 · prototype

```
int WebRtcIsacfix_EncodePitchGain(int16_t * PitchGains_Q12,Bitstr_enc * streamdata,IsacSaveEncoderData * encData)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006534"></a>

## WebRtcIsacfix_EncodePitchLag

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/entropy_coding.h, строка 77 · prototype

```
int WebRtcIsacfix_EncodePitchLag(int16_t * PitchLagQ7,int16_t * PitchGain_Q12,Bitstr_enc * streamdata,IsacSaveEncoderData * encData)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006535"></a>

## WebRtcIsacfix_DecodePitchGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/entropy_coding.h, строка 82 · prototype

```
int WebRtcIsacfix_DecodePitchGain(Bitstr_dec * streamdata,int16_t * PitchGain_Q12)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006536"></a>

## WebRtcIsacfix_DecodePitchLag

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/entropy_coding.h, строка 85 · prototype

```
int WebRtcIsacfix_DecodePitchLag(Bitstr_dec * streamdata,int16_t * PitchGain_Q12,int16_t * PitchLagQ7)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006537"></a>

## WebRtcIsacfix_DecodeFrameLen

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/entropy_coding.h, строка 89 · prototype

```
int WebRtcIsacfix_DecodeFrameLen(Bitstr_dec * streamdata,size_t * framelength)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006538"></a>

## WebRtcIsacfix_EncodeFrameLen

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/entropy_coding.h, строка 91 · prototype

```
int WebRtcIsacfix_EncodeFrameLen(int16_t framelength,Bitstr_enc * streamdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006539"></a>

## WebRtcIsacfix_DecodeSendBandwidth

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/entropy_coding.h, строка 93 · prototype

```
int WebRtcIsacfix_DecodeSendBandwidth(Bitstr_dec * streamdata,int16_t * BWno)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006540"></a>

## WebRtcIsacfix_EncodeReceiveBandwidth

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/entropy_coding.h, строка 95 · prototype

```
int WebRtcIsacfix_EncodeReceiveBandwidth(int16_t * BWno,Bitstr_enc * streamdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006541"></a>

## WebRtcIsacfix_TranscodeLpcCoef

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/entropy_coding.h, строка 97 · prototype

```
void WebRtcIsacfix_TranscodeLpcCoef(int32_t * tmpcoeffs_gQ6,int16_t * index_gQQ)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006542"></a>

## WebRtcIsacfix_MatrixProduct1C

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/entropy_coding.h, строка 121 · prototype

```
void WebRtcIsacfix_MatrixProduct1C(const int16_t matrix0[],const int32_t matrix1[],int32_t matrix_product[],int matrix1_index_factor1,int matrix0_index_factor1,int matrix1_index_init_case,int matrix1_index_step,int matrix0_index_step,int inner_loop_count,int mid_loop_count,int shift)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006543"></a>

## WebRtcIsacfix_MatrixProduct2C

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/entropy_coding.h, строка 132 · prototype

```
void WebRtcIsacfix_MatrixProduct2C(const int16_t matrix0[],const int32_t matrix1[],int32_t matrix_product[],int matrix0_index_factor,int matrix0_index_step)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006544"></a>

## WebRtcIsacfix_MatrixProduct1Neon

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/entropy_coding.h, строка 139 · prototype

```
void WebRtcIsacfix_MatrixProduct1Neon(const int16_t matrix0[],const int32_t matrix1[],int32_t matrix_product[],int matrix1_index_factor1,int matrix0_index_factor1,int matrix1_index_init_case,int matrix1_index_step,int matrix0_index_step,int inner_loop_count,int mid_loop_count,int shift)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006545"></a>

## WebRtcIsacfix_MatrixProduct2Neon

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/entropy_coding.h, строка 150 · prototype

```
void WebRtcIsacfix_MatrixProduct2Neon(const int16_t matrix0[],const int32_t matrix1[],int32_t matrix_product[],int matrix0_index_factor,int matrix0_index_step)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006546"></a>

## WebRtcIsacfix_MatrixProduct1MIPS

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/entropy_coding.h, строка 158 · prototype

```
void WebRtcIsacfix_MatrixProduct1MIPS(const int16_t matrix0[],const int32_t matrix1[],int32_t matrix_product[],int matrix1_index_factor1,int matrix0_index_factor1,int matrix1_index_init_case,int matrix1_index_step,int matrix0_index_step,int inner_loop_count,int mid_loop_count,int shift)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006547"></a>

## WebRtcIsacfix_MatrixProduct2MIPS

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/entropy_coding.h, строка 170 · prototype

```
void WebRtcIsacfix_MatrixProduct2MIPS(const int16_t matrix0[],const int32_t matrix1[],int32_t matrix_product[],int matrix0_index_factor,int matrix0_index_step)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006548"></a>

## WebRtcIsacfix_FftRadix16Fastest

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/fft.h, строка 35 · prototype

```
int16_t WebRtcIsacfix_FftRadix16Fastest(int16_t RexQx[],int16_t ImxQx[],int16_t iSign)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006549"></a>

## WebRtcIsacfix_HighpassFilterFixDec32C

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/filterbank_internal.h, строка 32 · prototype

```
void WebRtcIsacfix_HighpassFilterFixDec32C(int16_t * io,int16_t len,const int16_t * coefficient,int32_t * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006550"></a>

## WebRtcIsacfix_HighpassFilterFixDec32MIPS

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/filterbank_internal.h, строка 38 · prototype

```
void WebRtcIsacfix_HighpassFilterFixDec32MIPS(int16_t * io,int16_t len,const int16_t * coefficient,int32_t * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006551"></a>

## WebRtcIsacfix_AllpassFilter2FixDec16C

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/filterbank_internal.h, строка 54 · prototype

```
void WebRtcIsacfix_AllpassFilter2FixDec16C(int16_t * data_ch1,int16_t * data_ch2,const int16_t * factor_ch1,const int16_t * factor_ch2,int length,int32_t * filter_state_ch1,int32_t * filter_state_ch2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006552"></a>

## WebRtcIsacfix_AllpassFilter2FixDec16Neon

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/filterbank_internal.h, строка 63 · prototype

```
void WebRtcIsacfix_AllpassFilter2FixDec16Neon(int16_t * data_ch1,int16_t * data_ch2,const int16_t * factor_ch1,const int16_t * factor_ch2,int length,int32_t * filter_state_ch1,int32_t * filter_state_ch2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006553"></a>

## WebRtcIsacfix_AllpassFilter2FixDec16MIPS

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/filterbank_internal.h, строка 73 · prototype

```
void WebRtcIsacfix_AllpassFilter2FixDec16MIPS(int16_t * data_ch1,int16_t * data_ch2,const int16_t * factor_ch1,const int16_t * factor_ch2,int length,int32_t * filter_state_ch1,int32_t * filter_state_ch2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006554"></a>

## webrtc::IsacFix::Control

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/isac_fix_type.h, строка 23 · function

```
int16_t webrtc::IsacFix::Control(instance_type * inst,int32_t rate,int framesize)
```

Возвращает результат WebRtcIsacfix_Control с аргументами inst, rate, framesize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–27

```
26 Возвращает WebRtcIsacfix_Control(inst, rate, framesize)
```

<a id="sym-2006555"></a>

## webrtc::IsacFix::ControlBwe

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/isac_fix_type.h, строка 28 · function

```
int16_t webrtc::IsacFix::ControlBwe(instance_type * inst,int32_t rate_bps,int frame_size_ms,int16_t enforce_frame_size)
```

Возвращает результат WebRtcIsacfix_ControlBwe с аргументами inst, rate_bps, frame_size_ms, enforce_frame_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–34

```
32 Возвращает WebRtcIsacfix_ControlBwe(inst, rate_bps, frame_size_ms, enforce_frame_size)
```

<a id="sym-2006556"></a>

## webrtc::IsacFix::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/isac_fix_type.h, строка 35 · function

```
int16_t webrtc::IsacFix::Create(instance_type ** inst)
```

Возвращает результат WebRtcIsacfix_Create с аргументами inst. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–37

```
36 Возвращает WebRtcIsacfix_Create(inst)
```

<a id="sym-2006557"></a>

## webrtc::IsacFix::DecodeInternal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/isac_fix_type.h, строка 38 · function

```
int webrtc::IsacFix::DecodeInternal(instance_type * inst,const uint8_t * encoded,size_t len,int16_t * decoded,int16_t * speech_type)
```

Возвращает результат WebRtcIsacfix_Decode с аргументами inst, encoded, len, decoded, speech_type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–44

```
43 Возвращает WebRtcIsacfix_Decode(inst, encoded, len, decoded, speech_type)
```

<a id="sym-2006558"></a>

## webrtc::IsacFix::DecodePlc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/isac_fix_type.h, строка 45 · function

```
size_t webrtc::IsacFix::DecodePlc(instance_type * inst,int16_t * decoded,size_t num_lost_frames)
```

Возвращает результат WebRtcIsacfix_DecodePlc с аргументами inst, decoded, num_lost_frames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–49

```
48 Возвращает WebRtcIsacfix_DecodePlc(inst, decoded, num_lost_frames)
```

<a id="sym-2006559"></a>

## webrtc::IsacFix::DecoderInit

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/isac_fix_type.h, строка 50 · function

```
void webrtc::IsacFix::DecoderInit(instance_type * inst)
```

Передаёт управление WebRtcIsacfix_DecoderInit с аргументами inst. Сам вызов записан как отдельная инструкция.

AST · строки 50–52

```
51 Вызывает WebRtcIsacfix_DecoderInit(inst)
```

<a id="sym-2006560"></a>

## webrtc::IsacFix::Encode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/isac_fix_type.h, строка 53 · function

```
int webrtc::IsacFix::Encode(instance_type * inst,const int16_t * speech_in,uint8_t * encoded)
```

Возвращает результат WebRtcIsacfix_Encode с аргументами inst, speech_in, encoded. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–57

```
56 Возвращает WebRtcIsacfix_Encode(inst, speech_in, encoded)
```

<a id="sym-2006561"></a>

## webrtc::IsacFix::EncoderInit

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/isac_fix_type.h, строка 58 · function

```
int16_t webrtc::IsacFix::EncoderInit(instance_type * inst,int16_t coding_mode)
```

Возвращает результат WebRtcIsacfix_EncoderInit с аргументами inst, coding_mode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–60

```
59 Возвращает WebRtcIsacfix_EncoderInit(inst, coding_mode)
```

<a id="sym-2006562"></a>

## webrtc::IsacFix::EncSampRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/isac_fix_type.h, строка 61 · function

```
uint16_t webrtc::IsacFix::EncSampRate(instance_type * inst)
```

AST · строки 61–63

```
62 Возвращает kFixSampleRate
```

<a id="sym-2006563"></a>

## webrtc::IsacFix::Free

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/isac_fix_type.h, строка 65 · function

```
int16_t webrtc::IsacFix::Free(instance_type * inst)
```

Возвращает результат WebRtcIsacfix_Free с аргументами inst. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–67

```
66 Возвращает WebRtcIsacfix_Free(inst)
```

<a id="sym-2006564"></a>

## webrtc::IsacFix::GetErrorCode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/isac_fix_type.h, строка 68 · function

```
int16_t webrtc::IsacFix::GetErrorCode(instance_type * inst)
```

Возвращает результат WebRtcIsacfix_GetErrorCode с аргументами inst. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–70

```
69 Возвращает WebRtcIsacfix_GetErrorCode(inst)
```

<a id="sym-2006565"></a>

## webrtc::IsacFix::GetNewFrameLen

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/isac_fix_type.h, строка 72 · function

```
int16_t webrtc::IsacFix::GetNewFrameLen(instance_type * inst)
```

Возвращает результат WebRtcIsacfix_GetNewFrameLen с аргументами inst. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–74

```
73 Возвращает WebRtcIsacfix_GetNewFrameLen(inst)
```

<a id="sym-2006566"></a>

## webrtc::IsacFix::SetDecSampRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/isac_fix_type.h, строка 75 · function

```
int16_t webrtc::IsacFix::SetDecSampRate(instance_type * inst,uint16_t sample_rate_hz)
```

AST · строки 75–79

```
77 Вызывает RTC_DCHECK_EQ(sample_rate_hz, kFixSampleRate)
78 Возвращает 0
```

<a id="sym-2006567"></a>

## webrtc::IsacFix::SetEncSampRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/isac_fix_type.h, строка 80 · function

```
int16_t webrtc::IsacFix::SetEncSampRate(instance_type * inst,uint16_t sample_rate_hz)
```

AST · строки 80–84

```
82 Вызывает RTC_DCHECK_EQ(sample_rate_hz, kFixSampleRate)
83 Возвращает 0
```

<a id="sym-2006568"></a>

## webrtc::IsacFix::SetEncSampRateInDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/isac_fix_type.h, строка 85 · function

```
void webrtc::IsacFix::SetEncSampRateInDecoder(instance_type * inst,uint16_t sample_rate_hz)
```

Передаёт управление RTC_DCHECK_EQ с аргументами sample_rate_hz, kFixSampleRate. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает RTC_DCHECK_EQ(sample_rate_hz, kFixSampleRate)
```

<a id="sym-2006569"></a>

## webrtc::IsacFix::SetInitialBweBottleneck

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/isac_fix_type.h, строка 89 · function

```
void webrtc::IsacFix::SetInitialBweBottleneck(instance_type * inst,int bottleneck_bits_per_second)
```

Передаёт управление WebRtcIsacfix_SetInitialBweBottleneck с аргументами inst, bottleneck_bits_per_second. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает WebRtcIsacfix_SetInitialBweBottleneck(inst, bottleneck_bits_per_second)
```

<a id="sym-2006570"></a>

## webrtc::IsacFix::SetMaxPayloadSize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/isac_fix_type.h, строка 93 · function

```
int16_t webrtc::IsacFix::SetMaxPayloadSize(instance_type * inst,int16_t max_payload_size_bytes)
```

Возвращает результат WebRtcIsacfix_SetMaxPayloadSize с аргументами inst, max_payload_size_bytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает WebRtcIsacfix_SetMaxPayloadSize(inst, max_payload_size_bytes)
```

<a id="sym-2006571"></a>

## webrtc::IsacFix::SetMaxRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/isac_fix_type.h, строка 97 · function

```
int16_t webrtc::IsacFix::SetMaxRate(instance_type * inst,int32_t max_bit_rate)
```

Возвращает результат WebRtcIsacfix_SetMaxRate с аргументами inst, max_bit_rate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–99

```
98 Возвращает WebRtcIsacfix_SetMaxRate(inst, max_bit_rate)
```

<a id="sym-2006572"></a>

## WebRtcIsacfix_GetVars

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/lpc_masking_model.h, строка 27 · prototype

```
void WebRtcIsacfix_GetVars(const int16_t * input,const int16_t * pitchGains_Q12,uint32_t * oldEnergy,int16_t * varscale)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006573"></a>

## WebRtcIsacfix_GetLpcCoef

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/lpc_masking_model.h, строка 32 · prototype

```
void WebRtcIsacfix_GetLpcCoef(int16_t * inLoQ0,int16_t * inHiQ0,MaskFiltstr_enc * maskdata,int16_t snrQ10,const int16_t * pitchGains_Q12,int32_t * gain_lo_hiQ17,int16_t * lo_coeffQ15,int16_t * hi_coeffQ15)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006574"></a>

## WebRtcIsacfix_CalculateResidualEnergyC

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/lpc_masking_model.h, строка 49 · prototype

```
int32_t WebRtcIsacfix_CalculateResidualEnergyC(int lpc_order,int32_t q_val_corr,int q_val_polynomial,int16_t * a_polynomial,int32_t * corr_coeffs,int * q_val_residual_energy)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006575"></a>

## WebRtcIsacfix_CalculateResidualEnergyMIPS

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/lpc_masking_model.h, строка 57 · prototype

```
int32_t WebRtcIsacfix_CalculateResidualEnergyMIPS(int lpc_order,int32_t q_val_corr,int q_val_polynomial,int16_t * a_polynomial,int32_t * corr_coeffs,int * q_val_residual_energy)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006576"></a>

## WebRtcIsacfix_PitchAnalysis

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/pitch_estimator.h, строка 23 · prototype

```
void WebRtcIsacfix_PitchAnalysis(const int16_t * in,int16_t * outQ0,PitchAnalysisStruct * State,int16_t * lagsQ7,int16_t * PitchGains_Q12)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006577"></a>

## WebRtcIsacfix_InitialPitch

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/pitch_estimator.h, строка 30 · prototype

```
void WebRtcIsacfix_InitialPitch(const int16_t * in,PitchAnalysisStruct * State,int16_t * qlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006578"></a>

## WebRtcIsacfix_PitchFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/pitch_estimator.h, строка 34 · prototype

```
void WebRtcIsacfix_PitchFilter(int16_t * indatFix,int16_t * outdatQQ,PitchFiltstr * pfp,int16_t * lagsQ7,int16_t * gainsQ12,int16_t type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006579"></a>

## WebRtcIsacfix_PitchFilterCore

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/pitch_estimator.h, строка 41 · prototype

```
void WebRtcIsacfix_PitchFilterCore(int loopNumber,int16_t gain,size_t index,int16_t sign,int16_t * inputState,int16_t * outputBuff2,const int16_t * coefficient,int16_t * inputBuf,int16_t * outputBuf,int * index2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006580"></a>

## WebRtcIsacfix_PitchFilterGains

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/pitch_estimator.h, строка 52 · prototype

```
void WebRtcIsacfix_PitchFilterGains(const int16_t * indatQ0,PitchFiltstr * pfp,int16_t * lagsQ7,int16_t * gainsQ12)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006581"></a>

## WebRtcIsacfix_DecimateAllpass32

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/pitch_estimator.h, строка 57 · prototype

```
void WebRtcIsacfix_DecimateAllpass32(const int16_t * in,int32_t * state_in,int16_t N,int16_t * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006582"></a>

## WebRtcIsacfix_Log2Q8

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/pitch_estimator.h, строка 63 · prototype

```
int32_t WebRtcIsacfix_Log2Q8(uint32_t x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006583"></a>

## WebRtcIsacfix_PCorr2Q32

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/fix/source/pitch_estimator.h, строка 65 · prototype

```
void WebRtcIsacfix_PCorr2Q32(const int16_t * in,int32_t * logcorQ8)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006584"></a>

## WebRtcIsac_Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 37 · prototype

```
int16_t WebRtcIsac_Create(ISACStruct ** ISAC_main_inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006585"></a>

## WebRtcIsac_Free

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 51 · prototype

```
int16_t WebRtcIsac_Free(ISACStruct * ISAC_main_inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006586"></a>

## WebRtcIsac_EncoderInit

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 72 · prototype

```
int16_t WebRtcIsac_EncoderInit(ISACStruct * ISAC_main_inst,int16_t CodingMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006587"></a>

## WebRtcIsac_Encode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 98 · prototype

```
int WebRtcIsac_Encode(ISACStruct * ISAC_main_inst,const int16_t * speechIn,uint8_t * encoded)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006588"></a>

## WebRtcIsac_DecoderInit

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 111 · prototype

```
void WebRtcIsac_DecoderInit(ISACStruct * ISAC_main_inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006589"></a>

## WebRtcIsac_UpdateBwEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 131 · prototype

```
int16_t WebRtcIsac_UpdateBwEstimate(ISACStruct * ISAC_main_inst,const uint8_t * encoded,size_t packet_size,uint16_t rtp_seq_number,uint32_t send_ts,uint32_t arr_ts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006590"></a>

## WebRtcIsac_Decode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 158 · prototype

```
int WebRtcIsac_Decode(ISACStruct * ISAC_main_inst,const uint8_t * encoded,size_t len,int16_t * decoded,int16_t * speechType)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006591"></a>

## WebRtcIsac_DecodePlc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 182 · prototype

```
size_t WebRtcIsac_DecodePlc(ISACStruct * ISAC_main_inst,int16_t * decoded,size_t noOfLostFrames)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006592"></a>

## WebRtcIsac_Control

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 205 · prototype

```
int16_t WebRtcIsac_Control(ISACStruct * ISAC_main_inst,int32_t rate,int framesize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006593"></a>

## WebRtcIsac_SetInitialBweBottleneck

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 209 · prototype

```
void WebRtcIsac_SetInitialBweBottleneck(ISACStruct * ISAC_main_inst,int bottleneck_bits_per_second)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006594"></a>

## WebRtcIsac_ControlBwe

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 237 · prototype

```
int16_t WebRtcIsac_ControlBwe(ISACStruct * ISAC_main_inst,int32_t rateBPS,int frameSizeMs,int16_t enforceFrameSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006595"></a>

## WebRtcIsac_ReadFrameLen

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 255 · prototype

```
int16_t WebRtcIsac_ReadFrameLen(const ISACStruct * ISAC_main_inst,const uint8_t * encoded,int16_t * frameLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006596"></a>

## WebRtcIsac_version

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 269 · prototype

```
void WebRtcIsac_version(char * version)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006597"></a>

## WebRtcIsac_GetErrorCode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 285 · prototype

```
int16_t WebRtcIsac_GetErrorCode(ISACStruct * ISAC_main_inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006598"></a>

## WebRtcIsac_GetUplinkBw

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 311 · prototype

```
int16_t WebRtcIsac_GetUplinkBw(ISACStruct * ISAC_main_inst,int32_t * bottleneck)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006599"></a>

## WebRtcIsac_SetMaxPayloadSize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 348 · prototype

```
int16_t WebRtcIsac_SetMaxPayloadSize(ISACStruct * ISAC_main_inst,int16_t maxPayloadBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006600"></a>

## WebRtcIsac_SetMaxRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 390 · prototype

```
int16_t WebRtcIsac_SetMaxRate(ISACStruct * ISAC_main_inst,int32_t maxRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006601"></a>

## WebRtcIsac_DecSampRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 403 · prototype

```
uint16_t WebRtcIsac_DecSampRate(ISACStruct * ISAC_main_inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006602"></a>

## WebRtcIsac_EncSampRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 415 · prototype

```
uint16_t WebRtcIsac_EncSampRate(ISACStruct * ISAC_main_inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006603"></a>

## WebRtcIsac_SetDecSampRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 431 · prototype

```
int16_t WebRtcIsac_SetDecSampRate(ISACStruct * ISAC_main_inst,uint16_t samp_rate_hz)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006604"></a>

## WebRtcIsac_SetEncSampRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 450 · prototype

```
int16_t WebRtcIsac_SetEncSampRate(ISACStruct * ISAC_main_inst,uint16_t sample_rate_hz)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006605"></a>

## WebRtcIsac_GetNewBitStream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 487 · prototype

```
int16_t WebRtcIsac_GetNewBitStream(ISACStruct * ISAC_main_inst,int16_t bweIndex,int16_t jitterInfo,int32_t rate,uint8_t * encoded,int16_t isRCU)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_GetNewBitStream(...)

This function returns encoded data, with the received bwe-index in the
stream. If the rate is set to a value less than bottleneck of codec
the new bistream will be re-encoded with the given target rate.
It should always return a complete packet, i.e. only called once
even for 60 msec frames.

NOTE 1! This function does not write in the ISACStruct, it is not allowed.
NOTE 2! Currently not implemented for SWB mode.
NOTE 3! Rates larger than the bottleneck of the codec will be limited
        to the current bottleneck.

Input:
       - ISAC_main_inst    : ISAC instance.
       - bweIndex          : Index of bandwidth estimate to put in new
                             bitstream
       - rate              : target rate of the transcoder is bits/sec.
                             Valid values are the accepted rate in iSAC,
                             i.e. 10000 to 56000.
       - isRCU                       : if the new bit-stream is an RCU
stream. Note that the rate parameter always indicates the target rate of the
main payload, regardless of 'isRCU' value.

Output:
       - encoded           : The encoded data vector

Return value               : >0 - Length (in bytes) of coded data
                             -1 - Error  or called in SWB mode
                                NOTE! No error code is written to
                                the struct since it is only allowed to read
                                the struct.
```

<a id="sym-2006606"></a>

## WebRtcIsac_GetDownLinkBwIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 508 · prototype

```
int16_t WebRtcIsac_GetDownLinkBwIndex(ISACStruct * ISAC_main_inst,int16_t * bweIndex,int16_t * jitterInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006607"></a>

## WebRtcIsac_UpdateUplinkBw

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 524 · prototype

```
int16_t WebRtcIsac_UpdateUplinkBw(ISACStruct * ISAC_main_inst,int16_t bweIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006608"></a>

## WebRtcIsac_ReadBwIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 540 · prototype

```
int16_t WebRtcIsac_ReadBwIndex(const uint8_t * encoded,int16_t * bweIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006609"></a>

## WebRtcIsac_GetNewFrameLen

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 559 · prototype

```
int16_t WebRtcIsac_GetNewFrameLen(ISACStruct * ISAC_main_inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006610"></a>

## WebRtcIsac_GetRedPayload

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 582 · prototype

```
int16_t WebRtcIsac_GetRedPayload(ISACStruct * ISAC_main_inst,uint8_t * encoded)
```

Комментарий исходника

```
**************************************************************************
 WebRtcIsac_GetRedPayload(...)

 Populates "encoded" with the redundant payload of the recently encoded
 frame. This function has to be called once that WebRtcIsac_Encode(...)
 returns a positive value. Regardless of the frame-size this function will
 be called only once after encoding is completed.

Input:
     - ISAC_main_inst    : iSAC struct

Output:
       - encoded            : the encoded data vector


Return value:
                             : >0 - Length (in bytes) of coded data
                             : -1 - Error
```

<a id="sym-2006611"></a>

## WebRtcIsac_DecodeRcu

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 603 · prototype

```
int WebRtcIsac_DecodeRcu(ISACStruct * ISAC_main_inst,const uint8_t * encoded,size_t len,int16_t * decoded,int16_t * speechType)
```

Комментарий исходника

```
**************************************************************************
WebRtcIsac_DecodeRcu(...)

This function decodes a redundant (RCU) iSAC frame. Function is called in
NetEq with a stored RCU payload i case of packet loss. Output speech length
will be a multiple of 480 samples: 480 or 960 samples,
depending on the framesize (30 or 60 ms).

Input:
     - ISAC_main_inst     : ISAC instance.
     - encoded            : encoded ISAC RCU frame(s)
     - len                : bytes in encoded vector

Output:
     - decoded            : The decoded vector

Return value              : >0 - number of samples in decoded vector
                            -1 - Error
```

<a id="sym-2006612"></a>

## WebRtcIsac_SetEncSampRateInDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/include/isac.h, строка 611 · prototype

```
void WebRtcIsac_SetEncSampRateInDecoder(ISACStruct * inst,int sample_rate_hz)
```

Комментарий исходника

```
If `inst` is a decoder but not an encoder: tell it what sample rate the
encoder is using, for bandwidth estimation purposes.
```

<a id="sym-2006613"></a>

## WebRtcIsac_EncLogisticMulti2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/arith_routines.h, строка 23 · prototype

```
int WebRtcIsac_EncLogisticMulti2(Bitstr * streamdata,int16_t * dataQ7,const uint16_t * env,int N,int16_t isSWB12kHz)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006614"></a>

## WebRtcIsac_EncTerminate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/arith_routines.h, строка 32 · prototype

```
int WebRtcIsac_EncTerminate(Bitstr * streamdata)
```

Комментарий исходника

```
returns the number of bytes in the stream
```

<a id="sym-2006615"></a>

## WebRtcIsac_DecLogisticMulti2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/arith_routines.h, строка 36 · prototype

```
int WebRtcIsac_DecLogisticMulti2(int16_t * data,Bitstr * streamdata,const uint16_t * env,const int16_t * dither,int N,int16_t isSWB12kHz)
```

Комментарий исходника

```
returns the number of bytes in the stream so far
```

<a id="sym-2006616"></a>

## WebRtcIsac_EncHistMulti

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/arith_routines.h, строка 45 · prototype

```
void WebRtcIsac_EncHistMulti(Bitstr * streamdata,const int * data,const uint16_t * const * cdf,int N)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006617"></a>

## WebRtcIsac_DecHistBisectMulti

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/arith_routines.h, строка 51 · prototype

```
int WebRtcIsac_DecHistBisectMulti(int * data,Bitstr * streamdata,const uint16_t * const * cdf,const uint16_t * cdf_size,int N)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006618"></a>

## WebRtcIsac_DecHistOneStepMulti

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/arith_routines.h, строка 59 · prototype

```
int WebRtcIsac_DecHistOneStepMulti(int * data,Bitstr * streamdata,const uint16_t * const * cdf,const uint16_t * init_index,int N)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006619"></a>

## WebRtcIsac_InitBandwidthEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/bandwidth_estimator.h, строка 78 · prototype

```
int32_t WebRtcIsac_InitBandwidthEstimator(BwEstimatorstr * bwest_str,enum IsacSamplingRate encoderSampRate,enum IsacSamplingRate decoderSampRate)
```

Комментарий исходника

```
returns 0 if everything went fine, -1 otherwise
```

<a id="sym-2006620"></a>

## WebRtcIsac_UpdateBandwidthEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/bandwidth_estimator.h, строка 94 · prototype

```
int16_t WebRtcIsac_UpdateBandwidthEstimator(BwEstimatorstr * bwest_str,uint16_t rtp_number,int32_t frame_length,uint32_t send_ts,uint32_t arr_ts,size_t pksize)
```

Комментарий исходника

```
returns 0 if everything went fine, -1 otherwise
```

<a id="sym-2006621"></a>

## WebRtcIsac_UpdateUplinkBwImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/bandwidth_estimator.h, строка 103 · prototype

```
int16_t WebRtcIsac_UpdateUplinkBwImpl(BwEstimatorstr * bwest_str,int16_t Index,enum IsacSamplingRate encoderSamplingFreq)
```

Комментарий исходника

```
Update receiving estimates. Used when we only receive BWE index, no iSAC data
packet.
```

<a id="sym-2006622"></a>

## WebRtcIsac_GetDownlinkBwJitIndexImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/bandwidth_estimator.h, строка 110 · prototype

```
void WebRtcIsac_GetDownlinkBwJitIndexImpl(BwEstimatorstr * bwest_str,int16_t * bottleneckIndex,int16_t * jitterInfo,enum IsacSamplingRate decoderSamplingFreq)
```

Комментарий исходника

```
Returns the bandwidth/jitter estimation code (integer 0...23) to put in the
sending iSAC payload
```

<a id="sym-2006623"></a>

## WebRtcIsac_GetDownlinkBandwidth

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/bandwidth_estimator.h, строка 117 · prototype

```
int32_t WebRtcIsac_GetDownlinkBandwidth(const BwEstimatorstr * bwest_str)
```

Комментарий исходника

```
Returns the bandwidth estimation (in bps)
```

<a id="sym-2006624"></a>

## WebRtcIsac_GetDownlinkMaxDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/bandwidth_estimator.h, строка 120 · prototype

```
int32_t WebRtcIsac_GetDownlinkMaxDelay(const BwEstimatorstr * bwest_str)
```

Комментарий исходника

```
Returns the max delay (in ms)
```

<a id="sym-2006625"></a>

## WebRtcIsac_GetUplinkBandwidth

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/bandwidth_estimator.h, строка 123 · prototype

```
int32_t WebRtcIsac_GetUplinkBandwidth(const BwEstimatorstr * bwest_str)
```

Комментарий исходника

```
Returns the bandwidth that iSAC should send with in bps
```

<a id="sym-2006626"></a>

## WebRtcIsac_GetUplinkMaxDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/bandwidth_estimator.h, строка 126 · prototype

```
int32_t WebRtcIsac_GetUplinkMaxDelay(const BwEstimatorstr * bwest_str)
```

Комментарий исходника

```
Returns the max delay value from the other side in ms
```

<a id="sym-2006627"></a>

## WebRtcIsac_GetMinBytes

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/bandwidth_estimator.h, строка 132 · prototype

```
int WebRtcIsac_GetMinBytes(RateModel * State,int StreamSize,int FrameLen,double BottleNeck,double DelayBuildUp,enum ISACBandwidth bandwidth)
```

Комментарий исходника

```
update amount of data in bottle neck buffer and burst handling
returns minimum payload size (bytes)
```

<a id="sym-2006628"></a>

## WebRtcIsac_UpdateRateModel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/bandwidth_estimator.h, строка 144 · prototype

```
void WebRtcIsac_UpdateRateModel(RateModel * State,int StreamSize,int FrameSamples,double BottleNeck)
```

Комментарий исходника

```
update long-term average bitrate and amount of data in buffer
```

<a id="sym-2006629"></a>

## WebRtcIsac_InitRateModel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/bandwidth_estimator.h, строка 150 · prototype

```
void WebRtcIsac_InitRateModel(RateModel * State)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006630"></a>

## WebRtcIsac_GetNewFrameLength

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/bandwidth_estimator.h, строка 153 · prototype

```
int WebRtcIsac_GetNewFrameLength(double bottle_neck,int current_framelength)
```

Комментарий исходника

```
Returns the new framelength value (input argument: bottle_neck)
```

<a id="sym-2006631"></a>

## WebRtcIsac_GetSnr

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/bandwidth_estimator.h, строка 156 · prototype

```
double WebRtcIsac_GetSnr(double bottle_neck,int new_framelength)
```

Комментарий исходника

```
Returns the new SNR value (input argument: bottle_neck)
```

<a id="sym-2006632"></a>

## WebRtcIsac_UpdateUplinkJitter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/bandwidth_estimator.h, строка 158 · prototype

```
int16_t WebRtcIsac_UpdateUplinkJitter(BwEstimatorstr * bwest_str,int32_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006633"></a>

## WebRtcIsac_ResetBitstream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/codec.h, строка 27 · prototype

```
void WebRtcIsac_ResetBitstream(Bitstr * bit_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006634"></a>

## WebRtcIsac_EstimateBandwidth

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/codec.h, строка 29 · prototype

```
int WebRtcIsac_EstimateBandwidth(BwEstimatorstr * bwest_str,Bitstr * streamdata,size_t packet_size,uint16_t rtp_seq_number,uint32_t send_ts,uint32_t arr_ts,enum IsacSamplingRate encoderSampRate,enum IsacSamplingRate decoderSampRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006635"></a>

## WebRtcIsac_DecodeLb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/codec.h, строка 38 · prototype

```
int WebRtcIsac_DecodeLb(const TransformTables * transform_tables,float * signal_out,ISACLBDecStruct * ISACdec_obj,int16_t * current_framesamples,int16_t isRCUPayload)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006636"></a>

## WebRtcIsac_DecodeRcuLb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/codec.h, строка 44 · prototype

```
int WebRtcIsac_DecodeRcuLb(float * signal_out,ISACLBDecStruct * ISACdec_obj,int16_t * current_framesamples)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006637"></a>

## WebRtcIsac_EncodeLb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/codec.h, строка 48 · prototype

```
int WebRtcIsac_EncodeLb(const TransformTables * transform_tables,float * in,ISACLBEncStruct * ISACencLB_obj,int16_t codingMode,int16_t bottleneckIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006638"></a>

## WebRtcIsac_EncodeStoredDataLb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/codec.h, строка 54 · prototype

```
int WebRtcIsac_EncodeStoredDataLb(const IsacSaveEncoderData * ISACSavedEnc_obj,Bitstr * ISACBitStr_obj,int BWnumber,float scale)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006639"></a>

## WebRtcIsac_EncodeStoredDataUb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/codec.h, строка 59 · prototype

```
int WebRtcIsac_EncodeStoredDataUb(const ISACUBSaveEncDataStruct * ISACSavedEnc_obj,Bitstr * bitStream,int32_t jitterInfo,float scale,enum ISACBandwidth bandwidth)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006640"></a>

## WebRtcIsac_GetRedPayloadUb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/codec.h, строка 66 · prototype

```
int16_t WebRtcIsac_GetRedPayloadUb(const ISACUBSaveEncDataStruct * ISACSavedEncObj,Bitstr * bitStreamObj,enum ISACBandwidth bandwidth)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006641"></a>

## WebRtcIsac_RateAllocation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/codec.h, строка 89 · prototype

```
int16_t WebRtcIsac_RateAllocation(int32_t inRateBitPerSec,double * rateLBBitPerSec,double * rateUBBitPerSec,enum ISACBandwidth * bandwidthKHz)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006642"></a>

## WebRtcIsac_DecodeUb16

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/codec.h, строка 109 · prototype

```
int WebRtcIsac_DecodeUb16(const TransformTables * transform_tables,float * signal_out,ISACUBDecStruct * ISACdec_obj,int16_t isRCUPayload)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_DecodeUb16()

Decode the upper-band if the codec is in 0-16 kHz mode.

Input/Output:
      -ISACdec_obj        : pointer to the upper-band decoder object. The
                            bit-stream is stored inside the decoder object.

Output:
      -signal_out         : decoded audio, 480 samples 30 ms.

Return value              : >0 number of decoded bytes.
                            <0 if an error occurred.
```

<a id="sym-2006643"></a>

## WebRtcIsac_DecodeUb12

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/codec.h, строка 129 · prototype

```
int WebRtcIsac_DecodeUb12(const TransformTables * transform_tables,float * signal_out,ISACUBDecStruct * ISACdec_obj,int16_t isRCUPayload)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_DecodeUb12()

Decode the upper-band if the codec is in 0-12 kHz mode.

Input/Output:
      -ISACdec_obj        : pointer to the upper-band decoder object. The
                            bit-stream is stored inside the decoder object.

Output:
      -signal_out         : decoded audio, 480 samples 30 ms.

Return value              : >0 number of decoded bytes.
                            <0 if an error occurred.
```

<a id="sym-2006644"></a>

## WebRtcIsac_EncodeUb16

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/codec.h, строка 149 · prototype

```
int WebRtcIsac_EncodeUb16(const TransformTables * transform_tables,float * in,ISACUBEncStruct * ISACenc_obj,int32_t jitterInfo)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_EncodeUb16()

Encode the upper-band if the codec is in 0-16 kHz mode.

Input:
      -in                 : upper-band audio, 160 samples (10 ms).

Input/Output:
      -ISACdec_obj        : pointer to the upper-band encoder object. The
                            bit-stream is stored inside the encoder object.

Return value              : >0 number of encoded bytes.
                            <0 if an error occurred.
```

<a id="sym-2006645"></a>

## WebRtcIsac_EncodeUb12

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/codec.h, строка 169 · prototype

```
int WebRtcIsac_EncodeUb12(const TransformTables * transform_tables,float * in,ISACUBEncStruct * ISACenc_obj,int32_t jitterInfo)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_EncodeUb12()

Encode the upper-band if the codec is in 0-12 kHz mode.

Input:
      -in                 : upper-band audio, 160 samples (10 ms).

Input/Output:
      -ISACdec_obj        : pointer to the upper-band encoder object. The
                            bit-stream is stored inside the encoder object.

Return value              : >0 number of encoded bytes.
                            <0 if an error occurred.
```

<a id="sym-2006646"></a>

## WebRtcIsac_InitMasking

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/codec.h, строка 176 · prototype

```
void WebRtcIsac_InitMasking(MaskFiltstr * maskdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006647"></a>

## WebRtcIsac_InitPostFilterbank

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/codec.h, строка 178 · prototype

```
void WebRtcIsac_InitPostFilterbank(PostFiltBankstr * postfiltdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006648"></a>

## WebRtcIsac_InitTransform

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/codec.h, строка 182 · prototype

```
void WebRtcIsac_InitTransform(TransformTables * tables)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006649"></a>

## WebRtcIsac_Time2Spec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/codec.h, строка 184 · prototype

```
void WebRtcIsac_Time2Spec(const TransformTables * tables,double * inre1,double * inre2,int16_t * outre,int16_t * outim,FFTstr * fftstr_obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006650"></a>

## WebRtcIsac_Spec2time

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/codec.h, строка 191 · prototype

```
void WebRtcIsac_Spec2time(const TransformTables * tables,double * inre,double * inim,double * outre1,double * outre2,FFTstr * fftstr_obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006651"></a>

## WebRtcIsac_FilterAndCombineFloat

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/codec.h, строка 200 · prototype

```
void WebRtcIsac_FilterAndCombineFloat(float * InLP,float * InHP,float * Out,PostFiltBankstr * postfiltdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006652"></a>

## WebRtcIsac_NormLatticeFilterMa

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/codec.h, строка 207 · prototype

```
void WebRtcIsac_NormLatticeFilterMa(int orderCoef,float * stateF,float * stateG,float * lat_in,double * filtcoeflo,double * lat_out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006653"></a>

## WebRtcIsac_NormLatticeFilterAr

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/codec.h, строка 214 · prototype

```
void WebRtcIsac_NormLatticeFilterAr(int orderCoef,float * stateF,float * stateG,double * lat_in,double * lo_filt_coef,float * lat_out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006654"></a>

## WebRtcIsac_Dir2Lat

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/codec.h, строка 221 · prototype

```
void WebRtcIsac_Dir2Lat(double * a,int orderCoef,float * sth,float * cth)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006655"></a>

## WebRtcIsac_GetCrc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/crc.h, строка 39 · prototype

```
int WebRtcIsac_GetCrc(const int16_t * encoded,int no_of_word8s,uint32_t * crc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006656"></a>

## WebRtcIsac_RemoveLarMean

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/encode_lpc_swb.h, строка 41 · prototype

```
int16_t WebRtcIsac_RemoveLarMean(double * lar,int16_t bandwidth)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_RemoveLarMean()

Remove the means from LAR coefficients.

Input:
     -lar                : pointer to lar vectors. LAR vectors are
                           concatenated.
     -bandwidth          : indicates if the given LAR vectors belong
                           to SWB-12kHz or SWB-16kHz.

Output:
     -lar                : pointer to mean-removed LAR:s.
```

<a id="sym-2006657"></a>

## WebRtcIsac_DecorrelateIntraVec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/encode_lpc_swb.h, строка 59 · prototype

```
int16_t WebRtcIsac_DecorrelateIntraVec(const double * inLAR,double * out,int16_t bandwidth)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_DecorrelateIntraVec()

Remove the correlation amonge the components of LAR vectors. If LAR vectors
of one frame are put in a matrix where each column is a LAR vector of a
sub-frame, then this is equivalent to multiplying the LAR matrix with
a decorrelting mtrix from left.

Input:
     -inLar              : pointer to mean-removed LAR vecrtors.
     -bandwidth          : indicates if the given LAR vectors belong
                           to SWB-12kHz or SWB-16kHz.

Output:
     -out                : decorrelated LAR vectors.
```

<a id="sym-2006658"></a>

## WebRtcIsac_DecorrelateInterVec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/encode_lpc_swb.h, строка 80 · prototype

```
int16_t WebRtcIsac_DecorrelateInterVec(const double * data,double * out,int16_t bandwidth)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_DecorrelateInterVec()

Remover the correlation among mean-removed LAR vectors. If LAR vectors
of one frame are put in a matrix where each column is a LAR vector of a
sub-frame, then this is equivalent to multiplying the LAR matrix with
a decorrelting mtrix from right.

Input:
     -data               : pointer to matrix of LAR vectors. The matrix
                           is stored column-wise.
     -bandwidth          : indicates if the given LAR vectors belong
                           to SWB-12kHz or SWB-16kHz.

Output:
     -out                : decorrelated LAR vectors.
```

<a id="sym-2006659"></a>

## WebRtcIsac_QuantizeUncorrLar

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/encode_lpc_swb.h, строка 98 · prototype

```
double WebRtcIsac_QuantizeUncorrLar(double * data,int * idx,int16_t bandwidth)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_QuantizeUncorrLar()

Quantize the uncorrelated parameters.

Input:
     -data               : uncorrelated LAR vectors.
     -bandwidth          : indicates if the given LAR vectors belong
                           to SWB-12kHz or SWB-16kHz.

Output:
     -data               : quantized version of the input.
     -idx                : pointer to quantization indices.
```

<a id="sym-2006660"></a>

## WebRtcIsac_CorrelateIntraVec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/encode_lpc_swb.h, строка 113 · prototype

```
int16_t WebRtcIsac_CorrelateIntraVec(const double * data,double * out,int16_t bandwidth)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_CorrelateIntraVec()

This is the inverse of WebRtcIsac_DecorrelateIntraVec().

Input:
     -data               : uncorrelated parameters.
     -bandwidth          : indicates if the given LAR vectors belong
                           to SWB-12kHz or SWB-16kHz.

Output:
     -out                : correlated parametrs.
```

<a id="sym-2006661"></a>

## WebRtcIsac_CorrelateInterVec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/encode_lpc_swb.h, строка 130 · prototype

```
int16_t WebRtcIsac_CorrelateInterVec(const double * data,double * out,int16_t bandwidth)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_CorrelateInterVec()

This is the inverse of WebRtcIsac_DecorrelateInterVec().

Input:
     -data
     -bandwidth          : indicates if the given LAR vectors belong
                           to SWB-12kHz or SWB-16kHz.

Output:
     -out                : correlated parametrs.
```

<a id="sym-2006662"></a>

## WebRtcIsac_AddLarMean

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/encode_lpc_swb.h, строка 147 · prototype

```
int16_t WebRtcIsac_AddLarMean(double * data,int16_t bandwidth)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_AddLarMean()

This is the inverse of WebRtcIsac_RemoveLarMean()

Input:
     -data               : pointer to mean-removed LAR:s.
     -bandwidth          : indicates if the given LAR vectors belong
                           to SWB-12kHz or SWB-16kHz.

Output:
     -data               : pointer to LARs.
```

<a id="sym-2006663"></a>

## WebRtcIsac_DequantizeLpcParam

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/encode_lpc_swb.h, строка 162 · prototype

```
int16_t WebRtcIsac_DequantizeLpcParam(const int * idx,double * out,int16_t bandwidth)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_DequantizeLpcParam()

Get the quantized value of uncorrelated LARs given the quantization indices.

Input:
     -idx                : pointer to quantiztion indices.
     -bandwidth          : indicates if the given LAR vectors belong
                           to SWB-12kHz or SWB-16kHz.

Output:
     -out                : pointer to quantized values.
```

<a id="sym-2006664"></a>

## WebRtcIsac_ToLogDomainRemoveMean

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/encode_lpc_swb.h, строка 177 · prototype

```
int16_t WebRtcIsac_ToLogDomainRemoveMean(double * lpGains)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_ToLogDomainRemoveMean()

Transform the LPC gain to log domain then remove the mean value.

Input:
     -lpcGain            : pointer to LPC Gain, expecting 6 LPC gains

Output:
     -lpcGain            : mean-removed in log domain.
```

<a id="sym-2006665"></a>

## WebRtcIsac_DecorrelateLPGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/encode_lpc_swb.h, строка 191 · prototype

```
int16_t WebRtcIsac_DecorrelateLPGain(const double * data,double * out)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_DecorrelateLPGain()

Decorrelate LPC gains. There are 6 LPC Gains per frame. This is like
multiplying gain vector with decorrelating matrix.

Input:
     -data               : LPC gain in log-domain with mean removed.

Output:
     -out                : decorrelated parameters.
```

<a id="sym-2006666"></a>

## WebRtcIsac_QuantizeLpcGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/encode_lpc_swb.h, строка 205 · prototype

```
double WebRtcIsac_QuantizeLpcGain(double * lpGains,int * idx)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_QuantizeLpcGain()

Quantize the decorrelated log-domain gains.

Input:
     -lpcGain            : uncorrelated LPC gains.

Output:
     -idx                : quantization indices
     -lpcGain            : quantized value of the inpt.
```

<a id="sym-2006667"></a>

## WebRtcIsac_DequantizeLpcGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/encode_lpc_swb.h, строка 218 · prototype

```
int16_t WebRtcIsac_DequantizeLpcGain(const int * idx,double * lpGains)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_DequantizeLpcGain()

Get the quantized values given the quantization indices.

Input:
     -idx                : pointer to quantization indices.

Output:
     -lpcGains           : quantized values of the given parametes.
```

<a id="sym-2006668"></a>

## WebRtcIsac_CorrelateLpcGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/encode_lpc_swb.h, строка 231 · prototype

```
int16_t WebRtcIsac_CorrelateLpcGain(const double * data,double * out)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_CorrelateLpcGain()

This is the inverse of WebRtcIsac_DecorrelateLPGain().

Input:
     -data               : decorrelated parameters.

Output:
     -out                : correlated parameters.
```

<a id="sym-2006669"></a>

## WebRtcIsac_AddMeanToLinearDomain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/encode_lpc_swb.h, строка 244 · prototype

```
int16_t WebRtcIsac_AddMeanToLinearDomain(double * lpcGains)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_AddMeanToLinearDomain()

This is the inverse of WebRtcIsac_ToLogDomainRemoveMean().

Input:
     -lpcGain            : LPC gain in log-domain & mean removed

Output:
     -lpcGain            : LPC gain in normal domain.
```

<a id="sym-2006670"></a>

## WebRtcIsac_DecodeSpec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 49 · prototype

```
int WebRtcIsac_DecodeSpec(Bitstr * streamdata,int16_t AvgPitchGain_Q12,enum ISACBand band,double * fr,double * fi)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_DecodeSpec()
Decode real and imaginary part of the DFT coefficients, given a bit-stream.
The decoded DFT coefficient can be transformed to time domain by
WebRtcIsac_Time2Spec().

Input:
 - streamdata            : pointer to a stucture containg the encoded
                           data and theparameters needed for entropy
                           coding.
 - AvgPitchGain_Q12      : average pitch-gain of the frame. This is only
                           relevant for 0-4 kHz band, and the input value is
                           not used in other bands.
 - band                  : specifies which band's DFT should be decoded.

Output:
  - *fr                  : pointer to a buffer where the real part of DFT
                           coefficients are written to.
  - *fi                  : pointer to a buffer where the imaginary part
                           of DFT coefficients are written to.

Return value             : < 0 if an error occures
                             0 if succeeded.
```

<a id="sym-2006671"></a>

## WebRtcIsac_EncodeSpec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 78 · prototype

```
int WebRtcIsac_EncodeSpec(const int16_t * fr,const int16_t * fi,int16_t AvgPitchGain_Q12,enum ISACBand band,Bitstr * streamdata)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_EncodeSpec()
Encode real and imaginary part of the DFT coefficients into the given
bit-stream.

Input:
 - *fr                   : pointer to a buffer where the real part of DFT
                           coefficients are written to.
 - *fi                   : pointer to a buffer where the imaginary part
                           of DFT coefficients are written to.
 - AvgPitchGain_Q12      : average pitch-gain of the frame. This is only
                           relevant for 0-4 kHz band, and the input value is
                           not used in other bands.
 - band                  : specifies which band's DFT should be decoded.

Output:
 - streamdata            : pointer to a stucture containg the encoded
                           data and theparameters needed for entropy
                           coding.

Return value             : < 0 if an error occures
                             0 if succeeded.
```

<a id="sym-2006672"></a>

## WebRtcIsac_DecodeLpcCoef

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 85 · prototype

```
int WebRtcIsac_DecodeLpcCoef(Bitstr * streamdata,double * LPCCoef)
```

Комментарий исходника

```
decode & dequantize LPC Coef
```

<a id="sym-2006673"></a>

## WebRtcIsac_DecodeLpcCoefUB

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 86 · prototype

```
int WebRtcIsac_DecodeLpcCoefUB(Bitstr * streamdata,double * lpcVecs,double * percepFilterGains,int16_t bandwidth)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006674"></a>

## WebRtcIsac_DecodeLpc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 91 · prototype

```
int WebRtcIsac_DecodeLpc(Bitstr * streamdata,double * LPCCoef_lo,double * LPCCoef_hi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006675"></a>

## WebRtcIsac_EncodeLpcLb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 96 · prototype

```
void WebRtcIsac_EncodeLpcLb(double * LPCCoef_lo,double * LPCCoef_hi,Bitstr * streamdata,IsacSaveEncoderData * encData)
```

Комментарий исходника

```
quantize & code LPC Coef
```

<a id="sym-2006676"></a>

## WebRtcIsac_EncodeLpcGainLb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 101 · prototype

```
void WebRtcIsac_EncodeLpcGainLb(double * LPCCoef_lo,double * LPCCoef_hi,Bitstr * streamdata,IsacSaveEncoderData * encData)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006677"></a>

## WebRtcIsac_EncodeLpcUB

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 139 · prototype

```
int16_t WebRtcIsac_EncodeLpcUB(double * lpcCoeff,Bitstr * streamdata,double * interpolLPCCoeff,int16_t bandwidth,ISACUBSaveEncDataStruct * encData)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_EncodeLpcUB()
Encode LPC parameters, given as A-polynomial, of upper-band. The encoding
is performed in LAR domain.
For the upper-band, we compute and encode LPC of some sub-frames, LPC of
other sub-frames are computed by linear interpolation, in LAR domain. This
function performs the interpolation and returns the LPC of all sub-frames.

Inputs:
 - lpcCoef               : a buffer containing A-polynomials of sub-frames
                           (excluding first coefficient that is 1).
 - bandwidth             : specifies if the codec is operating at 0-12 kHz
                           or 0-16 kHz mode.

Input/output:
 - streamdata            : pointer to a structure containing the encoded
                           data and the parameters needed for entropy
                           coding.

Output:
 - interpolLPCCoeff      : Decoded and interpolated LPC (A-polynomial)
                           of all sub-frames.
                           If LP analysis is of order K, and there are N
                           sub-frames then this is a buffer of size
                           (k + 1) * N, each vector starts with the LPC gain
                           of the corresponding sub-frame. The LPC gains
                           are encoded and inserted after this function is
                           called. The first A-coefficient which is 1 is not
                           included.

Return value             : 0 if encoding is successful,
                          <0 if failed to encode.
```

<a id="sym-2006678"></a>

## WebRtcIsac_DecodeInterpolLpcUb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 173 · prototype

```
int16_t WebRtcIsac_DecodeInterpolLpcUb(Bitstr * streamdata,double * percepFilterParam,int16_t bandwidth)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_DecodeInterpolLpcUb()
Decode LPC coefficients and interpolate to get the coefficients fo all
sub-frmaes.

Inputs:
 - bandwidth             : spepecifies if the codec is in 0-12 kHz or
                           0-16 kHz mode.

Input/output:
 - streamdata            : pointer to a stucture containg the encoded
                           data and theparameters needed for entropy
                           coding.

Output:
 - percepFilterParam     : Decoded and interpolated LPC (A-polynomial) of
                           all sub-frames.
                           If LP analysis is of order K, and there are N
                           sub-frames then this is a buffer of size
                           (k + 1) * N, each vector starts with the LPC gain
                           of the corresponding sub-frame. The LPC gains
                           are encoded and inserted after this function is
                           called. The first A-coefficient which is 1 is not
                           included.

Return value             : 0 if encoding is successful,
                          <0 if failed to encode.
```

<a id="sym-2006679"></a>

## WebRtcIsac_DecodeRc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 178 · prototype

```
int WebRtcIsac_DecodeRc(Bitstr * streamdata,int16_t * RCQ15)
```

Комментарий исходника

```
Decode & dequantize RC
```

<a id="sym-2006680"></a>

## WebRtcIsac_EncodeRc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 181 · prototype

```
void WebRtcIsac_EncodeRc(int16_t * RCQ15,Bitstr * streamdata)
```

Комментарий исходника

```
Quantize & code RC
```

<a id="sym-2006681"></a>

## WebRtcIsac_DecodeGain2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 184 · prototype

```
int WebRtcIsac_DecodeGain2(Bitstr * streamdata,int32_t * Gain2)
```

Комментарий исходника

```
Decode & dequantize squared Gain
```

<a id="sym-2006682"></a>

## WebRtcIsac_EncodeGain2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 187 · prototype

```
int WebRtcIsac_EncodeGain2(int32_t * gain2,Bitstr * streamdata)
```

Комментарий исходника

```
Quantize & code squared Gain (input is squared gain)
```

<a id="sym-2006683"></a>

## WebRtcIsac_EncodePitchGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 189 · prototype

```
void WebRtcIsac_EncodePitchGain(int16_t * PitchGains_Q12,Bitstr * streamdata,IsacSaveEncoderData * encData)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006684"></a>

## WebRtcIsac_EncodePitchLag

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 193 · prototype

```
void WebRtcIsac_EncodePitchLag(double * PitchLags,int16_t * PitchGain_Q12,Bitstr * streamdata,IsacSaveEncoderData * encData)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006685"></a>

## WebRtcIsac_DecodePitchGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 198 · prototype

```
int WebRtcIsac_DecodePitchGain(Bitstr * streamdata,int16_t * PitchGain_Q12)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006686"></a>

## WebRtcIsac_DecodePitchLag

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 199 · prototype

```
int WebRtcIsac_DecodePitchLag(Bitstr * streamdata,int16_t * PitchGain_Q12,double * PitchLag)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006687"></a>

## WebRtcIsac_DecodeFrameLen

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 203 · prototype

```
int WebRtcIsac_DecodeFrameLen(Bitstr * streamdata,int16_t * framelength)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006688"></a>

## WebRtcIsac_EncodeFrameLen

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 204 · prototype

```
int WebRtcIsac_EncodeFrameLen(int16_t framelength,Bitstr * streamdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006689"></a>

## WebRtcIsac_DecodeSendBW

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 205 · prototype

```
int WebRtcIsac_DecodeSendBW(Bitstr * streamdata,int16_t * BWno)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006690"></a>

## WebRtcIsac_EncodeReceiveBw

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 206 · prototype

```
void WebRtcIsac_EncodeReceiveBw(int * BWno,Bitstr * streamdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006691"></a>

## WebRtcIsac_Poly2Rc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 209 · prototype

```
void WebRtcIsac_Poly2Rc(double * a,int N,double * RC)
```

Комментарий исходника

```
Step-down
```

<a id="sym-2006692"></a>

## WebRtcIsac_Rc2Poly

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 212 · prototype

```
void WebRtcIsac_Rc2Poly(double * RC,int N,double * a)
```

Комментарий исходника

```
Step-up
```

<a id="sym-2006693"></a>

## WebRtcIsac_TranscodeLPCCoef

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 214 · prototype

```
void WebRtcIsac_TranscodeLPCCoef(double * LPCCoef_lo,double * LPCCoef_hi,int * index_g)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006694"></a>

## WebRtcIsac_EncodeLpcGainUb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 234 · prototype

```
void WebRtcIsac_EncodeLpcGainUb(double * lpGains,Bitstr * streamdata,int * lpcGainIndex)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_EncodeLpcGainUb()
Encode LPC gains of sub-Frames.

Input/outputs:
 - lpGains               : a buffer which contains 'SUBFRAME' number of
                           LP gains to be encoded. The input values are
                           overwritten by the quantized values.
 - streamdata            : pointer to a stucture containg the encoded
                           data and theparameters needed for entropy
                           coding.

Output:
 - lpcGainIndex          : quantization indices for lpc gains, these will
                           be stored to be used  for FEC.
```

<a id="sym-2006695"></a>

## WebRtcIsac_StoreLpcGainUb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 251 · prototype

```
void WebRtcIsac_StoreLpcGainUb(double * lpGains,Bitstr * streamdata)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_EncodeLpcGainUb()
Store LPC gains of sub-Frames in 'streamdata'.

Input:
 - lpGains               : a buffer which contains 'SUBFRAME' number of
                           LP gains to be encoded.
Input/outputs:
 - streamdata            : pointer to a stucture containg the encoded
                           data and theparameters needed for entropy
                           coding.
```

<a id="sym-2006696"></a>

## WebRtcIsac_DecodeLpcGainUb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 268 · prototype

```
int16_t WebRtcIsac_DecodeLpcGainUb(double * lpGains,Bitstr * streamdata)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_DecodeLpcGainUb()
Decode the LPC gain of sub-frames.

Input/output:
 - streamdata            : pointer to a stucture containg the encoded
                           data and theparameters needed for entropy
                           coding.

Output:
 - lpGains               : a buffer where decoded LPC gians will be stored.

Return value             : 0 if succeeded.
                          <0 if failed.
```

<a id="sym-2006697"></a>

## WebRtcIsac_EncodeBandwidth

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 286 · prototype

```
int16_t WebRtcIsac_EncodeBandwidth(enum ISACBandwidth bandwidth,Bitstr * streamData)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_EncodeBandwidth()
Encode if the bandwidth of encoded audio is 0-12 kHz or 0-16 kHz.

Input:
 - bandwidth             : an enumerator specifying if the codec in is
                           0-12 kHz or 0-16 kHz mode.

Input/output:
 - streamdata            : pointer to a stucture containg the encoded
                           data and theparameters needed for entropy
                           coding.

Return value             : 0 if succeeded.
                          <0 if failed.
```

<a id="sym-2006698"></a>

## WebRtcIsac_DecodeBandwidth

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 306 · prototype

```
int16_t WebRtcIsac_DecodeBandwidth(Bitstr * streamData,enum ISACBandwidth * bandwidth)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_DecodeBandwidth()
Decode the bandwidth of the encoded audio, i.e. if the bandwidth is 0-12 kHz
or 0-16 kHz.

Input/output:
 - streamdata            : pointer to a stucture containg the encoded
                           data and theparameters needed for entropy
                           coding.

Output:
 - bandwidth             : an enumerator specifying if the codec is in
                           0-12 kHz or 0-16 kHz mode.

Return value             : 0 if succeeded.
                          <0 if failed.
```

<a id="sym-2006699"></a>

## WebRtcIsac_EncodeJitterInfo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 326 · prototype

```
int16_t WebRtcIsac_EncodeJitterInfo(int32_t jitterIndex,Bitstr * streamData)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_EncodeJitterInfo()
Decode the jitter information.

Input/output:
 - streamdata            : pointer to a stucture containg the encoded
                           data and theparameters needed for entropy
                           coding.

Input:
 - jitterInfo            : one bit of info specifying if the channel is
                           in high/low jitter. Zero indicates low jitter
                           and one indicates high jitter.

Return value             : 0 if succeeded.
                          <0 if failed.
```

<a id="sym-2006700"></a>

## WebRtcIsac_DecodeJitterInfo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/entropy_coding.h, строка 345 · prototype

```
int16_t WebRtcIsac_DecodeJitterInfo(Bitstr * streamData,int32_t * jitterInfo)
```

Комментарий исходника

```
****************************************************************************
WebRtcIsac_DecodeJitterInfo()
Decode the jitter information.

Input/output:
 - streamdata            : pointer to a stucture containg the encoded
                           data and theparameters needed for entropy
                           coding.

Output:
 - jitterInfo            : one bit of info specifying if the channel is
                           in high/low jitter. Zero indicates low jitter
                           and one indicates high jitter.

Return value             : 0 if succeeded.
                          <0 if failed.
```

<a id="sym-2006701"></a>

## WebRtcIsac_AutoCorr

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/filter_functions.h, строка 18 · prototype

```
void WebRtcIsac_AutoCorr(double * r,const double * x,size_t N,size_t order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006702"></a>

## WebRtcIsac_WeightingFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/filter_functions.h, строка 20 · prototype

```
void WebRtcIsac_WeightingFilter(const double * in,double * weiout,double * whiout,WeightFiltstr * wfdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006703"></a>

## webrtc::IsacFloat::Control

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/isac_float_type.h, строка 21 · function

```
int16_t webrtc::IsacFloat::Control(instance_type * inst,int32_t rate,int framesize)
```

Возвращает результат WebRtcIsac_Control с аргументами inst, rate, framesize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–25

```
24 Возвращает WebRtcIsac_Control(inst, rate, framesize)
```

<a id="sym-2006704"></a>

## webrtc::IsacFloat::ControlBwe

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/isac_float_type.h, строка 26 · function

```
int16_t webrtc::IsacFloat::ControlBwe(instance_type * inst,int32_t rate_bps,int frame_size_ms,int16_t enforce_frame_size)
```

Возвращает результат WebRtcIsac_ControlBwe с аргументами inst, rate_bps, frame_size_ms, enforce_frame_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–32

```
30 Возвращает WebRtcIsac_ControlBwe(inst, rate_bps, frame_size_ms, enforce_frame_size)
```

<a id="sym-2006705"></a>

## webrtc::IsacFloat::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/isac_float_type.h, строка 33 · function

```
int16_t webrtc::IsacFloat::Create(instance_type ** inst)
```

Возвращает результат WebRtcIsac_Create с аргументами inst. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–35

```
34 Возвращает WebRtcIsac_Create(inst)
```

<a id="sym-2006706"></a>

## webrtc::IsacFloat::DecodeInternal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/isac_float_type.h, строка 36 · function

```
int webrtc::IsacFloat::DecodeInternal(instance_type * inst,const uint8_t * encoded,size_t len,int16_t * decoded,int16_t * speech_type)
```

Возвращает результат WebRtcIsac_Decode с аргументами inst, encoded, len, decoded, speech_type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–42

```
41 Возвращает WebRtcIsac_Decode(inst, encoded, len, decoded, speech_type)
```

<a id="sym-2006707"></a>

## webrtc::IsacFloat::DecodePlc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/isac_float_type.h, строка 43 · function

```
size_t webrtc::IsacFloat::DecodePlc(instance_type * inst,int16_t * decoded,size_t num_lost_frames)
```

Возвращает результат WebRtcIsac_DecodePlc с аргументами inst, decoded, num_lost_frames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–47

```
46 Возвращает WebRtcIsac_DecodePlc(inst, decoded, num_lost_frames)
```

<a id="sym-2006708"></a>

## webrtc::IsacFloat::DecoderInit

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/isac_float_type.h, строка 49 · function

```
void webrtc::IsacFloat::DecoderInit(instance_type * inst)
```

Передаёт управление WebRtcIsac_DecoderInit с аргументами inst. Сам вызов записан как отдельная инструкция.

AST · строки 49–51

```
50 Вызывает WebRtcIsac_DecoderInit(inst)
```

<a id="sym-2006709"></a>

## webrtc::IsacFloat::Encode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/isac_float_type.h, строка 52 · function

```
int webrtc::IsacFloat::Encode(instance_type * inst,const int16_t * speech_in,uint8_t * encoded)
```

Возвращает результат WebRtcIsac_Encode с аргументами inst, speech_in, encoded. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–56

```
55 Возвращает WebRtcIsac_Encode(inst, speech_in, encoded)
```

<a id="sym-2006710"></a>

## webrtc::IsacFloat::EncoderInit

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/isac_float_type.h, строка 57 · function

```
int16_t webrtc::IsacFloat::EncoderInit(instance_type * inst,int16_t coding_mode)
```

Возвращает результат WebRtcIsac_EncoderInit с аргументами inst, coding_mode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–59

```
58 Возвращает WebRtcIsac_EncoderInit(inst, coding_mode)
```

<a id="sym-2006711"></a>

## webrtc::IsacFloat::EncSampRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/isac_float_type.h, строка 60 · function

```
uint16_t webrtc::IsacFloat::EncSampRate(instance_type * inst)
```

Возвращает результат WebRtcIsac_EncSampRate с аргументами inst. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–62

```
61 Возвращает WebRtcIsac_EncSampRate(inst)
```

<a id="sym-2006712"></a>

## webrtc::IsacFloat::Free

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/isac_float_type.h, строка 64 · function

```
int16_t webrtc::IsacFloat::Free(instance_type * inst)
```

Возвращает результат WebRtcIsac_Free с аргументами inst. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–66

```
65 Возвращает WebRtcIsac_Free(inst)
```

<a id="sym-2006713"></a>

## webrtc::IsacFloat::GetErrorCode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/isac_float_type.h, строка 67 · function

```
int16_t webrtc::IsacFloat::GetErrorCode(instance_type * inst)
```

Возвращает результат WebRtcIsac_GetErrorCode с аргументами inst. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–69

```
68 Возвращает WebRtcIsac_GetErrorCode(inst)
```

<a id="sym-2006714"></a>

## webrtc::IsacFloat::GetNewFrameLen

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/isac_float_type.h, строка 71 · function

```
int16_t webrtc::IsacFloat::GetNewFrameLen(instance_type * inst)
```

Возвращает результат WebRtcIsac_GetNewFrameLen с аргументами inst. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–73

```
72 Возвращает WebRtcIsac_GetNewFrameLen(inst)
```

<a id="sym-2006715"></a>

## webrtc::IsacFloat::SetDecSampRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/isac_float_type.h, строка 74 · function

```
int16_t webrtc::IsacFloat::SetDecSampRate(instance_type * inst,uint16_t sample_rate_hz)
```

Возвращает результат WebRtcIsac_SetDecSampRate с аргументами inst, sample_rate_hz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает WebRtcIsac_SetDecSampRate(inst, sample_rate_hz)
```

<a id="sym-2006716"></a>

## webrtc::IsacFloat::SetEncSampRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/isac_float_type.h, строка 78 · function

```
int16_t webrtc::IsacFloat::SetEncSampRate(instance_type * inst,uint16_t sample_rate_hz)
```

Возвращает результат WebRtcIsac_SetEncSampRate с аргументами inst, sample_rate_hz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает WebRtcIsac_SetEncSampRate(inst, sample_rate_hz)
```

<a id="sym-2006717"></a>

## webrtc::IsacFloat::SetEncSampRateInDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/isac_float_type.h, строка 82 · function

```
void webrtc::IsacFloat::SetEncSampRateInDecoder(instance_type * inst,uint16_t sample_rate_hz)
```

Передаёт управление WebRtcIsac_SetEncSampRateInDecoder с аргументами inst, sample_rate_hz. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает WebRtcIsac_SetEncSampRateInDecoder(inst, sample_rate_hz)
```

<a id="sym-2006718"></a>

## webrtc::IsacFloat::SetInitialBweBottleneck

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/isac_float_type.h, строка 86 · function

```
void webrtc::IsacFloat::SetInitialBweBottleneck(instance_type * inst,int bottleneck_bits_per_second)
```

Передаёт управление WebRtcIsac_SetInitialBweBottleneck с аргументами inst, bottleneck_bits_per_second. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает WebRtcIsac_SetInitialBweBottleneck(inst, bottleneck_bits_per_second)
```

<a id="sym-2006719"></a>

## webrtc::IsacFloat::SetMaxPayloadSize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/isac_float_type.h, строка 90 · function

```
int16_t webrtc::IsacFloat::SetMaxPayloadSize(instance_type * inst,int16_t max_payload_size_bytes)
```

Возвращает результат WebRtcIsac_SetMaxPayloadSize с аргументами inst, max_payload_size_bytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает WebRtcIsac_SetMaxPayloadSize(inst, max_payload_size_bytes)
```

<a id="sym-2006720"></a>

## webrtc::IsacFloat::SetMaxRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/isac_float_type.h, строка 94 · function

```
int16_t webrtc::IsacFloat::SetMaxRate(instance_type * inst,int32_t max_bit_rate)
```

Возвращает результат WebRtcIsac_SetMaxRate с аргументами inst, max_bit_rate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–96

```
95 Возвращает WebRtcIsac_SetMaxRate(inst, max_bit_rate)
```

<a id="sym-2006721"></a>

## WebRtcIsac_InitPitchFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/isac_vad.h, строка 18 · prototype

```
void WebRtcIsac_InitPitchFilter(PitchFiltstr * pitchfiltdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006722"></a>

## WebRtcIsac_InitPitchAnalysis

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/isac_vad.h, строка 19 · prototype

```
void WebRtcIsac_InitPitchAnalysis(PitchAnalysisStruct * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006723"></a>

## WebRtcIsac_InitPreFilterbank

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/isac_vad.h, строка 20 · prototype

```
void WebRtcIsac_InitPreFilterbank(PreFiltBankstr * prefiltdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006724"></a>

## WebRtcIsac_LevDurb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/isac_vad.h, строка 22 · prototype

```
double WebRtcIsac_LevDurb(double * a,double * k,double * r,size_t order)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006725"></a>

## WebRtcIsac_AllPassFilter2Float

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/isac_vad.h, строка 33 · prototype

```
void WebRtcIsac_AllPassFilter2Float(float * InOut,const float * APSectionFactors,int lengthInOut,int NumberOfSections,float * FilterState)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006726"></a>

## WebRtcIsac_SplitAndFilterFloat

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/isac_vad.h, строка 38 · prototype

```
void WebRtcIsac_SplitAndFilterFloat(float * in,float * LP,float * HP,double * LP_la,double * HP_la,PreFiltBankstr * prefiltdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006727"></a>

## WebRtcIsac_GetLpcCoefLb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/lpc_analysis.h, строка 24 · prototype

```
void WebRtcIsac_GetLpcCoefLb(double * inLo,double * inHi,MaskFiltstr * maskdata,double signal_noise_ratio,const int16_t * pitchGains_Q12,double * lo_coeff,double * hi_coeff)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006728"></a>

## WebRtcIsac_GetLpcGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/lpc_analysis.h, строка 32 · prototype

```
void WebRtcIsac_GetLpcGain(double signal_noise_ratio,const double * filtCoeffVecs,int numVecs,double * gain,double corrLo[][UB_LPC_ORDER+1],const double * varscale)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006729"></a>

## WebRtcIsac_GetLpcCoefUb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/lpc_analysis.h, строка 39 · prototype

```
void WebRtcIsac_GetLpcCoefUb(double * inSignal,MaskFiltstr * maskdata,double * lpCoeff,double corr[][UB_LPC_ORDER+1],double * varscale,int16_t bandwidth)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006730"></a>

## WebRtcIsac_lrint

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/os_specific_inline.h, строка 21 · function

```
long int WebRtcIsac_lrint(double x_dbl)
```

AST с фрагментами · строки 21–31

```
22 Объявляет — long int x_int;
24 Фрагмент с неоднозначным синтаксисом — __asm
25 Фрагмент с неоднозначным синтаксисом — fld x_dbl fistp x_int
28 Операция — ;
30 Возвращает x_int
```

<a id="sym-2006731"></a>

## WebRtcIsac_lrint

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/os_specific_inline.h, строка 34 · function

```
long int WebRtcIsac_lrint(double x_dbl)
```

AST · строки 34–38

```
35 Объявляет — long int x_int;
36 Записывает в x_int значение (long int)floor(x_dbl + 0.499999999999)
37 Возвращает x_int
```

<a id="sym-2006732"></a>

## WebRtcIsac_PitchAnalysis

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/pitch_estimator.h, строка 25 · prototype

```
void WebRtcIsac_PitchAnalysis(const double * in,double * out,PitchAnalysisStruct * State,double * lags,double * gains)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006733"></a>

## WebRtcIsac_PitchfilterPre

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/pitch_filter.h, строка 16 · prototype

```
void WebRtcIsac_PitchfilterPre(double * indat,double * outdat,PitchFiltstr * pfp,double * lags,double * gains)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006734"></a>

## WebRtcIsac_PitchfilterPost

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/pitch_filter.h, строка 22 · prototype

```
void WebRtcIsac_PitchfilterPost(double * indat,double * outdat,PitchFiltstr * pfp,double * lags,double * gains)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006735"></a>

## WebRtcIsac_PitchfilterPre_la

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/pitch_filter.h, строка 28 · prototype

```
void WebRtcIsac_PitchfilterPre_la(double * indat,double * outdat,PitchFiltstr * pfp,double * lags,double * gains)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006736"></a>

## WebRtcIsac_PitchfilterPre_gains

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/source/pitch_filter.h, строка 34 · prototype

```
void WebRtcIsac_PitchfilterPre_gains(double * indat,double * outdat,double out_dG[][PITCH_FRAME_LEN+QLOOKAHEAD],PitchFiltstr * pfp,double * lags,double * gains)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006737"></a>

## get_arrival_time

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/util/utility.h, строка 82 · prototype

```
void get_arrival_time(int current_framesamples,size_t packet_size,int bottleneck,BottleNeckModel * BN_data,short senderSampFreqHz,short receiverSampFreqHz)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006738"></a>

## readframe

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/util/utility.h, строка 90 · prototype

```
int readframe(short * data,FILE * inp,int length)
```

Комментарий исходника

```
function for reading audio data from PCM file
```

<a id="sym-2006739"></a>

## readSwitch

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/util/utility.h, строка 92 · prototype

```
short readSwitch(int argc,char * argv[],char * strID)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006740"></a>

## readParamDouble

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/util/utility.h, строка 94 · prototype

```
double readParamDouble(int argc,char * argv[],char * strID,double defaultVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006741"></a>

## readParamInt

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/util/utility.h, строка 96 · prototype

```
int readParamInt(int argc,char * argv[],char * strID,int defaultVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006742"></a>

## readParamString

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/isac/main/util/utility.h, строка 98 · prototype

```
int readParamString(int argc,char * argv[],char * strID,char * stringParam,int maxSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006743"></a>

## webrtc::LegacyEncodedAudioFrame::LegacyEncodedAudioFrame

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/legacy_encoded_audio_frame.h, строка 28 · prototype

```
webrtc::LegacyEncodedAudioFrame::LegacyEncodedAudioFrame(AudioDecoder * decoder,rtc::Buffer && payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006744"></a>

## webrtc::LegacyEncodedAudioFrame::SplitBySamples

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/legacy_encoded_audio_frame.h, строка 31 · prototype

```
std::vector<AudioDecoder::ParseResult> webrtc::LegacyEncodedAudioFrame::SplitBySamples(AudioDecoder * decoder,rtc::Buffer && payload,uint32_t timestamp,size_t bytes_per_ms,uint32_t timestamps_per_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006745"></a>

## webrtc::LegacyEncodedAudioFrame::Duration

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/legacy_encoded_audio_frame.h, строка 38 · prototype

```
size_t webrtc::LegacyEncodedAudioFrame::Duration() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006746"></a>

## webrtc::LegacyEncodedAudioFrame::Decode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/legacy_encoded_audio_frame.h, строка 40 · prototype

```
absl::optional<DecodeResult> webrtc::LegacyEncodedAudioFrame::Decode(rtc::ArrayView<int16_t> decoded) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006747"></a>

## webrtc::LegacyEncodedAudioFrame::payload

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/legacy_encoded_audio_frame.h, строка 44 · function

```
const rtc::Buffer & webrtc::LegacyEncodedAudioFrame::payload() const
```

Границы Ctags · строки 44–44

```
44 Возвращает payload_
```

<a id="sym-2006748"></a>

## webrtc::GetFormatParameter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_coder_opus_common.h, строка 26 · prototype

```
absl::optional<std::string> webrtc::GetFormatParameter(const SdpAudioFormat & format,absl::string_view param)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006749"></a>

## webrtc::GetFormatParameter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_coder_opus_common.h, строка 30 · function

```
absl::optional<T> webrtc::GetFormatParameter(const SdpAudioFormat & format,absl::string_view param)
```

AST · строки 30–33

```
32 Возвращает rtc::StringToNumber<T>(GetFormatParameter(format, param).value_or(""))
```

<a id="sym-2006750"></a>

## webrtc::GetFormatParameter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_coder_opus_common.h, строка 36 · prototype

```
absl::optional<std::vector<unsigned char>> webrtc::GetFormatParameter(const SdpAudioFormat & format,absl::string_view param)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006751"></a>

## webrtc::OpusFrame::OpusFrame

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_coder_opus_common.h, строка 42 · function

```
webrtc::OpusFrame::OpusFrame(AudioDecoder * decoder,rtc::Buffer && payload,bool is_primary_payload)
```

AST · строки 42–47

```
45 Инициализирует — : decoder_(decoder), payload_(std::move(payload)), is_primary_payload_(is_primary_payload)
47 Пустое тело функции.
```

<a id="sym-2006752"></a>

## webrtc::OpusFrame::Duration

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_coder_opus_common.h, строка 49 · function

```
size_t webrtc::OpusFrame::Duration() const
```

AST · строки 49–57

```
50 Объявляет — int ret;
51 Если (is_primary_payload_)
52   Записывает в ret значение decoder_->PacketDuration(payload_.data(), payload_.size())
53 Иначе
54   Записывает в ret значение decoder_->PacketDurationRedundant(payload_.data(), payload_.size())
56 Возвращает (ret < 0) ? 0 : static_cast<size_t>(ret)
```

<a id="sym-2006753"></a>

## webrtc::OpusFrame::IsDtxPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_coder_opus_common.h, строка 59 · function

```
bool webrtc::OpusFrame::IsDtxPacket() const
```

AST · строки 59–59

```
59 Возвращает payload_.size() <= 2
```

<a id="sym-2006754"></a>

## webrtc::OpusFrame::Decode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_coder_opus_common.h, строка 61 · function

```
absl::optional<DecodeResult> webrtc::OpusFrame::Decode(rtc::ArrayView<int16_t> decoded) const
```

AST · строки 61–79

```
63 Объявляет — AudioDecoder::SpeechType speech_type = AudioDecoder::kSpeech;
64 Объявляет — int ret;
65 Если (is_primary_payload_)
66   Записывает в ret значение decoder_->Decode( payload_.data(), payload_.size(), decoder_->SampleRateHz(), decoded.size() * sizeof(int16_t), decoded.data(), &speech_type)
69 Иначе
70   Записывает в ret значение decoder_->DecodeRedundant( payload_.data(), payload_.size(), decoder_->SampleRateHz(), decoded.size() * sizeof(int16_t), decoded.data(), &speech_type)
75 Если (ret < 0)
76   Возвращает absl::nullopt
78 Возвращает DecodeResult{static_cast<size_t>(ret), speech_type}
```

<a id="sym-2006755"></a>

## webrtc::AudioDecoderMultiChannelOpusImpl::MakeAudioDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_decoder_multi_channel_opus_impl.h, строка 29 · prototype

```
std::unique_ptr<AudioDecoderMultiChannelOpusImpl> webrtc::AudioDecoderMultiChannelOpusImpl::MakeAudioDecoder(AudioDecoderMultiChannelOpusConfig config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006756"></a>

## webrtc::AudioDecoderMultiChannelOpusImpl::AudioDecoderMultiChannelOpusImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_decoder_multi_channel_opus_impl.h, строка 34 · prototype

```
webrtc::AudioDecoderMultiChannelOpusImpl::AudioDecoderMultiChannelOpusImpl(const AudioDecoderMultiChannelOpusImpl &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006757"></a>

## webrtc::AudioDecoderMultiChannelOpusImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_decoder_multi_channel_opus_impl.h, строка 36 · prototype

```
AudioDecoderMultiChannelOpusImpl & webrtc::AudioDecoderMultiChannelOpusImpl::operator =(const AudioDecoderMultiChannelOpusImpl &)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006758"></a>

## webrtc::AudioDecoderMultiChannelOpusImpl::ParsePayload

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_decoder_multi_channel_opus_impl.h, строка 39 · prototype

```
std::vector<ParseResult> webrtc::AudioDecoderMultiChannelOpusImpl::ParsePayload(rtc::Buffer && payload,uint32_t timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006759"></a>

## webrtc::AudioDecoderMultiChannelOpusImpl::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_decoder_multi_channel_opus_impl.h, строка 41 · prototype

```
void webrtc::AudioDecoderMultiChannelOpusImpl::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006760"></a>

## webrtc::AudioDecoderMultiChannelOpusImpl::PacketDuration

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_decoder_multi_channel_opus_impl.h, строка 42 · prototype

```
int webrtc::AudioDecoderMultiChannelOpusImpl::PacketDuration(const uint8_t * encoded,size_t encoded_len) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006761"></a>

## webrtc::AudioDecoderMultiChannelOpusImpl::PacketDurationRedundant

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_decoder_multi_channel_opus_impl.h, строка 43 · prototype

```
int webrtc::AudioDecoderMultiChannelOpusImpl::PacketDurationRedundant(const uint8_t * encoded,size_t encoded_len) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006762"></a>

## webrtc::AudioDecoderMultiChannelOpusImpl::PacketHasFec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_decoder_multi_channel_opus_impl.h, строка 45 · prototype

```
bool webrtc::AudioDecoderMultiChannelOpusImpl::PacketHasFec(const uint8_t * encoded,size_t encoded_len) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006763"></a>

## webrtc::AudioDecoderMultiChannelOpusImpl::SampleRateHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_decoder_multi_channel_opus_impl.h, строка 46 · prototype

```
int webrtc::AudioDecoderMultiChannelOpusImpl::SampleRateHz() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006764"></a>

## webrtc::AudioDecoderMultiChannelOpusImpl::Channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_decoder_multi_channel_opus_impl.h, строка 47 · prototype

```
size_t webrtc::AudioDecoderMultiChannelOpusImpl::Channels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006765"></a>

## webrtc::AudioDecoderMultiChannelOpusImpl::SdpToConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_decoder_multi_channel_opus_impl.h, строка 49 · prototype

```
absl::optional<AudioDecoderMultiChannelOpusConfig> webrtc::AudioDecoderMultiChannelOpusImpl::SdpToConfig(const SdpAudioFormat & format)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006766"></a>

## webrtc::AudioDecoderMultiChannelOpusImpl::DecodeInternal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_decoder_multi_channel_opus_impl.h, строка 53 · prototype

```
int webrtc::AudioDecoderMultiChannelOpusImpl::DecodeInternal(const uint8_t * encoded,size_t encoded_len,int sample_rate_hz,int16_t * decoded,SpeechType * speech_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006767"></a>

## webrtc::AudioDecoderMultiChannelOpusImpl::DecodeRedundantInternal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_decoder_multi_channel_opus_impl.h, строка 58 · prototype

```
int webrtc::AudioDecoderMultiChannelOpusImpl::DecodeRedundantInternal(const uint8_t * encoded,size_t encoded_len,int sample_rate_hz,int16_t * decoded,SpeechType * speech_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006768"></a>

## webrtc::AudioDecoderMultiChannelOpusImpl::AudioDecoderMultiChannelOpusImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_decoder_multi_channel_opus_impl.h, строка 65 · prototype

```
webrtc::AudioDecoderMultiChannelOpusImpl::AudioDecoderMultiChannelOpusImpl(OpusDecInst * dec_state,AudioDecoderMultiChannelOpusConfig config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006769"></a>

## webrtc::AudioDecoderOpusImpl::AudioDecoderOpusImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_decoder_opus.h, строка 27 · prototype

```
webrtc::AudioDecoderOpusImpl::AudioDecoderOpusImpl(size_t num_channels,int sample_rate_hz=48000)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006770"></a>

## webrtc::AudioDecoderOpusImpl::AudioDecoderOpusImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_decoder_opus.h, строка 31 · prototype

```
webrtc::AudioDecoderOpusImpl::AudioDecoderOpusImpl(const AudioDecoderOpusImpl &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006771"></a>

## webrtc::AudioDecoderOpusImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_decoder_opus.h, строка 32 · prototype

```
AudioDecoderOpusImpl & webrtc::AudioDecoderOpusImpl::operator =(const AudioDecoderOpusImpl &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006772"></a>

## webrtc::AudioDecoderOpusImpl::ParsePayload

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_decoder_opus.h, строка 34 · prototype

```
std::vector<ParseResult> webrtc::AudioDecoderOpusImpl::ParsePayload(rtc::Buffer && payload,uint32_t timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006773"></a>

## webrtc::AudioDecoderOpusImpl::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_decoder_opus.h, строка 36 · prototype

```
void webrtc::AudioDecoderOpusImpl::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006774"></a>

## webrtc::AudioDecoderOpusImpl::PacketDuration

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_decoder_opus.h, строка 37 · prototype

```
int webrtc::AudioDecoderOpusImpl::PacketDuration(const uint8_t * encoded,size_t encoded_len) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006775"></a>

## webrtc::AudioDecoderOpusImpl::PacketDurationRedundant

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_decoder_opus.h, строка 38 · prototype

```
int webrtc::AudioDecoderOpusImpl::PacketDurationRedundant(const uint8_t * encoded,size_t encoded_len) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006776"></a>

## webrtc::AudioDecoderOpusImpl::PacketHasFec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_decoder_opus.h, строка 40 · prototype

```
bool webrtc::AudioDecoderOpusImpl::PacketHasFec(const uint8_t * encoded,size_t encoded_len) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006777"></a>

## webrtc::AudioDecoderOpusImpl::SampleRateHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_decoder_opus.h, строка 41 · prototype

```
int webrtc::AudioDecoderOpusImpl::SampleRateHz() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006778"></a>

## webrtc::AudioDecoderOpusImpl::Channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_decoder_opus.h, строка 42 · prototype

```
size_t webrtc::AudioDecoderOpusImpl::Channels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006779"></a>

## webrtc::AudioDecoderOpusImpl::DecodeInternal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_decoder_opus.h, строка 45 · prototype

```
int webrtc::AudioDecoderOpusImpl::DecodeInternal(const uint8_t * encoded,size_t encoded_len,int sample_rate_hz,int16_t * decoded,SpeechType * speech_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006780"></a>

## webrtc::AudioDecoderOpusImpl::DecodeRedundantInternal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_decoder_opus.h, строка 50 · prototype

```
int webrtc::AudioDecoderOpusImpl::DecodeRedundantInternal(const uint8_t * encoded,size_t encoded_len,int sample_rate_hz,int16_t * decoded,SpeechType * speech_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006781"></a>

## webrtc::AudioEncoderMultiChannelOpusImpl::AudioEncoderMultiChannelOpusImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_multi_channel_opus_impl.h, строка 31 · prototype

```
webrtc::AudioEncoderMultiChannelOpusImpl::AudioEncoderMultiChannelOpusImpl(const AudioEncoderMultiChannelOpusConfig & config,int payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006782"></a>

## webrtc::AudioEncoderMultiChannelOpusImpl::AudioEncoderMultiChannelOpusImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_multi_channel_opus_impl.h, строка 36 · prototype

```
webrtc::AudioEncoderMultiChannelOpusImpl::AudioEncoderMultiChannelOpusImpl(const AudioEncoderMultiChannelOpusImpl &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006783"></a>

## webrtc::AudioEncoderMultiChannelOpusImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_multi_channel_opus_impl.h, строка 38 · prototype

```
AudioEncoderMultiChannelOpusImpl & webrtc::AudioEncoderMultiChannelOpusImpl::operator =(const AudioEncoderMultiChannelOpusImpl &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006784"></a>

## webrtc::AudioEncoderMultiChannelOpusImpl::GetPayloadName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_multi_channel_opus_impl.h, строка 42 · function

```
const char * webrtc::AudioEncoderMultiChannelOpusImpl::GetPayloadName()
```

AST · строки 42–42

```
42 Возвращает "multiopus"
```

<a id="sym-2006785"></a>

## webrtc::AudioEncoderMultiChannelOpusImpl::QueryAudioEncoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_multi_channel_opus_impl.h, строка 43 · prototype

```
absl::optional<AudioCodecInfo> webrtc::AudioEncoderMultiChannelOpusImpl::QueryAudioEncoder(const SdpAudioFormat & format)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006786"></a>

## webrtc::AudioEncoderMultiChannelOpusImpl::SampleRateHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_multi_channel_opus_impl.h, строка 46 · prototype

```
int webrtc::AudioEncoderMultiChannelOpusImpl::SampleRateHz() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006787"></a>

## webrtc::AudioEncoderMultiChannelOpusImpl::NumChannels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_multi_channel_opus_impl.h, строка 47 · prototype

```
size_t webrtc::AudioEncoderMultiChannelOpusImpl::NumChannels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006788"></a>

## webrtc::AudioEncoderMultiChannelOpusImpl::Num10MsFramesInNextPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_multi_channel_opus_impl.h, строка 48 · prototype

```
size_t webrtc::AudioEncoderMultiChannelOpusImpl::Num10MsFramesInNextPacket() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006789"></a>

## webrtc::AudioEncoderMultiChannelOpusImpl::Max10MsFramesInAPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_multi_channel_opus_impl.h, строка 49 · prototype

```
size_t webrtc::AudioEncoderMultiChannelOpusImpl::Max10MsFramesInAPacket() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006790"></a>

## webrtc::AudioEncoderMultiChannelOpusImpl::GetTargetBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_multi_channel_opus_impl.h, строка 50 · prototype

```
int webrtc::AudioEncoderMultiChannelOpusImpl::GetTargetBitrate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006791"></a>

## webrtc::AudioEncoderMultiChannelOpusImpl::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_multi_channel_opus_impl.h, строка 52 · prototype

```
void webrtc::AudioEncoderMultiChannelOpusImpl::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006792"></a>

## webrtc::AudioEncoderMultiChannelOpusImpl::GetFrameLengthRange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_multi_channel_opus_impl.h, строка 53 · prototype

```
absl::optional<std::pair<TimeDelta,TimeDelta>> webrtc::AudioEncoderMultiChannelOpusImpl::GetFrameLengthRange() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006793"></a>

## webrtc::AudioEncoderMultiChannelOpusImpl::EncodeImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_multi_channel_opus_impl.h, строка 57 · prototype

```
EncodedInfo webrtc::AudioEncoderMultiChannelOpusImpl::EncodeImpl(uint32_t rtp_timestamp,rtc::ArrayView<const int16_t> audio,rtc::Buffer * encoded)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006794"></a>

## webrtc::AudioEncoderMultiChannelOpusImpl::SdpToConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_multi_channel_opus_impl.h, строка 62 · prototype

```
absl::optional<AudioEncoderMultiChannelOpusConfig> webrtc::AudioEncoderMultiChannelOpusImpl::SdpToConfig(const SdpAudioFormat & format)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006795"></a>

## webrtc::AudioEncoderMultiChannelOpusImpl::QueryAudioEncoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_multi_channel_opus_impl.h, строка 64 · prototype

```
AudioCodecInfo webrtc::AudioEncoderMultiChannelOpusImpl::QueryAudioEncoder(const AudioEncoderMultiChannelOpusConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006796"></a>

## webrtc::AudioEncoderMultiChannelOpusImpl::MakeAudioEncoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_multi_channel_opus_impl.h, строка 66 · prototype

```
std::unique_ptr<AudioEncoder> webrtc::AudioEncoderMultiChannelOpusImpl::MakeAudioEncoder(const AudioEncoderMultiChannelOpusConfig &,int payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006797"></a>

## webrtc::AudioEncoderMultiChannelOpusImpl::Num10msFramesPerPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_multi_channel_opus_impl.h, строка 70 · prototype

```
size_t webrtc::AudioEncoderMultiChannelOpusImpl::Num10msFramesPerPacket() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006798"></a>

## webrtc::AudioEncoderMultiChannelOpusImpl::SamplesPer10msFrame

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_multi_channel_opus_impl.h, строка 71 · prototype

```
size_t webrtc::AudioEncoderMultiChannelOpusImpl::SamplesPer10msFrame() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006799"></a>

## webrtc::AudioEncoderMultiChannelOpusImpl::SufficientOutputBufferSize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_multi_channel_opus_impl.h, строка 72 · prototype

```
size_t webrtc::AudioEncoderMultiChannelOpusImpl::SufficientOutputBufferSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006800"></a>

## webrtc::AudioEncoderMultiChannelOpusImpl::RecreateEncoderInstance

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_multi_channel_opus_impl.h, строка 73 · prototype

```
bool webrtc::AudioEncoderMultiChannelOpusImpl::RecreateEncoderInstance(const AudioEncoderMultiChannelOpusConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006801"></a>

## webrtc::AudioEncoderMultiChannelOpusImpl::SetFrameLength

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_multi_channel_opus_impl.h, строка 75 · prototype

```
void webrtc::AudioEncoderMultiChannelOpusImpl::SetFrameLength(int frame_length_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006802"></a>

## webrtc::AudioEncoderMultiChannelOpusImpl::SetNumChannelsToEncode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_multi_channel_opus_impl.h, строка 76 · prototype

```
void webrtc::AudioEncoderMultiChannelOpusImpl::SetNumChannelsToEncode(size_t num_channels_to_encode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006803"></a>

## webrtc::AudioEncoderMultiChannelOpusImpl::SetProjectedPacketLossRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_multi_channel_opus_impl.h, строка 77 · prototype

```
void webrtc::AudioEncoderMultiChannelOpusImpl::SetProjectedPacketLossRate(float fraction)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006804"></a>

## webrtc::AudioEncoderOpusImpl::GetNewComplexity

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 38 · prototype

```
absl::optional<int> webrtc::AudioEncoderOpusImpl::GetNewComplexity(const AudioEncoderOpusConfig & config)
```

Комментарий исходника

```
Returns empty if the current bitrate falls within the hysteresis window,
defined by complexity_threshold_bps +/- complexity_threshold_window_bps.
Otherwise, returns the current complexity depending on whether the
current bitrate is above or below complexity_threshold_bps.
```

<a id="sym-2006805"></a>

## webrtc::AudioEncoderOpusImpl::GetNewBandwidth

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 44 · prototype

```
absl::optional<int> webrtc::AudioEncoderOpusImpl::GetNewBandwidth(const AudioEncoderOpusConfig & config,OpusEncInst * inst)
```

Комментарий исходника

```
Returns OPUS_AUTO if the the current bitrate is above wideband threshold.
Returns empty if it is below, but bandwidth coincides with the desired one.
Otherwise returns the desired bandwidth.
```

<a id="sym-2006806"></a>

## webrtc::AudioEncoderOpusImpl::AudioEncoderOpusImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 52 · prototype

```
webrtc::AudioEncoderOpusImpl::AudioEncoderOpusImpl(const AudioEncoderOpusConfig & config,int payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006807"></a>

## webrtc::AudioEncoderOpusImpl::AudioEncoderOpusImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 55 · prototype

```
webrtc::AudioEncoderOpusImpl::AudioEncoderOpusImpl(const AudioEncoderOpusConfig & config,int payload_type,const AudioNetworkAdaptorCreator & audio_network_adaptor_creator,std::unique_ptr<SmoothingFilter> bitrate_smoother)
```

Комментарий исходника

```
Dependency injection for testing.
```

<a id="sym-2006808"></a>

## webrtc::AudioEncoderOpusImpl::AudioEncoderOpusImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 61 · prototype

```
webrtc::AudioEncoderOpusImpl::AudioEncoderOpusImpl(int payload_type,const SdpAudioFormat & format)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006809"></a>

## webrtc::AudioEncoderOpusImpl::AudioEncoderOpusImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 64 · prototype

```
webrtc::AudioEncoderOpusImpl::AudioEncoderOpusImpl(const AudioEncoderOpusImpl &)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006810"></a>

## webrtc::AudioEncoderOpusImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 65 · prototype

```
AudioEncoderOpusImpl & webrtc::AudioEncoderOpusImpl::operator =(const AudioEncoderOpusImpl &)
```

Явное объявление · строки 65–65

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006811"></a>

## webrtc::AudioEncoderOpusImpl::SampleRateHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 67 · prototype

```
int webrtc::AudioEncoderOpusImpl::SampleRateHz() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006812"></a>

## webrtc::AudioEncoderOpusImpl::NumChannels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 68 · prototype

```
size_t webrtc::AudioEncoderOpusImpl::NumChannels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006813"></a>

## webrtc::AudioEncoderOpusImpl::RtpTimestampRateHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 69 · prototype

```
int webrtc::AudioEncoderOpusImpl::RtpTimestampRateHz() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006814"></a>

## webrtc::AudioEncoderOpusImpl::Num10MsFramesInNextPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 70 · prototype

```
size_t webrtc::AudioEncoderOpusImpl::Num10MsFramesInNextPacket() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006815"></a>

## webrtc::AudioEncoderOpusImpl::Max10MsFramesInAPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 71 · prototype

```
size_t webrtc::AudioEncoderOpusImpl::Max10MsFramesInAPacket() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006816"></a>

## webrtc::AudioEncoderOpusImpl::GetTargetBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 72 · prototype

```
int webrtc::AudioEncoderOpusImpl::GetTargetBitrate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006817"></a>

## webrtc::AudioEncoderOpusImpl::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 74 · prototype

```
void webrtc::AudioEncoderOpusImpl::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006818"></a>

## webrtc::AudioEncoderOpusImpl::SetFec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 75 · prototype

```
bool webrtc::AudioEncoderOpusImpl::SetFec(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006819"></a>

## webrtc::AudioEncoderOpusImpl::SetDtx

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 80 · prototype

```
bool webrtc::AudioEncoderOpusImpl::SetDtx(bool enable)
```

Комментарий исходника

```
Set Opus DTX. Once enabled, Opus stops transmission, when it detects
voice being inactive. During that, it still sends 2 packets (one for
content, one for signaling) about every 400 ms.
```

<a id="sym-2006820"></a>

## webrtc::AudioEncoderOpusImpl::GetDtx

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 81 · prototype

```
bool webrtc::AudioEncoderOpusImpl::GetDtx() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006821"></a>

## webrtc::AudioEncoderOpusImpl::SetApplication

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 83 · prototype

```
bool webrtc::AudioEncoderOpusImpl::SetApplication(Application application)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006822"></a>

## webrtc::AudioEncoderOpusImpl::SetMaxPlaybackRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 84 · prototype

```
void webrtc::AudioEncoderOpusImpl::SetMaxPlaybackRate(int frequency_hz)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006823"></a>

## webrtc::AudioEncoderOpusImpl::EnableAudioNetworkAdaptor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 85 · prototype

```
bool webrtc::AudioEncoderOpusImpl::EnableAudioNetworkAdaptor(const std::string & config_string,RtcEventLog * event_log)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006824"></a>

## webrtc::AudioEncoderOpusImpl::DisableAudioNetworkAdaptor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 87 · prototype

```
void webrtc::AudioEncoderOpusImpl::DisableAudioNetworkAdaptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006825"></a>

## webrtc::AudioEncoderOpusImpl::OnReceivedUplinkPacketLossFraction

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 88 · prototype

```
void webrtc::AudioEncoderOpusImpl::OnReceivedUplinkPacketLossFraction(float uplink_packet_loss_fraction)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006826"></a>

## webrtc::AudioEncoderOpusImpl::OnReceivedTargetAudioBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 90 · prototype

```
void webrtc::AudioEncoderOpusImpl::OnReceivedTargetAudioBitrate(int target_audio_bitrate_bps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006827"></a>

## webrtc::AudioEncoderOpusImpl::OnReceivedUplinkBandwidth

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 91 · prototype

```
void webrtc::AudioEncoderOpusImpl::OnReceivedUplinkBandwidth(int target_audio_bitrate_bps,absl::optional<int64_t> bwe_period_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006828"></a>

## webrtc::AudioEncoderOpusImpl::OnReceivedUplinkAllocation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 94 · prototype

```
void webrtc::AudioEncoderOpusImpl::OnReceivedUplinkAllocation(BitrateAllocationUpdate update)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006829"></a>

## webrtc::AudioEncoderOpusImpl::OnReceivedRtt

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 95 · prototype

```
void webrtc::AudioEncoderOpusImpl::OnReceivedRtt(int rtt_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006830"></a>

## webrtc::AudioEncoderOpusImpl::OnReceivedOverhead

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 96 · prototype

```
void webrtc::AudioEncoderOpusImpl::OnReceivedOverhead(size_t overhead_bytes_per_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006831"></a>

## webrtc::AudioEncoderOpusImpl::SetReceiverFrameLengthRange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 97 · prototype

```
void webrtc::AudioEncoderOpusImpl::SetReceiverFrameLengthRange(int min_frame_length_ms,int max_frame_length_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006832"></a>

## webrtc::AudioEncoderOpusImpl::GetANAStats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 99 · prototype

```
ANAStats webrtc::AudioEncoderOpusImpl::GetANAStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006833"></a>

## webrtc::AudioEncoderOpusImpl::GetFrameLengthRange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 100 · prototype

```
absl::optional<std::pair<TimeDelta,TimeDelta>> webrtc::AudioEncoderOpusImpl::GetFrameLengthRange() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006834"></a>

## webrtc::AudioEncoderOpusImpl::supported_frame_lengths_ms

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 102 · function

```
rtc::ArrayView<const int> webrtc::AudioEncoderOpusImpl::supported_frame_lengths_ms() const
```

AST · строки 102–104

```
103 Возвращает config_.supported_frame_lengths_ms
```

<a id="sym-2006835"></a>

## webrtc::AudioEncoderOpusImpl::packet_loss_rate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 107 · function

```
float webrtc::AudioEncoderOpusImpl::packet_loss_rate() const
```

AST · строки 107–107

```
107 Возвращает packet_loss_rate_
```

<a id="sym-2006836"></a>

## webrtc::AudioEncoderOpusImpl::application

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 108 · function

```
AudioEncoderOpusConfig::ApplicationMode webrtc::AudioEncoderOpusImpl::application() const
```

AST · строки 108–110

```
109 Возвращает config_.application
```

<a id="sym-2006837"></a>

## webrtc::AudioEncoderOpusImpl::fec_enabled

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 111 · function

```
bool webrtc::AudioEncoderOpusImpl::fec_enabled() const
```

AST · строки 111–111

```
111 Возвращает config_.fec_enabled
```

<a id="sym-2006838"></a>

## webrtc::AudioEncoderOpusImpl::num_channels_to_encode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 112 · function

```
size_t webrtc::AudioEncoderOpusImpl::num_channels_to_encode() const
```

AST · строки 112–112

```
112 Возвращает num_channels_to_encode_
```

<a id="sym-2006839"></a>

## webrtc::AudioEncoderOpusImpl::next_frame_length_ms

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 113 · function

```
int webrtc::AudioEncoderOpusImpl::next_frame_length_ms() const
```

AST · строки 113–113

```
113 Возвращает next_frame_length_ms_
```

<a id="sym-2006840"></a>

## webrtc::AudioEncoderOpusImpl::EncodeImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 116 · prototype

```
EncodedInfo webrtc::AudioEncoderOpusImpl::EncodeImpl(uint32_t rtp_timestamp,rtc::ArrayView<const int16_t> audio,rtc::Buffer * encoded)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006841"></a>

## webrtc::AudioEncoderOpusImpl::SdpToConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 123 · prototype

```
absl::optional<AudioEncoderOpusConfig> webrtc::AudioEncoderOpusImpl::SdpToConfig(const SdpAudioFormat & format)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006842"></a>

## webrtc::AudioEncoderOpusImpl::AppendSupportedEncoders

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 125 · prototype

```
void webrtc::AudioEncoderOpusImpl::AppendSupportedEncoders(std::vector<AudioCodecSpec> * specs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006843"></a>

## webrtc::AudioEncoderOpusImpl::QueryAudioEncoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 126 · prototype

```
AudioCodecInfo webrtc::AudioEncoderOpusImpl::QueryAudioEncoder(const AudioEncoderOpusConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006844"></a>

## webrtc::AudioEncoderOpusImpl::MakeAudioEncoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 127 · prototype

```
std::unique_ptr<AudioEncoder> webrtc::AudioEncoderOpusImpl::MakeAudioEncoder(const AudioEncoderOpusConfig &,int payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006845"></a>

## webrtc::AudioEncoderOpusImpl::Num10msFramesPerPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 131 · prototype

```
size_t webrtc::AudioEncoderOpusImpl::Num10msFramesPerPacket() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006846"></a>

## webrtc::AudioEncoderOpusImpl::SamplesPer10msFrame

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 132 · prototype

```
size_t webrtc::AudioEncoderOpusImpl::SamplesPer10msFrame() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006847"></a>

## webrtc::AudioEncoderOpusImpl::SufficientOutputBufferSize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 133 · prototype

```
size_t webrtc::AudioEncoderOpusImpl::SufficientOutputBufferSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006848"></a>

## webrtc::AudioEncoderOpusImpl::RecreateEncoderInstance

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 134 · prototype

```
bool webrtc::AudioEncoderOpusImpl::RecreateEncoderInstance(const AudioEncoderOpusConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006849"></a>

## webrtc::AudioEncoderOpusImpl::SetFrameLength

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 135 · prototype

```
void webrtc::AudioEncoderOpusImpl::SetFrameLength(int frame_length_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006850"></a>

## webrtc::AudioEncoderOpusImpl::SetNumChannelsToEncode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 136 · prototype

```
void webrtc::AudioEncoderOpusImpl::SetNumChannelsToEncode(size_t num_channels_to_encode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006851"></a>

## webrtc::AudioEncoderOpusImpl::SetProjectedPacketLossRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 137 · prototype

```
void webrtc::AudioEncoderOpusImpl::SetProjectedPacketLossRate(float fraction)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006852"></a>

## webrtc::AudioEncoderOpusImpl::OnReceivedUplinkBandwidth

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 139 · prototype

```
void webrtc::AudioEncoderOpusImpl::OnReceivedUplinkBandwidth(int target_audio_bitrate_bps,absl::optional<int64_t> bwe_period_ms,absl::optional<int64_t> link_capacity_allocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006853"></a>

## webrtc::AudioEncoderOpusImpl::SetTargetBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 146 · prototype

```
void webrtc::AudioEncoderOpusImpl::SetTargetBitrate(int target_bps)
```

Комментарий исходника

```
TODO(minyue): remove "override" when we can deprecate
`AudioEncoder::SetTargetBitrate`.
```

<a id="sym-2006854"></a>

## webrtc::AudioEncoderOpusImpl::ApplyAudioNetworkAdaptor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 148 · prototype

```
void webrtc::AudioEncoderOpusImpl::ApplyAudioNetworkAdaptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006855"></a>

## webrtc::AudioEncoderOpusImpl::DefaultAudioNetworkAdaptorCreator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 149 · prototype

```
std::unique_ptr<AudioNetworkAdaptor> webrtc::AudioEncoderOpusImpl::DefaultAudioNetworkAdaptorCreator(absl::string_view config_string,RtcEventLog * event_log) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006856"></a>

## webrtc::AudioEncoderOpusImpl::MaybeUpdateUplinkBandwidth

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/audio_encoder_opus.h, строка 153 · prototype

```
void webrtc::AudioEncoderOpusImpl::MaybeUpdateUplinkBandwidth()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006857"></a>

## WebRtcOpus_EncoderCreate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 47 · prototype

```
int16_t WebRtcOpus_EncoderCreate(OpusEncInst ** inst,size_t channels,int32_t application,int sample_rate_hz)
```

Комментарий исходника

```
**************************************************************************
WebRtcOpus_EncoderCreate(...)

This function creates an Opus encoder that encodes mono or stereo.

Input:
     - channels           : number of channels; 1 or 2.
     - application        : 0 - VOIP applications.
                                Favor speech intelligibility.
                            1 - Audio applications.
                                Favor faithfulness to the original input.
     - sample_rate_hz     : sample rate of input audio

Output:
     - inst               : a pointer to Encoder context that is created
                            if success.

Return value              : 0 - Success
                           -1 - Error
```

<a id="sym-2006858"></a>

## WebRtcOpus_MultistreamEncoderCreate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 76 · prototype

```
int16_t WebRtcOpus_MultistreamEncoderCreate(OpusEncInst ** inst,size_t channels,int32_t application,size_t streams,size_t coupled_streams,const unsigned char * channel_mapping)
```

Комментарий исходника

```
**************************************************************************
WebRtcOpus_MultistreamEncoderCreate(...)

This function creates an Opus encoder with any supported channel count.

Input:
     - channels           : number of channels in the input of the encoder.
     - application        : 0 - VOIP applications.
                                Favor speech intelligibility.
                            1 - Audio applications.
                                Favor faithfulness to the original input.
     - streams            : number of streams, as described in RFC 7845.
     - coupled_streams    : number of coupled streams, as described in
                            RFC 7845.
     - channel_mapping    : the channel mapping; pointer to array of
                            `channel` bytes, as described in RFC 7845.

Output:
     - inst               : a pointer to Encoder context that is created
                            if success.

Return value              : 0 - Success
                           -1 - Error
```

<a id="sym-2006859"></a>

## WebRtcOpus_EncoderFree

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 84 · prototype

```
int16_t WebRtcOpus_EncoderFree(OpusEncInst * inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006860"></a>

## WebRtcOpus_Encode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 104 · prototype

```
int WebRtcOpus_Encode(OpusEncInst * inst,const int16_t * audio_in,size_t samples,size_t length_encoded_buffer,uint8_t * encoded)
```

Комментарий исходника

```
**************************************************************************
WebRtcOpus_Encode(...)

This function encodes audio as a series of Opus frames and inserts
it into a packet. Input buffer can be any length.

Input:
     - inst                  : Encoder context
     - audio_in              : Input speech data buffer
     - samples               : Samples per channel in audio_in
     - length_encoded_buffer : Output buffer size

Output:
     - encoded               : Output compressed data buffer

Return value                 : >=0 - Length (in bytes) of coded data
                               -1 - Error
```

<a id="sym-2006861"></a>

## WebRtcOpus_SetBitRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 122 · prototype

```
int16_t WebRtcOpus_SetBitRate(OpusEncInst * inst,int32_t rate)
```

Комментарий исходника

```
**************************************************************************
WebRtcOpus_SetBitRate(...)

This function adjusts the target bitrate of the encoder.

Input:
     - inst               : Encoder context
     - rate               : New target bitrate

Return value              :  0 - Success
                            -1 - Error
```

<a id="sym-2006862"></a>

## WebRtcOpus_SetPacketLossRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 135 · prototype

```
int16_t WebRtcOpus_SetPacketLossRate(OpusEncInst * inst,int32_t loss_rate)
```

Комментарий исходника

```
**************************************************************************
WebRtcOpus_SetPacketLossRate(...)

This function configures the encoder's expected packet loss percentage.

Input:
     - inst               : Encoder context
     - loss_rate          : loss percentage in the range 0-100, inclusive.
Return value              :  0 - Success
                            -1 - Error
```

<a id="sym-2006863"></a>

## WebRtcOpus_SetMaxPlaybackRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 160 · prototype

```
int16_t WebRtcOpus_SetMaxPlaybackRate(OpusEncInst * inst,int32_t frequency_hz)
```

Комментарий исходника

```
**************************************************************************
WebRtcOpus_SetMaxPlaybackRate(...)

Configures the maximum playback rate for encoding. Due to hardware
limitations, the receiver may render audio up to a playback rate. Opus
encoder can use this information to optimize for network usage and encoding
complexity. This will affect the audio bandwidth in the coded audio. However,
the input/output sample rate is not affected.

Input:
     - inst               : Encoder context
     - frequency_hz       : Maximum playback rate in Hz.
                            This parameter can take any value. The relation
                            between the value and the Opus internal mode is
                            as following:
                            frequency_hz <= 8000           narrow band
                            8000 < frequency_hz <= 12000   medium band
                            12000 < frequency_hz <= 16000  wide band
                            16000 < frequency_hz <= 24000  super wide band
                            frequency_hz > 24000           full band
Return value              :  0 - Success
                            -1 - Error
```

<a id="sym-2006864"></a>

## WebRtcOpus_GetMaxPlaybackRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 175 · prototype

```
int16_t WebRtcOpus_GetMaxPlaybackRate(OpusEncInst * const inst,int32_t * result_hz)
```

Комментарий исходника

```
**************************************************************************
WebRtcOpus_GetMaxPlaybackRate(...)

Queries the maximum playback rate for encoding. If different single-stream
encoders have different maximum playback rates, this function fails.

Input:
     - inst               : Encoder context.
Output:
     - result_hz          : The maximum playback rate in Hz.
Return value              :  0 - Success
                            -1 - Error
```

<a id="sym-2006865"></a>

## WebRtcOpus_EnableFec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 193 · prototype

```
int16_t WebRtcOpus_EnableFec(OpusEncInst * inst)
```

Комментарий исходника

```
**************************************************************************
WebRtcOpus_EnableFec()

This function enables FEC for encoding.

Input:
     - inst               : Encoder context

Return value              :  0 - Success
                            -1 - Error
```

<a id="sym-2006866"></a>

## WebRtcOpus_DisableFec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 206 · prototype

```
int16_t WebRtcOpus_DisableFec(OpusEncInst * inst)
```

Комментарий исходника

```
**************************************************************************
WebRtcOpus_DisableFec()

This function disables FEC for encoding.

Input:
     - inst               : Encoder context

Return value              :  0 - Success
                            -1 - Error
```

<a id="sym-2006867"></a>

## WebRtcOpus_EnableDtx

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 219 · prototype

```
int16_t WebRtcOpus_EnableDtx(OpusEncInst * inst)
```

Комментарий исходника

```
**************************************************************************
WebRtcOpus_EnableDtx()

This function enables Opus internal DTX for encoding.

Input:
     - inst               : Encoder context

Return value              :  0 - Success
                            -1 - Error
```

<a id="sym-2006868"></a>

## WebRtcOpus_DisableDtx

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 232 · prototype

```
int16_t WebRtcOpus_DisableDtx(OpusEncInst * inst)
```

Комментарий исходника

```
**************************************************************************
WebRtcOpus_DisableDtx()

This function disables Opus internal DTX for encoding.

Input:
     - inst               : Encoder context

Return value              :  0 - Success
                            -1 - Error
```

<a id="sym-2006869"></a>

## WebRtcOpus_GetUseDtx

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 246 · prototype

```
int16_t WebRtcOpus_GetUseDtx(OpusEncInst * inst)
```

Комментарий исходника

```
**************************************************************************
WebRtcOpus_GetUseDtx()

This function gets the DTX configuration used for encoding.

Input:
     - inst               : Encoder context

Return value              :  0 - Encoder does not use DTX.
                             1 - Encoder uses DTX.
                            -1 - Error.
```

<a id="sym-2006870"></a>

## WebRtcOpus_EnableCbr

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 259 · prototype

```
int16_t WebRtcOpus_EnableCbr(OpusEncInst * inst)
```

Комментарий исходника

```
**************************************************************************
WebRtcOpus_EnableCbr()

This function enables CBR for encoding.

Input:
     - inst               : Encoder context

Return value              :  0 - Success
                            -1 - Error
```

<a id="sym-2006871"></a>

## WebRtcOpus_DisableCbr

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 272 · prototype

```
int16_t WebRtcOpus_DisableCbr(OpusEncInst * inst)
```

Комментарий исходника

```
**************************************************************************
WebRtcOpus_DisableCbr()

This function disables CBR for encoding.

Input:
     - inst               : Encoder context

Return value              :  0 - Success
                            -1 - Error
```

<a id="sym-2006872"></a>

## WebRtcOpus_SetComplexity

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 287 · prototype

```
int16_t WebRtcOpus_SetComplexity(OpusEncInst * inst,int32_t complexity)
```

Комментарий исходника

```
WebRtcOpus_SetComplexity(...)

This function adjusts the computational complexity. The effect is the same as
calling the complexity setting of Opus as an Opus encoder related CTL.

Input:
     - inst               : Encoder context
     - complexity         : New target complexity (0-10, inclusive)

Return value              :  0 - Success
                            -1 - Error
```

<a id="sym-2006873"></a>

## WebRtcOpus_GetBandwidth

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 300 · prototype

```
int32_t WebRtcOpus_GetBandwidth(OpusEncInst * inst)
```

Комментарий исходника

```
WebRtcOpus_GetBandwidth(...)

This function returns the current bandwidth.

Input:
     - inst               : Encoder context

Return value              :  Bandwidth - Success
                            -1 - Error
```

<a id="sym-2006874"></a>

## WebRtcOpus_SetBandwidth

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 321 · prototype

```
int16_t WebRtcOpus_SetBandwidth(OpusEncInst * inst,int32_t bandwidth)
```

Комментарий исходника

```
WebRtcOpus_SetBandwidth(...)

By default Opus decides which bandwidth to encode the signal in depending on
the the bitrate. This function overrules the previous setting and forces the
encoder to encode in narrowband/wideband/fullband/etc.

Input:
     - inst               : Encoder context
     - bandwidth          : New target bandwidth. Valid values are:
                            OPUS_BANDWIDTH_NARROWBAND
                            OPUS_BANDWIDTH_MEDIUMBAND
                            OPUS_BANDWIDTH_WIDEBAND
                            OPUS_BANDWIDTH_SUPERWIDEBAND
                            OPUS_BANDWIDTH_FULLBAND

Return value              :  0 - Success
                            -1 - Error
```

<a id="sym-2006875"></a>

## WebRtcOpus_GetInDtx

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 335 · prototype

```
int32_t WebRtcOpus_GetInDtx(OpusEncInst * inst)
```

Комментарий исходника

```
WebRtcOpus_GetInDtx(...)

Gets the DTX state of the encoder.

Input:
     - inst   : Encoder context

Return value  : -1 - Error.
                1  - Last encoded frame was comfort noise update during DTX.
                0  - Last encoded frame was encoded with encoder not in DTX.
```

<a id="sym-2006876"></a>

## WebRtcOpus_SetForceChannels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 357 · prototype

```
int16_t WebRtcOpus_SetForceChannels(OpusEncInst * inst,size_t num_channels)
```

Комментарий исходника

```
WebRtcOpus_SetForceChannels(...)

If the encoder is initialized as a stereo encoder, Opus will by default
decide whether to encode in mono or stereo based on the bitrate. This
function overrules the previous setting, and forces the encoder to encode
in auto/mono/stereo.

If the Encoder is initialized as a mono encoder, and one tries to force
stereo, the function will return an error.

Input:
     - inst               : Encoder context
     - num_channels       : 0 - Not forced
                            1 - Mono
                            2 - Stereo

Return value              :  0 - Success
                            -1 - Error
```

<a id="sym-2006877"></a>

## WebRtcOpus_DecoderCreate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 359 · prototype

```
int16_t WebRtcOpus_DecoderCreate(OpusDecInst ** inst,size_t channels,int sample_rate_hz)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006878"></a>

## WebRtcOpus_MultistreamDecoderCreate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 385 · prototype

```
int16_t WebRtcOpus_MultistreamDecoderCreate(OpusDecInst ** inst,size_t channels,size_t streams,size_t coupled_streams,const unsigned char * channel_mapping)
```

Комментарий исходника

```
**************************************************************************
WebRtcOpus_MultistreamDecoderCreate(...)

This function creates an Opus decoder with any supported channel count.

Input:
     - channels           : number of output channels that the decoder
                            will produce.
     - streams            : number of encoded streams, as described in
                            RFC 7845.
     - coupled_streams    : number of coupled streams, as described in
                            RFC 7845.
     - channel_mapping    : the channel mapping; pointer to array of
                            `channel` bytes, as described in RFC 7845.

Output:
     - inst               : a pointer to a Decoder context that is created
                            if success.

Return value              : 0 - Success
                           -1 - Error
```

<a id="sym-2006879"></a>

## WebRtcOpus_DecoderFree

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 392 · prototype

```
int16_t WebRtcOpus_DecoderFree(OpusDecInst * inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006880"></a>

## WebRtcOpus_DecoderChannels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 399 · prototype

```
size_t WebRtcOpus_DecoderChannels(OpusDecInst * inst)
```

Комментарий исходника

```
**************************************************************************
WebRtcOpus_DecoderChannels(...)

This function returns the number of channels created for Opus decoder.
```

<a id="sym-2006881"></a>

## WebRtcOpus_DecoderInit

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 409 · prototype

```
void WebRtcOpus_DecoderInit(OpusDecInst * inst)
```

Комментарий исходника

```
**************************************************************************
WebRtcOpus_DecoderInit(...)

This function resets state of the decoder.

Input:
     - inst               : Decoder context
```

<a id="sym-2006882"></a>

## WebRtcOpus_Decode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 431 · prototype

```
int WebRtcOpus_Decode(OpusDecInst * inst,const uint8_t * encoded,size_t encoded_bytes,int16_t * decoded,int16_t * audio_type)
```

Комментарий исходника

```
**************************************************************************
WebRtcOpus_Decode(...)

This function decodes an Opus packet into one or more audio frames at the
ACM interface's sampling rate (32 kHz).

Input:
     - inst               : Decoder context
     - encoded            : Encoded data
     - encoded_bytes      : Bytes in encoded vector

Output:
     - decoded            : The decoded vector
     - audio_type         : 1 normal, 2 CNG (for Opus it should
                            always return 1 since we're not using Opus's
                            built-in DTX/CNG scheme)

Return value              : >0 - Samples per channel in decoded vector
                            -1 - Error
```

<a id="sym-2006883"></a>

## WebRtcOpus_DecodeFec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 455 · prototype

```
int WebRtcOpus_DecodeFec(OpusDecInst * inst,const uint8_t * encoded,size_t encoded_bytes,int16_t * decoded,int16_t * audio_type)
```

Комментарий исходника

```
**************************************************************************
WebRtcOpus_DecodeFec(...)

This function decodes the FEC data from an Opus packet into one or more audio
frames at the ACM interface's sampling rate (32 kHz).

Input:
     - inst               : Decoder context
     - encoded            : Encoded data
     - encoded_bytes      : Bytes in encoded vector

Output:
     - decoded            : The decoded vector (previous frame)

Return value              : >0 - Samples per channel in decoded vector
                             0 - No FEC data in the packet
                            -1 - Error
```

<a id="sym-2006884"></a>

## WebRtcOpus_DurationEst

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 473 · prototype

```
int WebRtcOpus_DurationEst(OpusDecInst * inst,const uint8_t * payload,size_t payload_length_bytes)
```

Комментарий исходника

```
**************************************************************************
WebRtcOpus_DurationEst(...)

This function calculates the duration of an opus packet.
Input:
       - inst                 : Decoder context
       - payload              : Encoded data pointer
       - payload_length_bytes : Bytes of encoded data

Return value                  : The duration of the packet, in samples per
                                channel.
```

<a id="sym-2006885"></a>

## WebRtcOpus_PlcDuration

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 489 · prototype

```
int WebRtcOpus_PlcDuration(OpusDecInst * inst)
```

Комментарий исходника

```
**************************************************************************
WebRtcOpus_PlcDuration(...)

This function calculates the duration of a frame returned by packet loss
concealment (PLC).

Input:
       - inst                 : Decoder context

Return value                  : The duration of a frame returned by PLC, in
                                samples per channel.
```

<a id="sym-2006886"></a>

## WebRtcOpus_FecDurationEst

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 509 · prototype

```
int WebRtcOpus_FecDurationEst(const uint8_t * payload,size_t payload_length_bytes,int sample_rate_hz)
```

Комментарий исходника

```
**************************************************************************
WebRtcOpus_FecDurationEst(...)

This function calculates the duration of the FEC data within an opus packet.
Input:
       - payload              : Encoded data pointer
       - payload_length_bytes : Bytes of encoded data
       - sample_rate_hz       : Sample rate of output audio

Return value                  : >0 - The duration of the FEC data in the
                                packet in samples per channel.
                                 0 - No FEC data in the packet.
```

<a id="sym-2006887"></a>

## WebRtcOpus_PacketHasFec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 524 · prototype

```
int WebRtcOpus_PacketHasFec(const uint8_t * payload,size_t payload_length_bytes)
```

Комментарий исходника

```
**************************************************************************
WebRtcOpus_PacketHasFec(...)

This function detects if an opus packet has FEC.
Input:
       - payload              : Encoded data pointer
       - payload_length_bytes : Bytes of encoded data

Return value                  : 0 - the packet does NOT contain FEC.
                                1 - the packet contains FEC.
```

<a id="sym-2006888"></a>

## WebRtcOpus_PacketHasVoiceActivity

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/opus_interface.h, строка 540 · prototype

```
int WebRtcOpus_PacketHasVoiceActivity(const uint8_t * payload,size_t payload_length_bytes)
```

Комментарий исходника

```
**************************************************************************
WebRtcOpus_PacketHasVoiceActivity(...)

This function returns the SILK VAD information encoded in the opus packet.
For CELT-only packets that do not have VAD information, it returns -1.
Input:
       - payload              : Encoded data pointer
       - payload_length_bytes : Bytes of encoded data

Return value                  : 0 - no frame had the VAD flag set.
                                1 - at least one frame had the VAD flag set.
                               -1 - VAD status could not be determined.
```

<a id="sym-2006889"></a>

## webrtc::AudioRingBuffer::AudioRingBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/audio_ring_buffer.h, строка 29 · prototype

```
webrtc::AudioRingBuffer::AudioRingBuffer(size_t channels,size_t max_frames)
```

Комментарий исходника

```
Specify the number of channels and maximum number of frames the buffer will
contain.
```

<a id="sym-2006890"></a>

## webrtc::AudioRingBuffer::~AudioRingBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/audio_ring_buffer.h, строка 30 · prototype

```
webrtc::AudioRingBuffer::~AudioRingBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006891"></a>

## webrtc::AudioRingBuffer::Write

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/audio_ring_buffer.h, строка 34 · prototype

```
void webrtc::AudioRingBuffer::Write(const float * const * data,size_t channels,size_t frames)
```

Комментарий исходника

```
Copies `data` to the buffer and advances the write pointer. `channels` must
be the same as at creation time.
```

<a id="sym-2006892"></a>

## webrtc::AudioRingBuffer::Read

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/audio_ring_buffer.h, строка 38 · prototype

```
void webrtc::AudioRingBuffer::Read(float * const * data,size_t channels,size_t frames)
```

Комментарий исходника

```
Copies from the buffer to `data` and advances the read pointer. `channels`
must be the same as at creation time.
```

<a id="sym-2006893"></a>

## webrtc::AudioRingBuffer::ReadFramesAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/audio_ring_buffer.h, строка 40 · prototype

```
size_t webrtc::AudioRingBuffer::ReadFramesAvailable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006894"></a>

## webrtc::AudioRingBuffer::WriteFramesAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/audio_ring_buffer.h, строка 41 · prototype

```
size_t webrtc::AudioRingBuffer::WriteFramesAvailable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006895"></a>

## webrtc::AudioRingBuffer::MoveReadPositionForward

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/audio_ring_buffer.h, строка 47 · prototype

```
void webrtc::AudioRingBuffer::MoveReadPositionForward(size_t frames)
```

Комментарий исходника

```
Moves the read position. The forward version advances the read pointer
towards the write pointer and the backward verison withdraws the read
pointer away from the write pointer (i.e. flushing and stuffing the buffer
respectively.)
```

<a id="sym-2006896"></a>

## webrtc::AudioRingBuffer::MoveReadPositionBackward

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/audio_ring_buffer.h, строка 48 · prototype

```
void webrtc::AudioRingBuffer::MoveReadPositionBackward(size_t frames)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006897"></a>

## webrtc::BlockerCallback::~BlockerCallback

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/blocker.h, строка 26 · function

```
webrtc::BlockerCallback::~BlockerCallback()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-2006898"></a>

## webrtc::BlockerCallback::ProcessBlock

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/blocker.h, строка 28 · prototype

```
void webrtc::BlockerCallback::ProcessBlock(const float * const * input,size_t num_frames,size_t num_input_channels,size_t num_output_channels,float * const * output)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006899"></a>

## webrtc::Blocker::Blocker

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/blocker.h, строка 67 · prototype

```
webrtc::Blocker::Blocker(size_t chunk_size,size_t block_size,size_t num_input_channels,size_t num_output_channels,const float * window,size_t shift_amount,BlockerCallback * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006900"></a>

## webrtc::Blocker::~Blocker

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/blocker.h, строка 74 · prototype

```
webrtc::Blocker::~Blocker()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006901"></a>

## webrtc::Blocker::ProcessChunk

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/blocker.h, строка 76 · prototype

```
void webrtc::Blocker::ProcessChunk(const float * const * input,size_t chunk_size,size_t num_input_channels,size_t num_output_channels,float * const * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006902"></a>

## webrtc::Blocker::initial_delay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/blocker.h, строка 82 · function

```
size_t webrtc::Blocker::initial_delay() const
```

AST · строки 82–82

```
82 Возвращает initial_delay_
```

<a id="sym-2006903"></a>

## webrtc::AlignedArray::AlignedArray

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/lapped_transform.h, строка 28 · function

```
webrtc::AlignedArray::AlignedArray(size_t rows,size_t cols,size_t alignment)
```

AST · строки 28–37

```
29 Инициализирует — : rows_(rows), cols_(cols)
30 Вызывает RTC_CHECK_GT(alignment, 0)
31 Записывает в head_row_ значение static_cast<T**>(AlignedMalloc(rows_ * sizeof(*head_row_), alignment))
33 Цикл — for (size_t i = 0; i < rows_; ++i)
34   Записывает в head_row_[i] значение static_cast<T*>( AlignedMalloc(cols_ * sizeof(**head_row_), alignment))
```

<a id="sym-2006904"></a>

## webrtc::AlignedArray::~AlignedArray

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/lapped_transform.h, строка 39 · function

```
webrtc::AlignedArray::~AlignedArray()
```

AST · строки 39–44

```
40 Цикл — for (size_t i = 0; i < rows_; ++i)
41   Вызывает AlignedFree(head_row_[i])
43 Вызывает AlignedFree(head_row_)
```

<a id="sym-2006905"></a>

## webrtc::AlignedArray::Array

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/lapped_transform.h, строка 46 · function

```
T * const * webrtc::AlignedArray::Array()
```

AST · строки 46–46

```
46 Возвращает head_row_
```

<a id="sym-2006906"></a>

## webrtc::AlignedArray::Array

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/lapped_transform.h, строка 48 · function

```
const T * const * webrtc::AlignedArray::Array() const
```

AST · строки 48–48

```
48 Возвращает head_row_
```

<a id="sym-2006907"></a>

## webrtc::AlignedArray::Row

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/lapped_transform.h, строка 50 · function

```
T * webrtc::AlignedArray::Row(size_t row)
```

AST · строки 50–53

```
51 Вызывает RTC_CHECK_LE(row, rows_)
52 Возвращает head_row_[row]
```

<a id="sym-2006908"></a>

## webrtc::AlignedArray::Row

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/lapped_transform.h, строка 55 · function

```
const T * webrtc::AlignedArray::Row(size_t row) const
```

AST · строки 55–58

```
56 Вызывает RTC_CHECK_LE(row, rows_)
57 Возвращает head_row_[row]
```

<a id="sym-2006909"></a>

## webrtc::LappedTransform::Callback::~Callback

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/lapped_transform.h, строка 78 · function

```
webrtc::LappedTransform::Callback::~Callback()
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-2006910"></a>

## webrtc::LappedTransform::Callback::ProcessAudioBlock

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/lapped_transform.h, строка 80 · prototype

```
void webrtc::LappedTransform::Callback::ProcessAudioBlock(const std::complex<float> * const * in_block,size_t num_in_channels,size_t frames,size_t num_out_channels,std::complex<float> * const * out_block)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006911"></a>

## webrtc::LappedTransform::LappedTransform

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/lapped_transform.h, строка 93 · prototype

```
webrtc::LappedTransform::LappedTransform(size_t num_in_channels,size_t num_out_channels,size_t chunk_length,const float * window,size_t block_length,size_t shift_amount,Callback * callback)
```

Комментарий исходника

```
Construct a transform instance. `chunk_length` is the number of samples in
each channel. `window` defines the window, owned by the caller (a copy is
made internally); `window` should have length equal to `block_length`.
`block_length` defines the length of a block, in samples.
`shift_amount` is in samples. `callback` is the caller-owned audio
processing function called for each block of the input chunk.
```

<a id="sym-2006912"></a>

## webrtc::LappedTransform::~LappedTransform

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/lapped_transform.h, строка 100 · prototype

```
webrtc::LappedTransform::~LappedTransform()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006913"></a>

## webrtc::LappedTransform::ProcessChunk

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/lapped_transform.h, строка 106 · prototype

```
void webrtc::LappedTransform::ProcessChunk(const float * const * in_chunk,float * const * out_chunk)
```

Комментарий исходника

```
Main audio processing helper method. Internally slices `in_chunk` into
blocks, transforms them to frequency domain, calls the callback for each
block and returns a de-blocked time domain chunk of audio through
`out_chunk`. Both buffers are caller-owned.
```

<a id="sym-2006914"></a>

## webrtc::LappedTransform::chunk_length

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/lapped_transform.h, строка 114 · function

```
size_t webrtc::LappedTransform::chunk_length() const
```

AST · строки 114–114

```
114 Возвращает chunk_length_
```

<a id="sym-2006915"></a>

## webrtc::LappedTransform::num_in_channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/lapped_transform.h, строка 122 · function

```
size_t webrtc::LappedTransform::num_in_channels() const
```

AST · строки 122–122

```
122 Возвращает num_in_channels_
```

<a id="sym-2006916"></a>

## webrtc::LappedTransform::num_out_channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/lapped_transform.h, строка 131 · function

```
size_t webrtc::LappedTransform::num_out_channels() const
```

AST · строки 131–131

```
131 Возвращает num_out_channels_
```

<a id="sym-2006917"></a>

## webrtc::LappedTransform::initial_delay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/lapped_transform.h, строка 137 · function

```
size_t webrtc::LappedTransform::initial_delay() const
```

Возвращает результат blocker_.initial_delay без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает blocker_.initial_delay()
```

<a id="sym-2006918"></a>

## webrtc::LappedTransform::BlockThunk::BlockThunk

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/lapped_transform.h, строка 144 · function

```
webrtc::LappedTransform::BlockThunk::BlockThunk(LappedTransform * parent)
```

AST · строки 144–144

```
144 Инициализирует — : parent_(parent)
144 Пустое тело функции.
```

<a id="sym-2006919"></a>

## webrtc::LappedTransform::BlockThunk::ProcessBlock

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/opus/test/lapped_transform.h, строка 146 · prototype

```
void webrtc::LappedTransform::BlockThunk::ProcessBlock(const float * const * input,size_t num_frames,size_t num_input_channels,size_t num_output_channels,float * const * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006920"></a>

## webrtc::AudioDecoderPcm16B::AudioDecoderPcm16B

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/pcm16b/audio_decoder_pcm16b.h, строка 26 · prototype

```
webrtc::AudioDecoderPcm16B::AudioDecoderPcm16B(int sample_rate_hz,size_t num_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006921"></a>

## webrtc::AudioDecoderPcm16B::AudioDecoderPcm16B

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/pcm16b/audio_decoder_pcm16b.h, строка 28 · prototype

```
webrtc::AudioDecoderPcm16B::AudioDecoderPcm16B(const AudioDecoderPcm16B &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006922"></a>

## webrtc::AudioDecoderPcm16B::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/pcm16b/audio_decoder_pcm16b.h, строка 29 · prototype

```
AudioDecoderPcm16B & webrtc::AudioDecoderPcm16B::operator =(const AudioDecoderPcm16B &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006923"></a>

## webrtc::AudioDecoderPcm16B::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/pcm16b/audio_decoder_pcm16b.h, строка 31 · prototype

```
void webrtc::AudioDecoderPcm16B::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006924"></a>

## webrtc::AudioDecoderPcm16B::ParsePayload

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/pcm16b/audio_decoder_pcm16b.h, строка 32 · prototype

```
std::vector<ParseResult> webrtc::AudioDecoderPcm16B::ParsePayload(rtc::Buffer && payload,uint32_t timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006925"></a>

## webrtc::AudioDecoderPcm16B::PacketDuration

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/pcm16b/audio_decoder_pcm16b.h, строка 34 · prototype

```
int webrtc::AudioDecoderPcm16B::PacketDuration(const uint8_t * encoded,size_t encoded_len) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006926"></a>

## webrtc::AudioDecoderPcm16B::SampleRateHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/pcm16b/audio_decoder_pcm16b.h, строка 35 · prototype

```
int webrtc::AudioDecoderPcm16B::SampleRateHz() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006927"></a>

## webrtc::AudioDecoderPcm16B::Channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/pcm16b/audio_decoder_pcm16b.h, строка 36 · prototype

```
size_t webrtc::AudioDecoderPcm16B::Channels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006928"></a>

## webrtc::AudioDecoderPcm16B::DecodeInternal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/pcm16b/audio_decoder_pcm16b.h, строка 39 · prototype

```
int webrtc::AudioDecoderPcm16B::DecodeInternal(const uint8_t * encoded,size_t encoded_len,int sample_rate_hz,int16_t * decoded,SpeechType * speech_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006929"></a>

## webrtc::AudioEncoderPcm16B::Config::Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/pcm16b/audio_encoder_pcm16b.h, строка 22 · function

```
webrtc::AudioEncoderPcm16B::Config::Config()
```

AST · строки 22–22

```
22 Инициализирует — : AudioEncoderPcm::Config(107), sample_rate_hz(8000)
22 Пустое тело функции.
```

<a id="sym-2006930"></a>

## webrtc::AudioEncoderPcm16B::Config::IsOk

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/pcm16b/audio_encoder_pcm16b.h, строка 23 · prototype

```
bool webrtc::AudioEncoderPcm16B::Config::IsOk() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006931"></a>

## webrtc::AudioEncoderPcm16B::AudioEncoderPcm16B

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/pcm16b/audio_encoder_pcm16b.h, строка 28 · function

```
webrtc::AudioEncoderPcm16B::AudioEncoderPcm16B(const Config & config)
```

AST · строки 28–29

```
29 Инициализирует — : AudioEncoderPcm(config, config.sample_rate_hz)
29 Пустое тело функции.
```

<a id="sym-2006932"></a>

## webrtc::AudioEncoderPcm16B::AudioEncoderPcm16B

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/pcm16b/audio_encoder_pcm16b.h, строка 31 · prototype

```
webrtc::AudioEncoderPcm16B::AudioEncoderPcm16B(const AudioEncoderPcm16B &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006933"></a>

## webrtc::AudioEncoderPcm16B::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/pcm16b/audio_encoder_pcm16b.h, строка 32 · prototype

```
AudioEncoderPcm16B & webrtc::AudioEncoderPcm16B::operator =(const AudioEncoderPcm16B &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006934"></a>

## webrtc::AudioEncoderPcm16B::EncodeCall

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/pcm16b/audio_encoder_pcm16b.h, строка 35 · prototype

```
size_t webrtc::AudioEncoderPcm16B::EncodeCall(const int16_t * audio,size_t input_len,uint8_t * encoded)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006935"></a>

## webrtc::AudioEncoderPcm16B::BytesPerSample

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/pcm16b/audio_encoder_pcm16b.h, строка 39 · prototype

```
size_t webrtc::AudioEncoderPcm16B::BytesPerSample() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006936"></a>

## webrtc::AudioEncoderPcm16B::GetCodecType

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/pcm16b/audio_encoder_pcm16b.h, строка 41 · prototype

```
AudioEncoder::CodecType webrtc::AudioEncoderPcm16B::GetCodecType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006937"></a>

## WebRtcPcm16b_Encode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/pcm16b/pcm16b.h, строка 40 · prototype

```
size_t WebRtcPcm16b_Encode(const int16_t * speech,size_t len,uint8_t * encoded)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006938"></a>

## WebRtcPcm16b_Decode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/pcm16b/pcm16b.h, строка 57 · prototype

```
size_t WebRtcPcm16b_Decode(const uint8_t * encoded,size_t len,int16_t * speech)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006939"></a>

## webrtc::Pcm16BAppendSupportedCodecSpecs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/pcm16b/pcm16b_common.h, строка 19 · prototype

```
void webrtc::Pcm16BAppendSupportedCodecSpecs(std::vector<AudioCodecSpec> * specs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006940"></a>

## webrtc::AudioEncoderCopyRed::Config::Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 39 · prototype

```
webrtc::AudioEncoderCopyRed::Config::Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006941"></a>

## webrtc::AudioEncoderCopyRed::Config::Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 40 · prototype

```
webrtc::AudioEncoderCopyRed::Config::Config(Config &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006942"></a>

## webrtc::AudioEncoderCopyRed::Config::~Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 41 · prototype

```
webrtc::AudioEncoderCopyRed::Config::~Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006943"></a>

## webrtc::AudioEncoderCopyRed::AudioEncoderCopyRed

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 46 · prototype

```
webrtc::AudioEncoderCopyRed::AudioEncoderCopyRed(Config && config,const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006944"></a>

## webrtc::AudioEncoderCopyRed::AudioEncoderCopyRed

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 50 · prototype

```
webrtc::AudioEncoderCopyRed::AudioEncoderCopyRed(const AudioEncoderCopyRed &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2006945"></a>

## webrtc::AudioEncoderCopyRed::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 51 · prototype

```
AudioEncoderCopyRed & webrtc::AudioEncoderCopyRed::operator =(const AudioEncoderCopyRed &)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2006946"></a>

## webrtc::AudioEncoderCopyRed::SampleRateHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 53 · prototype

```
int webrtc::AudioEncoderCopyRed::SampleRateHz() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006947"></a>

## webrtc::AudioEncoderCopyRed::NumChannels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 54 · prototype

```
size_t webrtc::AudioEncoderCopyRed::NumChannels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006948"></a>

## webrtc::AudioEncoderCopyRed::RtpTimestampRateHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 55 · prototype

```
int webrtc::AudioEncoderCopyRed::RtpTimestampRateHz() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006949"></a>

## webrtc::AudioEncoderCopyRed::Num10MsFramesInNextPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 56 · prototype

```
size_t webrtc::AudioEncoderCopyRed::Num10MsFramesInNextPacket() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006950"></a>

## webrtc::AudioEncoderCopyRed::Max10MsFramesInAPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 57 · prototype

```
size_t webrtc::AudioEncoderCopyRed::Max10MsFramesInAPacket() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006951"></a>

## webrtc::AudioEncoderCopyRed::GetTargetBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 58 · prototype

```
int webrtc::AudioEncoderCopyRed::GetTargetBitrate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006952"></a>

## webrtc::AudioEncoderCopyRed::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 60 · prototype

```
void webrtc::AudioEncoderCopyRed::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006953"></a>

## webrtc::AudioEncoderCopyRed::SetFec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 61 · prototype

```
bool webrtc::AudioEncoderCopyRed::SetFec(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006954"></a>

## webrtc::AudioEncoderCopyRed::SetDtx

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 63 · prototype

```
bool webrtc::AudioEncoderCopyRed::SetDtx(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006955"></a>

## webrtc::AudioEncoderCopyRed::GetDtx

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 64 · prototype

```
bool webrtc::AudioEncoderCopyRed::GetDtx() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006956"></a>

## webrtc::AudioEncoderCopyRed::SetApplication

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 66 · prototype

```
bool webrtc::AudioEncoderCopyRed::SetApplication(Application application)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006957"></a>

## webrtc::AudioEncoderCopyRed::SetMaxPlaybackRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 67 · prototype

```
void webrtc::AudioEncoderCopyRed::SetMaxPlaybackRate(int frequency_hz)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006958"></a>

## webrtc::AudioEncoderCopyRed::EnableAudioNetworkAdaptor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 68 · prototype

```
bool webrtc::AudioEncoderCopyRed::EnableAudioNetworkAdaptor(const std::string & config_string,RtcEventLog * event_log)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006959"></a>

## webrtc::AudioEncoderCopyRed::DisableAudioNetworkAdaptor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 70 · prototype

```
void webrtc::AudioEncoderCopyRed::DisableAudioNetworkAdaptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006960"></a>

## webrtc::AudioEncoderCopyRed::OnReceivedUplinkPacketLossFraction

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 71 · prototype

```
void webrtc::AudioEncoderCopyRed::OnReceivedUplinkPacketLossFraction(float uplink_packet_loss_fraction)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006961"></a>

## webrtc::AudioEncoderCopyRed::OnReceivedUplinkBandwidth

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 73 · prototype

```
void webrtc::AudioEncoderCopyRed::OnReceivedUplinkBandwidth(int target_audio_bitrate_bps,absl::optional<int64_t> bwe_period_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006962"></a>

## webrtc::AudioEncoderCopyRed::OnReceivedUplinkAllocation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 76 · prototype

```
void webrtc::AudioEncoderCopyRed::OnReceivedUplinkAllocation(BitrateAllocationUpdate update)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006963"></a>

## webrtc::AudioEncoderCopyRed::OnReceivedRtt

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 77 · prototype

```
void webrtc::AudioEncoderCopyRed::OnReceivedRtt(int rtt_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006964"></a>

## webrtc::AudioEncoderCopyRed::OnReceivedOverhead

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 78 · prototype

```
void webrtc::AudioEncoderCopyRed::OnReceivedOverhead(size_t overhead_bytes_per_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006965"></a>

## webrtc::AudioEncoderCopyRed::SetReceiverFrameLengthRange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 79 · prototype

```
void webrtc::AudioEncoderCopyRed::SetReceiverFrameLengthRange(int min_frame_length_ms,int max_frame_length_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006966"></a>

## webrtc::AudioEncoderCopyRed::GetANAStats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 81 · prototype

```
ANAStats webrtc::AudioEncoderCopyRed::GetANAStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006967"></a>

## webrtc::AudioEncoderCopyRed::GetFrameLengthRange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 82 · prototype

```
absl::optional<std::pair<TimeDelta,TimeDelta>> webrtc::AudioEncoderCopyRed::GetFrameLengthRange() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2006968"></a>

## webrtc::AudioEncoderCopyRed::ReclaimContainedEncoders

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 84 · prototype

```
rtc::ArrayView<std::unique_ptr<AudioEncoder>> webrtc::AudioEncoderCopyRed::ReclaimContainedEncoders()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006969"></a>

## webrtc::AudioEncoderCopyRed::EncodeImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/red/audio_encoder_copy_red.h, строка 88 · prototype

```
EncodedInfo webrtc::AudioEncoderCopyRed::EncodeImpl(uint32_t rtp_timestamp,rtc::ArrayView<const int16_t> audio,rtc::Buffer * encoded)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006970"></a>

## webrtc::AudioCodecSpeedTest::AudioCodecSpeedTest

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/tools/audio_codec_speed_test.h, строка 27 · prototype

```
webrtc::AudioCodecSpeedTest::AudioCodecSpeedTest(int block_duration_ms,int input_sampling_khz,int output_sampling_khz)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006971"></a>

## webrtc::AudioCodecSpeedTest::SetUp

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/tools/audio_codec_speed_test.h, строка 30 · prototype

```
void webrtc::AudioCodecSpeedTest::SetUp()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006972"></a>

## webrtc::AudioCodecSpeedTest::TearDown

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/tools/audio_codec_speed_test.h, строка 31 · prototype

```
void webrtc::AudioCodecSpeedTest::TearDown()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006973"></a>

## webrtc::AudioCodecSpeedTest::EncodeABlock

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/tools/audio_codec_speed_test.h, строка 38 · prototype

```
float webrtc::AudioCodecSpeedTest::EncodeABlock(int16_t * in_data,uint8_t * bit_stream,size_t max_bytes,size_t * encoded_bytes)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006974"></a>

## webrtc::AudioCodecSpeedTest::DecodeABlock

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/tools/audio_codec_speed_test.h, строка 48 · prototype

```
float webrtc::AudioCodecSpeedTest::DecodeABlock(const uint8_t * bit_stream,size_t encoded_bytes,int16_t * out_data)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006975"></a>

## webrtc::AudioCodecSpeedTest::EncodeDecode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/codecs/tools/audio_codec_speed_test.h, строка 54 · prototype

```
void webrtc::AudioCodecSpeedTest::EncodeDecode(size_t audio_duration)
```

Комментарий исходника

```
Encoding and decode an audio of `audio_duration` (in seconds) and
record the runtime for encoding and decoding separately.
```

<a id="sym-2006976"></a>

## webrtc::AudioPacketizationCallback::~AudioPacketizationCallback

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/include/audio_coding_module.h, строка 39 · function

```
webrtc::AudioPacketizationCallback::~AudioPacketizationCallback()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-2006977"></a>

## webrtc::AudioPacketizationCallback::SendData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/include/audio_coding_module.h, строка 41 · function

```
int32_t webrtc::AudioPacketizationCallback::SendData(AudioFrameType frame_type,uint8_t payload_type,uint32_t timestamp,const uint8_t * payload_data,size_t payload_len_bytes,int64_t absolute_capture_timestamp_ms)
```

Возвращает результат SendData с аргументами frame_type, payload_type, timestamp, payload_data, payload_len_bytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–51

```
49 Возвращает SendData(frame_type, payload_type, timestamp, payload_data, payload_len_bytes)
```

<a id="sym-2006978"></a>

## webrtc::AudioPacketizationCallback::SendData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/include/audio_coding_module.h, строка 52 · function

```
int32_t webrtc::AudioPacketizationCallback::SendData(AudioFrameType frame_type,uint8_t payload_type,uint32_t timestamp,const uint8_t * payload_data,size_t payload_len_bytes)
```

AST · строки 52–59

```
57 Операция — RTC_DCHECK_NOTREACHED() << "This method must be overridden, or not used."
58 Возвращает -1
```

<a id="sym-2006979"></a>

## webrtc::AudioCodingModule::AudioCodingModule

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/include/audio_coding_module.h, строка 64 · function

```
webrtc::AudioCodingModule::AudioCodingModule()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-2006980"></a>

## webrtc::AudioCodingModule::Config::Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/include/audio_coding_module.h, строка 68 · prototype

```
webrtc::AudioCodingModule::Config::Config(rtc::scoped_refptr<AudioDecoderFactory> decoder_factory=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006981"></a>

## webrtc::AudioCodingModule::Config::Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/include/audio_coding_module.h, строка 70 · prototype

```
webrtc::AudioCodingModule::Config::Config(const Config &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006982"></a>

## webrtc::AudioCodingModule::Config::~Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/include/audio_coding_module.h, строка 71 · prototype

```
webrtc::AudioCodingModule::Config::~Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-2006983"></a>

## webrtc::AudioCodingModule::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/include/audio_coding_module.h, строка 79 · prototype

```
AudioCodingModule * webrtc::AudioCodingModule::Create(const Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2006984"></a>

## webrtc::AudioCodingModule::~AudioCodingModule

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/include/audio_coding_module.h, строка 80 · prototype

```
webrtc::AudioCodingModule::~AudioCodingModule()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2006985"></a>

## webrtc::AudioCodingModule::ModifyEncoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/include/audio_coding_module.h, строка 91 · prototype

```
void webrtc::AudioCodingModule::ModifyEncoder(rtc::FunctionView<void (std::unique_ptr<AudioEncoder> *)> modifier)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006986"></a>

## webrtc::AudioCodingModule::SetEncoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/include/audio_coding_module.h, строка 95 · function

```
void webrtc::AudioCodingModule::SetEncoder(std::unique_ptr<AudioEncoder> new_encoder)
```

AST · строки 95–99

```
96 Вызывает ModifyEncoder([&](std::unique_ptr<AudioEncoder>* encoder) { *encoder = std::move(new_encoder); })
```

<a id="sym-2006987"></a>

## webrtc::AudioCodingModule::SetEncoder::__anon80e05ed40102

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/include/audio_coding_module.h, строка 96 · function

```
webrtc::AudioCodingModule::SetEncoder::__anon80e05ed40102(std::unique_ptr<AudioEncoder>* encoder)
```

Лямбда AST · строки 96–98

```
96 Захват лямбды — [&]
97 Записывает в *encoder значение std::move(new_encoder)
```

<a id="sym-2006988"></a>

## webrtc::AudioCodingModule::RegisterTransportCallback

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/include/audio_coding_module.h, строка 116 · prototype

```
int32_t webrtc::AudioCodingModule::RegisterTransportCallback(AudioPacketizationCallback * transport)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006989"></a>

## webrtc::AudioCodingModule::Add10MsData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/include/audio_coding_module.h, строка 136 · prototype

```
int32_t webrtc::AudioCodingModule::Add10MsData(const AudioFrame & audio_frame)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006990"></a>

## webrtc::AudioCodingModule::SetPacketLossRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/include/audio_coding_module.h, строка 153 · prototype

```
int webrtc::AudioCodingModule::SetPacketLossRate(int packet_loss_rate)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006991"></a>

## webrtc::AudioCodingModule::InitializeReceiver

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/include/audio_coding_module.h, строка 172 · prototype

```
int32_t webrtc::AudioCodingModule::InitializeReceiver()
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006992"></a>

## webrtc::AudioCodingModule::SetReceiveCodecs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/include/audio_coding_module.h, строка 175 · prototype

```
void webrtc::AudioCodingModule::SetReceiveCodecs(const std::map<int,SdpAudioFormat> & codecs)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006993"></a>

## webrtc::AudioCodingModule::IncomingPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/include/audio_coding_module.h, строка 192 · prototype

```
int32_t webrtc::AudioCodingModule::IncomingPacket(const uint8_t * incoming_payload,size_t payload_len_bytes,const RTPHeader & rtp_header)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006994"></a>

## webrtc::AudioCodingModule::PlayoutData10Ms

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/include/audio_coding_module.h, строка 216 · prototype

```
int32_t webrtc::AudioCodingModule::PlayoutData10Ms(int32_t desired_freq_hz,AudioFrame * audio_frame,bool * muted)
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006995"></a>

## webrtc::AudioCodingModule::GetNetworkStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/include/audio_coding_module.h, строка 236 · prototype

```
int32_t webrtc::AudioCodingModule::GetNetworkStatistics(NetworkStatistics * network_statistics)
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006996"></a>

## webrtc::AudioCodingModule::GetANAStats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/include/audio_coding_module.h, строка 239 · prototype

```
ANAStats webrtc::AudioCodingModule::GetANAStats() const
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006997"></a>

## webrtc::AudioCodingModule::GetTargetBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/include/audio_coding_module.h, строка 241 · prototype

```
int webrtc::AudioCodingModule::GetTargetBitrate() const
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2006998"></a>

## webrtc::AudioDecodingCallStats::AudioDecodingCallStats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/include/audio_coding_module_typedefs.h, строка 54 · function

```
webrtc::AudioDecodingCallStats::AudioDecodingCallStats()
```

AST · строки 54–62

```
55 Инициализирует — : calls_to_silence_generator(0), calls_to_neteq(0), decoded_normal(0), decoded_neteq_plc(0), decoded_codec_plc(0), decoded_cng(0), decoded_plc_cng(0), decoded_muted_output(0)
62 Пустое тело функции.
```

<a id="sym-2006999"></a>

## webrtc::Accelerate::Accelerate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/accelerate.h, строка 30 · function

```
webrtc::Accelerate::Accelerate(int sample_rate_hz,size_t num_channels,const BackgroundNoise & background_noise)
```

AST · строки 30–33

```
33 Инициализирует — : TimeStretch(sample_rate_hz, num_channels, background_noise)
33 Пустое тело функции.
```

<a id="sym-2007000"></a>

## webrtc::Accelerate::Accelerate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/accelerate.h, строка 35 · prototype

```
webrtc::Accelerate::Accelerate(const Accelerate &)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

