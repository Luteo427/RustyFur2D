# Записи 2008001–2009000

[По модулям](README.md) · [Предыдущий том](symbols-2008.md) · [Следующий том](symbols-2010.md)

<a id="sym-2008001"></a>

## webrtc::TestAllCodecs::~TestAllCodecs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestAllCodecs.h, строка 52 · prototype

```
webrtc::TestAllCodecs::~TestAllCodecs()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008002"></a>

## webrtc::TestAllCodecs::Perform

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestAllCodecs.h, строка 54 · prototype

```
void webrtc::TestAllCodecs::Perform()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008003"></a>

## webrtc::TestAllCodecs::RegisterSendCodec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestAllCodecs.h, строка 61 · prototype

```
void webrtc::TestAllCodecs::RegisterSendCodec(char side,char * codec_name,int32_t sampling_freq_hz,int rate,int packet_size,size_t extra_byte)
```

Комментарий исходника

```
The default value of '-1' indicates that the registration is based only on
codec name, and a sampling frequency matching is not required.
This is useful for codecs which support several sampling frequency.
Note! Only mono mode is tested in this test.
```

<a id="sym-2008004"></a>

## webrtc::TestAllCodecs::Run

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestAllCodecs.h, строка 68 · prototype

```
void webrtc::TestAllCodecs::Run(TestPack * channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008005"></a>

## webrtc::TestAllCodecs::OpenOutFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestAllCodecs.h, строка 69 · prototype

```
void webrtc::TestAllCodecs::OpenOutFile(int test_number)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008006"></a>

## webrtc::TestRedFec::TestRedFec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestRedFec.h, строка 28 · prototype

```
webrtc::TestRedFec::TestRedFec()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008007"></a>

## webrtc::TestRedFec::~TestRedFec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestRedFec.h, строка 29 · prototype

```
webrtc::TestRedFec::~TestRedFec()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008008"></a>

## webrtc::TestRedFec::Perform

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestRedFec.h, строка 31 · prototype

```
void webrtc::TestRedFec::Perform()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008009"></a>

## webrtc::TestRedFec::RegisterSendCodec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestRedFec.h, строка 34 · prototype

```
void webrtc::TestRedFec::RegisterSendCodec(const std::unique_ptr<AudioCodingModule> & acm,const SdpAudioFormat & codec_format,absl::optional<Vad::Aggressiveness> vad_mode,bool use_red)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008010"></a>

## webrtc::TestRedFec::Run

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestRedFec.h, строка 38 · prototype

```
void webrtc::TestRedFec::Run()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008011"></a>

## webrtc::TestRedFec::OpenOutFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestRedFec.h, строка 39 · prototype

```
void webrtc::TestRedFec::OpenOutFile(int16_t testNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008012"></a>

## webrtc::TestPackStereo::TestPackStereo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestStereo.h, строка 29 · prototype

```
webrtc::TestPackStereo::TestPackStereo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008013"></a>

## webrtc::TestPackStereo::~TestPackStereo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestStereo.h, строка 30 · prototype

```
webrtc::TestPackStereo::~TestPackStereo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008014"></a>

## webrtc::TestPackStereo::RegisterReceiverACM

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestStereo.h, строка 32 · prototype

```
void webrtc::TestPackStereo::RegisterReceiverACM(AudioCodingModule * acm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008015"></a>

## webrtc::TestPackStereo::SendData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestStereo.h, строка 34 · prototype

```
int32_t webrtc::TestPackStereo::SendData(AudioFrameType frame_type,uint8_t payload_type,uint32_t timestamp,const uint8_t * payload_data,size_t payload_size,int64_t absolute_capture_timestamp_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008016"></a>

## webrtc::TestPackStereo::payload_size

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestStereo.h, строка 41 · prototype

```
uint16_t webrtc::TestPackStereo::payload_size()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008017"></a>

## webrtc::TestPackStereo::timestamp_diff

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestStereo.h, строка 42 · prototype

```
uint32_t webrtc::TestPackStereo::timestamp_diff()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008018"></a>

## webrtc::TestPackStereo::reset_payload_size

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestStereo.h, строка 43 · prototype

```
void webrtc::TestPackStereo::reset_payload_size()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008019"></a>

## webrtc::TestPackStereo::set_codec_mode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestStereo.h, строка 44 · prototype

```
void webrtc::TestPackStereo::set_codec_mode(StereoMonoMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008020"></a>

## webrtc::TestPackStereo::set_lost_packet

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestStereo.h, строка 45 · prototype

```
void webrtc::TestPackStereo::set_lost_packet(bool lost)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008021"></a>

## webrtc::TestStereo::TestStereo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestStereo.h, строка 61 · prototype

```
webrtc::TestStereo::TestStereo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008022"></a>

## webrtc::TestStereo::~TestStereo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestStereo.h, строка 62 · prototype

```
webrtc::TestStereo::~TestStereo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008023"></a>

## webrtc::TestStereo::Perform

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestStereo.h, строка 64 · prototype

```
void webrtc::TestStereo::Perform()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008024"></a>

## webrtc::TestStereo::RegisterSendCodec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestStereo.h, строка 70 · prototype

```
void webrtc::TestStereo::RegisterSendCodec(char side,char * codec_name,int32_t samp_freq_hz,int rate,int pack_size,int channels)
```

Комментарий исходника

```
The default value of '-1' indicates that the registration is based only on
codec name and a sampling frequncy matching is not required. This is useful
for codecs which support several sampling frequency.
```

<a id="sym-2008025"></a>

## webrtc::TestStereo::Run

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestStereo.h, строка 77 · prototype

```
void webrtc::TestStereo::Run(TestPackStereo * channel,int in_channels,int out_channels,int percent_loss=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008026"></a>

## webrtc::TestStereo::OpenOutFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestStereo.h, строка 81 · prototype

```
void webrtc::TestStereo::OpenOutFile(int16_t test_number)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008027"></a>

## webrtc::MonitoringAudioPacketizationCallback::MonitoringAudioPacketizationCallback

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestVADDTX.h, строка 30 · prototype

```
webrtc::MonitoringAudioPacketizationCallback::MonitoringAudioPacketizationCallback(AudioPacketizationCallback * next)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008028"></a>

## webrtc::MonitoringAudioPacketizationCallback::SendData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestVADDTX.h, строка 33 · prototype

```
int32_t webrtc::MonitoringAudioPacketizationCallback::SendData(AudioFrameType frame_type,uint8_t payload_type,uint32_t timestamp,const uint8_t * payload_data,size_t payload_len_bytes,int64_t absolute_capture_timestamp_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008029"></a>

## webrtc::MonitoringAudioPacketizationCallback::PrintStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestVADDTX.h, строка 40 · prototype

```
void webrtc::MonitoringAudioPacketizationCallback::PrintStatistics()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008030"></a>

## webrtc::MonitoringAudioPacketizationCallback::ResetStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestVADDTX.h, строка 41 · prototype

```
void webrtc::MonitoringAudioPacketizationCallback::ResetStatistics()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008031"></a>

## webrtc::MonitoringAudioPacketizationCallback::GetStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestVADDTX.h, строка 42 · prototype

```
void webrtc::MonitoringAudioPacketizationCallback::GetStatistics(uint32_t * stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008032"></a>

## webrtc::TestVadDtx::TestVadDtx

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestVADDTX.h, строка 60 · prototype

```
webrtc::TestVadDtx::TestVadDtx()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008033"></a>

## webrtc::TestVadDtx::RegisterCodec

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestVADDTX.h, строка 64 · prototype

```
bool webrtc::TestVadDtx::RegisterCodec(const SdpAudioFormat & codec_format,absl::optional<Vad::Aggressiveness> vad_mode)
```

Комментарий исходника

```
Returns true iff CN was added.
```

<a id="sym-2008034"></a>

## webrtc::TestVadDtx::Run

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestVADDTX.h, строка 77 · prototype

```
void webrtc::TestVadDtx::Run(absl::string_view in_filename,int frequency,int channels,absl::string_view out_filename,bool append,const int * expects)
```

Комментарий исходника

```
Encoding a file and see if the numbers that various packets occur follow
the expectation. Saves result to a file.
expects[x] means
-1 : do not care,
0  : there have been no packets of type `x`,
1  : there have been packets of type `x`,
with `x` indicates the following packet types
0 - kEmptyFrame
1 - kAudioFrameSpeech
2 - kAudioFrameCN
```

<a id="sym-2008035"></a>

## webrtc::TestWebRtcVadDtx::TestWebRtcVadDtx

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestVADDTX.h, строка 96 · prototype

```
webrtc::TestWebRtcVadDtx::TestWebRtcVadDtx()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008036"></a>

## webrtc::TestWebRtcVadDtx::Perform

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestVADDTX.h, строка 98 · prototype

```
void webrtc::TestWebRtcVadDtx::Perform()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008037"></a>

## webrtc::TestWebRtcVadDtx::RunTestCases

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestVADDTX.h, строка 101 · prototype

```
void webrtc::TestWebRtcVadDtx::RunTestCases(const SdpAudioFormat & codec_format)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008038"></a>

## webrtc::TestWebRtcVadDtx::Test

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestVADDTX.h, строка 102 · prototype

```
void webrtc::TestWebRtcVadDtx::Test(bool new_outfile,bool expect_dtx_enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008039"></a>

## webrtc::TestOpusDtx::Perform

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestVADDTX.h, строка 110 · prototype

```
void webrtc::TestOpusDtx::Perform()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008040"></a>

## webrtc::TwoWayCommunication::TwoWayCommunication

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TwoWayCommunication.h, строка 26 · prototype

```
webrtc::TwoWayCommunication::TwoWayCommunication()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008041"></a>

## webrtc::TwoWayCommunication::~TwoWayCommunication

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TwoWayCommunication.h, строка 27 · prototype

```
webrtc::TwoWayCommunication::~TwoWayCommunication()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008042"></a>

## webrtc::TwoWayCommunication::Perform

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TwoWayCommunication.h, строка 29 · prototype

```
void webrtc::TwoWayCommunication::Perform()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008043"></a>

## webrtc::TwoWayCommunication::SetUpAutotest

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TwoWayCommunication.h, строка 32 · prototype

```
void webrtc::TwoWayCommunication::SetUpAutotest(AudioEncoderFactory * const encoder_factory,const SdpAudioFormat & format1,int payload_type1,const SdpAudioFormat & format2,int payload_type2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008044"></a>

## webrtc::ISACTest::ISACTest

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/iSACTest.h, строка 35 · prototype

```
webrtc::ISACTest::ISACTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008045"></a>

## webrtc::ISACTest::~ISACTest

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/iSACTest.h, строка 36 · prototype

```
webrtc::ISACTest::~ISACTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008046"></a>

## webrtc::ISACTest::Perform

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/iSACTest.h, строка 38 · prototype

```
void webrtc::ISACTest::Perform()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008047"></a>

## webrtc::ISACTest::Setup

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/iSACTest.h, строка 41 · prototype

```
void webrtc::ISACTest::Setup()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008048"></a>

## webrtc::ISACTest::Run10ms

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/iSACTest.h, строка 43 · prototype

```
void webrtc::ISACTest::Run10ms()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008049"></a>

## webrtc::ISACTest::EncodeDecode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/iSACTest.h, строка 45 · prototype

```
void webrtc::ISACTest::EncodeDecode(int testNr,ACMTestISACConfig & wbISACConfig,ACMTestISACConfig & swbISACConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008050"></a>

## webrtc::ISACTest::SwitchingSamplingRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/iSACTest.h, строка 49 · prototype

```
void webrtc::ISACTest::SwitchingSamplingRate(int testNr,int maxSampRateChange)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008051"></a>

## webrtc::OpusTest::OpusTest

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/opus_test.h, строка 27 · prototype

```
webrtc::OpusTest::OpusTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008052"></a>

## webrtc::OpusTest::~OpusTest

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/opus_test.h, строка 28 · prototype

```
webrtc::OpusTest::~OpusTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008053"></a>

## webrtc::OpusTest::Perform

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/opus_test.h, строка 30 · prototype

```
void webrtc::OpusTest::Perform()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008054"></a>

## webrtc::OpusTest::Run

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/opus_test.h, строка 33 · prototype

```
void webrtc::OpusTest::Run(TestPackStereo * channel,size_t channels,int bitrate,size_t frame_length,int percent_loss=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008055"></a>

## webrtc::OpusTest::OpenOutFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/opus_test.h, строка 39 · prototype

```
void webrtc::OpusTest::OpenOutFile(int test_number)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008056"></a>

## webrtc::AudioDeviceBuffer::Stats::ResetRecStats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 45 · function

```
void webrtc::AudioDeviceBuffer::Stats::ResetRecStats()
```

AST · строки 45–49

```
46 Записывает в rec_callbacks значение 0
47 Записывает в rec_samples значение 0
48 Записывает в max_rec_level значение 0
```

<a id="sym-2008057"></a>

## webrtc::AudioDeviceBuffer::Stats::ResetPlayStats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 51 · function

```
void webrtc::AudioDeviceBuffer::Stats::ResetPlayStats()
```

AST · строки 51–55

```
52 Записывает в play_callbacks значение 0
53 Записывает в play_samples значение 0
54 Записывает в max_play_level значение 0
```

<a id="sym-2008058"></a>

## webrtc::AudioDeviceBuffer::AudioDeviceBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 81 · prototype

```
webrtc::AudioDeviceBuffer::AudioDeviceBuffer(TaskQueueFactory * task_queue_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008059"></a>

## webrtc::AudioDeviceBuffer::~AudioDeviceBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 82 · prototype

```
webrtc::AudioDeviceBuffer::~AudioDeviceBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008060"></a>

## webrtc::AudioDeviceBuffer::RegisterAudioCallback

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 84 · prototype

```
int32_t webrtc::AudioDeviceBuffer::RegisterAudioCallback(AudioTransport * audio_callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008061"></a>

## webrtc::AudioDeviceBuffer::StartPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 86 · prototype

```
void webrtc::AudioDeviceBuffer::StartPlayout()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008062"></a>

## webrtc::AudioDeviceBuffer::StartRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 87 · prototype

```
void webrtc::AudioDeviceBuffer::StartRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008063"></a>

## webrtc::AudioDeviceBuffer::StopPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 88 · prototype

```
void webrtc::AudioDeviceBuffer::StopPlayout()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008064"></a>

## webrtc::AudioDeviceBuffer::StopRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 89 · prototype

```
void webrtc::AudioDeviceBuffer::StopRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008065"></a>

## webrtc::AudioDeviceBuffer::SetRecordingSampleRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 91 · prototype

```
int32_t webrtc::AudioDeviceBuffer::SetRecordingSampleRate(uint32_t fsHz)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008066"></a>

## webrtc::AudioDeviceBuffer::SetPlayoutSampleRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 92 · prototype

```
int32_t webrtc::AudioDeviceBuffer::SetPlayoutSampleRate(uint32_t fsHz)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008067"></a>

## webrtc::AudioDeviceBuffer::RecordingSampleRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 93 · prototype

```
uint32_t webrtc::AudioDeviceBuffer::RecordingSampleRate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008068"></a>

## webrtc::AudioDeviceBuffer::PlayoutSampleRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 94 · prototype

```
uint32_t webrtc::AudioDeviceBuffer::PlayoutSampleRate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008069"></a>

## webrtc::AudioDeviceBuffer::SetRecordingChannels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 96 · prototype

```
int32_t webrtc::AudioDeviceBuffer::SetRecordingChannels(size_t channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008070"></a>

## webrtc::AudioDeviceBuffer::SetPlayoutChannels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 97 · prototype

```
int32_t webrtc::AudioDeviceBuffer::SetPlayoutChannels(size_t channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008071"></a>

## webrtc::AudioDeviceBuffer::RecordingChannels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 98 · prototype

```
size_t webrtc::AudioDeviceBuffer::RecordingChannels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008072"></a>

## webrtc::AudioDeviceBuffer::PlayoutChannels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 99 · prototype

```
size_t webrtc::AudioDeviceBuffer::PlayoutChannels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008073"></a>

## webrtc::AudioDeviceBuffer::SetRecordedBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 102 · prototype

```
int32_t webrtc::AudioDeviceBuffer::SetRecordedBuffer(const void * audio_buffer,size_t samples_per_channel)
```

Комментарий исходника

```
TODO(bugs.webrtc.org/13621) Deprecate this function
```

<a id="sym-2008074"></a>

## webrtc::AudioDeviceBuffer::SetRecordedBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 105 · prototype

```
int32_t webrtc::AudioDeviceBuffer::SetRecordedBuffer(const void * audio_buffer,size_t samples_per_channel,int64_t capture_timestamp_ns)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008075"></a>

## webrtc::AudioDeviceBuffer::SetVQEData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 108 · prototype

```
void webrtc::AudioDeviceBuffer::SetVQEData(int play_delay_ms,int rec_delay_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008076"></a>

## webrtc::AudioDeviceBuffer::DeliverRecordedData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 109 · prototype

```
int32_t webrtc::AudioDeviceBuffer::DeliverRecordedData()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008077"></a>

## webrtc::AudioDeviceBuffer::NewMicLevel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 110 · prototype

```
uint32_t webrtc::AudioDeviceBuffer::NewMicLevel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008078"></a>

## webrtc::AudioDeviceBuffer::RequestPlayoutData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 112 · prototype

```
int32_t webrtc::AudioDeviceBuffer::RequestPlayoutData(size_t samples_per_channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008079"></a>

## webrtc::AudioDeviceBuffer::GetPlayoutData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 113 · prototype

```
int32_t webrtc::AudioDeviceBuffer::GetPlayoutData(void * audio_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008080"></a>

## webrtc::AudioDeviceBuffer::SetTypingStatus

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 115 · prototype

```
int32_t webrtc::AudioDeviceBuffer::SetTypingStatus(bool typing_status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008081"></a>

## webrtc::AudioDeviceBuffer::StartPeriodicLogging

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 119 · prototype

```
void webrtc::AudioDeviceBuffer::StartPeriodicLogging()
```

Комментарий исходника

```
Starts/stops periodic logging of audio stats.
```

<a id="sym-2008082"></a>

## webrtc::AudioDeviceBuffer::StopPeriodicLogging

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 120 · prototype

```
void webrtc::AudioDeviceBuffer::StopPeriodicLogging()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008083"></a>

## webrtc::AudioDeviceBuffer::LogStats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 128 · prototype

```
void webrtc::AudioDeviceBuffer::LogStats(LogState state)
```

Комментарий исходника

```
Called periodically on the internal thread created by the TaskQueue.
Updates some stats but dooes it on the task queue to ensure that access of
members is serialized hence avoiding usage of locks.
state = LOG_START => members are initialized and the timer starts.
state = LOG_STOP => no logs are printed and the timer stops.
state = LOG_ACTIVE => logs are printed and the timer is kept alive.
```

<a id="sym-2008084"></a>

## webrtc::AudioDeviceBuffer::UpdateRecStats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 132 · prototype

```
void webrtc::AudioDeviceBuffer::UpdateRecStats(int16_t max_abs,size_t samples_per_channel)
```

Комментарий исходника

```
Updates counters in each play/record callback. These counters are later
(periodically) read by LogStats() using a lock.
```

<a id="sym-2008085"></a>

## webrtc::AudioDeviceBuffer::UpdatePlayStats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 133 · prototype

```
void webrtc::AudioDeviceBuffer::UpdatePlayStats(int16_t max_abs,size_t samples_per_channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008086"></a>

## webrtc::AudioDeviceBuffer::ResetRecStats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 137 · prototype

```
void webrtc::AudioDeviceBuffer::ResetRecStats()
```

Комментарий исходника

```
Clears all members tracking stats for recording and playout.
These methods both run on the task queue.
```

<a id="sym-2008087"></a>

## webrtc::AudioDeviceBuffer::ResetPlayStats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 138 · prototype

```
void webrtc::AudioDeviceBuffer::ResetPlayStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008088"></a>

## webrtc::AudioDeviceBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 177 · prototype

```
bool playing_ webrtc::AudioDeviceBuffer::RTC_GUARDED_BY(main_thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Keeps track of if playout/recording are active or not. A combination
of these states are used to determine when to start and stop the timer.
Only used on the creating thread and not used to control any media flow.
```

<a id="sym-2008089"></a>

## webrtc::AudioDeviceBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 178 · prototype

```
bool recording_ webrtc::AudioDeviceBuffer::RTC_GUARDED_BY(main_thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2008090"></a>

## webrtc::AudioDeviceBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 200 · prototype

```
size_t num_stat_reports_ webrtc::AudioDeviceBuffer::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Counts number of times LogStats() has been called.
```

<a id="sym-2008091"></a>

## webrtc::AudioDeviceBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 203 · prototype

```
int64_t last_timer_task_time_ webrtc::AudioDeviceBuffer::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Time stamp of last timer task (drives logging).
```

<a id="sym-2008092"></a>

## webrtc::AudioDeviceBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 211 · prototype

```
int64_t play_start_time_ webrtc::AudioDeviceBuffer::RTC_GUARDED_BY(main_thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Time stamps of when playout and recording starts.
```

<a id="sym-2008093"></a>

## webrtc::AudioDeviceBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 212 · prototype

```
int64_t rec_start_time_ webrtc::AudioDeviceBuffer::RTC_GUARDED_BY(main_thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2008094"></a>

## webrtc::AudioDeviceBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 215 · prototype

```
Stats stats_ webrtc::AudioDeviceBuffer::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Contains counters for playout and recording statistics.
```

<a id="sym-2008095"></a>

## webrtc::AudioDeviceBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 219 · prototype

```
Stats last_stats_ webrtc::AudioDeviceBuffer::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Stores current stats at each timer task. Used to calculate differences
between two successive timer events.
```

<a id="sym-2008096"></a>

## webrtc::AudioDeviceBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_buffer.h, строка 229 · prototype

```
bool log_stats_ webrtc::AudioDeviceBuffer::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Set to true when logging of audio stats is enabled for the first time in
StartPeriodicLogging() and set to false by StopPeriodicLogging().
Setting this member to false prevents (possiby invalid) log messages from
being printed in the LogStats() task.
```

<a id="sym-2008097"></a>

## webrtc::AudioDeviceGeneric::ActiveAudioLayer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 35 · prototype

```
int32_t webrtc::AudioDeviceGeneric::ActiveAudioLayer(AudioDeviceModule::AudioLayer & audioLayer) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008098"></a>

## webrtc::AudioDeviceGeneric::Init

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 39 · prototype

```
InitStatus webrtc::AudioDeviceGeneric::Init()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008099"></a>

## webrtc::AudioDeviceGeneric::Terminate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 40 · prototype

```
int32_t webrtc::AudioDeviceGeneric::Terminate()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008100"></a>

## webrtc::AudioDeviceGeneric::Initialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 41 · prototype

```
bool webrtc::AudioDeviceGeneric::Initialized() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008101"></a>

## webrtc::AudioDeviceGeneric::PlayoutDevices

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 44 · prototype

```
int16_t webrtc::AudioDeviceGeneric::PlayoutDevices()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008102"></a>

## webrtc::AudioDeviceGeneric::RecordingDevices

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 45 · prototype

```
int16_t webrtc::AudioDeviceGeneric::RecordingDevices()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008103"></a>

## webrtc::AudioDeviceGeneric::PlayoutDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 46 · prototype

```
int32_t webrtc::AudioDeviceGeneric::PlayoutDeviceName(uint16_t index,char name[kAdmMaxDeviceNameSize],char guid[kAdmMaxGuidSize])
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008104"></a>

## webrtc::AudioDeviceGeneric::RecordingDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 49 · prototype

```
int32_t webrtc::AudioDeviceGeneric::RecordingDeviceName(uint16_t index,char name[kAdmMaxDeviceNameSize],char guid[kAdmMaxGuidSize])
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008105"></a>

## webrtc::AudioDeviceGeneric::SetPlayoutDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 54 · prototype

```
int32_t webrtc::AudioDeviceGeneric::SetPlayoutDevice(uint16_t index)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008106"></a>

## webrtc::AudioDeviceGeneric::SetPlayoutDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 55 · prototype

```
int32_t webrtc::AudioDeviceGeneric::SetPlayoutDevice(AudioDeviceModule::WindowsDeviceType device)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008107"></a>

## webrtc::AudioDeviceGeneric::SetRecordingDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 57 · prototype

```
int32_t webrtc::AudioDeviceGeneric::SetRecordingDevice(uint16_t index)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008108"></a>

## webrtc::AudioDeviceGeneric::SetRecordingDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 58 · prototype

```
int32_t webrtc::AudioDeviceGeneric::SetRecordingDevice(AudioDeviceModule::WindowsDeviceType device)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008109"></a>

## webrtc::AudioDeviceGeneric::PlayoutIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 62 · prototype

```
int32_t webrtc::AudioDeviceGeneric::PlayoutIsAvailable(bool & available)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008110"></a>

## webrtc::AudioDeviceGeneric::InitPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 63 · prototype

```
int32_t webrtc::AudioDeviceGeneric::InitPlayout()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008111"></a>

## webrtc::AudioDeviceGeneric::PlayoutIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 64 · prototype

```
bool webrtc::AudioDeviceGeneric::PlayoutIsInitialized() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008112"></a>

## webrtc::AudioDeviceGeneric::RecordingIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 65 · prototype

```
int32_t webrtc::AudioDeviceGeneric::RecordingIsAvailable(bool & available)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008113"></a>

## webrtc::AudioDeviceGeneric::InitRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 66 · prototype

```
int32_t webrtc::AudioDeviceGeneric::InitRecording()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008114"></a>

## webrtc::AudioDeviceGeneric::RecordingIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 67 · prototype

```
bool webrtc::AudioDeviceGeneric::RecordingIsInitialized() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008115"></a>

## webrtc::AudioDeviceGeneric::StartPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 70 · prototype

```
int32_t webrtc::AudioDeviceGeneric::StartPlayout()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008116"></a>

## webrtc::AudioDeviceGeneric::StopPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 71 · prototype

```
int32_t webrtc::AudioDeviceGeneric::StopPlayout()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008117"></a>

## webrtc::AudioDeviceGeneric::Playing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 72 · prototype

```
bool webrtc::AudioDeviceGeneric::Playing() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008118"></a>

## webrtc::AudioDeviceGeneric::StartRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 73 · prototype

```
int32_t webrtc::AudioDeviceGeneric::StartRecording()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008119"></a>

## webrtc::AudioDeviceGeneric::StopRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 74 · prototype

```
int32_t webrtc::AudioDeviceGeneric::StopRecording()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008120"></a>

## webrtc::AudioDeviceGeneric::Recording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 75 · prototype

```
bool webrtc::AudioDeviceGeneric::Recording() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008121"></a>

## webrtc::AudioDeviceGeneric::InitSpeaker

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 78 · prototype

```
int32_t webrtc::AudioDeviceGeneric::InitSpeaker()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008122"></a>

## webrtc::AudioDeviceGeneric::SpeakerIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 79 · prototype

```
bool webrtc::AudioDeviceGeneric::SpeakerIsInitialized() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008123"></a>

## webrtc::AudioDeviceGeneric::InitMicrophone

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 80 · prototype

```
int32_t webrtc::AudioDeviceGeneric::InitMicrophone()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008124"></a>

## webrtc::AudioDeviceGeneric::MicrophoneIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 81 · prototype

```
bool webrtc::AudioDeviceGeneric::MicrophoneIsInitialized() const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008125"></a>

## webrtc::AudioDeviceGeneric::SpeakerVolumeIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 84 · prototype

```
int32_t webrtc::AudioDeviceGeneric::SpeakerVolumeIsAvailable(bool & available)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008126"></a>

## webrtc::AudioDeviceGeneric::SetSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 85 · prototype

```
int32_t webrtc::AudioDeviceGeneric::SetSpeakerVolume(uint32_t volume)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008127"></a>

## webrtc::AudioDeviceGeneric::SpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 86 · prototype

```
int32_t webrtc::AudioDeviceGeneric::SpeakerVolume(uint32_t & volume) const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008128"></a>

## webrtc::AudioDeviceGeneric::MaxSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 87 · prototype

```
int32_t webrtc::AudioDeviceGeneric::MaxSpeakerVolume(uint32_t & maxVolume) const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008129"></a>

## webrtc::AudioDeviceGeneric::MinSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 88 · prototype

```
int32_t webrtc::AudioDeviceGeneric::MinSpeakerVolume(uint32_t & minVolume) const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008130"></a>

## webrtc::AudioDeviceGeneric::MicrophoneVolumeIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 91 · prototype

```
int32_t webrtc::AudioDeviceGeneric::MicrophoneVolumeIsAvailable(bool & available)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008131"></a>

## webrtc::AudioDeviceGeneric::SetMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 92 · prototype

```
int32_t webrtc::AudioDeviceGeneric::SetMicrophoneVolume(uint32_t volume)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008132"></a>

## webrtc::AudioDeviceGeneric::MicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 93 · prototype

```
int32_t webrtc::AudioDeviceGeneric::MicrophoneVolume(uint32_t & volume) const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008133"></a>

## webrtc::AudioDeviceGeneric::MaxMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 94 · prototype

```
int32_t webrtc::AudioDeviceGeneric::MaxMicrophoneVolume(uint32_t & maxVolume) const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008134"></a>

## webrtc::AudioDeviceGeneric::MinMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 95 · prototype

```
int32_t webrtc::AudioDeviceGeneric::MinMicrophoneVolume(uint32_t & minVolume) const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008135"></a>

## webrtc::AudioDeviceGeneric::SpeakerMuteIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 98 · prototype

```
int32_t webrtc::AudioDeviceGeneric::SpeakerMuteIsAvailable(bool & available)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008136"></a>

## webrtc::AudioDeviceGeneric::SetSpeakerMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 99 · prototype

```
int32_t webrtc::AudioDeviceGeneric::SetSpeakerMute(bool enable)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008137"></a>

## webrtc::AudioDeviceGeneric::SpeakerMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 100 · prototype

```
int32_t webrtc::AudioDeviceGeneric::SpeakerMute(bool & enabled) const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008138"></a>

## webrtc::AudioDeviceGeneric::MicrophoneMuteIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 103 · prototype

```
int32_t webrtc::AudioDeviceGeneric::MicrophoneMuteIsAvailable(bool & available)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008139"></a>

## webrtc::AudioDeviceGeneric::SetMicrophoneMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 104 · prototype

```
int32_t webrtc::AudioDeviceGeneric::SetMicrophoneMute(bool enable)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008140"></a>

## webrtc::AudioDeviceGeneric::MicrophoneMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 105 · prototype

```
int32_t webrtc::AudioDeviceGeneric::MicrophoneMute(bool & enabled) const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008141"></a>

## webrtc::AudioDeviceGeneric::StereoPlayoutIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 108 · prototype

```
int32_t webrtc::AudioDeviceGeneric::StereoPlayoutIsAvailable(bool & available)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008142"></a>

## webrtc::AudioDeviceGeneric::SetStereoPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 109 · prototype

```
int32_t webrtc::AudioDeviceGeneric::SetStereoPlayout(bool enable)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008143"></a>

## webrtc::AudioDeviceGeneric::StereoPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 110 · prototype

```
int32_t webrtc::AudioDeviceGeneric::StereoPlayout(bool & enabled) const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008144"></a>

## webrtc::AudioDeviceGeneric::StereoRecordingIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 111 · prototype

```
int32_t webrtc::AudioDeviceGeneric::StereoRecordingIsAvailable(bool & available)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008145"></a>

## webrtc::AudioDeviceGeneric::SetStereoRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 112 · prototype

```
int32_t webrtc::AudioDeviceGeneric::SetStereoRecording(bool enable)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008146"></a>

## webrtc::AudioDeviceGeneric::StereoRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 113 · prototype

```
int32_t webrtc::AudioDeviceGeneric::StereoRecording(bool & enabled) const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008147"></a>

## webrtc::AudioDeviceGeneric::PlayoutDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 116 · prototype

```
int32_t webrtc::AudioDeviceGeneric::PlayoutDelay(uint16_t & delayMS) const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008148"></a>

## webrtc::AudioDeviceGeneric::BuiltInAECIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 119 · prototype

```
bool webrtc::AudioDeviceGeneric::BuiltInAECIsAvailable() const
```

Комментарий исходника

```
Android only
```

<a id="sym-2008149"></a>

## webrtc::AudioDeviceGeneric::BuiltInAGCIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 120 · prototype

```
bool webrtc::AudioDeviceGeneric::BuiltInAGCIsAvailable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008150"></a>

## webrtc::AudioDeviceGeneric::BuiltInNSIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 121 · prototype

```
bool webrtc::AudioDeviceGeneric::BuiltInNSIsAvailable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008151"></a>

## webrtc::AudioDeviceGeneric::EnableBuiltInAEC

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 124 · prototype

```
int32_t webrtc::AudioDeviceGeneric::EnableBuiltInAEC(bool enable)
```

Комментарий исходника

```
Windows Core Audio and Android only.
```

<a id="sym-2008152"></a>

## webrtc::AudioDeviceGeneric::EnableBuiltInAGC

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 125 · prototype

```
int32_t webrtc::AudioDeviceGeneric::EnableBuiltInAGC(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008153"></a>

## webrtc::AudioDeviceGeneric::EnableBuiltInNS

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 126 · prototype

```
int32_t webrtc::AudioDeviceGeneric::EnableBuiltInNS(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008154"></a>

## webrtc::AudioDeviceGeneric::GetPlayoutUnderrunCount

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 129 · prototype

```
int32_t webrtc::AudioDeviceGeneric::GetPlayoutUnderrunCount() const
```

Комментарий исходника

```
Play underrun count.
```

<a id="sym-2008155"></a>

## webrtc::AudioDeviceGeneric::GetPlayoutAudioParameters

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 134 · prototype

```
int webrtc::AudioDeviceGeneric::GetPlayoutAudioParameters(AudioParameters * params) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008156"></a>

## webrtc::AudioDeviceGeneric::GetRecordAudioParameters

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 135 · prototype

```
int webrtc::AudioDeviceGeneric::GetRecordAudioParameters(AudioParameters * params) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008157"></a>

## webrtc::AudioDeviceGeneric::AttachAudioBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 138 · prototype

```
void webrtc::AudioDeviceGeneric::AttachAudioBuffer(AudioDeviceBuffer * audioBuffer)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008158"></a>

## webrtc::AudioDeviceGeneric::~AudioDeviceGeneric

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_generic.h, строка 140 · function

```
webrtc::AudioDeviceGeneric::~AudioDeviceGeneric()
```

AST · строки 140–140

```
140 Пустое тело функции.
```

<a id="sym-2008159"></a>

## webrtc::AudioDeviceModuleImpl::CheckPlatform

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 41 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::CheckPlatform()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008160"></a>

## webrtc::AudioDeviceModuleImpl::CreatePlatformSpecificObjects

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 42 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::CreatePlatformSpecificObjects()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008161"></a>

## webrtc::AudioDeviceModuleImpl::AttachAudioBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 43 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::AttachAudioBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008162"></a>

## webrtc::AudioDeviceModuleImpl::AudioDeviceModuleImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 45 · prototype

```
webrtc::AudioDeviceModuleImpl::AudioDeviceModuleImpl(AudioLayer audio_layer,TaskQueueFactory * task_queue_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008163"></a>

## webrtc::AudioDeviceModuleImpl::ActiveAudioLayer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 50 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::ActiveAudioLayer(AudioLayer * audioLayer) const
```

Комментарий исходника

```
Retrieve the currently utilized audio layer
```

<a id="sym-2008164"></a>

## webrtc::AudioDeviceModuleImpl::RegisterAudioCallback

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 53 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::RegisterAudioCallback(AudioTransport * audioCallback)
```

Комментарий исходника

```
Full-duplex transportation of PCM audio
```

<a id="sym-2008165"></a>

## webrtc::AudioDeviceModuleImpl::Init

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 56 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::Init()
```

Комментарий исходника

```
Main initializaton and termination
```

<a id="sym-2008166"></a>

## webrtc::AudioDeviceModuleImpl::Terminate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 57 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::Terminate()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008167"></a>

## webrtc::AudioDeviceModuleImpl::Initialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 58 · prototype

```
bool webrtc::AudioDeviceModuleImpl::Initialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008168"></a>

## webrtc::AudioDeviceModuleImpl::PlayoutDevices

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 61 · prototype

```
int16_t webrtc::AudioDeviceModuleImpl::PlayoutDevices()
```

Комментарий исходника

```
Device enumeration
```

<a id="sym-2008169"></a>

## webrtc::AudioDeviceModuleImpl::RecordingDevices

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 62 · prototype

```
int16_t webrtc::AudioDeviceModuleImpl::RecordingDevices()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008170"></a>

## webrtc::AudioDeviceModuleImpl::PlayoutDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 63 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::PlayoutDeviceName(uint16_t index,char name[kAdmMaxDeviceNameSize],char guid[kAdmMaxGuidSize])
```

Реализация для этой записи пока не установлена.

<a id="sym-2008171"></a>

## webrtc::AudioDeviceModuleImpl::RecordingDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 66 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::RecordingDeviceName(uint16_t index,char name[kAdmMaxDeviceNameSize],char guid[kAdmMaxGuidSize])
```

Реализация для этой записи пока не установлена.

<a id="sym-2008172"></a>

## webrtc::AudioDeviceModuleImpl::SetPlayoutDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 71 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::SetPlayoutDevice(uint16_t index)
```

Комментарий исходника

```
Device selection
```

<a id="sym-2008173"></a>

## webrtc::AudioDeviceModuleImpl::SetPlayoutDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 72 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::SetPlayoutDevice(WindowsDeviceType device)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008174"></a>

## webrtc::AudioDeviceModuleImpl::SetRecordingDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 73 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::SetRecordingDevice(uint16_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008175"></a>

## webrtc::AudioDeviceModuleImpl::SetRecordingDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 74 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::SetRecordingDevice(WindowsDeviceType device)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008176"></a>

## webrtc::AudioDeviceModuleImpl::PlayoutIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 77 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::PlayoutIsAvailable(bool * available)
```

Комментарий исходника

```
Audio transport initialization
```

<a id="sym-2008177"></a>

## webrtc::AudioDeviceModuleImpl::InitPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 78 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::InitPlayout()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008178"></a>

## webrtc::AudioDeviceModuleImpl::PlayoutIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 79 · prototype

```
bool webrtc::AudioDeviceModuleImpl::PlayoutIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008179"></a>

## webrtc::AudioDeviceModuleImpl::RecordingIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 80 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::RecordingIsAvailable(bool * available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008180"></a>

## webrtc::AudioDeviceModuleImpl::InitRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 81 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::InitRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008181"></a>

## webrtc::AudioDeviceModuleImpl::RecordingIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 82 · prototype

```
bool webrtc::AudioDeviceModuleImpl::RecordingIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008182"></a>

## webrtc::AudioDeviceModuleImpl::StartPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 85 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::StartPlayout()
```

Комментарий исходника

```
Audio transport control
```

<a id="sym-2008183"></a>

## webrtc::AudioDeviceModuleImpl::StopPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 86 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::StopPlayout()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008184"></a>

## webrtc::AudioDeviceModuleImpl::Playing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 87 · prototype

```
bool webrtc::AudioDeviceModuleImpl::Playing() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008185"></a>

## webrtc::AudioDeviceModuleImpl::StartRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 88 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::StartRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008186"></a>

## webrtc::AudioDeviceModuleImpl::StopRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 89 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::StopRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008187"></a>

## webrtc::AudioDeviceModuleImpl::Recording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 90 · prototype

```
bool webrtc::AudioDeviceModuleImpl::Recording() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008188"></a>

## webrtc::AudioDeviceModuleImpl::InitSpeaker

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 93 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::InitSpeaker()
```

Комментарий исходника

```
Audio mixer initialization
```

<a id="sym-2008189"></a>

## webrtc::AudioDeviceModuleImpl::SpeakerIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 94 · prototype

```
bool webrtc::AudioDeviceModuleImpl::SpeakerIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008190"></a>

## webrtc::AudioDeviceModuleImpl::InitMicrophone

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 95 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::InitMicrophone()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008191"></a>

## webrtc::AudioDeviceModuleImpl::MicrophoneIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 96 · prototype

```
bool webrtc::AudioDeviceModuleImpl::MicrophoneIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008192"></a>

## webrtc::AudioDeviceModuleImpl::SpeakerVolumeIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 99 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::SpeakerVolumeIsAvailable(bool * available)
```

Комментарий исходника

```
Speaker volume controls
```

<a id="sym-2008193"></a>

## webrtc::AudioDeviceModuleImpl::SetSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 100 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::SetSpeakerVolume(uint32_t volume)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008194"></a>

## webrtc::AudioDeviceModuleImpl::SpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 101 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::SpeakerVolume(uint32_t * volume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008195"></a>

## webrtc::AudioDeviceModuleImpl::MaxSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 102 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::MaxSpeakerVolume(uint32_t * maxVolume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008196"></a>

## webrtc::AudioDeviceModuleImpl::MinSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 103 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::MinSpeakerVolume(uint32_t * minVolume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008197"></a>

## webrtc::AudioDeviceModuleImpl::MicrophoneVolumeIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 106 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::MicrophoneVolumeIsAvailable(bool * available)
```

Комментарий исходника

```
Microphone volume controls
```

<a id="sym-2008198"></a>

## webrtc::AudioDeviceModuleImpl::SetMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 107 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::SetMicrophoneVolume(uint32_t volume)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008199"></a>

## webrtc::AudioDeviceModuleImpl::MicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 108 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::MicrophoneVolume(uint32_t * volume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008200"></a>

## webrtc::AudioDeviceModuleImpl::MaxMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 109 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::MaxMicrophoneVolume(uint32_t * maxVolume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008201"></a>

## webrtc::AudioDeviceModuleImpl::MinMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 110 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::MinMicrophoneVolume(uint32_t * minVolume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008202"></a>

## webrtc::AudioDeviceModuleImpl::SpeakerMuteIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 113 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::SpeakerMuteIsAvailable(bool * available)
```

Комментарий исходника

```
Speaker mute control
```

<a id="sym-2008203"></a>

## webrtc::AudioDeviceModuleImpl::SetSpeakerMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 114 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::SetSpeakerMute(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008204"></a>

## webrtc::AudioDeviceModuleImpl::SpeakerMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 115 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::SpeakerMute(bool * enabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008205"></a>

## webrtc::AudioDeviceModuleImpl::MicrophoneMuteIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 118 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::MicrophoneMuteIsAvailable(bool * available)
```

Комментарий исходника

```
Microphone mute control
```

<a id="sym-2008206"></a>

## webrtc::AudioDeviceModuleImpl::SetMicrophoneMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 119 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::SetMicrophoneMute(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008207"></a>

## webrtc::AudioDeviceModuleImpl::MicrophoneMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 120 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::MicrophoneMute(bool * enabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008208"></a>

## webrtc::AudioDeviceModuleImpl::StereoPlayoutIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 123 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::StereoPlayoutIsAvailable(bool * available) const
```

Комментарий исходника

```
Stereo support
```

<a id="sym-2008209"></a>

## webrtc::AudioDeviceModuleImpl::SetStereoPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 124 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::SetStereoPlayout(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008210"></a>

## webrtc::AudioDeviceModuleImpl::StereoPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 125 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::StereoPlayout(bool * enabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008211"></a>

## webrtc::AudioDeviceModuleImpl::StereoRecordingIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 126 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::StereoRecordingIsAvailable(bool * available) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008212"></a>

## webrtc::AudioDeviceModuleImpl::SetStereoRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 127 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::SetStereoRecording(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008213"></a>

## webrtc::AudioDeviceModuleImpl::StereoRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 128 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::StereoRecording(bool * enabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008214"></a>

## webrtc::AudioDeviceModuleImpl::PlayoutDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 131 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::PlayoutDelay(uint16_t * delayMS) const
```

Комментарий исходника

```
Delay information and control
```

<a id="sym-2008215"></a>

## webrtc::AudioDeviceModuleImpl::BuiltInAECIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 133 · prototype

```
bool webrtc::AudioDeviceModuleImpl::BuiltInAECIsAvailable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008216"></a>

## webrtc::AudioDeviceModuleImpl::EnableBuiltInAEC

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 134 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::EnableBuiltInAEC(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008217"></a>

## webrtc::AudioDeviceModuleImpl::BuiltInAGCIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 135 · prototype

```
bool webrtc::AudioDeviceModuleImpl::BuiltInAGCIsAvailable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008218"></a>

## webrtc::AudioDeviceModuleImpl::EnableBuiltInAGC

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 136 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::EnableBuiltInAGC(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008219"></a>

## webrtc::AudioDeviceModuleImpl::BuiltInNSIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 137 · prototype

```
bool webrtc::AudioDeviceModuleImpl::BuiltInNSIsAvailable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008220"></a>

## webrtc::AudioDeviceModuleImpl::EnableBuiltInNS

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 138 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::EnableBuiltInNS(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008221"></a>

## webrtc::AudioDeviceModuleImpl::GetPlayoutUnderrunCount

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 141 · prototype

```
int32_t webrtc::AudioDeviceModuleImpl::GetPlayoutUnderrunCount() const
```

Комментарий исходника

```
Play underrun count.
```

<a id="sym-2008222"></a>

## webrtc::AudioDeviceModuleImpl::GetPlayoutAudioParameters

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 144 · prototype

```
int webrtc::AudioDeviceModuleImpl::GetPlayoutAudioParameters(AudioParameters * params) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008223"></a>

## webrtc::AudioDeviceModuleImpl::GetRecordAudioParameters

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 145 · prototype

```
int webrtc::AudioDeviceModuleImpl::GetRecordAudioParameters(AudioParameters * params) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008224"></a>

## webrtc::AudioDeviceModuleImpl::GetAndroidAudioManagerForTest

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 150 · function

```
AudioManager * webrtc::AudioDeviceModuleImpl::GetAndroidAudioManagerForTest()
```

Возвращает результат audio_manager_android_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–152

```
151 Возвращает audio_manager_android_.get()
```

<a id="sym-2008225"></a>

## webrtc::AudioDeviceModuleImpl::GetAudioDeviceBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 154 · function

```
AudioDeviceBuffer * webrtc::AudioDeviceModuleImpl::GetAudioDeviceBuffer()
```

Применяет унарный оператор & к audio_device_buffer_ и возвращает результат.

AST · строки 154–154

```
154 Возвращает &audio_device_buffer_
```

<a id="sym-2008226"></a>

## webrtc::AudioDeviceModuleImpl::RestartPlayoutInternally

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 156 · function

```
int webrtc::AudioDeviceModuleImpl::RestartPlayoutInternally()
```

AST · строки 156–156

```
156 Возвращает -1
```

<a id="sym-2008227"></a>

## webrtc::AudioDeviceModuleImpl::RestartRecordingInternally

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 157 · function

```
int webrtc::AudioDeviceModuleImpl::RestartRecordingInternally()
```

AST · строки 157–157

```
157 Возвращает -1
```

<a id="sym-2008228"></a>

## webrtc::AudioDeviceModuleImpl::SetPlayoutSampleRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 158 · function

```
int webrtc::AudioDeviceModuleImpl::SetPlayoutSampleRate(uint32_t sample_rate)
```

AST · строки 158–158

```
158 Возвращает -1
```

<a id="sym-2008229"></a>

## webrtc::AudioDeviceModuleImpl::SetRecordingSampleRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 159 · function

```
int webrtc::AudioDeviceModuleImpl::SetRecordingSampleRate(uint32_t sample_rate)
```

AST · строки 159–159

```
159 Возвращает -1
```

<a id="sym-2008230"></a>

## webrtc::AudioDeviceModuleImpl::Platform

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 162 · prototype

```
PlatformType webrtc::AudioDeviceModuleImpl::Platform() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008231"></a>

## webrtc::AudioDeviceModuleImpl::PlatformAudioLayer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_impl.h, строка 163 · prototype

```
AudioLayer webrtc::AudioDeviceModuleImpl::PlatformAudioLayer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008232"></a>

## webrtc::AudioDeviceName::AudioDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_name.h, строка 29 · prototype

```
webrtc::AudioDeviceName::AudioDeviceName()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2008233"></a>

## webrtc::AudioDeviceName::AudioDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_name.h, строка 30 · prototype

```
webrtc::AudioDeviceName::AudioDeviceName(absl::string_view device_name,absl::string_view unique_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008234"></a>

## webrtc::AudioDeviceName::~AudioDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_name.h, строка 32 · prototype

```
webrtc::AudioDeviceName::~AudioDeviceName()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2008235"></a>

## webrtc::AudioDeviceName::AudioDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_name.h, строка 35 · prototype

```
webrtc::AudioDeviceName::AudioDeviceName(const AudioDeviceName & other)
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2008236"></a>

## webrtc::AudioDeviceName::AudioDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_name.h, строка 36 · prototype

```
webrtc::AudioDeviceName::AudioDeviceName(AudioDeviceName &&)
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2008237"></a>

## webrtc::AudioDeviceName::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_name.h, строка 37 · prototype

```
AudioDeviceName & webrtc::AudioDeviceName::operator =(const AudioDeviceName &)
```

Явное объявление · строки 37–37

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2008238"></a>

## webrtc::AudioDeviceName::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_name.h, строка 38 · prototype

```
AudioDeviceName & webrtc::AudioDeviceName::operator =(AudioDeviceName &&)
```

Явное объявление · строки 38–38

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2008239"></a>

## webrtc::AudioDeviceName::IsValid

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/audio_device_name.h, строка 40 · prototype

```
bool webrtc::AudioDeviceName::IsValid()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008240"></a>

## webrtc::AudioDeviceDummy::AudioDeviceDummy

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 25 · function

```
webrtc::AudioDeviceDummy::AudioDeviceDummy()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-2008241"></a>

## webrtc::AudioDeviceDummy::~AudioDeviceDummy

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 26 · function

```
webrtc::AudioDeviceDummy::~AudioDeviceDummy()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-2008242"></a>

## webrtc::AudioDeviceDummy::ActiveAudioLayer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 29 · prototype

```
int32_t webrtc::AudioDeviceDummy::ActiveAudioLayer(AudioDeviceModule::AudioLayer & audioLayer) const
```

Комментарий исходника

```
Retrieve the currently utilized audio layer
```

<a id="sym-2008243"></a>

## webrtc::AudioDeviceDummy::Init

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 33 · prototype

```
InitStatus webrtc::AudioDeviceDummy::Init()
```

Комментарий исходника

```
Main initializaton and termination
```

<a id="sym-2008244"></a>

## webrtc::AudioDeviceDummy::Terminate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 34 · prototype

```
int32_t webrtc::AudioDeviceDummy::Terminate()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008245"></a>

## webrtc::AudioDeviceDummy::Initialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 35 · prototype

```
bool webrtc::AudioDeviceDummy::Initialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008246"></a>

## webrtc::AudioDeviceDummy::PlayoutDevices

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 38 · prototype

```
int16_t webrtc::AudioDeviceDummy::PlayoutDevices()
```

Комментарий исходника

```
Device enumeration
```

<a id="sym-2008247"></a>

## webrtc::AudioDeviceDummy::RecordingDevices

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 39 · prototype

```
int16_t webrtc::AudioDeviceDummy::RecordingDevices()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008248"></a>

## webrtc::AudioDeviceDummy::PlayoutDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 40 · prototype

```
int32_t webrtc::AudioDeviceDummy::PlayoutDeviceName(uint16_t index,char name[kAdmMaxDeviceNameSize],char guid[kAdmMaxGuidSize])
```

Реализация для этой записи пока не установлена.

<a id="sym-2008249"></a>

## webrtc::AudioDeviceDummy::RecordingDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 43 · prototype

```
int32_t webrtc::AudioDeviceDummy::RecordingDeviceName(uint16_t index,char name[kAdmMaxDeviceNameSize],char guid[kAdmMaxGuidSize])
```

Реализация для этой записи пока не установлена.

<a id="sym-2008250"></a>

## webrtc::AudioDeviceDummy::SetPlayoutDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 48 · prototype

```
int32_t webrtc::AudioDeviceDummy::SetPlayoutDevice(uint16_t index)
```

Комментарий исходника

```
Device selection
```

<a id="sym-2008251"></a>

## webrtc::AudioDeviceDummy::SetPlayoutDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 49 · prototype

```
int32_t webrtc::AudioDeviceDummy::SetPlayoutDevice(AudioDeviceModule::WindowsDeviceType device)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008252"></a>

## webrtc::AudioDeviceDummy::SetRecordingDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 51 · prototype

```
int32_t webrtc::AudioDeviceDummy::SetRecordingDevice(uint16_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008253"></a>

## webrtc::AudioDeviceDummy::SetRecordingDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 52 · prototype

```
int32_t webrtc::AudioDeviceDummy::SetRecordingDevice(AudioDeviceModule::WindowsDeviceType device)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008254"></a>

## webrtc::AudioDeviceDummy::PlayoutIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 56 · prototype

```
int32_t webrtc::AudioDeviceDummy::PlayoutIsAvailable(bool & available)
```

Комментарий исходника

```
Audio transport initialization
```

<a id="sym-2008255"></a>

## webrtc::AudioDeviceDummy::InitPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 57 · prototype

```
int32_t webrtc::AudioDeviceDummy::InitPlayout()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008256"></a>

## webrtc::AudioDeviceDummy::PlayoutIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 58 · prototype

```
bool webrtc::AudioDeviceDummy::PlayoutIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008257"></a>

## webrtc::AudioDeviceDummy::RecordingIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 59 · prototype

```
int32_t webrtc::AudioDeviceDummy::RecordingIsAvailable(bool & available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008258"></a>

## webrtc::AudioDeviceDummy::InitRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 60 · prototype

```
int32_t webrtc::AudioDeviceDummy::InitRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008259"></a>

## webrtc::AudioDeviceDummy::RecordingIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 61 · prototype

```
bool webrtc::AudioDeviceDummy::RecordingIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008260"></a>

## webrtc::AudioDeviceDummy::StartPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 64 · prototype

```
int32_t webrtc::AudioDeviceDummy::StartPlayout()
```

Комментарий исходника

```
Audio transport control
```

<a id="sym-2008261"></a>

## webrtc::AudioDeviceDummy::StopPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 65 · prototype

```
int32_t webrtc::AudioDeviceDummy::StopPlayout()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008262"></a>

## webrtc::AudioDeviceDummy::Playing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 66 · prototype

```
bool webrtc::AudioDeviceDummy::Playing() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008263"></a>

## webrtc::AudioDeviceDummy::StartRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 67 · prototype

```
int32_t webrtc::AudioDeviceDummy::StartRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008264"></a>

## webrtc::AudioDeviceDummy::StopRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 68 · prototype

```
int32_t webrtc::AudioDeviceDummy::StopRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008265"></a>

## webrtc::AudioDeviceDummy::Recording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 69 · prototype

```
bool webrtc::AudioDeviceDummy::Recording() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008266"></a>

## webrtc::AudioDeviceDummy::InitSpeaker

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 72 · prototype

```
int32_t webrtc::AudioDeviceDummy::InitSpeaker()
```

Комментарий исходника

```
Audio mixer initialization
```

<a id="sym-2008267"></a>

## webrtc::AudioDeviceDummy::SpeakerIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 73 · prototype

```
bool webrtc::AudioDeviceDummy::SpeakerIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008268"></a>

## webrtc::AudioDeviceDummy::InitMicrophone

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 74 · prototype

```
int32_t webrtc::AudioDeviceDummy::InitMicrophone()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008269"></a>

## webrtc::AudioDeviceDummy::MicrophoneIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 75 · prototype

```
bool webrtc::AudioDeviceDummy::MicrophoneIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008270"></a>

## webrtc::AudioDeviceDummy::SpeakerVolumeIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 78 · prototype

```
int32_t webrtc::AudioDeviceDummy::SpeakerVolumeIsAvailable(bool & available)
```

Комментарий исходника

```
Speaker volume controls
```

<a id="sym-2008271"></a>

## webrtc::AudioDeviceDummy::SetSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 79 · prototype

```
int32_t webrtc::AudioDeviceDummy::SetSpeakerVolume(uint32_t volume)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008272"></a>

## webrtc::AudioDeviceDummy::SpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 80 · prototype

```
int32_t webrtc::AudioDeviceDummy::SpeakerVolume(uint32_t & volume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008273"></a>

## webrtc::AudioDeviceDummy::MaxSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 81 · prototype

```
int32_t webrtc::AudioDeviceDummy::MaxSpeakerVolume(uint32_t & maxVolume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008274"></a>

## webrtc::AudioDeviceDummy::MinSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 82 · prototype

```
int32_t webrtc::AudioDeviceDummy::MinSpeakerVolume(uint32_t & minVolume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008275"></a>

## webrtc::AudioDeviceDummy::MicrophoneVolumeIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 85 · prototype

```
int32_t webrtc::AudioDeviceDummy::MicrophoneVolumeIsAvailable(bool & available)
```

Комментарий исходника

```
Microphone volume controls
```

<a id="sym-2008276"></a>

## webrtc::AudioDeviceDummy::SetMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 86 · prototype

```
int32_t webrtc::AudioDeviceDummy::SetMicrophoneVolume(uint32_t volume)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008277"></a>

## webrtc::AudioDeviceDummy::MicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 87 · prototype

```
int32_t webrtc::AudioDeviceDummy::MicrophoneVolume(uint32_t & volume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008278"></a>

## webrtc::AudioDeviceDummy::MaxMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 88 · prototype

```
int32_t webrtc::AudioDeviceDummy::MaxMicrophoneVolume(uint32_t & maxVolume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008279"></a>

## webrtc::AudioDeviceDummy::MinMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 89 · prototype

```
int32_t webrtc::AudioDeviceDummy::MinMicrophoneVolume(uint32_t & minVolume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008280"></a>

## webrtc::AudioDeviceDummy::SpeakerMuteIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 92 · prototype

```
int32_t webrtc::AudioDeviceDummy::SpeakerMuteIsAvailable(bool & available)
```

Комментарий исходника

```
Speaker mute control
```

<a id="sym-2008281"></a>

## webrtc::AudioDeviceDummy::SetSpeakerMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 93 · prototype

```
int32_t webrtc::AudioDeviceDummy::SetSpeakerMute(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008282"></a>

## webrtc::AudioDeviceDummy::SpeakerMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 94 · prototype

```
int32_t webrtc::AudioDeviceDummy::SpeakerMute(bool & enabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008283"></a>

## webrtc::AudioDeviceDummy::MicrophoneMuteIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 97 · prototype

```
int32_t webrtc::AudioDeviceDummy::MicrophoneMuteIsAvailable(bool & available)
```

Комментарий исходника

```
Microphone mute control
```

<a id="sym-2008284"></a>

## webrtc::AudioDeviceDummy::SetMicrophoneMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 98 · prototype

```
int32_t webrtc::AudioDeviceDummy::SetMicrophoneMute(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008285"></a>

## webrtc::AudioDeviceDummy::MicrophoneMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 99 · prototype

```
int32_t webrtc::AudioDeviceDummy::MicrophoneMute(bool & enabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008286"></a>

## webrtc::AudioDeviceDummy::StereoPlayoutIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 102 · prototype

```
int32_t webrtc::AudioDeviceDummy::StereoPlayoutIsAvailable(bool & available)
```

Комментарий исходника

```
Stereo support
```

<a id="sym-2008287"></a>

## webrtc::AudioDeviceDummy::SetStereoPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 103 · prototype

```
int32_t webrtc::AudioDeviceDummy::SetStereoPlayout(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008288"></a>

## webrtc::AudioDeviceDummy::StereoPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 104 · prototype

```
int32_t webrtc::AudioDeviceDummy::StereoPlayout(bool & enabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008289"></a>

## webrtc::AudioDeviceDummy::StereoRecordingIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 105 · prototype

```
int32_t webrtc::AudioDeviceDummy::StereoRecordingIsAvailable(bool & available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008290"></a>

## webrtc::AudioDeviceDummy::SetStereoRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 106 · prototype

```
int32_t webrtc::AudioDeviceDummy::SetStereoRecording(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008291"></a>

## webrtc::AudioDeviceDummy::StereoRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 107 · prototype

```
int32_t webrtc::AudioDeviceDummy::StereoRecording(bool & enabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008292"></a>

## webrtc::AudioDeviceDummy::PlayoutDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 110 · prototype

```
int32_t webrtc::AudioDeviceDummy::PlayoutDelay(uint16_t & delayMS) const
```

Комментарий исходника

```
Delay information and control
```

<a id="sym-2008293"></a>

## webrtc::AudioDeviceDummy::AttachAudioBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/audio_device_dummy.h, строка 112 · prototype

```
void webrtc::AudioDeviceDummy::AttachAudioBuffer(AudioDeviceBuffer * audioBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008294"></a>

## webrtc::FileAudioDevice::FileAudioDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 38 · prototype

```
webrtc::FileAudioDevice::FileAudioDevice(absl::string_view inputFilename,absl::string_view outputFilename)
```

Комментарий исходника

```
Constructs a file audio device with `id`. It will read audio from
`inputFilename` and record output audio to `outputFilename`.

The input file should be a readable 48k stereo raw file, and the output
file should point to a writable location. The output format will also be
48k stereo raw audio.
```

<a id="sym-2008295"></a>

## webrtc::FileAudioDevice::~FileAudioDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 40 · prototype

```
webrtc::FileAudioDevice::~FileAudioDevice()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008296"></a>

## webrtc::FileAudioDevice::ActiveAudioLayer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 43 · prototype

```
int32_t webrtc::FileAudioDevice::ActiveAudioLayer(AudioDeviceModule::AudioLayer & audioLayer) const
```

Комментарий исходника

```
Retrieve the currently utilized audio layer
```

<a id="sym-2008297"></a>

## webrtc::FileAudioDevice::Init

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 47 · prototype

```
InitStatus webrtc::FileAudioDevice::Init()
```

Комментарий исходника

```
Main initializaton and termination
```

<a id="sym-2008298"></a>

## webrtc::FileAudioDevice::Terminate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 48 · prototype

```
int32_t webrtc::FileAudioDevice::Terminate()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008299"></a>

## webrtc::FileAudioDevice::Initialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 49 · prototype

```
bool webrtc::FileAudioDevice::Initialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008300"></a>

## webrtc::FileAudioDevice::PlayoutDevices

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 52 · prototype

```
int16_t webrtc::FileAudioDevice::PlayoutDevices()
```

Комментарий исходника

```
Device enumeration
```

<a id="sym-2008301"></a>

## webrtc::FileAudioDevice::RecordingDevices

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 53 · prototype

```
int16_t webrtc::FileAudioDevice::RecordingDevices()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008302"></a>

## webrtc::FileAudioDevice::PlayoutDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 54 · prototype

```
int32_t webrtc::FileAudioDevice::PlayoutDeviceName(uint16_t index,char name[kAdmMaxDeviceNameSize],char guid[kAdmMaxGuidSize])
```

Реализация для этой записи пока не установлена.

<a id="sym-2008303"></a>

## webrtc::FileAudioDevice::RecordingDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 57 · prototype

```
int32_t webrtc::FileAudioDevice::RecordingDeviceName(uint16_t index,char name[kAdmMaxDeviceNameSize],char guid[kAdmMaxGuidSize])
```

Реализация для этой записи пока не установлена.

<a id="sym-2008304"></a>

## webrtc::FileAudioDevice::SetPlayoutDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 62 · prototype

```
int32_t webrtc::FileAudioDevice::SetPlayoutDevice(uint16_t index)
```

Комментарий исходника

```
Device selection
```

<a id="sym-2008305"></a>

## webrtc::FileAudioDevice::SetPlayoutDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 63 · prototype

```
int32_t webrtc::FileAudioDevice::SetPlayoutDevice(AudioDeviceModule::WindowsDeviceType device)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008306"></a>

## webrtc::FileAudioDevice::SetRecordingDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 65 · prototype

```
int32_t webrtc::FileAudioDevice::SetRecordingDevice(uint16_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008307"></a>

## webrtc::FileAudioDevice::SetRecordingDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 66 · prototype

```
int32_t webrtc::FileAudioDevice::SetRecordingDevice(AudioDeviceModule::WindowsDeviceType device)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008308"></a>

## webrtc::FileAudioDevice::PlayoutIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 70 · prototype

```
int32_t webrtc::FileAudioDevice::PlayoutIsAvailable(bool & available)
```

Комментарий исходника

```
Audio transport initialization
```

<a id="sym-2008309"></a>

## webrtc::FileAudioDevice::InitPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 71 · prototype

```
int32_t webrtc::FileAudioDevice::InitPlayout()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008310"></a>

## webrtc::FileAudioDevice::PlayoutIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 72 · prototype

```
bool webrtc::FileAudioDevice::PlayoutIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008311"></a>

## webrtc::FileAudioDevice::RecordingIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 73 · prototype

```
int32_t webrtc::FileAudioDevice::RecordingIsAvailable(bool & available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008312"></a>

## webrtc::FileAudioDevice::InitRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 74 · prototype

```
int32_t webrtc::FileAudioDevice::InitRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008313"></a>

## webrtc::FileAudioDevice::RecordingIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 75 · prototype

```
bool webrtc::FileAudioDevice::RecordingIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008314"></a>

## webrtc::FileAudioDevice::StartPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 78 · prototype

```
int32_t webrtc::FileAudioDevice::StartPlayout()
```

Комментарий исходника

```
Audio transport control
```

<a id="sym-2008315"></a>

## webrtc::FileAudioDevice::StopPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 79 · prototype

```
int32_t webrtc::FileAudioDevice::StopPlayout()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008316"></a>

## webrtc::FileAudioDevice::Playing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 80 · prototype

```
bool webrtc::FileAudioDevice::Playing() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008317"></a>

## webrtc::FileAudioDevice::StartRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 81 · prototype

```
int32_t webrtc::FileAudioDevice::StartRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008318"></a>

## webrtc::FileAudioDevice::StopRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 82 · prototype

```
int32_t webrtc::FileAudioDevice::StopRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008319"></a>

## webrtc::FileAudioDevice::Recording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 83 · prototype

```
bool webrtc::FileAudioDevice::Recording() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008320"></a>

## webrtc::FileAudioDevice::InitSpeaker

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 86 · prototype

```
int32_t webrtc::FileAudioDevice::InitSpeaker()
```

Комментарий исходника

```
Audio mixer initialization
```

<a id="sym-2008321"></a>

## webrtc::FileAudioDevice::SpeakerIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 87 · prototype

```
bool webrtc::FileAudioDevice::SpeakerIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008322"></a>

## webrtc::FileAudioDevice::InitMicrophone

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 88 · prototype

```
int32_t webrtc::FileAudioDevice::InitMicrophone()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008323"></a>

## webrtc::FileAudioDevice::MicrophoneIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 89 · prototype

```
bool webrtc::FileAudioDevice::MicrophoneIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008324"></a>

## webrtc::FileAudioDevice::SpeakerVolumeIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 92 · prototype

```
int32_t webrtc::FileAudioDevice::SpeakerVolumeIsAvailable(bool & available)
```

Комментарий исходника

```
Speaker volume controls
```

<a id="sym-2008325"></a>

## webrtc::FileAudioDevice::SetSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 93 · prototype

```
int32_t webrtc::FileAudioDevice::SetSpeakerVolume(uint32_t volume)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008326"></a>

## webrtc::FileAudioDevice::SpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 94 · prototype

```
int32_t webrtc::FileAudioDevice::SpeakerVolume(uint32_t & volume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008327"></a>

## webrtc::FileAudioDevice::MaxSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 95 · prototype

```
int32_t webrtc::FileAudioDevice::MaxSpeakerVolume(uint32_t & maxVolume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008328"></a>

## webrtc::FileAudioDevice::MinSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 96 · prototype

```
int32_t webrtc::FileAudioDevice::MinSpeakerVolume(uint32_t & minVolume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008329"></a>

## webrtc::FileAudioDevice::MicrophoneVolumeIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 99 · prototype

```
int32_t webrtc::FileAudioDevice::MicrophoneVolumeIsAvailable(bool & available)
```

Комментарий исходника

```
Microphone volume controls
```

<a id="sym-2008330"></a>

## webrtc::FileAudioDevice::SetMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 100 · prototype

```
int32_t webrtc::FileAudioDevice::SetMicrophoneVolume(uint32_t volume)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008331"></a>

## webrtc::FileAudioDevice::MicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 101 · prototype

```
int32_t webrtc::FileAudioDevice::MicrophoneVolume(uint32_t & volume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008332"></a>

## webrtc::FileAudioDevice::MaxMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 102 · prototype

```
int32_t webrtc::FileAudioDevice::MaxMicrophoneVolume(uint32_t & maxVolume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008333"></a>

## webrtc::FileAudioDevice::MinMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 103 · prototype

```
int32_t webrtc::FileAudioDevice::MinMicrophoneVolume(uint32_t & minVolume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008334"></a>

## webrtc::FileAudioDevice::SpeakerMuteIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 106 · prototype

```
int32_t webrtc::FileAudioDevice::SpeakerMuteIsAvailable(bool & available)
```

Комментарий исходника

```
Speaker mute control
```

<a id="sym-2008335"></a>

## webrtc::FileAudioDevice::SetSpeakerMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 107 · prototype

```
int32_t webrtc::FileAudioDevice::SetSpeakerMute(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008336"></a>

## webrtc::FileAudioDevice::SpeakerMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 108 · prototype

```
int32_t webrtc::FileAudioDevice::SpeakerMute(bool & enabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008337"></a>

## webrtc::FileAudioDevice::MicrophoneMuteIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 111 · prototype

```
int32_t webrtc::FileAudioDevice::MicrophoneMuteIsAvailable(bool & available)
```

Комментарий исходника

```
Microphone mute control
```

<a id="sym-2008338"></a>

## webrtc::FileAudioDevice::SetMicrophoneMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 112 · prototype

```
int32_t webrtc::FileAudioDevice::SetMicrophoneMute(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008339"></a>

## webrtc::FileAudioDevice::MicrophoneMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 113 · prototype

```
int32_t webrtc::FileAudioDevice::MicrophoneMute(bool & enabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008340"></a>

## webrtc::FileAudioDevice::StereoPlayoutIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 116 · prototype

```
int32_t webrtc::FileAudioDevice::StereoPlayoutIsAvailable(bool & available)
```

Комментарий исходника

```
Stereo support
```

<a id="sym-2008341"></a>

## webrtc::FileAudioDevice::SetStereoPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 117 · prototype

```
int32_t webrtc::FileAudioDevice::SetStereoPlayout(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008342"></a>

## webrtc::FileAudioDevice::StereoPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 118 · prototype

```
int32_t webrtc::FileAudioDevice::StereoPlayout(bool & enabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008343"></a>

## webrtc::FileAudioDevice::StereoRecordingIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 119 · prototype

```
int32_t webrtc::FileAudioDevice::StereoRecordingIsAvailable(bool & available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008344"></a>

## webrtc::FileAudioDevice::SetStereoRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 120 · prototype

```
int32_t webrtc::FileAudioDevice::SetStereoRecording(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008345"></a>

## webrtc::FileAudioDevice::StereoRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 121 · prototype

```
int32_t webrtc::FileAudioDevice::StereoRecording(bool & enabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008346"></a>

## webrtc::FileAudioDevice::PlayoutDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 124 · prototype

```
int32_t webrtc::FileAudioDevice::PlayoutDelay(uint16_t & delayMS) const
```

Комментарий исходника

```
Delay information and control
```

<a id="sym-2008347"></a>

## webrtc::FileAudioDevice::AttachAudioBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 126 · prototype

```
void webrtc::FileAudioDevice::AttachAudioBuffer(AudioDeviceBuffer * audioBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008348"></a>

## webrtc::FileAudioDevice::RecThreadFunc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 129 · prototype

```
void webrtc::FileAudioDevice::RecThreadFunc(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008349"></a>

## webrtc::FileAudioDevice::PlayThreadFunc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 130 · prototype

```
void webrtc::FileAudioDevice::PlayThreadFunc(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008350"></a>

## webrtc::FileAudioDevice::RecThreadProcess

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 131 · prototype

```
bool webrtc::FileAudioDevice::RecThreadProcess()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008351"></a>

## webrtc::FileAudioDevice::PlayThreadProcess

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device.h, строка 132 · prototype

```
bool webrtc::FileAudioDevice::PlayThreadProcess()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008352"></a>

## webrtc::FileAudioDeviceFactory::CreateFileAudioDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device_factory.h, строка 28 · prototype

```
FileAudioDevice * webrtc::FileAudioDeviceFactory::CreateFileAudioDevice()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008353"></a>

## webrtc::FileAudioDeviceFactory::SetFilenamesToUse

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/dummy/file_audio_device_factory.h, строка 32 · prototype

```
void webrtc::FileAudioDeviceFactory::SetFilenamesToUse(absl::string_view inputAudioFilename,absl::string_view outputAudioFilename)
```

Комментарий исходника

```
The input file must be a readable 48k stereo raw file. The output
file must be writable. The strings will be copied.
```

<a id="sym-2008354"></a>

## webrtc::FineAudioBuffer::FineAudioBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/fine_audio_buffer.h, строка 33 · prototype

```
webrtc::FineAudioBuffer::FineAudioBuffer(AudioDeviceBuffer * audio_device_buffer)
```

Комментарий исходника

```
`device_buffer` is a buffer that provides 10ms of audio data.
```

<a id="sym-2008355"></a>

## webrtc::FineAudioBuffer::~FineAudioBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/fine_audio_buffer.h, строка 34 · prototype

```
webrtc::FineAudioBuffer::~FineAudioBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008356"></a>

## webrtc::FineAudioBuffer::ResetPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/fine_audio_buffer.h, строка 37 · prototype

```
void webrtc::FineAudioBuffer::ResetPlayout()
```

Комментарий исходника

```
Clears buffers and counters dealing with playout and/or recording.
```

<a id="sym-2008357"></a>

## webrtc::FineAudioBuffer::ResetRecord

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/fine_audio_buffer.h, строка 38 · prototype

```
void webrtc::FineAudioBuffer::ResetRecord()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008358"></a>

## webrtc::FineAudioBuffer::IsReadyForPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/fine_audio_buffer.h, строка 42 · prototype

```
bool webrtc::FineAudioBuffer::IsReadyForPlayout() const
```

Комментарий исходника

```
Utility methods which returns true if valid parameters are acquired at
constructions.
```

<a id="sym-2008359"></a>

## webrtc::FineAudioBuffer::IsReadyForRecord

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/fine_audio_buffer.h, строка 43 · prototype

```
bool webrtc::FineAudioBuffer::IsReadyForRecord() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008360"></a>

## webrtc::FineAudioBuffer::GetPlayoutData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/fine_audio_buffer.h, строка 51 · prototype

```
void webrtc::FineAudioBuffer::GetPlayoutData(rtc::ArrayView<int16_t> audio_buffer,int playout_delay_ms)
```

Комментарий исходника

```
Copies audio samples into `audio_buffer` where number of requested
elements is specified by `audio_buffer.size()`. The producer will always
fill up the audio buffer and if no audio exists, the buffer will contain
silence instead. The provided delay estimate in `playout_delay_ms` should
contain an estimate of the latency between when an audio frame is read from
WebRTC and when it is played out on the speaker.
```

<a id="sym-2008361"></a>

## webrtc::FineAudioBuffer::DeliverRecordedData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/fine_audio_buffer.h, строка 63 · prototype

```
void webrtc::FineAudioBuffer::DeliverRecordedData(rtc::ArrayView<const int16_t> audio_buffer,int record_delay_ms)
```

Комментарий исходника

```
Consumes the audio data in `audio_buffer` and sends it to the WebRTC layer
in chunks of 10ms. The sum of the provided delay estimate in
`record_delay_ms` and the latest `playout_delay_ms` in GetPlayoutData()
are given to the AEC in the audio processing module.
They can be fixed values on most platforms and they are ignored if an
external (hardware/built-in) AEC is used.
Example: buffer size is 5ms => call #1 stores 5ms of data, call #2 stores
5ms of data and sends a total of 10ms to WebRTC and clears the internal
cache. Call #3 restarts the scheme above.
```

<a id="sym-2008362"></a>

## webrtc::AudioDeviceModule::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 46 · prototype

```
rtc::scoped_refptr<AudioDeviceModule> webrtc::AudioDeviceModule::Create(AudioLayer audio_layer,TaskQueueFactory * task_queue_factory)
```

Комментарий исходника

```
Creates a default ADM for usage in production code.
```

<a id="sym-2008363"></a>

## webrtc::AudioDeviceModule::CreateForTest

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 51 · prototype

```
rtc::scoped_refptr<AudioDeviceModuleForTest> webrtc::AudioDeviceModule::CreateForTest(AudioLayer audio_layer,TaskQueueFactory * task_queue_factory)
```

Комментарий исходника

```
Creates an ADM with support for extra test methods. Don't use this factory
in production code.
```

<a id="sym-2008364"></a>

## webrtc::AudioDeviceModule::ActiveAudioLayer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 56 · prototype

```
int32_t webrtc::AudioDeviceModule::ActiveAudioLayer(AudioLayer * audioLayer) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008365"></a>

## webrtc::AudioDeviceModule::RegisterAudioCallback

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 59 · prototype

```
int32_t webrtc::AudioDeviceModule::RegisterAudioCallback(AudioTransport * audioCallback)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008366"></a>

## webrtc::AudioDeviceModule::Init

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 62 · prototype

```
int32_t webrtc::AudioDeviceModule::Init()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008367"></a>

## webrtc::AudioDeviceModule::Terminate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 63 · prototype

```
int32_t webrtc::AudioDeviceModule::Terminate()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008368"></a>

## webrtc::AudioDeviceModule::Initialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 64 · prototype

```
bool webrtc::AudioDeviceModule::Initialized() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008369"></a>

## webrtc::AudioDeviceModule::PlayoutDevices

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 67 · prototype

```
int16_t webrtc::AudioDeviceModule::PlayoutDevices()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008370"></a>

## webrtc::AudioDeviceModule::RecordingDevices

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 68 · prototype

```
int16_t webrtc::AudioDeviceModule::RecordingDevices()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008371"></a>

## webrtc::AudioDeviceModule::PlayoutDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 69 · prototype

```
int32_t webrtc::AudioDeviceModule::PlayoutDeviceName(uint16_t index,char name[kAdmMaxDeviceNameSize],char guid[kAdmMaxGuidSize])
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008372"></a>

## webrtc::AudioDeviceModule::RecordingDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 72 · prototype

```
int32_t webrtc::AudioDeviceModule::RecordingDeviceName(uint16_t index,char name[kAdmMaxDeviceNameSize],char guid[kAdmMaxGuidSize])
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008373"></a>

## webrtc::AudioDeviceModule::SetPlayoutDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 77 · prototype

```
int32_t webrtc::AudioDeviceModule::SetPlayoutDevice(uint16_t index)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008374"></a>

## webrtc::AudioDeviceModule::SetPlayoutDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 78 · prototype

```
int32_t webrtc::AudioDeviceModule::SetPlayoutDevice(WindowsDeviceType device)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008375"></a>

## webrtc::AudioDeviceModule::SetRecordingDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 79 · prototype

```
int32_t webrtc::AudioDeviceModule::SetRecordingDevice(uint16_t index)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008376"></a>

## webrtc::AudioDeviceModule::SetRecordingDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 80 · prototype

```
int32_t webrtc::AudioDeviceModule::SetRecordingDevice(WindowsDeviceType device)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008377"></a>

## webrtc::AudioDeviceModule::PlayoutIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 83 · prototype

```
int32_t webrtc::AudioDeviceModule::PlayoutIsAvailable(bool * available)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008378"></a>

## webrtc::AudioDeviceModule::InitPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 84 · prototype

```
int32_t webrtc::AudioDeviceModule::InitPlayout()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008379"></a>

## webrtc::AudioDeviceModule::PlayoutIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 85 · prototype

```
bool webrtc::AudioDeviceModule::PlayoutIsInitialized() const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008380"></a>

## webrtc::AudioDeviceModule::RecordingIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 86 · prototype

```
int32_t webrtc::AudioDeviceModule::RecordingIsAvailable(bool * available)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008381"></a>

## webrtc::AudioDeviceModule::InitRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 87 · prototype

```
int32_t webrtc::AudioDeviceModule::InitRecording()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008382"></a>

## webrtc::AudioDeviceModule::RecordingIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 88 · prototype

```
bool webrtc::AudioDeviceModule::RecordingIsInitialized() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008383"></a>

## webrtc::AudioDeviceModule::StartPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 91 · prototype

```
int32_t webrtc::AudioDeviceModule::StartPlayout()
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008384"></a>

## webrtc::AudioDeviceModule::StopPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 92 · prototype

```
int32_t webrtc::AudioDeviceModule::StopPlayout()
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008385"></a>

## webrtc::AudioDeviceModule::Playing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 93 · prototype

```
bool webrtc::AudioDeviceModule::Playing() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008386"></a>

## webrtc::AudioDeviceModule::StartRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 94 · prototype

```
int32_t webrtc::AudioDeviceModule::StartRecording()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008387"></a>

## webrtc::AudioDeviceModule::StopRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 95 · prototype

```
int32_t webrtc::AudioDeviceModule::StopRecording()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008388"></a>

## webrtc::AudioDeviceModule::Recording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 96 · prototype

```
bool webrtc::AudioDeviceModule::Recording() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008389"></a>

## webrtc::AudioDeviceModule::InitSpeaker

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 99 · prototype

```
int32_t webrtc::AudioDeviceModule::InitSpeaker()
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008390"></a>

## webrtc::AudioDeviceModule::SpeakerIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 100 · prototype

```
bool webrtc::AudioDeviceModule::SpeakerIsInitialized() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008391"></a>

## webrtc::AudioDeviceModule::InitMicrophone

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 101 · prototype

```
int32_t webrtc::AudioDeviceModule::InitMicrophone()
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008392"></a>

## webrtc::AudioDeviceModule::MicrophoneIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 102 · prototype

```
bool webrtc::AudioDeviceModule::MicrophoneIsInitialized() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008393"></a>

## webrtc::AudioDeviceModule::SpeakerVolumeIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 105 · prototype

```
int32_t webrtc::AudioDeviceModule::SpeakerVolumeIsAvailable(bool * available)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008394"></a>

## webrtc::AudioDeviceModule::SetSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 106 · prototype

```
int32_t webrtc::AudioDeviceModule::SetSpeakerVolume(uint32_t volume)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008395"></a>

## webrtc::AudioDeviceModule::SpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 107 · prototype

```
int32_t webrtc::AudioDeviceModule::SpeakerVolume(uint32_t * volume) const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008396"></a>

## webrtc::AudioDeviceModule::MaxSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 108 · prototype

```
int32_t webrtc::AudioDeviceModule::MaxSpeakerVolume(uint32_t * maxVolume) const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008397"></a>

## webrtc::AudioDeviceModule::MinSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 109 · prototype

```
int32_t webrtc::AudioDeviceModule::MinSpeakerVolume(uint32_t * minVolume) const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008398"></a>

## webrtc::AudioDeviceModule::MicrophoneVolumeIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 112 · prototype

```
int32_t webrtc::AudioDeviceModule::MicrophoneVolumeIsAvailable(bool * available)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008399"></a>

## webrtc::AudioDeviceModule::SetMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 113 · prototype

```
int32_t webrtc::AudioDeviceModule::SetMicrophoneVolume(uint32_t volume)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008400"></a>

## webrtc::AudioDeviceModule::MicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 114 · prototype

```
int32_t webrtc::AudioDeviceModule::MicrophoneVolume(uint32_t * volume) const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008401"></a>

## webrtc::AudioDeviceModule::MaxMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 115 · prototype

```
int32_t webrtc::AudioDeviceModule::MaxMicrophoneVolume(uint32_t * maxVolume) const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008402"></a>

## webrtc::AudioDeviceModule::MinMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 116 · prototype

```
int32_t webrtc::AudioDeviceModule::MinMicrophoneVolume(uint32_t * minVolume) const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008403"></a>

## webrtc::AudioDeviceModule::SpeakerMuteIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 119 · prototype

```
int32_t webrtc::AudioDeviceModule::SpeakerMuteIsAvailable(bool * available)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008404"></a>

## webrtc::AudioDeviceModule::SetSpeakerMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 120 · prototype

```
int32_t webrtc::AudioDeviceModule::SetSpeakerMute(bool enable)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008405"></a>

## webrtc::AudioDeviceModule::SpeakerMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 121 · prototype

```
int32_t webrtc::AudioDeviceModule::SpeakerMute(bool * enabled) const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008406"></a>

## webrtc::AudioDeviceModule::MicrophoneMuteIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 124 · prototype

```
int32_t webrtc::AudioDeviceModule::MicrophoneMuteIsAvailable(bool * available)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008407"></a>

## webrtc::AudioDeviceModule::SetMicrophoneMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 125 · prototype

```
int32_t webrtc::AudioDeviceModule::SetMicrophoneMute(bool enable)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008408"></a>

## webrtc::AudioDeviceModule::MicrophoneMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 126 · prototype

```
int32_t webrtc::AudioDeviceModule::MicrophoneMute(bool * enabled) const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008409"></a>

## webrtc::AudioDeviceModule::StereoPlayoutIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 129 · prototype

```
int32_t webrtc::AudioDeviceModule::StereoPlayoutIsAvailable(bool * available) const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008410"></a>

## webrtc::AudioDeviceModule::SetStereoPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 130 · prototype

```
int32_t webrtc::AudioDeviceModule::SetStereoPlayout(bool enable)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008411"></a>

## webrtc::AudioDeviceModule::StereoPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 131 · prototype

```
int32_t webrtc::AudioDeviceModule::StereoPlayout(bool * enabled) const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008412"></a>

## webrtc::AudioDeviceModule::StereoRecordingIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 132 · prototype

```
int32_t webrtc::AudioDeviceModule::StereoRecordingIsAvailable(bool * available) const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008413"></a>

## webrtc::AudioDeviceModule::SetStereoRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 133 · prototype

```
int32_t webrtc::AudioDeviceModule::SetStereoRecording(bool enable)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008414"></a>

## webrtc::AudioDeviceModule::StereoRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 134 · prototype

```
int32_t webrtc::AudioDeviceModule::StereoRecording(bool * enabled) const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008415"></a>

## webrtc::AudioDeviceModule::PlayoutDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 137 · prototype

```
int32_t webrtc::AudioDeviceModule::PlayoutDelay(uint16_t * delayMS) const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008416"></a>

## webrtc::AudioDeviceModule::BuiltInAECIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 140 · prototype

```
bool webrtc::AudioDeviceModule::BuiltInAECIsAvailable() const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008417"></a>

## webrtc::AudioDeviceModule::BuiltInAGCIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 141 · prototype

```
bool webrtc::AudioDeviceModule::BuiltInAGCIsAvailable() const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008418"></a>

## webrtc::AudioDeviceModule::BuiltInNSIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 142 · prototype

```
bool webrtc::AudioDeviceModule::BuiltInNSIsAvailable() const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008419"></a>

## webrtc::AudioDeviceModule::EnableBuiltInAEC

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 145 · prototype

```
int32_t webrtc::AudioDeviceModule::EnableBuiltInAEC(bool enable)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008420"></a>

## webrtc::AudioDeviceModule::EnableBuiltInAGC

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 146 · prototype

```
int32_t webrtc::AudioDeviceModule::EnableBuiltInAGC(bool enable)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008421"></a>

## webrtc::AudioDeviceModule::EnableBuiltInNS

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 147 · prototype

```
int32_t webrtc::AudioDeviceModule::EnableBuiltInNS(bool enable)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008422"></a>

## webrtc::AudioDeviceModule::GetPlayoutUnderrunCount

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 151 · function

```
int32_t webrtc::AudioDeviceModule::GetPlayoutUnderrunCount() const
```

AST · строки 151–151

```
151 Возвращает -1
```

<a id="sym-2008423"></a>

## webrtc::AudioDeviceModule::GetPlayoutAudioParameters

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 155 · prototype

```
int webrtc::AudioDeviceModule::GetPlayoutAudioParameters(AudioParameters * params) const
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008424"></a>

## webrtc::AudioDeviceModule::GetRecordAudioParameters

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 156 · prototype

```
int webrtc::AudioDeviceModule::GetRecordAudioParameters(AudioParameters * params) const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008425"></a>

## webrtc::AudioDeviceModule::~AudioDeviceModule

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 160 · function

```
webrtc::AudioDeviceModule::~AudioDeviceModule()
```

AST · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-2008426"></a>

## webrtc::AudioDeviceModuleForTest::RestartPlayoutInternally

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 170 · prototype

```
int webrtc::AudioDeviceModuleForTest::RestartPlayoutInternally()
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008427"></a>

## webrtc::AudioDeviceModuleForTest::RestartRecordingInternally

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 171 · prototype

```
int webrtc::AudioDeviceModuleForTest::RestartRecordingInternally()
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008428"></a>

## webrtc::AudioDeviceModuleForTest::SetPlayoutSampleRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 173 · prototype

```
int webrtc::AudioDeviceModuleForTest::SetPlayoutSampleRate(uint32_t sample_rate)
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008429"></a>

## webrtc::AudioDeviceModuleForTest::SetRecordingSampleRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device.h, строка 174 · prototype

```
int webrtc::AudioDeviceModuleForTest::SetRecordingSampleRate(uint32_t sample_rate)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008430"></a>

## webrtc::AudioDeviceDataObserver::OnCaptureData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_data_observer.h, строка 28 · prototype

```
void webrtc::AudioDeviceDataObserver::OnCaptureData(const void * audio_samples,size_t num_samples,size_t bytes_per_sample,size_t num_channels,uint32_t samples_per_sec)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008431"></a>

## webrtc::AudioDeviceDataObserver::OnRenderData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_data_observer.h, строка 34 · prototype

```
void webrtc::AudioDeviceDataObserver::OnRenderData(const void * audio_samples,size_t num_samples,size_t bytes_per_sample,size_t num_channels,uint32_t samples_per_sec)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008432"></a>

## webrtc::AudioDeviceDataObserver::AudioDeviceDataObserver

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_data_observer.h, строка 40 · prototype

```
webrtc::AudioDeviceDataObserver::AudioDeviceDataObserver()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2008433"></a>

## webrtc::AudioDeviceDataObserver::~AudioDeviceDataObserver

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_data_observer.h, строка 41 · prototype

```
webrtc::AudioDeviceDataObserver::~AudioDeviceDataObserver()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2008434"></a>

## webrtc::CreateAudioDeviceWithDataObserver

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_data_observer.h, строка 46 · prototype

```
rtc::scoped_refptr<AudioDeviceModule> webrtc::CreateAudioDeviceWithDataObserver(rtc::scoped_refptr<AudioDeviceModule> impl,std::unique_ptr<AudioDeviceDataObserver> observer)
```

Комментарий исходника

```
Creates an ADMWrapper around an ADM instance that registers
the provided AudioDeviceDataObserver.
```

<a id="sym-2008435"></a>

## webrtc::CreateAudioDeviceWithDataObserver

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_data_observer.h, строка 53 · prototype

```
webrtc::CreateAudioDeviceWithDataObserver(rtc::scoped_refptr<AudioDeviceModule> impl,AudioDeviceDataObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008436"></a>

## webrtc::CreateAudioDeviceWithDataObserver

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_data_observer.h, строка 58 · prototype

```
rtc::scoped_refptr<AudioDeviceModule> webrtc::CreateAudioDeviceWithDataObserver(AudioDeviceModule::AudioLayer audio_layer,TaskQueueFactory * task_queue_factory,std::unique_ptr<AudioDeviceDataObserver> observer)
```

Комментарий исходника

```
Creates an ADM instance with AudioDeviceDataObserver registered.
```

<a id="sym-2008437"></a>

## webrtc::CreateAudioDeviceWithDataObserver

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_data_observer.h, строка 65 · prototype

```
webrtc::CreateAudioDeviceWithDataObserver(AudioDeviceModule::AudioLayer audio_layer,TaskQueueFactory * task_queue_factory,AudioDeviceDataObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008438"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::AudioDeviceModuleDefault

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 25 · function

```
webrtc::webrtc_impl::AudioDeviceModuleDefault::AudioDeviceModuleDefault()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-2008439"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::~AudioDeviceModuleDefault

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 26 · function

```
webrtc::webrtc_impl::AudioDeviceModuleDefault::~AudioDeviceModuleDefault()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-2008440"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::RegisterAudioCallback

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 28 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::RegisterAudioCallback(AudioTransport * audioCallback)
```

AST · строки 28–30

```
29 Возвращает 0
```

<a id="sym-2008441"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::Init

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 31 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::Init()
```

AST · строки 31–31

```
31 Возвращает 0
```

<a id="sym-2008442"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::InitSpeaker

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 32 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::InitSpeaker()
```

AST · строки 32–32

```
32 Возвращает 0
```

<a id="sym-2008443"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::SetPlayoutDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 33 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::SetPlayoutDevice(uint16_t index)
```

AST · строки 33–33

```
33 Возвращает 0
```

<a id="sym-2008444"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::SetPlayoutDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 34 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::SetPlayoutDevice(AudioDeviceModule::WindowsDeviceType device)
```

AST · строки 34–37

```
36 Возвращает 0
```

<a id="sym-2008445"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::SetStereoPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 38 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::SetStereoPlayout(bool enable)
```

AST · строки 38–38

```
38 Возвращает 0
```

<a id="sym-2008446"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::StopPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 39 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::StopPlayout()
```

AST · строки 39–39

```
39 Возвращает 0
```

<a id="sym-2008447"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::InitMicrophone

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 40 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::InitMicrophone()
```

AST · строки 40–40

```
40 Возвращает 0
```

<a id="sym-2008448"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::SetRecordingDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 41 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::SetRecordingDevice(uint16_t index)
```

AST · строки 41–41

```
41 Возвращает 0
```

<a id="sym-2008449"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::SetRecordingDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 42 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::SetRecordingDevice(AudioDeviceModule::WindowsDeviceType device)
```

AST · строки 42–45

```
44 Возвращает 0
```

<a id="sym-2008450"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::SetStereoRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 46 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::SetStereoRecording(bool enable)
```

AST · строки 46–46

```
46 Возвращает 0
```

<a id="sym-2008451"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::StopRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 47 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::StopRecording()
```

AST · строки 47–47

```
47 Возвращает 0
```

<a id="sym-2008452"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::Terminate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 49 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::Terminate()
```

AST · строки 49–49

```
49 Возвращает 0
```

<a id="sym-2008453"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::ActiveAudioLayer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 51 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::ActiveAudioLayer(AudioDeviceModule::AudioLayer * audioLayer) const
```

AST · строки 51–54

```
53 Возвращает 0
```

<a id="sym-2008454"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::Initialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 55 · function

```
bool webrtc::webrtc_impl::AudioDeviceModuleDefault::Initialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-2008455"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::PlayoutDevices

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 56 · function

```
int16_t webrtc::webrtc_impl::AudioDeviceModuleDefault::PlayoutDevices()
```

AST · строки 56–56

```
56 Возвращает 0
```

<a id="sym-2008456"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::RecordingDevices

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 57 · function

```
int16_t webrtc::webrtc_impl::AudioDeviceModuleDefault::RecordingDevices()
```

AST · строки 57–57

```
57 Возвращает 0
```

<a id="sym-2008457"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::PlayoutDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 58 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::PlayoutDeviceName(uint16_t index,char name[kAdmMaxDeviceNameSize],char guid[kAdmMaxGuidSize])
```

AST · строки 58–62

```
61 Возвращает 0
```

<a id="sym-2008458"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::RecordingDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 63 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::RecordingDeviceName(uint16_t index,char name[kAdmMaxDeviceNameSize],char guid[kAdmMaxGuidSize])
```

AST · строки 63–67

```
66 Возвращает 0
```

<a id="sym-2008459"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::PlayoutIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 68 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::PlayoutIsAvailable(bool * available)
```

AST · строки 68–68

```
68 Возвращает 0
```

<a id="sym-2008460"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::InitPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 69 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::InitPlayout()
```

AST · строки 69–69

```
69 Возвращает 0
```

<a id="sym-2008461"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::PlayoutIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 70 · function

```
bool webrtc::webrtc_impl::AudioDeviceModuleDefault::PlayoutIsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-2008462"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::RecordingIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 71 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::RecordingIsAvailable(bool * available)
```

AST · строки 71–71

```
71 Возвращает 0
```

<a id="sym-2008463"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::InitRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 72 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::InitRecording()
```

AST · строки 72–72

```
72 Возвращает 0
```

<a id="sym-2008464"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::RecordingIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 73 · function

```
bool webrtc::webrtc_impl::AudioDeviceModuleDefault::RecordingIsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–73

```
73 Возвращает true
```

<a id="sym-2008465"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::StartPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 74 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::StartPlayout()
```

AST · строки 74–74

```
74 Возвращает 0
```

<a id="sym-2008466"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::Playing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 75 · function

```
bool webrtc::webrtc_impl::AudioDeviceModuleDefault::Playing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–75

```
75 Возвращает false
```

<a id="sym-2008467"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::StartRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 76 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::StartRecording()
```

AST · строки 76–76

```
76 Возвращает 0
```

<a id="sym-2008468"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::Recording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 77 · function

```
bool webrtc::webrtc_impl::AudioDeviceModuleDefault::Recording() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 77–77

```
77 Возвращает false
```

<a id="sym-2008469"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::SpeakerIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 78 · function

```
bool webrtc::webrtc_impl::AudioDeviceModuleDefault::SpeakerIsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–78

```
78 Возвращает true
```

<a id="sym-2008470"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::MicrophoneIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 79 · function

```
bool webrtc::webrtc_impl::AudioDeviceModuleDefault::MicrophoneIsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–79

```
79 Возвращает true
```

<a id="sym-2008471"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::SpeakerVolumeIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 80 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::SpeakerVolumeIsAvailable(bool * available)
```

AST · строки 80–80

```
80 Возвращает 0
```

<a id="sym-2008472"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::SetSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 81 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::SetSpeakerVolume(uint32_t volume)
```

AST · строки 81–81

```
81 Возвращает 0
```

<a id="sym-2008473"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::SpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 82 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::SpeakerVolume(uint32_t * volume) const
```

AST · строки 82–82

```
82 Возвращает 0
```

<a id="sym-2008474"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::MaxSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 83 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::MaxSpeakerVolume(uint32_t * maxVolume) const
```

AST · строки 83–83

```
83 Возвращает 0
```

<a id="sym-2008475"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::MinSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 84 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::MinSpeakerVolume(uint32_t * minVolume) const
```

AST · строки 84–84

```
84 Возвращает 0
```

<a id="sym-2008476"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::MicrophoneVolumeIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 85 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::MicrophoneVolumeIsAvailable(bool * available)
```

AST · строки 85–85

```
85 Возвращает 0
```

<a id="sym-2008477"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::SetMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 86 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::SetMicrophoneVolume(uint32_t volume)
```

AST · строки 86–86

```
86 Возвращает 0
```

<a id="sym-2008478"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::MicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 87 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::MicrophoneVolume(uint32_t * volume) const
```

AST · строки 87–87

```
87 Возвращает 0
```

<a id="sym-2008479"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::MaxMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 88 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::MaxMicrophoneVolume(uint32_t * maxVolume) const
```

AST · строки 88–88

```
88 Возвращает 0
```

<a id="sym-2008480"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::MinMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 89 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::MinMicrophoneVolume(uint32_t * minVolume) const
```

AST · строки 89–89

```
89 Возвращает 0
```

<a id="sym-2008481"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::SpeakerMuteIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 90 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::SpeakerMuteIsAvailable(bool * available)
```

AST · строки 90–90

```
90 Возвращает 0
```

<a id="sym-2008482"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::SetSpeakerMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 91 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::SetSpeakerMute(bool enable)
```

AST · строки 91–91

```
91 Возвращает 0
```

<a id="sym-2008483"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::SpeakerMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 92 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::SpeakerMute(bool * enabled) const
```

AST · строки 92–92

```
92 Возвращает 0
```

<a id="sym-2008484"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::MicrophoneMuteIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 93 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::MicrophoneMuteIsAvailable(bool * available)
```

AST · строки 93–93

```
93 Возвращает 0
```

<a id="sym-2008485"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::SetMicrophoneMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 94 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::SetMicrophoneMute(bool enable)
```

AST · строки 94–94

```
94 Возвращает 0
```

<a id="sym-2008486"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::MicrophoneMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 95 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::MicrophoneMute(bool * enabled) const
```

AST · строки 95–95

```
95 Возвращает 0
```

<a id="sym-2008487"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::StereoPlayoutIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 96 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::StereoPlayoutIsAvailable(bool * available) const
```

AST · строки 96–99

```
97 Записывает в *available значение false
98 Возвращает 0
```

<a id="sym-2008488"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::StereoPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 100 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::StereoPlayout(bool * enabled) const
```

AST · строки 100–100

```
100 Возвращает 0
```

<a id="sym-2008489"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::StereoRecordingIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 101 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::StereoRecordingIsAvailable(bool * available) const
```

AST · строки 101–104

```
102 Записывает в *available значение false
103 Возвращает 0
```

<a id="sym-2008490"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::StereoRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 105 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::StereoRecording(bool * enabled) const
```

AST · строки 105–105

```
105 Возвращает 0
```

<a id="sym-2008491"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::PlayoutDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 106 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::PlayoutDelay(uint16_t * delayMS) const
```

AST · строки 106–109

```
107 Записывает в *delayMS значение 0
108 Возвращает 0
```

<a id="sym-2008492"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::BuiltInAECIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 110 · function

```
bool webrtc::webrtc_impl::AudioDeviceModuleDefault::BuiltInAECIsAvailable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 110–110

```
110 Возвращает false
```

<a id="sym-2008493"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::EnableBuiltInAEC

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 111 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::EnableBuiltInAEC(bool enable)
```

AST · строки 111–111

```
111 Возвращает -1
```

<a id="sym-2008494"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::BuiltInAGCIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 112 · function

```
bool webrtc::webrtc_impl::AudioDeviceModuleDefault::BuiltInAGCIsAvailable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 112–112

```
112 Возвращает false
```

<a id="sym-2008495"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::EnableBuiltInAGC

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 113 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::EnableBuiltInAGC(bool enable)
```

AST · строки 113–113

```
113 Возвращает -1
```

<a id="sym-2008496"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::BuiltInNSIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 114 · function

```
bool webrtc::webrtc_impl::AudioDeviceModuleDefault::BuiltInNSIsAvailable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 114–114

```
114 Возвращает false
```

<a id="sym-2008497"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::EnableBuiltInNS

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 115 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::EnableBuiltInNS(bool enable)
```

AST · строки 115–115

```
115 Возвращает -1
```

<a id="sym-2008498"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::GetPlayoutUnderrunCount

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 117 · function

```
int32_t webrtc::webrtc_impl::AudioDeviceModuleDefault::GetPlayoutUnderrunCount() const
```

AST · строки 117–117

```
117 Возвращает -1
```

<a id="sym-2008499"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::GetPlayoutAudioParameters

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 120 · function

```
int webrtc::webrtc_impl::AudioDeviceModuleDefault::GetPlayoutAudioParameters(AudioParameters * params) const
```

AST · строки 120–122

```
121 Возвращает -1
```

<a id="sym-2008500"></a>

## webrtc::webrtc_impl::AudioDeviceModuleDefault::GetRecordAudioParameters

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_default.h, строка 123 · function

```
int webrtc::webrtc_impl::AudioDeviceModuleDefault::GetRecordAudioParameters(AudioParameters * params) const
```

AST · строки 123–125

```
124 Возвращает -1
```

<a id="sym-2008501"></a>

## webrtc::AudioTransport::RecordedDataIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_defines.h, строка 37 · prototype

```
int32_t webrtc::AudioTransport::RecordedDataIsAvailable(const void * audioSamples,size_t nSamples,size_t nBytesPerSample,size_t nChannels,uint32_t samplesPerSec,uint32_t totalDelayMS,int32_t clockDrift,uint32_t currentMicLevel,bool keyPressed,uint32_t & newMicLevel)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008502"></a>

## webrtc::AudioTransport::RecordedDataIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_defines.h, строка 48 · function

```
int32_t webrtc::AudioTransport::RecordedDataIsAvailable(const void * audioSamples,size_t nSamples,size_t nBytesPerSample,size_t nChannels,uint32_t samplesPerSec,uint32_t totalDelayMS,int32_t clockDrift,uint32_t currentMicLevel,bool keyPressed,uint32_t & newMicLevel,int64_t estimatedCaptureTimeNS)
```

Возвращает результат RecordedDataIsAvailable с аргументами  audioSamples, nSamples, nBytesPerSample, nChannels, samplesPerSec, totalDelayMS, clockDrift, currentMicLevel, keyPressed, newMicLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–66

```
63 Возвращает RecordedDataIsAvailable( audioSamples, nSamples, nBytesPerSample, nChannels, samplesPerSec, totalDelayMS, clockDrift, currentMicLevel, keyPressed, newMicLevel)
```

<a id="sym-2008503"></a>

## webrtc::AudioTransport::NeedMorePlayData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_defines.h, строка 69 · prototype

```
int32_t webrtc::AudioTransport::NeedMorePlayData(size_t nSamples,size_t nBytesPerSample,size_t nChannels,uint32_t samplesPerSec,void * audioSamples,size_t & nSamplesOut,int64_t * elapsed_time_ms,int64_t * ntp_time_ms)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008504"></a>

## webrtc::AudioTransport::PullRenderData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_defines.h, строка 80 · prototype

```
void webrtc::AudioTransport::PullRenderData(int bits_per_sample,int sample_rate,size_t number_of_channels,size_t number_of_frames,void * audio_data,int64_t * elapsed_time_ms,int64_t * ntp_time_ms)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008505"></a>

## webrtc::AudioTransport::~AudioTransport

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_defines.h, строка 89 · function

```
webrtc::AudioTransport::~AudioTransport()
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-2008506"></a>

## webrtc::AudioParameters::AudioParameters

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_defines.h, строка 101 · function

```
webrtc::AudioParameters::AudioParameters()
```

AST · строки 101–105

```
102 Инициализирует — : sample_rate_(0), channels_(0), frames_per_buffer_(0), frames_per_10ms_buffer_(0)
105 Пустое тело функции.
```

<a id="sym-2008507"></a>

## webrtc::AudioParameters::AudioParameters

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_defines.h, строка 106 · function

```
webrtc::AudioParameters::AudioParameters(int sample_rate,size_t channels,size_t frames_per_buffer)
```

AST · строки 106–110

```
107 Инициализирует — : sample_rate_(sample_rate), channels_(channels), frames_per_buffer_(frames_per_buffer), frames_per_10ms_buffer_(static_cast<size_t>(sample_rate / 100))
110 Пустое тело функции.
```

<a id="sym-2008508"></a>

## webrtc::AudioParameters::reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_defines.h, строка 111 · function

```
void webrtc::AudioParameters::reset(int sample_rate,size_t channels,size_t frames_per_buffer)
```

AST · строки 111–116

```
112 Записывает в sample_rate_ значение sample_rate
113 Записывает в channels_ значение channels
114 Записывает в frames_per_buffer_ значение frames_per_buffer
115 Записывает в frames_per_10ms_buffer_ значение static_cast<size_t>(sample_rate / 100)
```

<a id="sym-2008509"></a>

## webrtc::AudioParameters::bits_per_sample

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_defines.h, строка 117 · function

```
size_t webrtc::AudioParameters::bits_per_sample() const
```

AST · строки 117–117

```
117 Возвращает kBitsPerSample
```

<a id="sym-2008510"></a>

## webrtc::AudioParameters::reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_defines.h, строка 118 · function

```
void webrtc::AudioParameters::reset(int sample_rate,size_t channels,double buffer_duration)
```

AST · строки 118–121

```
119 Вызывает reset(sample_rate, channels, static_cast<size_t>(sample_rate * buffer_duration + 0.5))
```

<a id="sym-2008511"></a>

## webrtc::AudioParameters::reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_defines.h, строка 122 · function

```
void webrtc::AudioParameters::reset(int sample_rate,size_t channels)
```

AST · строки 122–124

```
123 Вызывает reset(sample_rate, channels, static_cast<size_t>(0))
```

<a id="sym-2008512"></a>

## webrtc::AudioParameters::sample_rate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_defines.h, строка 125 · function

```
int webrtc::AudioParameters::sample_rate() const
```

AST · строки 125–125

```
125 Возвращает sample_rate_
```

<a id="sym-2008513"></a>

## webrtc::AudioParameters::channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_defines.h, строка 126 · function

```
size_t webrtc::AudioParameters::channels() const
```

AST · строки 126–126

```
126 Возвращает channels_
```

<a id="sym-2008514"></a>

## webrtc::AudioParameters::frames_per_buffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_defines.h, строка 127 · function

```
size_t webrtc::AudioParameters::frames_per_buffer() const
```

AST · строки 127–127

```
127 Возвращает frames_per_buffer_
```

<a id="sym-2008515"></a>

## webrtc::AudioParameters::frames_per_10ms_buffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_defines.h, строка 128 · function

```
size_t webrtc::AudioParameters::frames_per_10ms_buffer() const
```

AST · строки 128–128

```
128 Возвращает frames_per_10ms_buffer_
```

<a id="sym-2008516"></a>

## webrtc::AudioParameters::GetBytesPerFrame

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_defines.h, строка 129 · function

```
size_t webrtc::AudioParameters::GetBytesPerFrame() const
```

AST · строки 129–129

```
129 Возвращает channels_ * kBitsPerSample / 8
```

<a id="sym-2008517"></a>

## webrtc::AudioParameters::GetBytesPerBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_defines.h, строка 130 · function

```
size_t webrtc::AudioParameters::GetBytesPerBuffer() const
```

AST · строки 130–132

```
131 Возвращает frames_per_buffer_ * GetBytesPerFrame()
```

<a id="sym-2008518"></a>

## webrtc::AudioParameters::is_valid

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_defines.h, строка 136 · function

```
bool webrtc::AudioParameters::is_valid() const
```

AST · строки 136–136

```
136 Возвращает ((sample_rate_ > 0) && (channels_ > 0))
```

<a id="sym-2008519"></a>

## webrtc::AudioParameters::is_complete

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_defines.h, строка 140 · function

```
bool webrtc::AudioParameters::is_complete() const
```

AST · строки 140–140

```
140 Возвращает (is_valid() && (frames_per_buffer_ > 0))
```

<a id="sym-2008520"></a>

## webrtc::AudioParameters::GetBytesPer10msBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_defines.h, строка 141 · function

```
size_t webrtc::AudioParameters::GetBytesPer10msBuffer() const
```

AST · строки 141–143

```
142 Возвращает frames_per_10ms_buffer_ * GetBytesPerFrame()
```

<a id="sym-2008521"></a>

## webrtc::AudioParameters::GetBufferSizeInMilliseconds

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_defines.h, строка 144 · function

```
double webrtc::AudioParameters::GetBufferSizeInMilliseconds() const
```

AST · строки 144–148

```
145 Если (sample_rate_ == 0)
146   Возвращает 0.0
147 Возвращает frames_per_buffer_ / (sample_rate_ / 1000.0)
```

<a id="sym-2008522"></a>

## webrtc::AudioParameters::GetBufferSizeInSeconds

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_defines.h, строка 149 · function

```
double webrtc::AudioParameters::GetBufferSizeInSeconds() const
```

AST · строки 149–153

```
150 Если (sample_rate_ == 0)
151   Возвращает 0.0
152 Возвращает static_cast<double>(frames_per_buffer_) / (sample_rate_)
```

<a id="sym-2008523"></a>

## webrtc::AudioParameters::ToString

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_defines.h, строка 154 · function

```
std::string webrtc::AudioParameters::ToString() const
```

AST · строки 154–166

```
155 Объявляет — char ss_buf[1024];
156 Объявляет — rtc::SimpleStringBuilder ss(ss_buf);
157 Операция — ss << "AudioParameters: "
158 Операция — ss << "sample_rate=" << sample_rate() << ", channels=" << channels()
159 Операция — ss << ", frames_per_buffer=" << frames_per_buffer()
160 Операция — ss << ", frames_per_10ms_buffer=" << frames_per_10ms_buffer()
161 Операция — ss << ", bytes_per_frame=" << GetBytesPerFrame()
162 Операция — ss << ", bytes_per_buffer=" << GetBytesPerBuffer()
163 Операция — ss << ", bytes_per_10ms_buffer=" << GetBytesPer10msBuffer()
164 Операция — ss << ", size_in_ms=" << GetBufferSizeInMilliseconds()
165 Возвращает ss.str()
```

<a id="sym-2008524"></a>

## webrtc::CreateWindowsCoreAudioAudioDeviceModule

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_factory.h, строка 48 · prototype

```
rtc::scoped_refptr<AudioDeviceModule> webrtc::CreateWindowsCoreAudioAudioDeviceModule(TaskQueueFactory * task_queue_factory,bool automatic_restart=true)
```

Комментарий исходника

```
Creates an AudioDeviceModule (ADM) for Windows based on the Core Audio API.
The creating thread must be a COM thread; otherwise nullptr will be returned.
By default `automatic_restart` is set to true and it results in support for
automatic restart of audio if e.g. the existing device is removed. If set to
false, no attempt to restart audio is performed under these conditions.

Example (assuming webrtc namespace):

public:
rtc::scoped_refptr<AudioDeviceModule> CreateAudioDevice() {
task_queue_factory_ = CreateDefaultTaskQueueFactory();
// Tell COM that this thread shall live in the MTA.
com_initializer_ = std::make_unique<ScopedCOMInitializer>(
ScopedCOMInitializer::kMTA);
if (!com_initializer_->Succeeded()) {
return nullptr;
}
// Create the ADM with support for automatic restart if devices are
// unplugged.
return CreateWindowsCoreAudioAudioDeviceModule(
task_queue_factory_.get());
}

private:
std::unique_ptr<ScopedCOMInitializer> com_initializer_;
std::unique_ptr<TaskQueueFactory> task_queue_factory_;
```

<a id="sym-2008525"></a>

## webrtc::CreateWindowsCoreAudioAudioDeviceModuleForTest

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/audio_device_factory.h, строка 53 · prototype

```
rtc::scoped_refptr<AudioDeviceModuleForTest> webrtc::CreateWindowsCoreAudioAudioDeviceModuleForTest(TaskQueueFactory * task_queue_factory,bool automatic_restart=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008526"></a>

## webrtc::FakeAudioDeviceModule::AddRef

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/fake_audio_device.h, строка 25 · function

```
void webrtc::FakeAudioDeviceModule::AddRef() const
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-2008527"></a>

## webrtc::FakeAudioDeviceModule::Release

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/fake_audio_device.h, строка 26 · function

```
rtc::RefCountReleaseStatus webrtc::FakeAudioDeviceModule::Release() const
```

AST · строки 26–28

```
27 Возвращает rtc::RefCountReleaseStatus::kDroppedLastRef
```

<a id="sym-2008528"></a>

## webrtc::test::MockAudioDeviceModule::CreateNice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/mock_audio_device.h, строка 25 · function

```
rtc::scoped_refptr<MockAudioDeviceModule> webrtc::test::MockAudioDeviceModule::CreateNice()
```

AST · строки 25–27

```
26 Возвращает rtc::make_ref_counted<::testing::NiceMock<MockAudioDeviceModule>>()
```

<a id="sym-2008529"></a>

## webrtc::test::MockAudioDeviceModule::CreateStrict

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/mock_audio_device.h, строка 28 · function

```
rtc::scoped_refptr<MockAudioDeviceModule> webrtc::test::MockAudioDeviceModule::CreateStrict()
```

AST · строки 28–31

```
29 Возвращает rtc::make_ref_counted< ::testing::StrictMock<MockAudioDeviceModule>>()
```

<a id="sym-2008530"></a>

## webrtc::test::MockAudioTransport::MockAudioTransport

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/mock_audio_transport.h, строка 22 · function

```
webrtc::test::MockAudioTransport::MockAudioTransport()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-2008531"></a>

## webrtc::test::MockAudioTransport::~MockAudioTransport

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/mock_audio_transport.h, строка 23 · function

```
webrtc::test::MockAudioTransport::~MockAudioTransport()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-2008532"></a>

## webrtc::TestAudioDeviceModule::SamplesPerFrame

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 35 · prototype

```
size_t webrtc::TestAudioDeviceModule::SamplesPerFrame(int sampling_frequency_in_hz)
```

Комментарий исходника

```
Returns the number of samples that Capturers and Renderers with this
sampling frequency will work with every time Capture or Render is called.
```

<a id="sym-2008533"></a>

## webrtc::TestAudioDeviceModule::Capturer::~Capturer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 39 · function

```
webrtc::TestAudioDeviceModule::Capturer::~Capturer()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-2008534"></a>

## webrtc::TestAudioDeviceModule::Capturer::SamplingFrequency

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 42 · prototype

```
int webrtc::TestAudioDeviceModule::Capturer::SamplingFrequency() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008535"></a>

## webrtc::TestAudioDeviceModule::Capturer::NumChannels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 44 · prototype

```
int webrtc::TestAudioDeviceModule::Capturer::NumChannels() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008536"></a>

## webrtc::TestAudioDeviceModule::Capturer::Capture

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 48 · prototype

```
bool webrtc::TestAudioDeviceModule::Capturer::Capture(rtc::BufferT<int16_t> * buffer)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008537"></a>

## webrtc::TestAudioDeviceModule::Renderer::~Renderer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 53 · function

```
webrtc::TestAudioDeviceModule::Renderer::~Renderer()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-2008538"></a>

## webrtc::TestAudioDeviceModule::Renderer::SamplingFrequency

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 56 · prototype

```
int webrtc::TestAudioDeviceModule::Renderer::SamplingFrequency() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008539"></a>

## webrtc::TestAudioDeviceModule::Renderer::NumChannels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 58 · prototype

```
int webrtc::TestAudioDeviceModule::Renderer::NumChannels() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008540"></a>

## webrtc::TestAudioDeviceModule::Renderer::Render

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 61 · prototype

```
bool webrtc::TestAudioDeviceModule::Renderer::Render(rtc::ArrayView<const int16_t> data)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008541"></a>

## webrtc::TestAudioDeviceModule::PulsedNoiseCapturer::~PulsedNoiseCapturer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 68 · function

```
webrtc::TestAudioDeviceModule::PulsedNoiseCapturer::~PulsedNoiseCapturer()
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-2008542"></a>

## webrtc::TestAudioDeviceModule::PulsedNoiseCapturer::SetMaxAmplitude

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 70 · prototype

```
void webrtc::TestAudioDeviceModule::PulsedNoiseCapturer::SetMaxAmplitude(int16_t amplitude)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008543"></a>

## webrtc::TestAudioDeviceModule::~TestAudioDeviceModule

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 73 · function

```
webrtc::TestAudioDeviceModule::~TestAudioDeviceModule()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-2008544"></a>

## webrtc::TestAudioDeviceModule::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 82 · prototype

```
rtc::scoped_refptr<TestAudioDeviceModule> webrtc::TestAudioDeviceModule::Create(TaskQueueFactory * task_queue_factory,std::unique_ptr<Capturer> capturer,std::unique_ptr<Renderer> renderer,float speed=1)
```

Комментарий исходника

```
Creates a new TestAudioDeviceModule. When capturing or playing, 10 ms audio
frames will be processed every 10ms / `speed`.
`capturer` is an object that produces audio data. Can be nullptr if this
device is never used for recording.
`renderer` is an object that receives audio data that would have been
played out. Can be nullptr if this device is never used for playing.
Use one of the Create... functions to get these instances.
```

<a id="sym-2008545"></a>

## webrtc::TestAudioDeviceModule::CreatePulsedNoiseCapturer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 91 · prototype

```
std::unique_ptr<PulsedNoiseCapturer> webrtc::TestAudioDeviceModule::CreatePulsedNoiseCapturer(int16_t max_amplitude,int sampling_frequency_in_hz,int num_channels=1)
```

Комментарий исходника

```
Returns a Capturer instance that generates a signal of `num_channels`
channels where every second frame is zero and every second frame is evenly
distributed random noise with max amplitude `max_amplitude`.
```

<a id="sym-2008546"></a>

## webrtc::TestAudioDeviceModule::CreateDiscardRenderer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 97 · prototype

```
std::unique_ptr<Renderer> webrtc::TestAudioDeviceModule::CreateDiscardRenderer(int sampling_frequency_in_hz,int num_channels=1)
```

Комментарий исходника

```
Returns a Renderer instance that does nothing with the audio data.
```

<a id="sym-2008547"></a>

## webrtc::TestAudioDeviceModule::CreateWavFileReader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 105 · prototype

```
std::unique_ptr<Capturer> webrtc::TestAudioDeviceModule::CreateWavFileReader(absl::string_view filename,int sampling_frequency_in_hz,int num_channels=1)
```

Комментарий исходника

```
Returns a Capturer instance that gets its data from a file. The sample rate
and channels will be checked against the Wav file.
```

<a id="sym-2008548"></a>

## webrtc::TestAudioDeviceModule::CreateWavFileReader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 114 · prototype

```
std::unique_ptr<Capturer> webrtc::TestAudioDeviceModule::CreateWavFileReader(absl::string_view filename,bool repeat=false)
```

Комментарий исходника

```
Returns a Capturer instance that gets its data from a file.
Automatically detects sample rate and num of channels.
`repeat` - if true, the file will be replayed from the start when we reach
the end of file.
```

<a id="sym-2008549"></a>

## webrtc::TestAudioDeviceModule::CreateWavFileWriter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 119 · prototype

```
std::unique_ptr<Renderer> webrtc::TestAudioDeviceModule::CreateWavFileWriter(absl::string_view filename,int sampling_frequency_in_hz,int num_channels=1)
```

Комментарий исходника

```
Returns a Renderer instance that writes its data to a file.
```

<a id="sym-2008550"></a>

## webrtc::TestAudioDeviceModule::CreateBoundedWavFileWriter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 127 · prototype

```
std::unique_ptr<Renderer> webrtc::TestAudioDeviceModule::CreateBoundedWavFileWriter(absl::string_view filename,int sampling_frequency_in_hz,int num_channels=1)
```

Комментарий исходника

```
Returns a Renderer instance that writes its data to a WAV file, cutting
off silence at the beginning (not necessarily perfect silence, see
kAmplitudeThreshold) and at the end (only actual 0 samples in this case).
```

<a id="sym-2008551"></a>

## webrtc::TestAudioDeviceModule::Init

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 132 · prototype

```
int32_t webrtc::TestAudioDeviceModule::Init()
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008552"></a>

## webrtc::TestAudioDeviceModule::RegisterAudioCallback

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 133 · prototype

```
int32_t webrtc::TestAudioDeviceModule::RegisterAudioCallback(AudioTransport * callback)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008553"></a>

## webrtc::TestAudioDeviceModule::StartPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 135 · prototype

```
int32_t webrtc::TestAudioDeviceModule::StartPlayout()
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008554"></a>

## webrtc::TestAudioDeviceModule::StopPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 136 · prototype

```
int32_t webrtc::TestAudioDeviceModule::StopPlayout()
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008555"></a>

## webrtc::TestAudioDeviceModule::StartRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 137 · prototype

```
int32_t webrtc::TestAudioDeviceModule::StartRecording()
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008556"></a>

## webrtc::TestAudioDeviceModule::StopRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 138 · prototype

```
int32_t webrtc::TestAudioDeviceModule::StopRecording()
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008557"></a>

## webrtc::TestAudioDeviceModule::Playing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 140 · prototype

```
bool webrtc::TestAudioDeviceModule::Playing() const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008558"></a>

## webrtc::TestAudioDeviceModule::Recording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 141 · prototype

```
bool webrtc::TestAudioDeviceModule::Recording() const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008559"></a>

## webrtc::TestAudioDeviceModule::WaitForRecordingEnd

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/include/test_audio_device.h, строка 144 · prototype

```
void webrtc::TestAudioDeviceModule::WaitForRecordingEnd()
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008560"></a>

## webrtc::AudioDeviceMac::AudioDeviceMac

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 63 · prototype

```
webrtc::AudioDeviceMac::AudioDeviceMac()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008561"></a>

## webrtc::AudioDeviceMac::~AudioDeviceMac

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 64 · prototype

```
webrtc::AudioDeviceMac::~AudioDeviceMac()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008562"></a>

## webrtc::AudioDeviceMac::ActiveAudioLayer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 67 · prototype

```
int32_t webrtc::AudioDeviceMac::ActiveAudioLayer(AudioDeviceModule::AudioLayer & audioLayer) const
```

Комментарий исходника

```
Retrieve the currently utilized audio layer
```

<a id="sym-2008563"></a>

## webrtc::AudioDeviceMac::Init

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 71 · prototype

```
InitStatus webrtc::AudioDeviceMac::Init()
```

Комментарий исходника

```
Main initializaton and termination
```

<a id="sym-2008564"></a>

## webrtc::AudioDeviceMac::Terminate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 72 · prototype

```
int32_t webrtc::AudioDeviceMac::Terminate()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008565"></a>

## webrtc::AudioDeviceMac::Initialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 73 · prototype

```
bool webrtc::AudioDeviceMac::Initialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008566"></a>

## webrtc::AudioDeviceMac::PlayoutDevices

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 76 · prototype

```
int16_t webrtc::AudioDeviceMac::PlayoutDevices()
```

Комментарий исходника

```
Device enumeration
```

<a id="sym-2008567"></a>

## webrtc::AudioDeviceMac::RecordingDevices

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 77 · prototype

```
int16_t webrtc::AudioDeviceMac::RecordingDevices()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008568"></a>

## webrtc::AudioDeviceMac::PlayoutDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 78 · prototype

```
int32_t webrtc::AudioDeviceMac::PlayoutDeviceName(uint16_t index,char name[kAdmMaxDeviceNameSize],char guid[kAdmMaxGuidSize])
```

Реализация для этой записи пока не установлена.

<a id="sym-2008569"></a>

## webrtc::AudioDeviceMac::RecordingDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 81 · prototype

```
int32_t webrtc::AudioDeviceMac::RecordingDeviceName(uint16_t index,char name[kAdmMaxDeviceNameSize],char guid[kAdmMaxGuidSize])
```

Реализация для этой записи пока не установлена.

<a id="sym-2008570"></a>

## webrtc::AudioDeviceMac::SetPlayoutDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 86 · prototype

```
int32_t webrtc::AudioDeviceMac::SetPlayoutDevice(uint16_t index)
```

Комментарий исходника

```
Device selection
```

<a id="sym-2008571"></a>

## webrtc::AudioDeviceMac::SetPlayoutDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 87 · prototype

```
int32_t webrtc::AudioDeviceMac::SetPlayoutDevice(AudioDeviceModule::WindowsDeviceType device)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008572"></a>

## webrtc::AudioDeviceMac::SetRecordingDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 88 · prototype

```
int32_t webrtc::AudioDeviceMac::SetRecordingDevice(uint16_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008573"></a>

## webrtc::AudioDeviceMac::SetRecordingDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 89 · prototype

```
int32_t webrtc::AudioDeviceMac::SetRecordingDevice(AudioDeviceModule::WindowsDeviceType device)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008574"></a>

## webrtc::AudioDeviceMac::PlayoutIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 93 · prototype

```
int32_t webrtc::AudioDeviceMac::PlayoutIsAvailable(bool & available)
```

Комментарий исходника

```
Audio transport initialization
```

<a id="sym-2008575"></a>

## webrtc::AudioDeviceMac::InitPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 94 · prototype

```
int32_t webrtc::AudioDeviceMac::InitPlayout()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008576"></a>

## webrtc::AudioDeviceMac::PlayoutIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 95 · prototype

```
bool webrtc::AudioDeviceMac::PlayoutIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008577"></a>

## webrtc::AudioDeviceMac::RecordingIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 96 · prototype

```
int32_t webrtc::AudioDeviceMac::RecordingIsAvailable(bool & available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008578"></a>

## webrtc::AudioDeviceMac::InitRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 97 · prototype

```
int32_t webrtc::AudioDeviceMac::InitRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008579"></a>

## webrtc::AudioDeviceMac::RecordingIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 98 · prototype

```
bool webrtc::AudioDeviceMac::RecordingIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008580"></a>

## webrtc::AudioDeviceMac::StartPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 101 · prototype

```
int32_t webrtc::AudioDeviceMac::StartPlayout()
```

Комментарий исходника

```
Audio transport control
```

<a id="sym-2008581"></a>

## webrtc::AudioDeviceMac::StopPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 102 · prototype

```
int32_t webrtc::AudioDeviceMac::StopPlayout()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008582"></a>

## webrtc::AudioDeviceMac::Playing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 103 · prototype

```
bool webrtc::AudioDeviceMac::Playing() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008583"></a>

## webrtc::AudioDeviceMac::StartRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 104 · prototype

```
int32_t webrtc::AudioDeviceMac::StartRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008584"></a>

## webrtc::AudioDeviceMac::StopRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 105 · prototype

```
int32_t webrtc::AudioDeviceMac::StopRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008585"></a>

## webrtc::AudioDeviceMac::Recording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 106 · prototype

```
bool webrtc::AudioDeviceMac::Recording() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008586"></a>

## webrtc::AudioDeviceMac::InitSpeaker

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 109 · prototype

```
int32_t webrtc::AudioDeviceMac::InitSpeaker()
```

Комментарий исходника

```
Audio mixer initialization
```

<a id="sym-2008587"></a>

## webrtc::AudioDeviceMac::SpeakerIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 110 · prototype

```
bool webrtc::AudioDeviceMac::SpeakerIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008588"></a>

## webrtc::AudioDeviceMac::InitMicrophone

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 111 · prototype

```
int32_t webrtc::AudioDeviceMac::InitMicrophone()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008589"></a>

## webrtc::AudioDeviceMac::MicrophoneIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 112 · prototype

```
bool webrtc::AudioDeviceMac::MicrophoneIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008590"></a>

## webrtc::AudioDeviceMac::SpeakerVolumeIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 115 · prototype

```
int32_t webrtc::AudioDeviceMac::SpeakerVolumeIsAvailable(bool & available)
```

Комментарий исходника

```
Speaker volume controls
```

<a id="sym-2008591"></a>

## webrtc::AudioDeviceMac::SetSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 117 · prototype

```
int32_t webrtc::AudioDeviceMac::SetSpeakerVolume(uint32_t volume)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008592"></a>

## webrtc::AudioDeviceMac::SpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 118 · prototype

```
int32_t webrtc::AudioDeviceMac::SpeakerVolume(uint32_t & volume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008593"></a>

## webrtc::AudioDeviceMac::MaxSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 119 · prototype

```
int32_t webrtc::AudioDeviceMac::MaxSpeakerVolume(uint32_t & maxVolume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008594"></a>

## webrtc::AudioDeviceMac::MinSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 120 · prototype

```
int32_t webrtc::AudioDeviceMac::MinSpeakerVolume(uint32_t & minVolume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008595"></a>

## webrtc::AudioDeviceMac::MicrophoneVolumeIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 123 · prototype

```
int32_t webrtc::AudioDeviceMac::MicrophoneVolumeIsAvailable(bool & available)
```

Комментарий исходника

```
Microphone volume controls
```

<a id="sym-2008596"></a>

## webrtc::AudioDeviceMac::SetMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 125 · prototype

```
int32_t webrtc::AudioDeviceMac::SetMicrophoneVolume(uint32_t volume)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008597"></a>

## webrtc::AudioDeviceMac::MicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 126 · prototype

```
int32_t webrtc::AudioDeviceMac::MicrophoneVolume(uint32_t & volume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008598"></a>

## webrtc::AudioDeviceMac::MaxMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 127 · prototype

```
int32_t webrtc::AudioDeviceMac::MaxMicrophoneVolume(uint32_t & maxVolume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008599"></a>

## webrtc::AudioDeviceMac::MinMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 128 · prototype

```
int32_t webrtc::AudioDeviceMac::MinMicrophoneVolume(uint32_t & minVolume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008600"></a>

## webrtc::AudioDeviceMac::MicrophoneMuteIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 131 · prototype

```
int32_t webrtc::AudioDeviceMac::MicrophoneMuteIsAvailable(bool & available)
```

Комментарий исходника

```
Microphone mute control
```

<a id="sym-2008601"></a>

## webrtc::AudioDeviceMac::SetMicrophoneMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 133 · prototype

```
int32_t webrtc::AudioDeviceMac::SetMicrophoneMute(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008602"></a>

## webrtc::AudioDeviceMac::MicrophoneMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 134 · prototype

```
int32_t webrtc::AudioDeviceMac::MicrophoneMute(bool & enabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008603"></a>

## webrtc::AudioDeviceMac::SpeakerMuteIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 137 · prototype

```
int32_t webrtc::AudioDeviceMac::SpeakerMuteIsAvailable(bool & available)
```

Комментарий исходника

```
Speaker mute control
```

<a id="sym-2008604"></a>

## webrtc::AudioDeviceMac::SetSpeakerMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 139 · prototype

```
int32_t webrtc::AudioDeviceMac::SetSpeakerMute(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008605"></a>

## webrtc::AudioDeviceMac::SpeakerMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 140 · prototype

```
int32_t webrtc::AudioDeviceMac::SpeakerMute(bool & enabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008606"></a>

## webrtc::AudioDeviceMac::StereoPlayoutIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 143 · prototype

```
int32_t webrtc::AudioDeviceMac::StereoPlayoutIsAvailable(bool & available)
```

Комментарий исходника

```
Stereo support
```

<a id="sym-2008607"></a>

## webrtc::AudioDeviceMac::SetStereoPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 145 · prototype

```
int32_t webrtc::AudioDeviceMac::SetStereoPlayout(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008608"></a>

## webrtc::AudioDeviceMac::StereoPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 146 · prototype

```
int32_t webrtc::AudioDeviceMac::StereoPlayout(bool & enabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008609"></a>

## webrtc::AudioDeviceMac::StereoRecordingIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 147 · prototype

```
int32_t webrtc::AudioDeviceMac::StereoRecordingIsAvailable(bool & available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008610"></a>

## webrtc::AudioDeviceMac::SetStereoRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 148 · prototype

```
int32_t webrtc::AudioDeviceMac::SetStereoRecording(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008611"></a>

## webrtc::AudioDeviceMac::StereoRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 149 · prototype

```
int32_t webrtc::AudioDeviceMac::StereoRecording(bool & enabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008612"></a>

## webrtc::AudioDeviceMac::PlayoutDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 152 · prototype

```
int32_t webrtc::AudioDeviceMac::PlayoutDelay(uint16_t & delayMS) const
```

Комментарий исходника

```
Delay information and control
```

<a id="sym-2008613"></a>

## webrtc::AudioDeviceMac::AttachAudioBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 154 · prototype

```
void webrtc::AudioDeviceMac::AttachAudioBuffer(AudioDeviceBuffer * audioBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008614"></a>

## webrtc::AudioDeviceMac::InitSpeakerLocked

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 158 · prototype

```
int32_t webrtc::AudioDeviceMac::InitSpeakerLocked()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008615"></a>

## webrtc::AudioDeviceMac::InitMicrophoneLocked

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 159 · prototype

```
int32_t webrtc::AudioDeviceMac::InitMicrophoneLocked()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008616"></a>

## webrtc::AudioDeviceMac::MicrophoneIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 161 · prototype

```
int32_t webrtc::AudioDeviceMac::MicrophoneIsAvailable(bool & available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008617"></a>

## webrtc::AudioDeviceMac::MicrophoneIsAvailableLocked

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 163 · prototype

```
int32_t webrtc::AudioDeviceMac::MicrophoneIsAvailableLocked(bool & available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008618"></a>

## webrtc::AudioDeviceMac::SpeakerIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 165 · prototype

```
int32_t webrtc::AudioDeviceMac::SpeakerIsAvailable(bool & available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008619"></a>

## webrtc::AudioDeviceMac::SpeakerIsAvailableLocked

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 167 · prototype

```
int32_t webrtc::AudioDeviceMac::SpeakerIsAvailableLocked(bool & available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008620"></a>

## webrtc::AudioDeviceMac::AtomicSet32

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 170 · prototype

```
void webrtc::AudioDeviceMac::AtomicSet32(int32_t * theValue,int32_t newValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008621"></a>

## webrtc::AudioDeviceMac::AtomicGet32

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 171 · prototype

```
int32_t webrtc::AudioDeviceMac::AtomicGet32(int32_t * theValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008622"></a>

## webrtc::AudioDeviceMac::logCAMsg

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 173 · prototype

```
void webrtc::AudioDeviceMac::logCAMsg(rtc::LoggingSeverity sev,const char * msg,const char * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008623"></a>

## webrtc::AudioDeviceMac::GetNumberDevices

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 177 · prototype

```
int32_t webrtc::AudioDeviceMac::GetNumberDevices(AudioObjectPropertyScope scope,AudioDeviceID scopedDeviceIds[],uint32_t deviceListLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008624"></a>

## webrtc::AudioDeviceMac::GetDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 181 · prototype

```
int32_t webrtc::AudioDeviceMac::GetDeviceName(AudioObjectPropertyScope scope,uint16_t index,rtc::ArrayView<char> name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008625"></a>

## webrtc::AudioDeviceMac::InitDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 185 · prototype

```
int32_t webrtc::AudioDeviceMac::InitDevice(uint16_t userDeviceIndex,AudioDeviceID & deviceId,bool isInput)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008626"></a>

## webrtc::AudioDeviceMac::SetDesiredPlayoutFormat

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 191 · prototype

```
OSStatus webrtc::AudioDeviceMac::SetDesiredPlayoutFormat()
```

Комментарий исходника

```
Always work with our preferred playout format inside VoE.
Then convert the output to the OS setting using an AudioConverter.
```

<a id="sym-2008627"></a>

## webrtc::AudioDeviceMac::objectListenerProc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 193 · prototype

```
OSStatus webrtc::AudioDeviceMac::objectListenerProc(AudioObjectID objectId,UInt32 numberAddresses,const AudioObjectPropertyAddress addresses[],void * clientData)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008628"></a>

## webrtc::AudioDeviceMac::implObjectListenerProc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 199 · prototype

```
OSStatus webrtc::AudioDeviceMac::implObjectListenerProc(AudioObjectID objectId,UInt32 numberAddresses,const AudioObjectPropertyAddress addresses[])
```

Реализация для этой записи пока не установлена.

<a id="sym-2008629"></a>

## webrtc::AudioDeviceMac::HandleDeviceChange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 203 · prototype

```
int32_t webrtc::AudioDeviceMac::HandleDeviceChange()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008630"></a>

## webrtc::AudioDeviceMac::HandleStreamFormatChange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 205 · prototype

```
int32_t webrtc::AudioDeviceMac::HandleStreamFormatChange(AudioObjectID objectId,AudioObjectPropertyAddress propertyAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008631"></a>

## webrtc::AudioDeviceMac::HandleDataSourceChange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 208 · prototype

```
int32_t webrtc::AudioDeviceMac::HandleDataSourceChange(AudioObjectID objectId,AudioObjectPropertyAddress propertyAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008632"></a>

## webrtc::AudioDeviceMac::HandleProcessorOverload

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 211 · prototype

```
int32_t webrtc::AudioDeviceMac::HandleProcessorOverload(AudioObjectPropertyAddress propertyAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008633"></a>

## webrtc::AudioDeviceMac::deviceIOProc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 213 · prototype

```
OSStatus webrtc::AudioDeviceMac::deviceIOProc(AudioDeviceID device,const AudioTimeStamp * now,const AudioBufferList * inputData,const AudioTimeStamp * inputTime,AudioBufferList * outputData,const AudioTimeStamp * outputTime,void * clientData)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008634"></a>

## webrtc::AudioDeviceMac::outConverterProc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 221 · prototype

```
OSStatus webrtc::AudioDeviceMac::outConverterProc(AudioConverterRef audioConverter,UInt32 * numberDataPackets,AudioBufferList * data,AudioStreamPacketDescription ** dataPacketDescription,void * userData)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008635"></a>

## webrtc::AudioDeviceMac::inDeviceIOProc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 228 · prototype

```
OSStatus webrtc::AudioDeviceMac::inDeviceIOProc(AudioDeviceID device,const AudioTimeStamp * now,const AudioBufferList * inputData,const AudioTimeStamp * inputTime,AudioBufferList * outputData,const AudioTimeStamp * outputTime,void * clientData)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008636"></a>

## webrtc::AudioDeviceMac::inConverterProc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 236 · prototype

```
OSStatus webrtc::AudioDeviceMac::inConverterProc(AudioConverterRef audioConverter,UInt32 * numberDataPackets,AudioBufferList * data,AudioStreamPacketDescription ** dataPacketDescription,void * inUserData)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008637"></a>

## webrtc::AudioDeviceMac::implDeviceIOProc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 243 · prototype

```
OSStatus webrtc::AudioDeviceMac::implDeviceIOProc(const AudioBufferList * inputData,const AudioTimeStamp * inputTime,AudioBufferList * outputData,const AudioTimeStamp * outputTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008638"></a>

## webrtc::AudioDeviceMac::implOutConverterProc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 249 · prototype

```
OSStatus webrtc::AudioDeviceMac::implOutConverterProc(UInt32 * numberDataPackets,AudioBufferList * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008639"></a>

## webrtc::AudioDeviceMac::implInDeviceIOProc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 252 · prototype

```
OSStatus webrtc::AudioDeviceMac::implInDeviceIOProc(const AudioBufferList * inputData,const AudioTimeStamp * inputTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008640"></a>

## webrtc::AudioDeviceMac::implInConverterProc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 256 · prototype

```
OSStatus webrtc::AudioDeviceMac::implInConverterProc(UInt32 * numberDataPackets,AudioBufferList * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008641"></a>

## webrtc::AudioDeviceMac::RunCapture

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 259 · prototype

```
void webrtc::AudioDeviceMac::RunCapture(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008642"></a>

## webrtc::AudioDeviceMac::RunRender

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 260 · prototype

```
void webrtc::AudioDeviceMac::RunRender(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008643"></a>

## webrtc::AudioDeviceMac::CaptureWorkerThread

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 261 · prototype

```
bool webrtc::AudioDeviceMac::CaptureWorkerThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008644"></a>

## webrtc::AudioDeviceMac::RenderWorkerThread

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 262 · prototype

```
bool webrtc::AudioDeviceMac::RenderWorkerThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008645"></a>

## webrtc::AudioDeviceMac::KeyPressed

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_device_mac.h, строка 264 · prototype

```
bool webrtc::AudioDeviceMac::KeyPressed()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008646"></a>

## webrtc::AudioMixerManagerMac::OpenSpeaker

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 24 · prototype

```
int32_t webrtc::AudioMixerManagerMac::OpenSpeaker(AudioDeviceID deviceID)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008647"></a>

## webrtc::AudioMixerManagerMac::OpenMicrophone

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 25 · prototype

```
int32_t webrtc::AudioMixerManagerMac::OpenMicrophone(AudioDeviceID deviceID)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008648"></a>

## webrtc::AudioMixerManagerMac::SetSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 26 · prototype

```
int32_t webrtc::AudioMixerManagerMac::SetSpeakerVolume(uint32_t volume)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008649"></a>

## webrtc::AudioMixerManagerMac::SpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 27 · prototype

```
int32_t webrtc::AudioMixerManagerMac::SpeakerVolume(uint32_t & volume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008650"></a>

## webrtc::AudioMixerManagerMac::MaxSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 28 · prototype

```
int32_t webrtc::AudioMixerManagerMac::MaxSpeakerVolume(uint32_t & maxVolume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008651"></a>

## webrtc::AudioMixerManagerMac::MinSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 29 · prototype

```
int32_t webrtc::AudioMixerManagerMac::MinSpeakerVolume(uint32_t & minVolume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008652"></a>

## webrtc::AudioMixerManagerMac::SpeakerVolumeIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 30 · prototype

```
int32_t webrtc::AudioMixerManagerMac::SpeakerVolumeIsAvailable(bool & available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008653"></a>

## webrtc::AudioMixerManagerMac::SpeakerMuteIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 31 · prototype

```
int32_t webrtc::AudioMixerManagerMac::SpeakerMuteIsAvailable(bool & available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008654"></a>

## webrtc::AudioMixerManagerMac::SetSpeakerMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 32 · prototype

```
int32_t webrtc::AudioMixerManagerMac::SetSpeakerMute(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008655"></a>

## webrtc::AudioMixerManagerMac::SpeakerMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 33 · prototype

```
int32_t webrtc::AudioMixerManagerMac::SpeakerMute(bool & enabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008656"></a>

## webrtc::AudioMixerManagerMac::StereoPlayoutIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 34 · prototype

```
int32_t webrtc::AudioMixerManagerMac::StereoPlayoutIsAvailable(bool & available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008657"></a>

## webrtc::AudioMixerManagerMac::StereoRecordingIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 35 · prototype

```
int32_t webrtc::AudioMixerManagerMac::StereoRecordingIsAvailable(bool & available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008658"></a>

## webrtc::AudioMixerManagerMac::MicrophoneMuteIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 36 · prototype

```
int32_t webrtc::AudioMixerManagerMac::MicrophoneMuteIsAvailable(bool & available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008659"></a>

## webrtc::AudioMixerManagerMac::SetMicrophoneMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 37 · prototype

```
int32_t webrtc::AudioMixerManagerMac::SetMicrophoneMute(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008660"></a>

## webrtc::AudioMixerManagerMac::MicrophoneMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 38 · prototype

```
int32_t webrtc::AudioMixerManagerMac::MicrophoneMute(bool & enabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008661"></a>

## webrtc::AudioMixerManagerMac::MicrophoneVolumeIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 39 · prototype

```
int32_t webrtc::AudioMixerManagerMac::MicrophoneVolumeIsAvailable(bool & available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008662"></a>

## webrtc::AudioMixerManagerMac::SetMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 40 · prototype

```
int32_t webrtc::AudioMixerManagerMac::SetMicrophoneVolume(uint32_t volume)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008663"></a>

## webrtc::AudioMixerManagerMac::MicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 41 · prototype

```
int32_t webrtc::AudioMixerManagerMac::MicrophoneVolume(uint32_t & volume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008664"></a>

## webrtc::AudioMixerManagerMac::MaxMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 42 · prototype

```
int32_t webrtc::AudioMixerManagerMac::MaxMicrophoneVolume(uint32_t & maxVolume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008665"></a>

## webrtc::AudioMixerManagerMac::MinMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 43 · prototype

```
int32_t webrtc::AudioMixerManagerMac::MinMicrophoneVolume(uint32_t & minVolume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008666"></a>

## webrtc::AudioMixerManagerMac::Close

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 44 · prototype

```
int32_t webrtc::AudioMixerManagerMac::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008667"></a>

## webrtc::AudioMixerManagerMac::CloseSpeaker

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 45 · prototype

```
int32_t webrtc::AudioMixerManagerMac::CloseSpeaker()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008668"></a>

## webrtc::AudioMixerManagerMac::CloseMicrophone

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 46 · prototype

```
int32_t webrtc::AudioMixerManagerMac::CloseMicrophone()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008669"></a>

## webrtc::AudioMixerManagerMac::SpeakerIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 47 · prototype

```
bool webrtc::AudioMixerManagerMac::SpeakerIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008670"></a>

## webrtc::AudioMixerManagerMac::MicrophoneIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 48 · prototype

```
bool webrtc::AudioMixerManagerMac::MicrophoneIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008671"></a>

## webrtc::AudioMixerManagerMac::AudioMixerManagerMac

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 51 · prototype

```
webrtc::AudioMixerManagerMac::AudioMixerManagerMac()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008672"></a>

## webrtc::AudioMixerManagerMac::~AudioMixerManagerMac

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 52 · prototype

```
webrtc::AudioMixerManagerMac::~AudioMixerManagerMac()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008673"></a>

## webrtc::AudioMixerManagerMac::CloseSpeakerLocked

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 55 · prototype

```
int32_t webrtc::AudioMixerManagerMac::CloseSpeakerLocked()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008674"></a>

## webrtc::AudioMixerManagerMac::CloseMicrophoneLocked

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 56 · prototype

```
int32_t webrtc::AudioMixerManagerMac::CloseMicrophoneLocked()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008675"></a>

## webrtc::AudioMixerManagerMac::logCAMsg

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mac/audio_mixer_manager_mac.h, строка 57 · prototype

```
void webrtc::AudioMixerManagerMac::logCAMsg(rtc::LoggingSeverity sev,const char * msg,const char * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008676"></a>

## webrtc::MockAudioDeviceBuffer::~MockAudioDeviceBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/mock_audio_device_buffer.h, строка 22 · function

```
webrtc::MockAudioDeviceBuffer::~MockAudioDeviceBuffer()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-2008677"></a>

## webrtc::AudioDeviceWindowsCore::AudioDeviceWindowsCore

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 51 · prototype

```
webrtc::AudioDeviceWindowsCore::AudioDeviceWindowsCore()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008678"></a>

## webrtc::AudioDeviceWindowsCore::~AudioDeviceWindowsCore

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 52 · prototype

```
webrtc::AudioDeviceWindowsCore::~AudioDeviceWindowsCore()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008679"></a>

## webrtc::AudioDeviceWindowsCore::CoreAudioIsSupported

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 54 · prototype

```
bool webrtc::AudioDeviceWindowsCore::CoreAudioIsSupported()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008680"></a>

## webrtc::AudioDeviceWindowsCore::ActiveAudioLayer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 57 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::ActiveAudioLayer(AudioDeviceModule::AudioLayer & audioLayer) const
```

Комментарий исходника

```
Retrieve the currently utilized audio layer
```

<a id="sym-2008681"></a>

## webrtc::AudioDeviceWindowsCore::Init

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 61 · prototype

```
InitStatus webrtc::AudioDeviceWindowsCore::Init()
```

Комментарий исходника

```
Main initializaton and termination
```

<a id="sym-2008682"></a>

## webrtc::AudioDeviceWindowsCore::Terminate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 62 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::Terminate()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008683"></a>

## webrtc::AudioDeviceWindowsCore::Initialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 63 · prototype

```
bool webrtc::AudioDeviceWindowsCore::Initialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008684"></a>

## webrtc::AudioDeviceWindowsCore::PlayoutDevices

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 66 · prototype

```
int16_t webrtc::AudioDeviceWindowsCore::PlayoutDevices()
```

Комментарий исходника

```
Device enumeration
```

<a id="sym-2008685"></a>

## webrtc::AudioDeviceWindowsCore::RecordingDevices

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 67 · prototype

```
int16_t webrtc::AudioDeviceWindowsCore::RecordingDevices()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008686"></a>

## webrtc::AudioDeviceWindowsCore::PlayoutDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 68 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::PlayoutDeviceName(uint16_t index,char name[kAdmMaxDeviceNameSize],char guid[kAdmMaxGuidSize])
```

Реализация для этой записи пока не установлена.

<a id="sym-2008687"></a>

## webrtc::AudioDeviceWindowsCore::RecordingDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 72 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::RecordingDeviceName(uint16_t index,char name[kAdmMaxDeviceNameSize],char guid[kAdmMaxGuidSize])
```

Реализация для этой записи пока не установлена.

<a id="sym-2008688"></a>

## webrtc::AudioDeviceWindowsCore::SetPlayoutDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 78 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::SetPlayoutDevice(uint16_t index)
```

Комментарий исходника

```
Device selection
```

<a id="sym-2008689"></a>

## webrtc::AudioDeviceWindowsCore::SetPlayoutDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 79 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::SetPlayoutDevice(AudioDeviceModule::WindowsDeviceType device)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008690"></a>

## webrtc::AudioDeviceWindowsCore::SetRecordingDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 80 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::SetRecordingDevice(uint16_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008691"></a>

## webrtc::AudioDeviceWindowsCore::SetRecordingDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 81 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::SetRecordingDevice(AudioDeviceModule::WindowsDeviceType device)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008692"></a>

## webrtc::AudioDeviceWindowsCore::PlayoutIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 85 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::PlayoutIsAvailable(bool & available)
```

Комментарий исходника

```
Audio transport initialization
```

<a id="sym-2008693"></a>

## webrtc::AudioDeviceWindowsCore::InitPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 86 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::InitPlayout()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008694"></a>

## webrtc::AudioDeviceWindowsCore::PlayoutIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 87 · prototype

```
bool webrtc::AudioDeviceWindowsCore::PlayoutIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008695"></a>

## webrtc::AudioDeviceWindowsCore::RecordingIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 88 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::RecordingIsAvailable(bool & available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008696"></a>

## webrtc::AudioDeviceWindowsCore::InitRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 89 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::InitRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008697"></a>

## webrtc::AudioDeviceWindowsCore::RecordingIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 90 · prototype

```
bool webrtc::AudioDeviceWindowsCore::RecordingIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008698"></a>

## webrtc::AudioDeviceWindowsCore::StartPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 93 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::StartPlayout()
```

Комментарий исходника

```
Audio transport control
```

<a id="sym-2008699"></a>

## webrtc::AudioDeviceWindowsCore::StopPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 94 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::StopPlayout()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008700"></a>

## webrtc::AudioDeviceWindowsCore::Playing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 95 · prototype

```
bool webrtc::AudioDeviceWindowsCore::Playing() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008701"></a>

## webrtc::AudioDeviceWindowsCore::StartRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 96 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::StartRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008702"></a>

## webrtc::AudioDeviceWindowsCore::StopRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 97 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::StopRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008703"></a>

## webrtc::AudioDeviceWindowsCore::Recording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 98 · prototype

```
bool webrtc::AudioDeviceWindowsCore::Recording() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008704"></a>

## webrtc::AudioDeviceWindowsCore::InitSpeaker

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 101 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::InitSpeaker()
```

Комментарий исходника

```
Audio mixer initialization
```

<a id="sym-2008705"></a>

## webrtc::AudioDeviceWindowsCore::SpeakerIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 102 · prototype

```
bool webrtc::AudioDeviceWindowsCore::SpeakerIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008706"></a>

## webrtc::AudioDeviceWindowsCore::InitMicrophone

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 103 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::InitMicrophone()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008707"></a>

## webrtc::AudioDeviceWindowsCore::MicrophoneIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 104 · prototype

```
bool webrtc::AudioDeviceWindowsCore::MicrophoneIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008708"></a>

## webrtc::AudioDeviceWindowsCore::SpeakerVolumeIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 107 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::SpeakerVolumeIsAvailable(bool & available)
```

Комментарий исходника

```
Speaker volume controls
```

<a id="sym-2008709"></a>

## webrtc::AudioDeviceWindowsCore::SetSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 109 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::SetSpeakerVolume(uint32_t volume)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008710"></a>

## webrtc::AudioDeviceWindowsCore::SpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 110 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::SpeakerVolume(uint32_t & volume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008711"></a>

## webrtc::AudioDeviceWindowsCore::MaxSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 112 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::MaxSpeakerVolume(uint32_t & maxVolume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008712"></a>

## webrtc::AudioDeviceWindowsCore::MinSpeakerVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 113 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::MinSpeakerVolume(uint32_t & minVolume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008713"></a>

## webrtc::AudioDeviceWindowsCore::MicrophoneVolumeIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 116 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::MicrophoneVolumeIsAvailable(bool & available)
```

Комментарий исходника

```
Microphone volume controls
```

<a id="sym-2008714"></a>

## webrtc::AudioDeviceWindowsCore::SetMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 118 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::SetMicrophoneVolume(uint32_t volume)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008715"></a>

## webrtc::AudioDeviceWindowsCore::MicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 120 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::MicrophoneVolume(uint32_t & volume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008716"></a>

## webrtc::AudioDeviceWindowsCore::MaxMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 122 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::MaxMicrophoneVolume(uint32_t & maxVolume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008717"></a>

## webrtc::AudioDeviceWindowsCore::MinMicrophoneVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 123 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::MinMicrophoneVolume(uint32_t & minVolume) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008718"></a>

## webrtc::AudioDeviceWindowsCore::SpeakerMuteIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 126 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::SpeakerMuteIsAvailable(bool & available)
```

Комментарий исходника

```
Speaker mute control
```

<a id="sym-2008719"></a>

## webrtc::AudioDeviceWindowsCore::SetSpeakerMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 128 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::SetSpeakerMute(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008720"></a>

## webrtc::AudioDeviceWindowsCore::SpeakerMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 129 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::SpeakerMute(bool & enabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008721"></a>

## webrtc::AudioDeviceWindowsCore::MicrophoneMuteIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 132 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::MicrophoneMuteIsAvailable(bool & available)
```

Комментарий исходника

```
Microphone mute control
```

<a id="sym-2008722"></a>

## webrtc::AudioDeviceWindowsCore::SetMicrophoneMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 134 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::SetMicrophoneMute(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008723"></a>

## webrtc::AudioDeviceWindowsCore::MicrophoneMute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 135 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::MicrophoneMute(bool & enabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008724"></a>

## webrtc::AudioDeviceWindowsCore::StereoPlayoutIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 138 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::StereoPlayoutIsAvailable(bool & available)
```

Комментарий исходника

```
Stereo support
```

<a id="sym-2008725"></a>

## webrtc::AudioDeviceWindowsCore::SetStereoPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 139 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::SetStereoPlayout(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008726"></a>

## webrtc::AudioDeviceWindowsCore::StereoPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 140 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::StereoPlayout(bool & enabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008727"></a>

## webrtc::AudioDeviceWindowsCore::StereoRecordingIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 141 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::StereoRecordingIsAvailable(bool & available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008728"></a>

## webrtc::AudioDeviceWindowsCore::SetStereoRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 142 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::SetStereoRecording(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008729"></a>

## webrtc::AudioDeviceWindowsCore::StereoRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 143 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::StereoRecording(bool & enabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008730"></a>

## webrtc::AudioDeviceWindowsCore::PlayoutDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 147 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::PlayoutDelay(uint16_t & delayMS) const
```

Комментарий исходника

```
Delay information and control
```

<a id="sym-2008731"></a>

## webrtc::AudioDeviceWindowsCore::BuiltInAECIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 150 · prototype

```
bool webrtc::AudioDeviceWindowsCore::BuiltInAECIsAvailable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008732"></a>

## webrtc::AudioDeviceWindowsCore::EnableBuiltInAEC

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 152 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::EnableBuiltInAEC(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008733"></a>

## webrtc::AudioDeviceWindowsCore::AttachAudioBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 155 · prototype

```
void webrtc::AudioDeviceWindowsCore::AttachAudioBuffer(AudioDeviceBuffer * audioBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008734"></a>

## webrtc::AudioDeviceWindowsCore::KeyPressed

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 158 · prototype

```
bool webrtc::AudioDeviceWindowsCore::KeyPressed() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008735"></a>

## webrtc::AudioDeviceWindowsCore::InitSpeakerLocked

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 168 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::InitSpeakerLocked()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008736"></a>

## webrtc::AudioDeviceWindowsCore::InitMicrophoneLocked

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 169 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::InitMicrophoneLocked()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008737"></a>

## webrtc::AudioDeviceWindowsCore::PlayoutDevicesLocked

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 170 · prototype

```
int16_t webrtc::AudioDeviceWindowsCore::PlayoutDevicesLocked()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008738"></a>

## webrtc::AudioDeviceWindowsCore::RecordingDevicesLocked

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 171 · prototype

```
int16_t webrtc::AudioDeviceWindowsCore::RecordingDevicesLocked()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008739"></a>

## webrtc::AudioDeviceWindowsCore::InitCaptureThreadPriority

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 172 · prototype

```
DWORD webrtc::AudioDeviceWindowsCore::InitCaptureThreadPriority()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008740"></a>

## webrtc::AudioDeviceWindowsCore::RevertCaptureThreadPriority

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 173 · prototype

```
void webrtc::AudioDeviceWindowsCore::RevertCaptureThreadPriority()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008741"></a>

## webrtc::AudioDeviceWindowsCore::WSAPICaptureThread

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 174 · prototype

```
DWORD WINAPI webrtc::AudioDeviceWindowsCore::WSAPICaptureThread(LPVOID context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008742"></a>

## webrtc::AudioDeviceWindowsCore::DoCaptureThread

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 175 · prototype

```
DWORD webrtc::AudioDeviceWindowsCore::DoCaptureThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008743"></a>

## webrtc::AudioDeviceWindowsCore::WSAPICaptureThreadPollDMO

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 177 · prototype

```
DWORD WINAPI webrtc::AudioDeviceWindowsCore::WSAPICaptureThreadPollDMO(LPVOID context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008744"></a>

## webrtc::AudioDeviceWindowsCore::DoCaptureThreadPollDMO

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 178 · prototype

```
DWORD webrtc::AudioDeviceWindowsCore::DoCaptureThreadPollDMO()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008745"></a>

## webrtc::AudioDeviceWindowsCore::WSAPIRenderThread

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 180 · prototype

```
DWORD WINAPI webrtc::AudioDeviceWindowsCore::WSAPIRenderThread(LPVOID context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008746"></a>

## webrtc::AudioDeviceWindowsCore::DoRenderThread

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 181 · prototype

```
DWORD webrtc::AudioDeviceWindowsCore::DoRenderThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008747"></a>

## webrtc::AudioDeviceWindowsCore::_Lock

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 183 · prototype

```
void webrtc::AudioDeviceWindowsCore::_Lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008748"></a>

## webrtc::AudioDeviceWindowsCore::_UnLock

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 184 · prototype

```
void webrtc::AudioDeviceWindowsCore::_UnLock()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008749"></a>

## webrtc::AudioDeviceWindowsCore::SetDMOProperties

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 186 · prototype

```
int webrtc::AudioDeviceWindowsCore::SetDMOProperties()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008750"></a>

## webrtc::AudioDeviceWindowsCore::SetBoolProperty

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 188 · prototype

```
int webrtc::AudioDeviceWindowsCore::SetBoolProperty(IPropertyStore * ptrPS,REFPROPERTYKEY key,VARIANT_BOOL value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008751"></a>

## webrtc::AudioDeviceWindowsCore::SetVtI4Property

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 192 · prototype

```
int webrtc::AudioDeviceWindowsCore::SetVtI4Property(IPropertyStore * ptrPS,REFPROPERTYKEY key,LONG value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008752"></a>

## webrtc::AudioDeviceWindowsCore::_EnumerateEndpointDevicesAll

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 194 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::_EnumerateEndpointDevicesAll(EDataFlow dataFlow) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008753"></a>

## webrtc::AudioDeviceWindowsCore::_TraceCOMError

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 195 · prototype

```
void webrtc::AudioDeviceWindowsCore::_TraceCOMError(HRESULT hr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008754"></a>

## webrtc::AudioDeviceWindowsCore::_RefreshDeviceList

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 197 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::_RefreshDeviceList(EDataFlow dir)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008755"></a>

## webrtc::AudioDeviceWindowsCore::_DeviceListCount

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 198 · prototype

```
int16_t webrtc::AudioDeviceWindowsCore::_DeviceListCount(EDataFlow dir)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008756"></a>

## webrtc::AudioDeviceWindowsCore::_GetDefaultDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 199 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::_GetDefaultDeviceName(EDataFlow dir,ERole role,LPWSTR szBuffer,int bufferLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008757"></a>

## webrtc::AudioDeviceWindowsCore::_GetListDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 203 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::_GetListDeviceName(EDataFlow dir,int index,LPWSTR szBuffer,int bufferLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008758"></a>

## webrtc::AudioDeviceWindowsCore::_GetDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 207 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::_GetDeviceName(IMMDevice * pDevice,LPWSTR pszBuffer,int bufferLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008759"></a>

## webrtc::AudioDeviceWindowsCore::_GetListDeviceID

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 208 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::_GetListDeviceID(EDataFlow dir,int index,LPWSTR szBuffer,int bufferLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008760"></a>

## webrtc::AudioDeviceWindowsCore::_GetDefaultDeviceID

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 212 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::_GetDefaultDeviceID(EDataFlow dir,ERole role,LPWSTR szBuffer,int bufferLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008761"></a>

## webrtc::AudioDeviceWindowsCore::_GetDefaultDeviceIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 216 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::_GetDefaultDeviceIndex(EDataFlow dir,ERole role,int * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008762"></a>

## webrtc::AudioDeviceWindowsCore::_GetDeviceID

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 217 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::_GetDeviceID(IMMDevice * pDevice,LPWSTR pszBuffer,int bufferLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008763"></a>

## webrtc::AudioDeviceWindowsCore::_GetDefaultDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 218 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::_GetDefaultDevice(EDataFlow dir,ERole role,IMMDevice ** ppDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008764"></a>

## webrtc::AudioDeviceWindowsCore::_GetListDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 219 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::_GetListDevice(EDataFlow dir,int index,IMMDevice ** ppDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008765"></a>

## webrtc::AudioDeviceWindowsCore::InitRecordingDMO

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 221 · prototype

```
int32_t webrtc::AudioDeviceWindowsCore::InitRecordingDMO()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008766"></a>

## webrtc::AudioDeviceWindowsCore::RTC_ACQUIRED_AFTER

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_core_win.h, строка 226 · prototype

```
Mutex volume_mutex_ webrtc::AudioDeviceWindowsCore::RTC_ACQUIRED_AFTER(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1747)

<a id="sym-2008767"></a>

## webrtc::webrtc_win::AudioInput::~AudioInput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 31 · function

```
webrtc::webrtc_win::AudioInput::~AudioInput()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-2008768"></a>

## webrtc::webrtc_win::AudioInput::Init

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 33 · prototype

```
int webrtc::webrtc_win::AudioInput::Init()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008769"></a>

## webrtc::webrtc_win::AudioInput::Terminate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 34 · prototype

```
int webrtc::webrtc_win::AudioInput::Terminate()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008770"></a>

## webrtc::webrtc_win::AudioInput::NumDevices

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 35 · prototype

```
int webrtc::webrtc_win::AudioInput::NumDevices() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008771"></a>

## webrtc::webrtc_win::AudioInput::SetDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 36 · prototype

```
int webrtc::webrtc_win::AudioInput::SetDevice(int index)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008772"></a>

## webrtc::webrtc_win::AudioInput::SetDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 37 · prototype

```
int webrtc::webrtc_win::AudioInput::SetDevice(AudioDeviceModule::WindowsDeviceType device)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008773"></a>

## webrtc::webrtc_win::AudioInput::DeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 38 · prototype

```
int webrtc::webrtc_win::AudioInput::DeviceName(int index,std::string * name,std::string * guid)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008774"></a>

## webrtc::webrtc_win::AudioInput::AttachAudioBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 39 · prototype

```
void webrtc::webrtc_win::AudioInput::AttachAudioBuffer(AudioDeviceBuffer * audio_buffer)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008775"></a>

## webrtc::webrtc_win::AudioInput::RecordingIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 40 · prototype

```
bool webrtc::webrtc_win::AudioInput::RecordingIsInitialized() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008776"></a>

## webrtc::webrtc_win::AudioInput::InitRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 41 · prototype

```
int webrtc::webrtc_win::AudioInput::InitRecording()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008777"></a>

## webrtc::webrtc_win::AudioInput::StartRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 42 · prototype

```
int webrtc::webrtc_win::AudioInput::StartRecording()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008778"></a>

## webrtc::webrtc_win::AudioInput::StopRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 43 · prototype

```
int webrtc::webrtc_win::AudioInput::StopRecording()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008779"></a>

## webrtc::webrtc_win::AudioInput::Recording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 44 · prototype

```
bool webrtc::webrtc_win::AudioInput::Recording()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008780"></a>

## webrtc::webrtc_win::AudioInput::VolumeIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 45 · prototype

```
int webrtc::webrtc_win::AudioInput::VolumeIsAvailable(bool * available)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008781"></a>

## webrtc::webrtc_win::AudioInput::RestartRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 46 · prototype

```
int webrtc::webrtc_win::AudioInput::RestartRecording()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008782"></a>

## webrtc::webrtc_win::AudioInput::Restarting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 47 · prototype

```
bool webrtc::webrtc_win::AudioInput::Restarting() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008783"></a>

## webrtc::webrtc_win::AudioInput::SetSampleRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 48 · prototype

```
int webrtc::webrtc_win::AudioInput::SetSampleRate(uint32_t sample_rate)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008784"></a>

## webrtc::webrtc_win::AudioOutput::~AudioOutput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 55 · function

```
webrtc::webrtc_win::AudioOutput::~AudioOutput()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-2008785"></a>

## webrtc::webrtc_win::AudioOutput::Init

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 57 · prototype

```
int webrtc::webrtc_win::AudioOutput::Init()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008786"></a>

## webrtc::webrtc_win::AudioOutput::Terminate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 58 · prototype

```
int webrtc::webrtc_win::AudioOutput::Terminate()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008787"></a>

## webrtc::webrtc_win::AudioOutput::NumDevices

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 59 · prototype

```
int webrtc::webrtc_win::AudioOutput::NumDevices() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008788"></a>

## webrtc::webrtc_win::AudioOutput::SetDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 60 · prototype

```
int webrtc::webrtc_win::AudioOutput::SetDevice(int index)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008789"></a>

## webrtc::webrtc_win::AudioOutput::SetDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 61 · prototype

```
int webrtc::webrtc_win::AudioOutput::SetDevice(AudioDeviceModule::WindowsDeviceType device)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008790"></a>

## webrtc::webrtc_win::AudioOutput::DeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 62 · prototype

```
int webrtc::webrtc_win::AudioOutput::DeviceName(int index,std::string * name,std::string * guid)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008791"></a>

## webrtc::webrtc_win::AudioOutput::AttachAudioBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 63 · prototype

```
void webrtc::webrtc_win::AudioOutput::AttachAudioBuffer(AudioDeviceBuffer * audio_buffer)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008792"></a>

## webrtc::webrtc_win::AudioOutput::PlayoutIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 64 · prototype

```
bool webrtc::webrtc_win::AudioOutput::PlayoutIsInitialized() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008793"></a>

## webrtc::webrtc_win::AudioOutput::InitPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 65 · prototype

```
int webrtc::webrtc_win::AudioOutput::InitPlayout()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008794"></a>

## webrtc::webrtc_win::AudioOutput::StartPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 66 · prototype

```
int webrtc::webrtc_win::AudioOutput::StartPlayout()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008795"></a>

## webrtc::webrtc_win::AudioOutput::StopPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 67 · prototype

```
int webrtc::webrtc_win::AudioOutput::StopPlayout()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008796"></a>

## webrtc::webrtc_win::AudioOutput::Playing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 68 · prototype

```
bool webrtc::webrtc_win::AudioOutput::Playing()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008797"></a>

## webrtc::webrtc_win::AudioOutput::VolumeIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 69 · prototype

```
int webrtc::webrtc_win::AudioOutput::VolumeIsAvailable(bool * available)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008798"></a>

## webrtc::webrtc_win::AudioOutput::RestartPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 70 · prototype

```
int webrtc::webrtc_win::AudioOutput::RestartPlayout()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008799"></a>

## webrtc::webrtc_win::AudioOutput::Restarting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 71 · prototype

```
bool webrtc::webrtc_win::AudioOutput::Restarting() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008800"></a>

## webrtc::webrtc_win::AudioOutput::SetSampleRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 72 · prototype

```
int webrtc::webrtc_win::AudioOutput::SetSampleRate(uint32_t sample_rate)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2008801"></a>

## webrtc::webrtc_win::CreateWindowsCoreAudioAudioDeviceModuleFromInputAndOutput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/audio_device_module_win.h, строка 78 · prototype

```
rtc::scoped_refptr<AudioDeviceModuleForTest> webrtc::webrtc_win::CreateWindowsCoreAudioAudioDeviceModuleFromInputAndOutput(std::unique_ptr<AudioInput> audio_input,std::unique_ptr<AudioOutput> audio_output,TaskQueueFactory * task_queue_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008802"></a>

## webrtc::webrtc_win::CoreAudioBase::as_integer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 56 · function

```
std::underlying_type<T>::type webrtc::webrtc_win::CoreAudioBase::as_integer(T const value)
```

AST · строки 56–58

```
57 Возвращает static_cast<typename std::underlying_type<T>::type>(value)
```

<a id="sym-2008803"></a>

## webrtc::webrtc_win::CoreAudioBase::ThreadRun

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 74 · prototype

```
void webrtc::webrtc_win::CoreAudioBase::ThreadRun()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008804"></a>

## webrtc::webrtc_win::CoreAudioBase::CoreAudioBase

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 76 · prototype

```
webrtc::webrtc_win::CoreAudioBase::CoreAudioBase(const CoreAudioBase &)
```

Явное объявление · строки 76–76

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2008805"></a>

## webrtc::webrtc_win::CoreAudioBase::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 77 · prototype

```
CoreAudioBase & webrtc::webrtc_win::CoreAudioBase::operator =(const CoreAudioBase &)
```

Явное объявление · строки 77–77

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2008806"></a>

## webrtc::webrtc_win::CoreAudioBase::CoreAudioBase

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 80 · prototype

```
webrtc::webrtc_win::CoreAudioBase::CoreAudioBase(Direction direction,bool automatic_restart,OnDataCallback data_callback,OnErrorCallback error_callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008807"></a>

## webrtc::webrtc_win::CoreAudioBase::~CoreAudioBase

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 84 · prototype

```
webrtc::webrtc_win::CoreAudioBase::~CoreAudioBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008808"></a>

## webrtc::webrtc_win::CoreAudioBase::GetDeviceID

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 86 · prototype

```
std::string webrtc::webrtc_win::CoreAudioBase::GetDeviceID(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008809"></a>

## webrtc::webrtc_win::CoreAudioBase::SetDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 87 · prototype

```
int webrtc::webrtc_win::CoreAudioBase::SetDevice(int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008810"></a>

## webrtc::webrtc_win::CoreAudioBase::DeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 88 · prototype

```
int webrtc::webrtc_win::CoreAudioBase::DeviceName(int index,std::string * name,std::string * guid) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008811"></a>

## webrtc::webrtc_win::CoreAudioBase::SwitchDeviceIfNeeded

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 93 · prototype

```
bool webrtc::webrtc_win::CoreAudioBase::SwitchDeviceIfNeeded()
```

Комментарий исходника

```
Checks if the current device ID is no longer in use (e.g. due to a
disconnected stream), and if so, switches device to the default audio
device. Called on the audio thread during restart attempts.
```

<a id="sym-2008812"></a>

## webrtc::webrtc_win::CoreAudioBase::Init

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 95 · prototype

```
bool webrtc::webrtc_win::CoreAudioBase::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008813"></a>

## webrtc::webrtc_win::CoreAudioBase::Start

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 96 · prototype

```
bool webrtc::webrtc_win::CoreAudioBase::Start()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008814"></a>

## webrtc::webrtc_win::CoreAudioBase::Stop

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 97 · prototype

```
bool webrtc::webrtc_win::CoreAudioBase::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008815"></a>

## webrtc::webrtc_win::CoreAudioBase::IsVolumeControlAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 98 · prototype

```
bool webrtc::webrtc_win::CoreAudioBase::IsVolumeControlAvailable(bool * available) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008816"></a>

## webrtc::webrtc_win::CoreAudioBase::Restart

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 99 · prototype

```
bool webrtc::webrtc_win::CoreAudioBase::Restart()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008817"></a>

## webrtc::webrtc_win::CoreAudioBase::direction

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 101 · function

```
Direction webrtc::webrtc_win::CoreAudioBase::direction() const
```

AST · строки 101–101

```
101 Возвращает direction_
```

<a id="sym-2008818"></a>

## webrtc::webrtc_win::CoreAudioBase::automatic_restart

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 102 · function

```
bool webrtc::webrtc_win::CoreAudioBase::automatic_restart() const
```

AST · строки 102–102

```
102 Возвращает automatic_restart_
```

<a id="sym-2008819"></a>

## webrtc::webrtc_win::CoreAudioBase::ReleaseCOMObjects

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 105 · prototype

```
void webrtc::webrtc_win::CoreAudioBase::ReleaseCOMObjects()
```

Комментарий исходника

```
Releases all allocated COM resources in the base class.
```

<a id="sym-2008820"></a>

## webrtc::webrtc_win::CoreAudioBase::NumberOfActiveDevices

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 109 · prototype

```
int webrtc::webrtc_win::CoreAudioBase::NumberOfActiveDevices() const
```

Комментарий исходника

```
Returns number of active devices given the specified `direction_` set
by the parent (input or output).
```

<a id="sym-2008821"></a>

## webrtc::webrtc_win::CoreAudioBase::NumberOfEnumeratedDevices

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 115 · prototype

```
int webrtc::webrtc_win::CoreAudioBase::NumberOfEnumeratedDevices() const
```

Комментарий исходника

```
Returns total number of enumerated audio devices which is the sum of all
active devices plus two extra (one default and one default
communications). The value in `direction_` determines if capture or
render devices are counted.
```

<a id="sym-2008822"></a>

## webrtc::webrtc_win::CoreAudioBase::IsInput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 117 · prototype

```
bool webrtc::webrtc_win::CoreAudioBase::IsInput() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008823"></a>

## webrtc::webrtc_win::CoreAudioBase::IsOutput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 118 · prototype

```
bool webrtc::webrtc_win::CoreAudioBase::IsOutput() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008824"></a>

## webrtc::webrtc_win::CoreAudioBase::IsDefaultDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 119 · prototype

```
bool webrtc::webrtc_win::CoreAudioBase::IsDefaultDevice(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008825"></a>

## webrtc::webrtc_win::CoreAudioBase::IsDefaultCommunicationsDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 120 · prototype

```
bool webrtc::webrtc_win::CoreAudioBase::IsDefaultCommunicationsDevice(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008826"></a>

## webrtc::webrtc_win::CoreAudioBase::IsDefaultDeviceId

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 121 · prototype

```
bool webrtc::webrtc_win::CoreAudioBase::IsDefaultDeviceId(absl::string_view device_id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008827"></a>

## webrtc::webrtc_win::CoreAudioBase::IsDefaultCommunicationsDeviceId

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 122 · prototype

```
bool webrtc::webrtc_win::CoreAudioBase::IsDefaultCommunicationsDeviceId(absl::string_view device_id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008828"></a>

## webrtc::webrtc_win::CoreAudioBase::GetDataFlow

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 123 · prototype

```
EDataFlow webrtc::webrtc_win::CoreAudioBase::GetDataFlow() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008829"></a>

## webrtc::webrtc_win::CoreAudioBase::IsRestarting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 124 · prototype

```
bool webrtc::webrtc_win::CoreAudioBase::IsRestarting() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008830"></a>

## webrtc::webrtc_win::CoreAudioBase::TimeSinceStart

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 125 · prototype

```
int64_t webrtc::webrtc_win::CoreAudioBase::TimeSinceStart() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008831"></a>

## webrtc::webrtc_win::CoreAudioBase::StopThread

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 165 · prototype

```
void webrtc::webrtc_win::CoreAudioBase::StopThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008832"></a>

## webrtc::webrtc_win::CoreAudioBase::GetAudioSessionState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 166 · prototype

```
AudioSessionState webrtc::webrtc_win::CoreAudioBase::GetAudioSessionState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008833"></a>

## webrtc::webrtc_win::CoreAudioBase::HandleRestartEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 171 · prototype

```
bool webrtc::webrtc_win::CoreAudioBase::HandleRestartEvent()
```

Комментарий исходника

```
Called on the audio thread when a restart event has been set.
It will then trigger calls to the installed error callbacks with error
type set to kStreamDisconnected.
```

<a id="sym-2008834"></a>

## webrtc::webrtc_win::CoreAudioBase::AddRef

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 174 · prototype

```
ULONG __stdcall webrtc::webrtc_win::CoreAudioBase::AddRef()
```

Комментарий исходника

```
IUnknown (required by IAudioSessionEvents and IMMNotificationClient).
```

<a id="sym-2008835"></a>

## webrtc::webrtc_win::CoreAudioBase::Release

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 175 · prototype

```
ULONG __stdcall webrtc::webrtc_win::CoreAudioBase::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008836"></a>

## webrtc::webrtc_win::CoreAudioBase::QueryInterface

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 176 · prototype

```
HRESULT __stdcall webrtc::webrtc_win::CoreAudioBase::QueryInterface(REFIID iid,void ** object)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008837"></a>

## webrtc::webrtc_win::CoreAudioBase::OnStateChanged

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 182 · prototype

```
HRESULT __stdcall webrtc::webrtc_win::CoreAudioBase::OnStateChanged(AudioSessionState new_state)
```

Комментарий исходника

```
IAudioSessionEvents implementation.
These methods are called on separate threads owned by the session manager.
More than one thread can be involved depending on the type of callback
and audio session.
```

<a id="sym-2008838"></a>

## webrtc::webrtc_win::CoreAudioBase::OnSessionDisconnected

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 183 · prototype

```
HRESULT __stdcall webrtc::webrtc_win::CoreAudioBase::OnSessionDisconnected(AudioSessionDisconnectReason disconnect_reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008839"></a>

## webrtc::webrtc_win::CoreAudioBase::OnDisplayNameChanged

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 185 · prototype

```
HRESULT __stdcall webrtc::webrtc_win::CoreAudioBase::OnDisplayNameChanged(LPCWSTR new_display_name,LPCGUID event_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008840"></a>

## webrtc::webrtc_win::CoreAudioBase::OnIconPathChanged

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 187 · prototype

```
HRESULT __stdcall webrtc::webrtc_win::CoreAudioBase::OnIconPathChanged(LPCWSTR new_icon_path,LPCGUID event_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008841"></a>

## webrtc::webrtc_win::CoreAudioBase::OnSimpleVolumeChanged

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 189 · prototype

```
HRESULT __stdcall webrtc::webrtc_win::CoreAudioBase::OnSimpleVolumeChanged(float new_simple_volume,BOOL new_mute,LPCGUID event_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008842"></a>

## webrtc::webrtc_win::CoreAudioBase::OnChannelVolumeChanged

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 192 · prototype

```
HRESULT __stdcall webrtc::webrtc_win::CoreAudioBase::OnChannelVolumeChanged(DWORD channel_count,float new_channel_volumes[],DWORD changed_channel,LPCGUID event_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008843"></a>

## webrtc::webrtc_win::CoreAudioBase::OnGroupingParamChanged

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_base_win.h, строка 196 · prototype

```
HRESULT __stdcall webrtc::webrtc_win::CoreAudioBase::OnGroupingParamChanged(LPCGUID new_grouping_param,LPCGUID event_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008844"></a>

## webrtc::webrtc_win::CoreAudioInput::CoreAudioInput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_input_win.h, строка 33 · prototype

```
webrtc::webrtc_win::CoreAudioInput::CoreAudioInput(bool automatic_restart)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008845"></a>

## webrtc::webrtc_win::CoreAudioInput::Init

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_input_win.h, строка 37 · prototype

```
int webrtc::webrtc_win::CoreAudioInput::Init()
```

Комментарий исходника

```
AudioInput implementation.
```

<a id="sym-2008846"></a>

## webrtc::webrtc_win::CoreAudioInput::Terminate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_input_win.h, строка 38 · prototype

```
int webrtc::webrtc_win::CoreAudioInput::Terminate()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008847"></a>

## webrtc::webrtc_win::CoreAudioInput::NumDevices

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_input_win.h, строка 39 · prototype

```
int webrtc::webrtc_win::CoreAudioInput::NumDevices() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008848"></a>

## webrtc::webrtc_win::CoreAudioInput::SetDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_input_win.h, строка 40 · prototype

```
int webrtc::webrtc_win::CoreAudioInput::SetDevice(int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008849"></a>

## webrtc::webrtc_win::CoreAudioInput::SetDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_input_win.h, строка 41 · prototype

```
int webrtc::webrtc_win::CoreAudioInput::SetDevice(AudioDeviceModule::WindowsDeviceType device)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008850"></a>

## webrtc::webrtc_win::CoreAudioInput::DeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_input_win.h, строка 42 · prototype

```
int webrtc::webrtc_win::CoreAudioInput::DeviceName(int index,std::string * name,std::string * guid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008851"></a>

## webrtc::webrtc_win::CoreAudioInput::AttachAudioBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_input_win.h, строка 43 · prototype

```
void webrtc::webrtc_win::CoreAudioInput::AttachAudioBuffer(AudioDeviceBuffer * audio_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008852"></a>

## webrtc::webrtc_win::CoreAudioInput::RecordingIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_input_win.h, строка 44 · prototype

```
bool webrtc::webrtc_win::CoreAudioInput::RecordingIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008853"></a>

## webrtc::webrtc_win::CoreAudioInput::InitRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_input_win.h, строка 45 · prototype

```
int webrtc::webrtc_win::CoreAudioInput::InitRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008854"></a>

## webrtc::webrtc_win::CoreAudioInput::StartRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_input_win.h, строка 46 · prototype

```
int webrtc::webrtc_win::CoreAudioInput::StartRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008855"></a>

## webrtc::webrtc_win::CoreAudioInput::StopRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_input_win.h, строка 47 · prototype

```
int webrtc::webrtc_win::CoreAudioInput::StopRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008856"></a>

## webrtc::webrtc_win::CoreAudioInput::Recording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_input_win.h, строка 48 · prototype

```
bool webrtc::webrtc_win::CoreAudioInput::Recording()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008857"></a>

## webrtc::webrtc_win::CoreAudioInput::VolumeIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_input_win.h, строка 49 · prototype

```
int webrtc::webrtc_win::CoreAudioInput::VolumeIsAvailable(bool * available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008858"></a>

## webrtc::webrtc_win::CoreAudioInput::RestartRecording

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_input_win.h, строка 50 · prototype

```
int webrtc::webrtc_win::CoreAudioInput::RestartRecording()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008859"></a>

## webrtc::webrtc_win::CoreAudioInput::Restarting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_input_win.h, строка 51 · prototype

```
bool webrtc::webrtc_win::CoreAudioInput::Restarting() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008860"></a>

## webrtc::webrtc_win::CoreAudioInput::SetSampleRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_input_win.h, строка 52 · prototype

```
int webrtc::webrtc_win::CoreAudioInput::SetSampleRate(uint32_t sample_rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008861"></a>

## webrtc::webrtc_win::CoreAudioInput::CoreAudioInput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_input_win.h, строка 54 · prototype

```
webrtc::webrtc_win::CoreAudioInput::CoreAudioInput(const CoreAudioInput &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2008862"></a>

## webrtc::webrtc_win::CoreAudioInput::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_input_win.h, строка 55 · prototype

```
CoreAudioInput & webrtc::webrtc_win::CoreAudioInput::operator =(const CoreAudioInput &)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2008863"></a>

## webrtc::webrtc_win::CoreAudioInput::ReleaseCOMObjects

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_input_win.h, строка 58 · prototype

```
void webrtc::webrtc_win::CoreAudioInput::ReleaseCOMObjects()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008864"></a>

## webrtc::webrtc_win::CoreAudioInput::OnDataCallback

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_input_win.h, строка 59 · prototype

```
bool webrtc::webrtc_win::CoreAudioInput::OnDataCallback(uint64_t device_frequency)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008865"></a>

## webrtc::webrtc_win::CoreAudioInput::OnErrorCallback

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_input_win.h, строка 60 · prototype

```
bool webrtc::webrtc_win::CoreAudioInput::OnErrorCallback(ErrorType error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008866"></a>

## webrtc::webrtc_win::CoreAudioInput::EstimateLatencyMillis

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_input_win.h, строка 61 · prototype

```
absl::optional<int> webrtc::webrtc_win::CoreAudioInput::EstimateLatencyMillis(uint64_t capture_time_100ns)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008867"></a>

## webrtc::webrtc_win::CoreAudioInput::HandleStreamDisconnected

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_input_win.h, строка 62 · prototype

```
bool webrtc::webrtc_win::CoreAudioInput::HandleStreamDisconnected()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008868"></a>

## webrtc::webrtc_win::CoreAudioOutput::CoreAudioOutput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_output_win.h, строка 33 · prototype

```
webrtc::webrtc_win::CoreAudioOutput::CoreAudioOutput(bool automatic_restart)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008869"></a>

## webrtc::webrtc_win::CoreAudioOutput::Init

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_output_win.h, строка 37 · prototype

```
int webrtc::webrtc_win::CoreAudioOutput::Init()
```

Комментарий исходника

```
AudioOutput implementation.
```

<a id="sym-2008870"></a>

## webrtc::webrtc_win::CoreAudioOutput::Terminate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_output_win.h, строка 38 · prototype

```
int webrtc::webrtc_win::CoreAudioOutput::Terminate()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008871"></a>

## webrtc::webrtc_win::CoreAudioOutput::NumDevices

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_output_win.h, строка 39 · prototype

```
int webrtc::webrtc_win::CoreAudioOutput::NumDevices() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008872"></a>

## webrtc::webrtc_win::CoreAudioOutput::SetDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_output_win.h, строка 40 · prototype

```
int webrtc::webrtc_win::CoreAudioOutput::SetDevice(int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008873"></a>

## webrtc::webrtc_win::CoreAudioOutput::SetDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_output_win.h, строка 41 · prototype

```
int webrtc::webrtc_win::CoreAudioOutput::SetDevice(AudioDeviceModule::WindowsDeviceType device)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008874"></a>

## webrtc::webrtc_win::CoreAudioOutput::DeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_output_win.h, строка 42 · prototype

```
int webrtc::webrtc_win::CoreAudioOutput::DeviceName(int index,std::string * name,std::string * guid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008875"></a>

## webrtc::webrtc_win::CoreAudioOutput::AttachAudioBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_output_win.h, строка 43 · prototype

```
void webrtc::webrtc_win::CoreAudioOutput::AttachAudioBuffer(AudioDeviceBuffer * audio_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008876"></a>

## webrtc::webrtc_win::CoreAudioOutput::PlayoutIsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_output_win.h, строка 44 · prototype

```
bool webrtc::webrtc_win::CoreAudioOutput::PlayoutIsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008877"></a>

## webrtc::webrtc_win::CoreAudioOutput::InitPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_output_win.h, строка 45 · prototype

```
int webrtc::webrtc_win::CoreAudioOutput::InitPlayout()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008878"></a>

## webrtc::webrtc_win::CoreAudioOutput::StartPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_output_win.h, строка 46 · prototype

```
int webrtc::webrtc_win::CoreAudioOutput::StartPlayout()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008879"></a>

## webrtc::webrtc_win::CoreAudioOutput::StopPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_output_win.h, строка 47 · prototype

```
int webrtc::webrtc_win::CoreAudioOutput::StopPlayout()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008880"></a>

## webrtc::webrtc_win::CoreAudioOutput::Playing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_output_win.h, строка 48 · prototype

```
bool webrtc::webrtc_win::CoreAudioOutput::Playing()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008881"></a>

## webrtc::webrtc_win::CoreAudioOutput::VolumeIsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_output_win.h, строка 49 · prototype

```
int webrtc::webrtc_win::CoreAudioOutput::VolumeIsAvailable(bool * available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008882"></a>

## webrtc::webrtc_win::CoreAudioOutput::RestartPlayout

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_output_win.h, строка 50 · prototype

```
int webrtc::webrtc_win::CoreAudioOutput::RestartPlayout()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008883"></a>

## webrtc::webrtc_win::CoreAudioOutput::Restarting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_output_win.h, строка 51 · prototype

```
bool webrtc::webrtc_win::CoreAudioOutput::Restarting() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008884"></a>

## webrtc::webrtc_win::CoreAudioOutput::SetSampleRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_output_win.h, строка 52 · prototype

```
int webrtc::webrtc_win::CoreAudioOutput::SetSampleRate(uint32_t sample_rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008885"></a>

## webrtc::webrtc_win::CoreAudioOutput::CoreAudioOutput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_output_win.h, строка 54 · prototype

```
webrtc::webrtc_win::CoreAudioOutput::CoreAudioOutput(const CoreAudioOutput &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2008886"></a>

## webrtc::webrtc_win::CoreAudioOutput::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_output_win.h, строка 55 · prototype

```
CoreAudioOutput & webrtc::webrtc_win::CoreAudioOutput::operator =(const CoreAudioOutput &)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2008887"></a>

## webrtc::webrtc_win::CoreAudioOutput::ReleaseCOMObjects

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_output_win.h, строка 58 · prototype

```
void webrtc::webrtc_win::CoreAudioOutput::ReleaseCOMObjects()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008888"></a>

## webrtc::webrtc_win::CoreAudioOutput::OnDataCallback

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_output_win.h, строка 59 · prototype

```
bool webrtc::webrtc_win::CoreAudioOutput::OnDataCallback(uint64_t device_frequency)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008889"></a>

## webrtc::webrtc_win::CoreAudioOutput::OnErrorCallback

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_output_win.h, строка 60 · prototype

```
bool webrtc::webrtc_win::CoreAudioOutput::OnErrorCallback(ErrorType error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008890"></a>

## webrtc::webrtc_win::CoreAudioOutput::EstimateOutputLatencyMillis

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_output_win.h, строка 61 · prototype

```
int webrtc::webrtc_win::CoreAudioOutput::EstimateOutputLatencyMillis(uint64_t device_frequency)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008891"></a>

## webrtc::webrtc_win::CoreAudioOutput::HandleStreamDisconnected

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_output_win.h, строка 62 · prototype

```
bool webrtc::webrtc_win::CoreAudioOutput::HandleStreamDisconnected()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008892"></a>

## webrtc::webrtc_win::ScopedMMCSSRegistration::PriorityClassToString

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 45 · function

```
const char * webrtc::webrtc_win::ScopedMMCSSRegistration::PriorityClassToString(DWORD priority_class)
```

AST · строки 45–62

```
46 Выбор ветви — switch (priority_class)
47   Ветка ABOVE_NORMAL_PRIORITY_CLASS
48     Возвращает "ABOVE_NORMAL"
49   Ветка BELOW_NORMAL_PRIORITY_CLASS
50     Возвращает "BELOW_NORMAL"
51   Ветка HIGH_PRIORITY_CLASS
52     Возвращает "HIGH"
53   Ветка IDLE_PRIORITY_CLASS
54     Возвращает "IDLE"
55   Ветка NORMAL_PRIORITY_CLASS
56     Возвращает "NORMAL"
57   Ветка REALTIME_PRIORITY_CLASS
58     Возвращает "REALTIME"
59   Ветка default
60     Возвращает "INVALID"
```

<a id="sym-2008893"></a>

## webrtc::webrtc_win::ScopedMMCSSRegistration::PriorityToString

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 64 · function

```
const char * webrtc::webrtc_win::ScopedMMCSSRegistration::PriorityToString(int priority)
```

AST · строки 64–84

```
65 Выбор ветви — switch (priority)
66   Ветка THREAD_PRIORITY_ABOVE_NORMAL
67     Возвращает "ABOVE_NORMAL"
68   Ветка THREAD_PRIORITY_BELOW_NORMAL
69     Возвращает "BELOW_NORMAL"
70   Ветка THREAD_PRIORITY_HIGHEST
71     Возвращает "HIGHEST"
72   Ветка THREAD_PRIORITY_IDLE
73     Возвращает "IDLE"
74   Ветка THREAD_PRIORITY_LOWEST
75     Возвращает "LOWEST"
76   Ветка THREAD_PRIORITY_NORMAL
77     Возвращает "NORMAL"
78   Ветка THREAD_PRIORITY_TIME_CRITICAL
79     Возвращает "TIME_CRITICAL"
80   Ветка default
82     Возвращает "INVALID"
```

<a id="sym-2008894"></a>

## webrtc::webrtc_win::ScopedMMCSSRegistration::ScopedMMCSSRegistration

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 86 · function

```
webrtc::webrtc_win::ScopedMMCSSRegistration::ScopedMMCSSRegistration(const wchar_t * task_name)
```

AST · строки 86–103

```
87 Операция — RTC_DLOG(LS_INFO) << "ScopedMMCSSRegistration: " << rtc::ToUtf8(task_name)
89 Объявляет — DWORD mmcss_task_index = 0;
90 Записывает в mmcss_handle_ значение AvSetMmThreadCharacteristicsW(task_name, &mmcss_task_index)
91 Если (mmcss_handle_ == nullptr)
92   Операция — RTC_LOG(LS_ERROR) << "Failed to enable MMCSS on this thread: " << GetLastError()
94 Иначе
95   Объявляет — const DWORD priority_class = GetPriorityClass(GetCurrentProcess());
96   Объявляет — const int priority = GetThreadPriority(GetCurrentThread());
97   Операция — RTC_DLOG(LS_INFO) << "priority class: " << PriorityClassToString(priority_class) << "(" << priority_class << ")"
100   Операция — RTC_DLOG(LS_INFO) << "priority: " << PriorityToString(priority) << "(" << priority << ")"
```

<a id="sym-2008895"></a>

## webrtc::webrtc_win::ScopedMMCSSRegistration::~ScopedMMCSSRegistration

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 105 · function

```
webrtc::webrtc_win::ScopedMMCSSRegistration::~ScopedMMCSSRegistration()
```

AST · строки 105–111

```
106 Если (Succeeded())
108   Операция — RTC_DLOG(LS_INFO) << "~ScopedMMCSSRegistration"
109   Вызывает AvRevertMmThreadCharacteristics(mmcss_handle_)
```

<a id="sym-2008896"></a>

## webrtc::webrtc_win::ScopedMMCSSRegistration::ScopedMMCSSRegistration

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 113 · prototype

```
webrtc::webrtc_win::ScopedMMCSSRegistration::ScopedMMCSSRegistration(const ScopedMMCSSRegistration &)
```

Явное объявление · строки 113–113

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2008897"></a>

## webrtc::webrtc_win::ScopedMMCSSRegistration::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 114 · prototype

```
ScopedMMCSSRegistration & webrtc::webrtc_win::ScopedMMCSSRegistration::operator =(const ScopedMMCSSRegistration &)
```

Явное объявление · строки 114–114

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2008898"></a>

## webrtc::webrtc_win::ScopedMMCSSRegistration::Succeeded

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 116 · function

```
bool webrtc::webrtc_win::ScopedMMCSSRegistration::Succeeded() const
```

Результат определяет оператор != для левого операнда mmcss_handle_ и правого операнда nullptr.

AST · строки 116–116

```
116 Возвращает mmcss_handle_ != nullptr
```

<a id="sym-2008899"></a>

## webrtc::webrtc_win::ScopedPropVariant::ScopedPropVariant

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 126 · function

```
webrtc::webrtc_win::ScopedPropVariant::ScopedPropVariant()
```

Передаёт управление PropVariantInit с аргументами &pv_. Сам вызов записан как отдельная инструкция.

AST · строки 126–126

```
126 Вызывает PropVariantInit(&pv_)
```

<a id="sym-2008900"></a>

## webrtc::webrtc_win::ScopedPropVariant::~ScopedPropVariant

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 128 · function

```
webrtc::webrtc_win::ScopedPropVariant::~ScopedPropVariant()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 128–128

```
128 Вызывает Reset()
```

<a id="sym-2008901"></a>

## webrtc::webrtc_win::ScopedPropVariant::ScopedPropVariant

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 130 · prototype

```
webrtc::webrtc_win::ScopedPropVariant::ScopedPropVariant(const ScopedPropVariant &)
```

Явное объявление · строки 130–130

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2008902"></a>

## webrtc::webrtc_win::ScopedPropVariant::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 131 · prototype

```
ScopedPropVariant & webrtc::webrtc_win::ScopedPropVariant::operator =(const ScopedPropVariant &)
```

Явное объявление · строки 131–131

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2008903"></a>

## webrtc::webrtc_win::ScopedPropVariant::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 132 · prototype

```
bool webrtc::webrtc_win::ScopedPropVariant::operator ==(const ScopedPropVariant &) const
```

Явное объявление · строки 132–132

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2008904"></a>

## webrtc::webrtc_win::ScopedPropVariant::operator !=

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 133 · prototype

```
bool webrtc::webrtc_win::ScopedPropVariant::operator !=(const ScopedPropVariant &) const
```

Явное объявление · строки 133–133

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2008905"></a>

## webrtc::webrtc_win::ScopedPropVariant::Receive

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 137 · function

```
PROPVARIANT * webrtc::webrtc_win::ScopedPropVariant::Receive()
```

AST · строки 137–140

```
138 Вызывает RTC_DCHECK_EQ(pv_.vt, VT_EMPTY)
139 Возвращает &pv_
```

<a id="sym-2008906"></a>

## webrtc::webrtc_win::ScopedPropVariant::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 143 · function

```
void webrtc::webrtc_win::ScopedPropVariant::Reset()
```

AST · строки 143–148

```
144 Если (pv_.vt != VT_EMPTY)
145   Объявляет — HRESULT result = PropVariantClear(&pv_);
146   Вызывает RTC_DCHECK_EQ(result, S_OK)
```

<a id="sym-2008907"></a>

## webrtc::webrtc_win::ScopedPropVariant::get

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 150 · function

```
const PROPVARIANT & webrtc::webrtc_win::ScopedPropVariant::get() const
```

Границы Ctags · строки 150–150

```
150 Возвращает pv_
```

<a id="sym-2008908"></a>

## webrtc::webrtc_win::ScopedPropVariant::ptr

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 151 · function

```
const PROPVARIANT * webrtc::webrtc_win::ScopedPropVariant::ptr() const
```

Применяет унарный оператор & к pv_ и возвращает результат.

AST · строки 151–151

```
151 Возвращает &pv_
```

<a id="sym-2008909"></a>

## webrtc::webrtc_win::ScopedCoMem::ScopedCoMem

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 161 · function

```
webrtc::webrtc_win::ScopedCoMem::ScopedCoMem()
```

AST · строки 161–161

```
161 Инициализирует — : mem_ptr_(nullptr)
161 Пустое тело функции.
```

<a id="sym-2008910"></a>

## webrtc::webrtc_win::ScopedCoMem::~ScopedCoMem

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 163 · function

```
webrtc::webrtc_win::ScopedCoMem::~ScopedCoMem()
```

Передаёт управление Reset с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 163–163

```
163 Вызывает Reset(nullptr)
```

<a id="sym-2008911"></a>

## webrtc::webrtc_win::ScopedCoMem::ScopedCoMem

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 165 · prototype

```
webrtc::webrtc_win::ScopedCoMem::ScopedCoMem(const ScopedCoMem &)
```

Явное объявление · строки 165–165

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2008912"></a>

## webrtc::webrtc_win::ScopedCoMem::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 166 · prototype

```
ScopedCoMem & webrtc::webrtc_win::ScopedCoMem::operator =(const ScopedCoMem &)
```

Явное объявление · строки 166–166

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2008913"></a>

## webrtc::webrtc_win::ScopedCoMem::operator &

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 168 · function

```
T ** webrtc::webrtc_win::ScopedCoMem::operator &()
```

AST · строки 168–171

```
169 Вызывает RTC_DCHECK(mem_ptr_ == nullptr)
170 Возвращает &mem_ptr_
```

<a id="sym-2008914"></a>

## webrtc::webrtc_win::ScopedCoMem::operator T*

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 173 · function

```
webrtc::webrtc_win::ScopedCoMem::operator T*()
```

Границы Ctags · строки 173–173

```
173 Возвращает mem_ptr_
```

<a id="sym-2008915"></a>

## webrtc::webrtc_win::ScopedCoMem::operator ->

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 175 · function

```
T * webrtc::webrtc_win::ScopedCoMem::operator ->()
```

AST · строки 175–178

```
176 Вызывает RTC_DCHECK(mem_ptr_ != nullptr)
177 Возвращает mem_ptr_
```

<a id="sym-2008916"></a>

## webrtc::webrtc_win::ScopedCoMem::operator ->

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 180 · function

```
const T * webrtc::webrtc_win::ScopedCoMem::operator ->() const
```

AST · строки 180–183

```
181 Вызывает RTC_DCHECK(mem_ptr_ != nullptr)
182 Возвращает mem_ptr_
```

<a id="sym-2008917"></a>

## webrtc::webrtc_win::ScopedCoMem::operator bool

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 185 · function

```
webrtc::webrtc_win::ScopedCoMem::operator bool() const
```

Границы Ctags · строки 185–185

```
185 Возвращает mem_ptr_
```

<a id="sym-2008918"></a>

## webrtc::webrtc_win::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 187 · function

```
bool webrtc::webrtc_win::operator ==(const ScopedCoMem & lhs,std::nullptr_t)
```

AST · строки 187–189

```
188 Возвращает lhs.Get() == nullptr
```

<a id="sym-2008919"></a>

## webrtc::webrtc_win::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 191 · function

```
bool webrtc::webrtc_win::operator ==(std::nullptr_t,const ScopedCoMem & rhs)
```

AST · строки 191–193

```
192 Возвращает rhs.Get() == nullptr
```

<a id="sym-2008920"></a>

## webrtc::webrtc_win::operator !=

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 195 · function

```
bool webrtc::webrtc_win::operator !=(const ScopedCoMem & lhs,std::nullptr_t)
```

AST · строки 195–197

```
196 Возвращает lhs.Get() != nullptr
```

<a id="sym-2008921"></a>

## webrtc::webrtc_win::operator !=

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 199 · function

```
bool webrtc::webrtc_win::operator !=(std::nullptr_t,const ScopedCoMem & rhs)
```

AST · строки 199–201

```
200 Возвращает rhs.Get() != nullptr
```

<a id="sym-2008922"></a>

## webrtc::webrtc_win::ScopedCoMem::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 203 · function

```
void webrtc::webrtc_win::ScopedCoMem::Reset(T * ptr)
```

AST · строки 203–207

```
204 Если (mem_ptr_)
205   Вызывает CoTaskMemFree(mem_ptr_)
206 Записывает в mem_ptr_ значение ptr
```

<a id="sym-2008923"></a>

## webrtc::webrtc_win::ScopedCoMem::Get

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 209 · function

```
T * webrtc::webrtc_win::ScopedCoMem::Get() const
```

AST · строки 209–209

```
209 Возвращает mem_ptr_
```

<a id="sym-2008924"></a>

## webrtc::webrtc_win::ScopedHandle::ScopedHandle

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 219 · function

```
webrtc::webrtc_win::ScopedHandle::ScopedHandle()
```

AST · строки 219–219

```
219 Инициализирует — : handle_(nullptr)
219 Пустое тело функции.
```

<a id="sym-2008925"></a>

## webrtc::webrtc_win::ScopedHandle::ScopedHandle

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 220 · function

```
webrtc::webrtc_win::ScopedHandle::ScopedHandle(HANDLE h)
```

AST · строки 220–220

```
220 Инициализирует — : handle_(nullptr)
220 Вызывает Set(h)
```

<a id="sym-2008926"></a>

## webrtc::webrtc_win::ScopedHandle::~ScopedHandle

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 222 · function

```
webrtc::webrtc_win::ScopedHandle::~ScopedHandle()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 222–222

```
222 Вызывает Close()
```

<a id="sym-2008927"></a>

## webrtc::webrtc_win::ScopedHandle::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 224 · prototype

```
ScopedHandle & webrtc::webrtc_win::ScopedHandle::operator =(const ScopedHandle &)
```

Явное объявление · строки 224–224

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2008928"></a>

## webrtc::webrtc_win::ScopedHandle::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 225 · prototype

```
bool webrtc::webrtc_win::ScopedHandle::operator ==(const ScopedHandle &) const
```

Явное объявление · строки 225–225

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2008929"></a>

## webrtc::webrtc_win::ScopedHandle::operator !=

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 226 · prototype

```
bool webrtc::webrtc_win::ScopedHandle::operator !=(const ScopedHandle &) const
```

Явное объявление · строки 226–226

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2008930"></a>

## webrtc::webrtc_win::ScopedHandle::IsValid

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 229 · function

```
bool webrtc::webrtc_win::ScopedHandle::IsValid() const
```

Результат определяет оператор != для левого операнда handle_ и правого операнда nullptr.

AST · строки 229–229

```
229 Возвращает handle_ != nullptr
```

<a id="sym-2008931"></a>

## webrtc::webrtc_win::ScopedHandle::Set

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 231 · function

```
void webrtc::webrtc_win::ScopedHandle::Set(HANDLE new_handle)
```

AST · строки 231–239

```
232 Вызывает Close()
236 Если (new_handle != INVALID_HANDLE_VALUE)
237   Записывает в handle_ значение new_handle
```

<a id="sym-2008932"></a>

## webrtc::webrtc_win::ScopedHandle::Get

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 241 · function

```
HANDLE webrtc::webrtc_win::ScopedHandle::Get() const
```

AST · строки 241–241

```
241 Возвращает handle_
```

<a id="sym-2008933"></a>

## webrtc::webrtc_win::ScopedHandle::operator HANDLE

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 243 · function

```
webrtc::webrtc_win::ScopedHandle::operator HANDLE() const
```

Границы Ctags · строки 243–243

```
243 Возвращает handle_
```

<a id="sym-2008934"></a>

## webrtc::webrtc_win::ScopedHandle::Close

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 245 · function

```
void webrtc::webrtc_win::ScopedHandle::Close()
```

AST · строки 245–252

```
246 Если (handle_)
247   Если (!::CloseHandle(handle_))
248     Вызывает RTC_DCHECK_NOTREACHED()
250   Записывает в handle_ значение nullptr
```

<a id="sym-2008935"></a>

## webrtc::webrtc_win::core_audio_utility::WaveFormatWrapper::WaveFormatWrapper

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 273 · function

```
webrtc::webrtc_win::core_audio_utility::WaveFormatWrapper::WaveFormatWrapper(WAVEFORMATEXTENSIBLE * p)
```

AST · строки 273–274

```
274 Инициализирует — : ptr_(reinterpret_cast<WAVEFORMATEX*>(p))
274 Пустое тело функции.
```

<a id="sym-2008936"></a>

## webrtc::webrtc_win::core_audio_utility::WaveFormatWrapper::WaveFormatWrapper

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 275 · function

```
webrtc::webrtc_win::core_audio_utility::WaveFormatWrapper::WaveFormatWrapper(WAVEFORMATEX * p)
```

AST · строки 275–275

```
275 Инициализирует — : ptr_(p)
275 Пустое тело функции.
```

<a id="sym-2008937"></a>

## webrtc::webrtc_win::core_audio_utility::WaveFormatWrapper::~WaveFormatWrapper

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 276 · prototype

```
webrtc::webrtc_win::core_audio_utility::WaveFormatWrapper::~WaveFormatWrapper()
```

Явное объявление · строки 276–276

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2008938"></a>

## webrtc::webrtc_win::core_audio_utility::WaveFormatWrapper::operator WAVEFORMATEX*

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 278 · function

```
webrtc::webrtc_win::core_audio_utility::WaveFormatWrapper::operator WAVEFORMATEX*() const
```

Границы Ctags · строки 278–278

```
278 Возвращает ptr_
```

<a id="sym-2008939"></a>

## webrtc::webrtc_win::core_audio_utility::WaveFormatWrapper::operator ->

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 279 · function

```
WAVEFORMATEX * webrtc::webrtc_win::core_audio_utility::WaveFormatWrapper::operator ->() const
```

AST · строки 279–279

```
279 Возвращает ptr_
```

<a id="sym-2008940"></a>

## webrtc::webrtc_win::core_audio_utility::WaveFormatWrapper::get

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 280 · function

```
WAVEFORMATEX * webrtc::webrtc_win::core_audio_utility::WaveFormatWrapper::get() const
```

AST · строки 280–280

```
280 Возвращает ptr_
```

<a id="sym-2008941"></a>

## webrtc::webrtc_win::core_audio_utility::WaveFormatWrapper::GetExtensible

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 281 · prototype

```
WAVEFORMATEXTENSIBLE * webrtc::webrtc_win::core_audio_utility::WaveFormatWrapper::GetExtensible() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008942"></a>

## webrtc::webrtc_win::core_audio_utility::WaveFormatWrapper::IsExtensible

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 283 · prototype

```
bool webrtc::webrtc_win::core_audio_utility::WaveFormatWrapper::IsExtensible() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008943"></a>

## webrtc::webrtc_win::core_audio_utility::WaveFormatWrapper::IsPcm

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 284 · prototype

```
bool webrtc::webrtc_win::core_audio_utility::WaveFormatWrapper::IsPcm() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008944"></a>

## webrtc::webrtc_win::core_audio_utility::WaveFormatWrapper::IsFloat

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 285 · prototype

```
bool webrtc::webrtc_win::core_audio_utility::WaveFormatWrapper::IsFloat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008945"></a>

## webrtc::webrtc_win::core_audio_utility::WaveFormatWrapper::size

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 286 · prototype

```
size_t webrtc::webrtc_win::core_audio_utility::WaveFormatWrapper::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2008946"></a>

## webrtc::webrtc_win::core_audio_utility::IsSupported

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 295 · prototype

```
bool webrtc::webrtc_win::core_audio_utility::IsSupported()
```

Комментарий исходника

```
Returns true if Windows Core Audio is supported.
Always verify that this method returns true before using any of the
other methods in this class.
```

<a id="sym-2008947"></a>

## webrtc::webrtc_win::core_audio_utility::IsMMCSSSupported

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 301 · prototype

```
bool webrtc::webrtc_win::core_audio_utility::IsMMCSSSupported()
```

Комментарий исходника

```
Returns true if Multimedia Class Scheduler service (MMCSS) is supported.
The MMCSS enables multimedia applications to ensure that their time-sensitive
processing receives prioritized access to CPU resources without denying CPU
resources to lower-priority applications.
```

<a id="sym-2008948"></a>

## webrtc::webrtc_win::core_audio_utility::NumberOfActiveDevices

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 310 · prototype

```
int webrtc::webrtc_win::core_audio_utility::NumberOfActiveDevices(EDataFlow data_flow)
```

Комментарий исходника

```
Number of active audio devices in the specified data flow direction.
Set `data_flow` to eAll to retrieve the total number of active audio
devices.
```

<a id="sym-2008949"></a>

## webrtc::webrtc_win::core_audio_utility::GetAudioClientVersion

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 315 · prototype

```
uint32_t webrtc::webrtc_win::core_audio_utility::GetAudioClientVersion()
```

Комментарий исходника

```
Returns 1, 2, or 3 depending on what version of IAudioClient the platform
supports.
Example: IAudioClient2 is supported on Windows 8 and higher => 2 is returned.
```

<a id="sym-2008950"></a>

## webrtc::webrtc_win::core_audio_utility::CreateDeviceEnumerator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 320 · prototype

```
Microsoft::WRL::ComPtr<IMMDeviceEnumerator> webrtc::webrtc_win::core_audio_utility::CreateDeviceEnumerator()
```

Комментарий исходника

```
Creates an IMMDeviceEnumerator interface which provides methods for
enumerating audio endpoint devices.
TODO(henrika): IMMDeviceEnumerator::RegisterEndpointNotificationCallback.
```

<a id="sym-2008951"></a>

## webrtc::webrtc_win::core_audio_utility::GetDefaultInputDeviceID

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 325 · prototype

```
std::string webrtc::webrtc_win::core_audio_utility::GetDefaultInputDeviceID()
```

Комментарий исходника

```
These functions return the unique device id of the default or
communications input/output device, or an empty string if no such device
exists or if the device has been disabled.
```

<a id="sym-2008952"></a>

## webrtc::webrtc_win::core_audio_utility::GetDefaultOutputDeviceID

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 326 · prototype

```
std::string webrtc::webrtc_win::core_audio_utility::GetDefaultOutputDeviceID()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008953"></a>

## webrtc::webrtc_win::core_audio_utility::GetCommunicationsInputDeviceID

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 327 · prototype

```
std::string webrtc::webrtc_win::core_audio_utility::GetCommunicationsInputDeviceID()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008954"></a>

## webrtc::webrtc_win::core_audio_utility::GetCommunicationsOutputDeviceID

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 328 · prototype

```
std::string webrtc::webrtc_win::core_audio_utility::GetCommunicationsOutputDeviceID()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008955"></a>

## webrtc::webrtc_win::core_audio_utility::CreateDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 333 · prototype

```
Microsoft::WRL::ComPtr<IMMDevice> webrtc::webrtc_win::core_audio_utility::CreateDevice(absl::string_view device_id,EDataFlow data_flow,ERole role)
```

Комментарий исходника

```
Creates an IMMDevice interface corresponding to the unique device id in
`device_id`, or by data-flow direction and role if `device_id` is set to
AudioDeviceName::kDefaultDeviceId.
```

<a id="sym-2008956"></a>

## webrtc::webrtc_win::core_audio_utility::GetDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 340 · prototype

```
webrtc::AudioDeviceName webrtc::webrtc_win::core_audio_utility::GetDeviceName(IMMDevice * device)
```

Комментарий исходника

```
Returns the unique ID and user-friendly name of a given endpoint device.
Example: "{0.0.1.00000000}.{8db6020f-18e3-4f25-b6f5-7726c9122574}", and
"Microphone (Realtek High Definition Audio)".
```

<a id="sym-2008957"></a>

## webrtc::webrtc_win::core_audio_utility::GetFriendlyName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 345 · prototype

```
std::string webrtc::webrtc_win::core_audio_utility::GetFriendlyName(absl::string_view device_id,EDataFlow data_flow,ERole role)
```

Комментарий исходника

```
Gets the user-friendly name of the endpoint device which is represented
by a unique id in `device_id`, or by data-flow direction and role if
`device_id` is set to AudioDeviceName::kDefaultDeviceId.
```

<a id="sym-2008958"></a>

## webrtc::webrtc_win::core_audio_utility::GetDataFlow

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 350 · prototype

```
EDataFlow webrtc::webrtc_win::core_audio_utility::GetDataFlow(IMMDevice * device)
```

Комментарий исходника

```
Query if the audio device is a rendering device or a capture device.
```

<a id="sym-2008959"></a>

## webrtc::webrtc_win::core_audio_utility::GetInputDeviceNames

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 354 · prototype

```
bool webrtc::webrtc_win::core_audio_utility::GetInputDeviceNames(webrtc::AudioDeviceNames * device_names)
```

Комментарий исходника

```
Enumerates all input devices and adds the names (friendly name and unique
device id) to the list in `device_names`.
```

<a id="sym-2008960"></a>

## webrtc::webrtc_win::core_audio_utility::GetOutputDeviceNames

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 358 · prototype

```
bool webrtc::webrtc_win::core_audio_utility::GetOutputDeviceNames(webrtc::AudioDeviceNames * device_names)
```

Комментарий исходника

```
Enumerates all output devices and adds the names (friendly name and unique
device id) to the list in `device_names`.
```

<a id="sym-2008961"></a>

## webrtc::webrtc_win::core_audio_utility::CreateSessionManager2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 367 · prototype

```
Microsoft::WRL::ComPtr<IAudioSessionManager2> webrtc::webrtc_win::core_audio_utility::CreateSessionManager2(IMMDevice * device)
```

Комментарий исходника

```
Creates an IAudioSessionManager2 interface for the specified `device`.
This interface provides access to e.g. the IAudioSessionEnumerator
```

<a id="sym-2008962"></a>

## webrtc::webrtc_win::core_audio_utility::CreateSessionEnumerator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 373 · prototype

```
Microsoft::WRL::ComPtr<IAudioSessionEnumerator> webrtc::webrtc_win::core_audio_utility::CreateSessionEnumerator(IMMDevice * device)
```

Комментарий исходника

```
Creates an IAudioSessionEnumerator interface for the specified `device`.
The client can use the interface to enumerate audio sessions on the audio
device
```

<a id="sym-2008963"></a>

## webrtc::webrtc_win::core_audio_utility::NumberOfActiveSessions

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 378 · prototype

```
int webrtc::webrtc_win::core_audio_utility::NumberOfActiveSessions(IMMDevice * device)
```

Комментарий исходника

```
Number of active audio sessions for the given `device`. Expired or inactive
sessions are not included.
```

<a id="sym-2008964"></a>

## webrtc::webrtc_win::core_audio_utility::CreateClient

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 382 · prototype

```
Microsoft::WRL::ComPtr<IAudioClient> webrtc::webrtc_win::core_audio_utility::CreateClient(absl::string_view device_id,EDataFlow data_flow,ERole role)
```

Комментарий исходника

```
Creates an IAudioClient instance for a specific device or the default
device specified by data-flow direction and role.
```

<a id="sym-2008965"></a>

## webrtc::webrtc_win::core_audio_utility::CreateClient2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 385 · prototype

```
Microsoft::WRL::ComPtr<IAudioClient2> webrtc::webrtc_win::core_audio_utility::CreateClient2(absl::string_view device_id,EDataFlow data_flow,ERole role)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008966"></a>

## webrtc::webrtc_win::core_audio_utility::CreateClient3

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 388 · prototype

```
Microsoft::WRL::ComPtr<IAudioClient3> webrtc::webrtc_win::core_audio_utility::CreateClient3(absl::string_view device_id,EDataFlow data_flow,ERole role)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008967"></a>

## webrtc::webrtc_win::core_audio_utility::SetClientProperties

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 397 · prototype

```
HRESULT webrtc::webrtc_win::core_audio_utility::SetClientProperties(IAudioClient2 * client)
```

Комментарий исходника

```
Sets the AudioCategory_Communications category. Should be called before
GetSharedModeMixFormat() and IsFormatSupported(). The `client` argument must
be an IAudioClient2 or IAudioClient3 interface pointer, hence only supported
on Windows 8 and above.
TODO(henrika): evaluate effect (if any).
```

<a id="sym-2008968"></a>

## webrtc::webrtc_win::core_audio_utility::GetBufferSizeLimits

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 405 · prototype

```
HRESULT webrtc::webrtc_win::core_audio_utility::GetBufferSizeLimits(IAudioClient2 * client,const WAVEFORMATEXTENSIBLE * format,REFERENCE_TIME * min_buffer_duration,REFERENCE_TIME * max_buffer_duration)
```

Комментарий исходника

```
Returns the buffer size limits of the hardware audio engine in
100-nanosecond units given a specified `format`. Does not require prior
audio stream initialization. The `client` argument must be an IAudioClient2
or IAudioClient3 interface pointer, hence only supported on Windows 8 and
above.
TODO(henrika): always fails with AUDCLNT_E_OFFLOAD_MODE_ONLY.
```

<a id="sym-2008969"></a>

## webrtc::webrtc_win::core_audio_utility::GetSharedModeMixFormat

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 415 · prototype

```
HRESULT webrtc::webrtc_win::core_audio_utility::GetSharedModeMixFormat(IAudioClient * client,WAVEFORMATEXTENSIBLE * format)
```

Комментарий исходника

```
Get the mix format that the audio engine uses internally for processing
of shared-mode streams. The client can call this method before calling
IAudioClient::Initialize. When creating a shared-mode stream for an audio
endpoint device, the Initialize method always accepts the stream format
obtained by this method.
```

<a id="sym-2008970"></a>

## webrtc::webrtc_win::core_audio_utility::IsFormatSupported

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 421 · prototype

```
bool webrtc::webrtc_win::core_audio_utility::IsFormatSupported(IAudioClient * client,AUDCLNT_SHAREMODE share_mode,const WAVEFORMATEXTENSIBLE * format)
```

Комментарий исходника

```
Returns true if the specified `client` supports the format in `format`
for the given `share_mode` (shared or exclusive). The client can call this
method before calling IAudioClient::Initialize.
```

<a id="sym-2008971"></a>

## webrtc::webrtc_win::core_audio_utility::GetDevicePeriod

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 432 · prototype

```
HRESULT webrtc::webrtc_win::core_audio_utility::GetDevicePeriod(IAudioClient * client,AUDCLNT_SHAREMODE share_mode,REFERENCE_TIME * device_period)
```

Комментарий исходника

```
For a shared-mode stream, the audio engine periodically processes the
data in the endpoint buffer at the period obtained in `device_period`.
For an exclusive mode stream, `device_period` corresponds to the minimum
time interval between successive processing by the endpoint device.
This period plus the stream latency between the buffer and endpoint device
represents the minimum possible latency that an audio application can
achieve. The time in `device_period` is expressed in 100-nanosecond units.
```

<a id="sym-2008972"></a>

## webrtc::webrtc_win::core_audio_utility::GetSharedModeEnginePeriod

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 442 · prototype

```
HRESULT webrtc::webrtc_win::core_audio_utility::GetSharedModeEnginePeriod(IAudioClient3 * client3,const WAVEFORMATEXTENSIBLE * format,uint32_t * default_period_in_frames,uint32_t * fundamental_period_in_frames,uint32_t * min_period_in_frames,uint32_t * max_period_in_frames)
```

Комментарий исходника

```
Returns the range of periodicities supported by the engine for the specified
stream `format`. The periodicity of the engine is the rate at which the
engine wakes an event-driven audio client to transfer audio data to or from
the engine. Can be used for low-latency support on some devices.
The `client` argument must be an IAudioClient3 interface pointer, hence only
supported on Windows 10 and above.
```

<a id="sym-2008973"></a>

## webrtc::webrtc_win::core_audio_utility::GetPreferredAudioParameters

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 454 · prototype

```
HRESULT webrtc::webrtc_win::core_audio_utility::GetPreferredAudioParameters(IAudioClient * client,webrtc::AudioParameters * params)
```

Комментарий исходника

```
Get the preferred audio parameters for the given `client` corresponding to
the stream format that the audio engine uses for its internal processing of
shared-mode streams. The acquired values should only be utilized for shared
mode streamed since there are no preferred settings for an exclusive mode
stream.
```

<a id="sym-2008974"></a>

## webrtc::webrtc_win::core_audio_utility::GetPreferredAudioParameters

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 459 · prototype

```
HRESULT webrtc::webrtc_win::core_audio_utility::GetPreferredAudioParameters(IAudioClient * client,webrtc::AudioParameters * params,uint32_t sample_rate)
```

Комментарий исходника

```
As above but override the preferred sample rate and use `sample_rate`
instead. Intended mainly for testing purposes and in combination with rate
conversion.
```

<a id="sym-2008975"></a>

## webrtc::webrtc_win::core_audio_utility::SharedModeInitialize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 483 · prototype

```
HRESULT webrtc::webrtc_win::core_audio_utility::SharedModeInitialize(IAudioClient * client,const WAVEFORMATEXTENSIBLE * format,HANDLE event_handle,REFERENCE_TIME buffer_duration,bool auto_convert_pcm,uint32_t * endpoint_buffer_size)
```

Комментарий исходника

```
After activating an IAudioClient interface on an audio endpoint device,
the client must initialize it once, and only once, to initialize the audio
stream between the client and the device. In shared mode, the client
connects indirectly through the audio engine which does the mixing.
If a valid event is provided in `event_handle`, the client will be
initialized for event-driven buffer handling. If `event_handle` is set to
nullptr, event-driven buffer handling is not utilized. To achieve the
minimum stream latency between the client application and audio endpoint
device, set `buffer_duration` to 0. A client has the option of requesting a
buffer size that is larger than what is strictly necessary to make timing
glitches rare or nonexistent. Increasing the buffer size does not necessarily
increase the stream latency. Each unit of reference time is 100 nanoseconds.
The `auto_convert_pcm` parameter can be used for testing purposes to ensure
that the sample rate of the client side does not have to match the audio
engine mix format. If `auto_convert_pcm` is set to true, a rate converter
will be inserted to convert between the sample rate in `format` and the
preferred rate given by GetPreferredAudioParameters().
The output parameter `endpoint_buffer_size` contains the size of the
endpoint buffer and it is expressed as the number of audio frames the
buffer can hold.
```

<a id="sym-2008976"></a>

## webrtc::webrtc_win::core_audio_utility::SharedModeInitializeLowLatency

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 497 · prototype

```
HRESULT webrtc::webrtc_win::core_audio_utility::SharedModeInitializeLowLatency(IAudioClient3 * client,const WAVEFORMATEXTENSIBLE * format,HANDLE event_handle,uint32_t period_in_frames,bool auto_convert_pcm,uint32_t * endpoint_buffer_size)
```

Комментарий исходника

```
Works as SharedModeInitialize() but adds support for using smaller engine
periods than the default period.
The `client` argument must be an IAudioClient3 interface pointer, hence only
supported on Windows 10 and above.
TODO(henrika): can probably be merged into SharedModeInitialize() to avoid
duplicating code. Keeping as separate method for now until decided if we
need low-latency support.
```

<a id="sym-2008977"></a>

## webrtc::webrtc_win::core_audio_utility::CreateRenderClient

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 508 · prototype

```
Microsoft::WRL::ComPtr<IAudioRenderClient> webrtc::webrtc_win::core_audio_utility::CreateRenderClient(IAudioClient * client)
```

Комментарий исходника

```
Creates an IAudioRenderClient client for an existing IAudioClient given by
`client`. The IAudioRenderClient interface enables a client to write
output data to a rendering endpoint buffer. The methods in this interface
manage the movement of data packets that contain audio-rendering data.
```

<a id="sym-2008978"></a>

## webrtc::webrtc_win::core_audio_utility::CreateCaptureClient

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 515 · prototype

```
Microsoft::WRL::ComPtr<IAudioCaptureClient> webrtc::webrtc_win::core_audio_utility::CreateCaptureClient(IAudioClient * client)
```

Комментарий исходника

```
Creates an IAudioCaptureClient client for an existing IAudioClient given by
`client`. The IAudioCaptureClient interface enables a client to read
input data from a capture endpoint buffer. The methods in this interface
manage the movement of data packets that contain capture data.
```

<a id="sym-2008979"></a>

## webrtc::webrtc_win::core_audio_utility::CreateAudioClock

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 521 · prototype

```
Microsoft::WRL::ComPtr<IAudioClock> webrtc::webrtc_win::core_audio_utility::CreateAudioClock(IAudioClient * client)
```

Комментарий исходника

```
Creates an IAudioClock interface for an existing IAudioClient given by
`client`. The IAudioClock interface enables a client to monitor a stream's
data rate and the current position in the stream.
```

<a id="sym-2008980"></a>

## webrtc::webrtc_win::core_audio_utility::CreateAudioSessionControl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 526 · prototype

```
Microsoft::WRL::ComPtr<IAudioSessionControl> webrtc::webrtc_win::core_audio_utility::CreateAudioSessionControl(IAudioClient * client)
```

Комментарий исходника

```
Creates an AudioSessionControl interface for an existing IAudioClient given
by `client`. The IAudioControl interface enables a client to configure the
control parameters for an audio session and to monitor events in the session.
```

<a id="sym-2008981"></a>

## webrtc::webrtc_win::core_audio_utility::CreateSimpleAudioVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 532 · prototype

```
Microsoft::WRL::ComPtr<ISimpleAudioVolume> webrtc::webrtc_win::core_audio_utility::CreateSimpleAudioVolume(IAudioClient * client)
```

Комментарий исходника

```
Creates an ISimpleAudioVolume interface for an existing IAudioClient given by
`client`. This interface enables a client to control the master volume level
of an active audio session.
```

<a id="sym-2008982"></a>

## webrtc::webrtc_win::core_audio_utility::FillRenderEndpointBufferWithSilence

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 538 · prototype

```
bool webrtc::webrtc_win::core_audio_utility::FillRenderEndpointBufferWithSilence(IAudioClient * client,IAudioRenderClient * render_client)
```

Комментарий исходника

```
Fills up the endpoint rendering buffer with silence for an existing
IAudioClient given by `client` and a corresponding IAudioRenderClient
given by `render_client`.
```

<a id="sym-2008983"></a>

## webrtc::webrtc_win::core_audio_utility::WaveFormatToString

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 543 · prototype

```
std::string webrtc::webrtc_win::core_audio_utility::WaveFormatToString(WaveFormatWrapper format)
```

Комментарий исходника

```
Prints/logs all fields of the format structure in `format`.
Also supports extended versions (WAVEFORMATEXTENSIBLE).
```

<a id="sym-2008984"></a>

## webrtc::webrtc_win::core_audio_utility::ReferenceTimeToTimeDelta

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 547 · prototype

```
webrtc::TimeDelta webrtc::webrtc_win::core_audio_utility::ReferenceTimeToTimeDelta(REFERENCE_TIME time)
```

Комментарий исходника

```
Converts Windows internal REFERENCE_TIME (100 nanosecond units) into
generic webrtc::TimeDelta which then can be converted to any time unit.
```

<a id="sym-2008985"></a>

## webrtc::webrtc_win::core_audio_utility::FramesToMilliseconds

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 551 · prototype

```
double webrtc::webrtc_win::core_audio_utility::FramesToMilliseconds(uint32_t num_frames,uint16_t sample_rate)
```

Комментарий исходника

```
Converts size expressed in number of audio frames, `num_frames`, into
milliseconds given a specified `sample_rate`.
```

<a id="sym-2008986"></a>

## webrtc::webrtc_win::core_audio_utility::ErrorToString

Source/ThirdParty/WebRTC/5414/Include/modules/audio_device/win/core_audio_utility_win.h, строка 554 · prototype

```
std::string webrtc::webrtc_win::core_audio_utility::ErrorToString(const _com_error & error)
```

Комментарий исходника

```
Converts a COM error into a human-readable string.
```

<a id="sym-2008987"></a>

## webrtc::AudioMixerCalculateEnergy

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/audio_frame_manipulator.h, строка 22 · prototype

```
uint32_t webrtc::AudioMixerCalculateEnergy(const AudioFrame & audio_frame)
```

Комментарий исходника

```
Updates the audioFrame's energy (based on its samples).
```

<a id="sym-2008988"></a>

## webrtc::Ramp

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/audio_frame_manipulator.h, строка 26 · prototype

```
void webrtc::Ramp(float start_gain,float target_gain,AudioFrame * audio_frame)
```

Комментарий исходника

```
Ramps up or down the provided audio frame. Ramp(0, 1, frame) will
linearly increase the samples in the frame from 0 to full volume.
```

<a id="sym-2008989"></a>

## webrtc::RemixFrame

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/audio_frame_manipulator.h, строка 29 · prototype

```
void webrtc::RemixFrame(size_t target_number_of_channels,AudioFrame * frame)
```

Комментарий исходника

```
Downmixes or upmixes a frame between stereo and mono.
```

<a id="sym-2008990"></a>

## webrtc::AudioMixerImpl::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/audio_mixer_impl.h, строка 40 · prototype

```
rtc::scoped_refptr<AudioMixerImpl> webrtc::AudioMixerImpl::Create(int max_sources_to_mix=kDefaultNumberOfMixedAudioSources)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008991"></a>

## webrtc::AudioMixerImpl::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/audio_mixer_impl.h, строка 43 · prototype

```
rtc::scoped_refptr<AudioMixerImpl> webrtc::AudioMixerImpl::Create(std::unique_ptr<OutputRateCalculator> output_rate_calculator,bool use_limiter,int max_sources_to_mix=kDefaultNumberOfMixedAudioSources)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008992"></a>

## webrtc::AudioMixerImpl::AudioMixerImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/audio_mixer_impl.h, строка 50 · prototype

```
webrtc::AudioMixerImpl::AudioMixerImpl(const AudioMixerImpl &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2008993"></a>

## webrtc::AudioMixerImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/audio_mixer_impl.h, строка 51 · prototype

```
AudioMixerImpl & webrtc::AudioMixerImpl::operator =(const AudioMixerImpl &)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2008994"></a>

## webrtc::AudioMixerImpl::AddSource

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/audio_mixer_impl.h, строка 54 · prototype

```
bool webrtc::AudioMixerImpl::AddSource(Source * audio_source)
```

Комментарий исходника

```
AudioMixer functions
```

<a id="sym-2008995"></a>

## webrtc::AudioMixerImpl::RemoveSource

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/audio_mixer_impl.h, строка 55 · prototype

```
void webrtc::AudioMixerImpl::RemoveSource(Source * audio_source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008996"></a>

## webrtc::AudioMixerImpl::Mix

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/audio_mixer_impl.h, строка 57 · prototype

```
void webrtc::AudioMixerImpl::Mix(size_t number_of_channels,AudioFrame * audio_frame_for_mixing)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008997"></a>

## webrtc::AudioMixerImpl::GetAudioSourceMixabilityStatusForTest

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/audio_mixer_impl.h, строка 64 · prototype

```
bool webrtc::AudioMixerImpl::GetAudioSourceMixabilityStatusForTest(Source * audio_source) const
```

Комментарий исходника

```
Returns true if the source was mixed last round. Returns
false and logs an error if the source was never added to the
mixer.
```

<a id="sym-2008998"></a>

## webrtc::AudioMixerImpl::AudioMixerImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/audio_mixer_impl.h, строка 67 · prototype

```
webrtc::AudioMixerImpl::AudioMixerImpl(std::unique_ptr<OutputRateCalculator> output_rate_calculator,bool use_limiter,int max_sources_to_mix)
```

Реализация для этой записи пока не установлена.

<a id="sym-2008999"></a>

## webrtc::AudioMixerImpl::GetAudioFromSources

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/audio_mixer_impl.h, строка 77 · prototype

```
rtc::ArrayView<AudioFrame * const> webrtc::AudioMixerImpl::GetAudioFromSources(int output_frequency)
```

Комментарий исходника

```
Compute what audio sources to mix from audio_source_list_. Ramp
in and out. Update mixed status. Mixes up to
kMaximumAmountOfMixedAudioSources audio sources.
```

<a id="sym-2009000"></a>

## webrtc::AudioMixerImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/audio_mixer_impl.h, строка 91 · prototype

```
std::vector<std::unique_ptr<SourceStatus>> audio_source_list_ webrtc::AudioMixerImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

