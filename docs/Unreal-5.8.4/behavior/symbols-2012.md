# Записи 2011001–2012000

[По модулям](README.md) · [Предыдущий том](symbols-2011.md) · [Следующий том](symbols-2013.md)

<a id="sym-2011001"></a>

## webrtc::PoleZeroFilter::PoleZeroFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/pole_zero_filter.h, строка 31 · prototype

```
webrtc::PoleZeroFilter::PoleZeroFilter(const float * numerator_coefficients,size_t order_numerator,const float * denominator_coefficients,size_t order_denominator)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011002"></a>

## webrtc::StandaloneVad::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/standalone_vad.h, строка 24 · prototype

```
StandaloneVad * webrtc::StandaloneVad::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011003"></a>

## webrtc::StandaloneVad::~StandaloneVad

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/standalone_vad.h, строка 25 · prototype

```
webrtc::StandaloneVad::~StandaloneVad()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011004"></a>

## webrtc::StandaloneVad::GetActivity

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/standalone_vad.h, строка 43 · prototype

```
int webrtc::StandaloneVad::GetActivity(double * p,size_t length_p)
```

Комментарий исходника

```
Outputs
p: a buffer where probabilities are written to.
length_p: number of elements of `p`.

return value:
-1: if no audio is stored or VAD returns error.
0: in success.
In case of error the content of `activity` is unchanged.

Note that due to a high false-positive (VAD decision is active while the
processed audio is just background noise) rate, stand-alone VAD is used as
a one-sided indicator. The activity probability is 0.5 if the frame is
classified as active, and the probability is 0.01 if the audio is
classified as passive. In this way, when probabilities are combined, the
effect of the stand-alone VAD is neutral if the input is classified as
active.
```

<a id="sym-2011005"></a>

## webrtc::StandaloneVad::AddAudio

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/standalone_vad.h, строка 46 · prototype

```
int webrtc::StandaloneVad::AddAudio(const int16_t * data,size_t length)
```

Комментарий исходника

```
Expecting 10 ms of 16 kHz audio to be pushed in.
```

<a id="sym-2011006"></a>

## webrtc::StandaloneVad::set_mode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/standalone_vad.h, строка 51 · prototype

```
int webrtc::StandaloneVad::set_mode(int mode)
```

Комментарий исходника

```
Set aggressiveness of VAD, 0 is the least aggressive and 3 is the most
aggressive mode. Returns -1 if the input is less than 0 or larger than 3,
otherwise 0 is returned.
```

<a id="sym-2011007"></a>

## webrtc::StandaloneVad::mode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/standalone_vad.h, строка 53 · function

```
int webrtc::StandaloneVad::mode() const
```

AST · строки 53–53

```
53 Возвращает mode_
```

<a id="sym-2011008"></a>

## webrtc::StandaloneVad::StandaloneVad

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/standalone_vad.h, строка 56 · prototype

```
webrtc::StandaloneVad::StandaloneVad(VadInst * vad)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011009"></a>

## webrtc::VadAudioProc::VadAudioProc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/vad_audio_proc.h, строка 31 · prototype

```
webrtc::VadAudioProc::VadAudioProc()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011010"></a>

## webrtc::VadAudioProc::~VadAudioProc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/vad_audio_proc.h, строка 32 · prototype

```
webrtc::VadAudioProc::~VadAudioProc()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011011"></a>

## webrtc::VadAudioProc::ExtractFeatures

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/vad_audio_proc.h, строка 34 · prototype

```
int webrtc::VadAudioProc::ExtractFeatures(const int16_t * audio_frame,size_t length,AudioFeatures * audio_features)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011012"></a>

## webrtc::VadAudioProc::PitchAnalysis

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/vad_audio_proc.h, строка 41 · prototype

```
void webrtc::VadAudioProc::PitchAnalysis(double * pitch_gains,double * pitch_lags_hz,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011013"></a>

## webrtc::VadAudioProc::SubframeCorrelation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/vad_audio_proc.h, строка 42 · prototype

```
void webrtc::VadAudioProc::SubframeCorrelation(double * corr,size_t length_corr,size_t subframe_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011014"></a>

## webrtc::VadAudioProc::GetLpcPolynomials

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/vad_audio_proc.h, строка 45 · prototype

```
void webrtc::VadAudioProc::GetLpcPolynomials(double * lpc,size_t length_lpc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011015"></a>

## webrtc::VadAudioProc::FindFirstSpectralPeaks

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/vad_audio_proc.h, строка 46 · prototype

```
void webrtc::VadAudioProc::FindFirstSpectralPeaks(double * f_peak,size_t length_f_peak)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011016"></a>

## webrtc::VadAudioProc::Rms

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/vad_audio_proc.h, строка 47 · prototype

```
void webrtc::VadAudioProc::Rms(double * rms,size_t length_rms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011017"></a>

## webrtc::VadAudioProc::ResetBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/vad_audio_proc.h, строка 48 · prototype

```
void webrtc::VadAudioProc::ResetBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011018"></a>

## webrtc::VadCircularBuffer::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/vad_circular_buffer.h, строка 26 · prototype

```
VadCircularBuffer * webrtc::VadCircularBuffer::Create(int buffer_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011019"></a>

## webrtc::VadCircularBuffer::~VadCircularBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/vad_circular_buffer.h, строка 27 · prototype

```
webrtc::VadCircularBuffer::~VadCircularBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011020"></a>

## webrtc::VadCircularBuffer::is_full

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/vad_circular_buffer.h, строка 30 · function

```
bool webrtc::VadCircularBuffer::is_full() const
```

AST · строки 30–30

```
30 Возвращает is_full_
```

<a id="sym-2011021"></a>

## webrtc::VadCircularBuffer::Oldest

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/vad_circular_buffer.h, строка 32 · prototype

```
double webrtc::VadCircularBuffer::Oldest() const
```

Комментарий исходника

```
Get the oldest entry in the buffer.
```

<a id="sym-2011022"></a>

## webrtc::VadCircularBuffer::Insert

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/vad_circular_buffer.h, строка 34 · prototype

```
void webrtc::VadCircularBuffer::Insert(double value)
```

Комментарий исходника

```
Insert new value into the buffer.
```

<a id="sym-2011023"></a>

## webrtc::VadCircularBuffer::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/vad_circular_buffer.h, строка 36 · prototype

```
void webrtc::VadCircularBuffer::Reset()
```

Комментарий исходника

```
Reset buffer, forget the past, start fresh.
```

<a id="sym-2011024"></a>

## webrtc::VadCircularBuffer::Mean

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/vad_circular_buffer.h, строка 40 · prototype

```
double webrtc::VadCircularBuffer::Mean()
```

Комментарий исходника

```
The mean value of the elements in the buffer. The return value is zero if
buffer is empty, i.e. no value is inserted.
```

<a id="sym-2011025"></a>

## webrtc::VadCircularBuffer::RemoveTransient

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/vad_circular_buffer.h, строка 44 · prototype

```
int webrtc::VadCircularBuffer::RemoveTransient(int width_threshold,double val_threshold)
```

Комментарий исходника

```
Remove transients. If the values exceed `val_threshold` for a period
shorter then or equal to `width_threshold`, then that period is considered
transient and set to zero.
```

<a id="sym-2011026"></a>

## webrtc::VadCircularBuffer::VadCircularBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/vad_circular_buffer.h, строка 47 · prototype

```
webrtc::VadCircularBuffer::VadCircularBuffer(int buffer_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011027"></a>

## webrtc::VadCircularBuffer::Get

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/vad_circular_buffer.h, строка 51 · prototype

```
int webrtc::VadCircularBuffer::Get(int index,double * value) const
```

Комментарий исходника

```
Get previous values. |index = 0| corresponds to the most recent
insertion. |index = 1| is the one before the most recent insertion, and
so on.
```

<a id="sym-2011028"></a>

## webrtc::VadCircularBuffer::Set

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/vad_circular_buffer.h, строка 53 · prototype

```
int webrtc::VadCircularBuffer::Set(int index,double value)
```

Комментарий исходника

```
Set a given position to `value`. `index` is interpreted as above.
```

<a id="sym-2011029"></a>

## webrtc::VadCircularBuffer::BufferLevel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/vad_circular_buffer.h, строка 55 · prototype

```
int webrtc::VadCircularBuffer::BufferLevel()
```

Комментарий исходника

```
Return the number of valid elements in the buffer.
```

<a id="sym-2011030"></a>

## webrtc::VadCircularBuffer::ConvertToLinearIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/vad_circular_buffer.h, строка 59 · prototype

```
int webrtc::VadCircularBuffer::ConvertToLinearIndex(int * index) const
```

Комментарий исходника

```
Convert an index with the interpretation as get() method to the
corresponding linear index.
```

<a id="sym-2011031"></a>

## webrtc::VoiceActivityDetector::VoiceActivityDetector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/voice_activity_detector.h, строка 32 · prototype

```
webrtc::VoiceActivityDetector::VoiceActivityDetector()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011032"></a>

## webrtc::VoiceActivityDetector::~VoiceActivityDetector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/voice_activity_detector.h, строка 33 · prototype

```
webrtc::VoiceActivityDetector::~VoiceActivityDetector()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011033"></a>

## webrtc::VoiceActivityDetector::ProcessChunk

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/voice_activity_detector.h, строка 38 · prototype

```
void webrtc::VoiceActivityDetector::ProcessChunk(const int16_t * audio,size_t length,int sample_rate_hz)
```

Комментарий исходника

```
Processes each audio chunk and estimates the voice probability.
TODO(bugs.webrtc.org/7494): Switch to rtc::ArrayView and remove
`sample_rate_hz`.
```

<a id="sym-2011034"></a>

## webrtc::VoiceActivityDetector::chunkwise_voice_probabilities

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/voice_activity_detector.h, строка 43 · function

```
const std::vector<double> & webrtc::VoiceActivityDetector::chunkwise_voice_probabilities() const
```

Границы Ctags · строки 43–45

```
44 Возвращает chunkwise_voice_probabilities_
```

<a id="sym-2011035"></a>

## webrtc::VoiceActivityDetector::chunkwise_rms

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/voice_activity_detector.h, строка 49 · function

```
const std::vector<double> & webrtc::VoiceActivityDetector::chunkwise_rms() const
```

Границы Ctags · строки 49–49

```
49 Возвращает chunkwise_rms_
```

<a id="sym-2011036"></a>

## webrtc::VoiceActivityDetector::last_voice_probability

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/voice_activity_detector.h, строка 53 · function

```
float webrtc::VoiceActivityDetector::last_voice_probability() const
```

AST · строки 53–53

```
53 Возвращает last_voice_probability_
```

<a id="sym-2011037"></a>

## webrtc::AcknowledgedBitrateEstimator::AcknowledgedBitrateEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/acknowledged_bitrate_estimator.h, строка 29 · prototype

```
webrtc::AcknowledgedBitrateEstimator::AcknowledgedBitrateEstimator(const FieldTrialsView * key_value_config,std::unique_ptr<BitrateEstimator> bitrate_estimator)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011038"></a>

## webrtc::AcknowledgedBitrateEstimator::AcknowledgedBitrateEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/acknowledged_bitrate_estimator.h, строка 33 · prototype

```
webrtc::AcknowledgedBitrateEstimator::AcknowledgedBitrateEstimator(const FieldTrialsView * key_value_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011039"></a>

## webrtc::AcknowledgedBitrateEstimator::IncomingPacketFeedbackVector

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/acknowledged_bitrate_estimator.h, строка 37 · prototype

```
void webrtc::AcknowledgedBitrateEstimator::IncomingPacketFeedbackVector(const std::vector<PacketResult> & packet_feedback_vector)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011040"></a>

## webrtc::AcknowledgedBitrateEstimator::bitrate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/acknowledged_bitrate_estimator.h, строка 39 · prototype

```
absl::optional<DataRate> webrtc::AcknowledgedBitrateEstimator::bitrate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011041"></a>

## webrtc::AcknowledgedBitrateEstimator::PeekRate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/acknowledged_bitrate_estimator.h, строка 40 · prototype

```
absl::optional<DataRate> webrtc::AcknowledgedBitrateEstimator::PeekRate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011042"></a>

## webrtc::AcknowledgedBitrateEstimator::SetAlr

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/acknowledged_bitrate_estimator.h, строка 41 · prototype

```
void webrtc::AcknowledgedBitrateEstimator::SetAlr(bool in_alr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011043"></a>

## webrtc::AcknowledgedBitrateEstimator::SetAlrEndedTime

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/acknowledged_bitrate_estimator.h, строка 42 · prototype

```
void webrtc::AcknowledgedBitrateEstimator::SetAlrEndedTime(Timestamp alr_ended_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011044"></a>

## webrtc::RobustThroughputEstimatorSettings::RobustThroughputEstimatorSettings

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/acknowledged_bitrate_estimator_interface.h, строка 32 · prototype

```
webrtc::RobustThroughputEstimatorSettings::RobustThroughputEstimatorSettings()
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011045"></a>

## webrtc::RobustThroughputEstimatorSettings::RobustThroughputEstimatorSettings

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/acknowledged_bitrate_estimator_interface.h, строка 33 · prototype

```
webrtc::RobustThroughputEstimatorSettings::RobustThroughputEstimatorSettings(const FieldTrialsView * key_value_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011046"></a>

## webrtc::RobustThroughputEstimatorSettings::Parser

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/acknowledged_bitrate_estimator_interface.h, строка 66 · prototype

```
std::unique_ptr<StructParametersParser> webrtc::RobustThroughputEstimatorSettings::Parser()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011047"></a>

## webrtc::AcknowledgedBitrateEstimatorInterface::Create

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/acknowledged_bitrate_estimator_interface.h, строка 71 · prototype

```
std::unique_ptr<AcknowledgedBitrateEstimatorInterface> webrtc::AcknowledgedBitrateEstimatorInterface::Create(const FieldTrialsView * key_value_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011048"></a>

## webrtc::AcknowledgedBitrateEstimatorInterface::~AcknowledgedBitrateEstimatorInterface

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/acknowledged_bitrate_estimator_interface.h, строка 73 · prototype

```
webrtc::AcknowledgedBitrateEstimatorInterface::~AcknowledgedBitrateEstimatorInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011049"></a>

## webrtc::AcknowledgedBitrateEstimatorInterface::IncomingPacketFeedbackVector

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/acknowledged_bitrate_estimator_interface.h, строка 75 · prototype

```
void webrtc::AcknowledgedBitrateEstimatorInterface::IncomingPacketFeedbackVector(const std::vector<PacketResult> & packet_feedback_vector)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011050"></a>

## webrtc::AcknowledgedBitrateEstimatorInterface::bitrate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/acknowledged_bitrate_estimator_interface.h, строка 77 · prototype

```
absl::optional<DataRate> webrtc::AcknowledgedBitrateEstimatorInterface::bitrate() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011051"></a>

## webrtc::AcknowledgedBitrateEstimatorInterface::PeekRate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/acknowledged_bitrate_estimator_interface.h, строка 78 · prototype

```
absl::optional<DataRate> webrtc::AcknowledgedBitrateEstimatorInterface::PeekRate() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011052"></a>

## webrtc::AcknowledgedBitrateEstimatorInterface::SetAlr

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/acknowledged_bitrate_estimator_interface.h, строка 79 · prototype

```
void webrtc::AcknowledgedBitrateEstimatorInterface::SetAlr(bool in_alr)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011053"></a>

## webrtc::AcknowledgedBitrateEstimatorInterface::SetAlrEndedTime

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/acknowledged_bitrate_estimator_interface.h, строка 80 · prototype

```
void webrtc::AcknowledgedBitrateEstimatorInterface::SetAlrEndedTime(Timestamp alr_ended_time)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011054"></a>

## webrtc::AlrDetectorConfig::Parser

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/alr_detector.h, строка 38 · prototype

```
std::unique_ptr<StructParametersParser> webrtc::AlrDetectorConfig::Parser()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011055"></a>

## webrtc::AlrDetector::AlrDetector

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/alr_detector.h, строка 49 · prototype

```
webrtc::AlrDetector::AlrDetector(AlrDetectorConfig config,RtcEventLog * event_log)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011056"></a>

## webrtc::AlrDetector::AlrDetector

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/alr_detector.h, строка 50 · prototype

```
webrtc::AlrDetector::AlrDetector(const FieldTrialsView * key_value_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011057"></a>

## webrtc::AlrDetector::AlrDetector

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/alr_detector.h, строка 51 · prototype

```
webrtc::AlrDetector::AlrDetector(const FieldTrialsView * key_value_config,RtcEventLog * event_log)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011058"></a>

## webrtc::AlrDetector::~AlrDetector

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/alr_detector.h, строка 52 · prototype

```
webrtc::AlrDetector::~AlrDetector()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011059"></a>

## webrtc::AlrDetector::OnBytesSent

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/alr_detector.h, строка 54 · prototype

```
void webrtc::AlrDetector::OnBytesSent(size_t bytes_sent,int64_t send_time_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011060"></a>

## webrtc::AlrDetector::SetEstimatedBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/alr_detector.h, строка 57 · prototype

```
void webrtc::AlrDetector::SetEstimatedBitrate(int bitrate_bps)
```

Комментарий исходника

```
Set current estimated bandwidth.
```

<a id="sym-2011061"></a>

## webrtc::AlrDetector::GetApplicationLimitedRegionStartTime

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/alr_detector.h, строка 61 · prototype

```
absl::optional<int64_t> webrtc::AlrDetector::GetApplicationLimitedRegionStartTime() const
```

Комментарий исходника

```
Returns time in milliseconds when the current application-limited region
started or empty result if the sender is currently not application-limited.
```

<a id="sym-2011062"></a>

## webrtc::BitrateEstimator::BitrateEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/bitrate_estimator.h, строка 31 · prototype

```
webrtc::BitrateEstimator::BitrateEstimator(const FieldTrialsView * key_value_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011063"></a>

## webrtc::BitrateEstimator::~BitrateEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/bitrate_estimator.h, строка 32 · prototype

```
webrtc::BitrateEstimator::~BitrateEstimator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011064"></a>

## webrtc::BitrateEstimator::Update

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/bitrate_estimator.h, строка 33 · prototype

```
void webrtc::BitrateEstimator::Update(Timestamp at_time,DataSize amount,bool in_alr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011065"></a>

## webrtc::BitrateEstimator::bitrate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/bitrate_estimator.h, строка 35 · prototype

```
absl::optional<DataRate> webrtc::BitrateEstimator::bitrate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011066"></a>

## webrtc::BitrateEstimator::PeekRate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/bitrate_estimator.h, строка 36 · prototype

```
absl::optional<DataRate> webrtc::BitrateEstimator::PeekRate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011067"></a>

## webrtc::BitrateEstimator::ExpectFastRateChange

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/bitrate_estimator.h, строка 38 · prototype

```
void webrtc::BitrateEstimator::ExpectFastRateChange()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011068"></a>

## webrtc::BitrateEstimator::UpdateWindow

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/bitrate_estimator.h, строка 41 · prototype

```
float webrtc::BitrateEstimator::UpdateWindow(int64_t now_ms,int bytes,int rate_window_ms,bool * is_small_sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011069"></a>

## webrtc::CongestionWindowPushbackController::CongestionWindowPushbackController

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/congestion_window_pushback_controller.h, строка 30 · prototype

```
webrtc::CongestionWindowPushbackController::CongestionWindowPushbackController(const FieldTrialsView * key_value_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011070"></a>

## webrtc::CongestionWindowPushbackController::UpdateOutstandingData

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/congestion_window_pushback_controller.h, строка 32 · prototype

```
void webrtc::CongestionWindowPushbackController::UpdateOutstandingData(int64_t outstanding_bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011071"></a>

## webrtc::CongestionWindowPushbackController::UpdatePacingQueue

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/congestion_window_pushback_controller.h, строка 33 · prototype

```
void webrtc::CongestionWindowPushbackController::UpdatePacingQueue(int64_t pacing_bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011072"></a>

## webrtc::CongestionWindowPushbackController::UpdateTargetBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/congestion_window_pushback_controller.h, строка 34 · prototype

```
uint32_t webrtc::CongestionWindowPushbackController::UpdateTargetBitrate(uint32_t bitrate_bps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011073"></a>

## webrtc::CongestionWindowPushbackController::SetDataWindow

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/congestion_window_pushback_controller.h, строка 35 · prototype

```
void webrtc::CongestionWindowPushbackController::SetDataWindow(DataSize data_window)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011074"></a>

## webrtc::BweSeparateAudioPacketsSettings::BweSeparateAudioPacketsSettings

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe.h, строка 38 · prototype

```
webrtc::BweSeparateAudioPacketsSettings::BweSeparateAudioPacketsSettings()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2011075"></a>

## webrtc::BweSeparateAudioPacketsSettings::BweSeparateAudioPacketsSettings

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe.h, строка 39 · prototype

```
webrtc::BweSeparateAudioPacketsSettings::BweSeparateAudioPacketsSettings(const FieldTrialsView * key_value_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011076"></a>

## webrtc::BweSeparateAudioPacketsSettings::Parser

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe.h, строка 46 · prototype

```
std::unique_ptr<StructParametersParser> webrtc::BweSeparateAudioPacketsSettings::Parser()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011077"></a>

## webrtc::DelayBasedBwe::Result::Result

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe.h, строка 52 · prototype

```
webrtc::DelayBasedBwe::Result::Result()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011078"></a>

## webrtc::DelayBasedBwe::Result::~Result

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe.h, строка 53 · prototype

```
webrtc::DelayBasedBwe::Result::~Result()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2011079"></a>

## webrtc::DelayBasedBwe::DelayBasedBwe

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe.h, строка 61 · prototype

```
webrtc::DelayBasedBwe::DelayBasedBwe(const FieldTrialsView * key_value_config,RtcEventLog * event_log,NetworkStatePredictor * network_state_predictor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011080"></a>

## webrtc::DelayBasedBwe::DelayBasedBwe

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe.h, строка 65 · prototype

```
webrtc::DelayBasedBwe::DelayBasedBwe()
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011081"></a>

## webrtc::DelayBasedBwe::DelayBasedBwe

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe.h, строка 66 · prototype

```
webrtc::DelayBasedBwe::DelayBasedBwe(const DelayBasedBwe &)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011082"></a>

## webrtc::DelayBasedBwe::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe.h, строка 67 · prototype

```
DelayBasedBwe & webrtc::DelayBasedBwe::operator =(const DelayBasedBwe &)
```

Явное объявление · строки 67–67

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011083"></a>

## webrtc::DelayBasedBwe::~DelayBasedBwe

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe.h, строка 69 · prototype

```
webrtc::DelayBasedBwe::~DelayBasedBwe()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011084"></a>

## webrtc::DelayBasedBwe::IncomingPacketFeedbackVector

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe.h, строка 71 · prototype

```
Result webrtc::DelayBasedBwe::IncomingPacketFeedbackVector(const TransportPacketsFeedback & msg,absl::optional<DataRate> acked_bitrate,absl::optional<DataRate> probe_bitrate,absl::optional<NetworkStateEstimate> network_estimate,bool in_alr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011085"></a>

## webrtc::DelayBasedBwe::OnRttUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe.h, строка 77 · prototype

```
void webrtc::DelayBasedBwe::OnRttUpdate(TimeDelta avg_rtt)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011086"></a>

## webrtc::DelayBasedBwe::LatestEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe.h, строка 78 · prototype

```
bool webrtc::DelayBasedBwe::LatestEstimate(std::vector<uint32_t> * ssrcs,DataRate * bitrate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011087"></a>

## webrtc::DelayBasedBwe::SetStartBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe.h, строка 79 · prototype

```
void webrtc::DelayBasedBwe::SetStartBitrate(DataRate start_bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011088"></a>

## webrtc::DelayBasedBwe::SetMinBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe.h, строка 80 · prototype

```
void webrtc::DelayBasedBwe::SetMinBitrate(DataRate min_bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011089"></a>

## webrtc::DelayBasedBwe::GetExpectedBwePeriod

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe.h, строка 81 · prototype

```
TimeDelta webrtc::DelayBasedBwe::GetExpectedBwePeriod() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011090"></a>

## webrtc::DelayBasedBwe::TriggerOveruse

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe.h, строка 82 · prototype

```
DataRate webrtc::DelayBasedBwe::TriggerOveruse(Timestamp at_time,absl::optional<DataRate> link_capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011091"></a>

## webrtc::DelayBasedBwe::last_estimate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe.h, строка 84 · function

```
DataRate webrtc::DelayBasedBwe::last_estimate() const
```

AST · строки 84–84

```
84 Возвращает prev_bitrate_
```

<a id="sym-2011092"></a>

## webrtc::DelayBasedBwe::IncomingPacketFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe.h, строка 88 · prototype

```
void webrtc::DelayBasedBwe::IncomingPacketFeedback(const PacketResult & packet_feedback,Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011093"></a>

## webrtc::DelayBasedBwe::MaybeUpdateEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe.h, строка 90 · prototype

```
Result webrtc::DelayBasedBwe::MaybeUpdateEstimate(absl::optional<DataRate> acked_bitrate,absl::optional<DataRate> probe_bitrate,absl::optional<NetworkStateEstimate> state_estimate,bool recovered_from_overuse,bool in_alr,Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011094"></a>

## webrtc::DelayBasedBwe::UpdateEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe.h, строка 99 · prototype

```
bool webrtc::DelayBasedBwe::UpdateEstimate(Timestamp at_time,absl::optional<DataRate> acked_bitrate,DataRate * target_rate)
```

Комментарий исходника

```
Updates the current remote rate estimate and returns true if a valid
estimate exists.
```

<a id="sym-2011095"></a>

## webrtc::test::TestBitrateObserver::TestBitrateObserver

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 35 · function

```
webrtc::test::TestBitrateObserver::TestBitrateObserver()
```

AST · строки 35–35

```
35 Инициализирует — : updated_(false), latest_bitrate_(0)
35 Пустое тело функции.
```

<a id="sym-2011096"></a>

## webrtc::test::TestBitrateObserver::~TestBitrateObserver

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 36 · function

```
webrtc::test::TestBitrateObserver::~TestBitrateObserver()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-2011097"></a>

## webrtc::test::TestBitrateObserver::OnReceiveBitrateChanged

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 38 · prototype

```
void webrtc::test::TestBitrateObserver::OnReceiveBitrateChanged(uint32_t bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011098"></a>

## webrtc::test::TestBitrateObserver::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 40 · function

```
void webrtc::test::TestBitrateObserver::Reset()
```

Выполняет присваивание updated_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в updated_ значение false
```

<a id="sym-2011099"></a>

## webrtc::test::TestBitrateObserver::updated

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 42 · function

```
bool webrtc::test::TestBitrateObserver::updated() const
```

AST · строки 42–42

```
42 Возвращает updated_
```

<a id="sym-2011100"></a>

## webrtc::test::TestBitrateObserver::latest_bitrate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 44 · function

```
uint32_t webrtc::test::TestBitrateObserver::latest_bitrate() const
```

AST · строки 44–44

```
44 Возвращает latest_bitrate_
```

<a id="sym-2011101"></a>

## webrtc::test::RtpStream::RtpStream

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 55 · prototype

```
webrtc::test::RtpStream::RtpStream(int fps,int bitrate_bps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011102"></a>

## webrtc::test::RtpStream::RtpStream

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 57 · prototype

```
webrtc::test::RtpStream::RtpStream(const RtpStream &)
```

Явное объявление · строки 57–57

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011103"></a>

## webrtc::test::RtpStream::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 58 · prototype

```
RtpStream & webrtc::test::RtpStream::operator =(const RtpStream &)
```

Явное объявление · строки 58–58

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011104"></a>

## webrtc::test::RtpStream::GenerateFrame

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 63 · prototype

```
int64_t webrtc::test::RtpStream::GenerateFrame(int64_t time_now_us,std::vector<PacketResult> * packets)
```

Комментарий исходника

```
Generates a new frame for this stream. If called too soon after the
previous frame, no frame will be generated. The frame is split into
packets.
```

<a id="sym-2011105"></a>

## webrtc::test::RtpStream::next_rtp_time

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 67 · prototype

```
int64_t webrtc::test::RtpStream::next_rtp_time() const
```

Комментарий исходника

```
The send-side time when the next frame can be generated.
```

<a id="sym-2011106"></a>

## webrtc::test::RtpStream::set_bitrate_bps

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 69 · prototype

```
void webrtc::test::RtpStream::set_bitrate_bps(int bitrate_bps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011107"></a>

## webrtc::test::RtpStream::bitrate_bps

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 71 · prototype

```
int webrtc::test::RtpStream::bitrate_bps() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011108"></a>

## webrtc::test::RtpStream::Compare

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 73 · prototype

```
bool webrtc::test::RtpStream::Compare(const std::unique_ptr<RtpStream> & lhs,const std::unique_ptr<RtpStream> & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011109"></a>

## webrtc::test::StreamGenerator::StreamGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 84 · prototype

```
webrtc::test::StreamGenerator::StreamGenerator(int capacity,int64_t time_now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011110"></a>

## webrtc::test::StreamGenerator::~StreamGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 85 · prototype

```
webrtc::test::StreamGenerator::~StreamGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011111"></a>

## webrtc::test::StreamGenerator::StreamGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 87 · prototype

```
webrtc::test::StreamGenerator::StreamGenerator(const StreamGenerator &)
```

Явное объявление · строки 87–87

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011112"></a>

## webrtc::test::StreamGenerator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 88 · prototype

```
StreamGenerator & webrtc::test::StreamGenerator::operator =(const StreamGenerator &)
```

Явное объявление · строки 88–88

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011113"></a>

## webrtc::test::StreamGenerator::AddStream

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 91 · prototype

```
void webrtc::test::StreamGenerator::AddStream(RtpStream * stream)
```

Комментарий исходника

```
Add a new stream.
```

<a id="sym-2011114"></a>

## webrtc::test::StreamGenerator::set_capacity_bps

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 94 · prototype

```
void webrtc::test::StreamGenerator::set_capacity_bps(int capacity_bps)
```

Комментарий исходника

```
Set the link capacity.
```

<a id="sym-2011115"></a>

## webrtc::test::StreamGenerator::SetBitrateBps

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 98 · prototype

```
void webrtc::test::StreamGenerator::SetBitrateBps(int bitrate_bps)
```

Комментарий исходника

```
Divides `bitrate_bps` among all streams. The allocated bitrate per stream
is decided by the initial allocation ratios.
```

<a id="sym-2011116"></a>

## webrtc::test::StreamGenerator::set_rtp_timestamp_offset

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 101 · prototype

```
void webrtc::test::StreamGenerator::set_rtp_timestamp_offset(uint32_t ssrc,uint32_t offset)
```

Комментарий исходника

```
Set the RTP timestamp offset for the stream identified by `ssrc`.
```

<a id="sym-2011117"></a>

## webrtc::test::StreamGenerator::GenerateFrame

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 105 · prototype

```
int64_t webrtc::test::StreamGenerator::GenerateFrame(std::vector<PacketResult> * packets,int64_t time_now_us)
```

Комментарий исходника

```
TODO(holmer): Break out the channel simulation part from this class to make
it possible to simulate different types of channels.
```

<a id="sym-2011118"></a>

## webrtc::DelayBasedBweTest::DelayBasedBweTest

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 120 · prototype

```
webrtc::DelayBasedBweTest::DelayBasedBweTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011119"></a>

## webrtc::DelayBasedBweTest::DelayBasedBweTest

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 121 · prototype

```
webrtc::DelayBasedBweTest::DelayBasedBweTest(absl::string_view field_trial_string)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011120"></a>

## webrtc::DelayBasedBweTest::AddDefaultStream

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 125 · prototype

```
void webrtc::DelayBasedBweTest::AddDefaultStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011121"></a>

## webrtc::DelayBasedBweTest::IncomingFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 128 · prototype

```
void webrtc::DelayBasedBweTest::IncomingFeedback(int64_t arrival_time_ms,int64_t send_time_ms,size_t payload_size)
```

Комментарий исходника

```
Helpers to insert a single packet into the delay-based BWE.
```

<a id="sym-2011122"></a>

## webrtc::DelayBasedBweTest::IncomingFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 131 · prototype

```
void webrtc::DelayBasedBweTest::IncomingFeedback(int64_t arrival_time_ms,int64_t send_time_ms,size_t payload_size,const PacedPacketInfo & pacing_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011123"></a>

## webrtc::DelayBasedBweTest::IncomingFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 135 · prototype

```
void webrtc::DelayBasedBweTest::IncomingFeedback(Timestamp receive_time,Timestamp send_time,size_t payload_size,const PacedPacketInfo & pacing_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011124"></a>

## webrtc::DelayBasedBweTest::GenerateAndProcessFrame

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 146 · prototype

```
bool webrtc::DelayBasedBweTest::GenerateAndProcessFrame(uint32_t ssrc,uint32_t bitrate_bps)
```

Комментарий исходника

```
Generates a frame of packets belonging to a stream at a given bitrate and
with a given ssrc. The stream is pushed through a very simple simulated
network, and is then given to the receive-side bandwidth estimator.
Returns true if an over-use was seen, false otherwise.
The StreamGenerator::updated() should be used to check for any changes in
target bitrate after the call to this function.
```

<a id="sym-2011125"></a>

## webrtc::DelayBasedBweTest::SteadyStateRun

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 152 · prototype

```
uint32_t webrtc::DelayBasedBweTest::SteadyStateRun(uint32_t ssrc,int number_of_frames,uint32_t start_bitrate,uint32_t min_bitrate,uint32_t max_bitrate,uint32_t target_bitrate)
```

Комментарий исходника

```
Run the bandwidth estimator with a stream of `number_of_frames` frames, or
until it reaches `target_bitrate`.
Can for instance be used to run the estimator for some time to get it
into a steady state.
```

<a id="sym-2011126"></a>

## webrtc::DelayBasedBweTest::TestTimestampGroupingTestHelper

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 159 · prototype

```
void webrtc::DelayBasedBweTest::TestTimestampGroupingTestHelper()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011127"></a>

## webrtc::DelayBasedBweTest::TestWrappingHelper

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 161 · prototype

```
void webrtc::DelayBasedBweTest::TestWrappingHelper(int silence_time_s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011128"></a>

## webrtc::DelayBasedBweTest::InitialBehaviorTestHelper

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 163 · prototype

```
void webrtc::DelayBasedBweTest::InitialBehaviorTestHelper(uint32_t expected_converge_bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011129"></a>

## webrtc::DelayBasedBweTest::RateIncreaseReorderingTestHelper

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 164 · prototype

```
void webrtc::DelayBasedBweTest::RateIncreaseReorderingTestHelper(uint32_t expected_bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011130"></a>

## webrtc::DelayBasedBweTest::RateIncreaseRtpTimestampsTestHelper

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 165 · prototype

```
void webrtc::DelayBasedBweTest::RateIncreaseRtpTimestampsTestHelper(int expected_iterations)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011131"></a>

## webrtc::DelayBasedBweTest::CapacityDropTestHelper

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_based_bwe_unittest_helper.h, строка 166 · prototype

```
void webrtc::DelayBasedBweTest::CapacityDropTestHelper(int number_of_streams,bool wrap_time_stamp,uint32_t expected_bitrate_drop_delta,int64_t receiver_clock_offset_change_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011132"></a>

## webrtc::DelayIncreaseDetectorInterface::DelayIncreaseDetectorInterface

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_increase_detector_interface.h, строка 21 · function

```
webrtc::DelayIncreaseDetectorInterface::DelayIncreaseDetectorInterface()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-2011133"></a>

## webrtc::DelayIncreaseDetectorInterface::~DelayIncreaseDetectorInterface

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_increase_detector_interface.h, строка 22 · function

```
webrtc::DelayIncreaseDetectorInterface::~DelayIncreaseDetectorInterface()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-2011134"></a>

## webrtc::DelayIncreaseDetectorInterface::DelayIncreaseDetectorInterface

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_increase_detector_interface.h, строка 24 · prototype

```
webrtc::DelayIncreaseDetectorInterface::DelayIncreaseDetectorInterface(const DelayIncreaseDetectorInterface &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011135"></a>

## webrtc::DelayIncreaseDetectorInterface::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_increase_detector_interface.h, строка 26 · prototype

```
DelayIncreaseDetectorInterface & webrtc::DelayIncreaseDetectorInterface::operator =(const DelayIncreaseDetectorInterface &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011136"></a>

## webrtc::DelayIncreaseDetectorInterface::Update

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_increase_detector_interface.h, строка 31 · prototype

```
void webrtc::DelayIncreaseDetectorInterface::Update(double recv_delta_ms,double send_delta_ms,int64_t send_time_ms,int64_t arrival_time_ms,size_t packet_size,bool calculated_deltas)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011137"></a>

## webrtc::DelayIncreaseDetectorInterface::State

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/delay_increase_detector_interface.h, строка 38 · prototype

```
BandwidthUsage webrtc::DelayIncreaseDetectorInterface::State() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011138"></a>

## webrtc::GoogCcNetworkController::GoogCcNetworkController

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/goog_cc_network_control.h, строка 48 · prototype

```
webrtc::GoogCcNetworkController::GoogCcNetworkController(NetworkControllerConfig config,GoogCcConfig goog_cc_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011139"></a>

## webrtc::GoogCcNetworkController::GoogCcNetworkController

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/goog_cc_network_control.h, строка 51 · prototype

```
webrtc::GoogCcNetworkController::GoogCcNetworkController()
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011140"></a>

## webrtc::GoogCcNetworkController::GoogCcNetworkController

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/goog_cc_network_control.h, строка 52 · prototype

```
webrtc::GoogCcNetworkController::GoogCcNetworkController(const GoogCcNetworkController &)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011141"></a>

## webrtc::GoogCcNetworkController::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/goog_cc_network_control.h, строка 53 · prototype

```
GoogCcNetworkController & webrtc::GoogCcNetworkController::operator =(const GoogCcNetworkController &)
```

Явное объявление · строки 53–53

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011142"></a>

## webrtc::GoogCcNetworkController::OnNetworkAvailability

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/goog_cc_network_control.h, строка 58 · prototype

```
NetworkControlUpdate webrtc::GoogCcNetworkController::OnNetworkAvailability(NetworkAvailability msg)
```

Комментарий исходника

```
NetworkControllerInterface
```

<a id="sym-2011143"></a>

## webrtc::GoogCcNetworkController::OnNetworkRouteChange

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/goog_cc_network_control.h, строка 59 · prototype

```
NetworkControlUpdate webrtc::GoogCcNetworkController::OnNetworkRouteChange(NetworkRouteChange msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011144"></a>

## webrtc::GoogCcNetworkController::OnProcessInterval

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/goog_cc_network_control.h, строка 60 · prototype

```
NetworkControlUpdate webrtc::GoogCcNetworkController::OnProcessInterval(ProcessInterval msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011145"></a>

## webrtc::GoogCcNetworkController::OnRemoteBitrateReport

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/goog_cc_network_control.h, строка 61 · prototype

```
NetworkControlUpdate webrtc::GoogCcNetworkController::OnRemoteBitrateReport(RemoteBitrateReport msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011146"></a>

## webrtc::GoogCcNetworkController::OnRoundTripTimeUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/goog_cc_network_control.h, строка 62 · prototype

```
NetworkControlUpdate webrtc::GoogCcNetworkController::OnRoundTripTimeUpdate(RoundTripTimeUpdate msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011147"></a>

## webrtc::GoogCcNetworkController::OnSentPacket

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/goog_cc_network_control.h, строка 63 · prototype

```
NetworkControlUpdate webrtc::GoogCcNetworkController::OnSentPacket(SentPacket msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011148"></a>

## webrtc::GoogCcNetworkController::OnReceivedPacket

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/goog_cc_network_control.h, строка 64 · prototype

```
NetworkControlUpdate webrtc::GoogCcNetworkController::OnReceivedPacket(ReceivedPacket msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011149"></a>

## webrtc::GoogCcNetworkController::OnStreamsConfig

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/goog_cc_network_control.h, строка 65 · prototype

```
NetworkControlUpdate webrtc::GoogCcNetworkController::OnStreamsConfig(StreamsConfig msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011150"></a>

## webrtc::GoogCcNetworkController::OnTargetRateConstraints

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/goog_cc_network_control.h, строка 66 · prototype

```
NetworkControlUpdate webrtc::GoogCcNetworkController::OnTargetRateConstraints(TargetRateConstraints msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011151"></a>

## webrtc::GoogCcNetworkController::OnTransportLossReport

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/goog_cc_network_control.h, строка 68 · prototype

```
NetworkControlUpdate webrtc::GoogCcNetworkController::OnTransportLossReport(TransportLossReport msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011152"></a>

## webrtc::GoogCcNetworkController::OnTransportPacketsFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/goog_cc_network_control.h, строка 69 · prototype

```
NetworkControlUpdate webrtc::GoogCcNetworkController::OnTransportPacketsFeedback(TransportPacketsFeedback msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011153"></a>

## webrtc::GoogCcNetworkController::OnNetworkStateEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/goog_cc_network_control.h, строка 71 · prototype

```
NetworkControlUpdate webrtc::GoogCcNetworkController::OnNetworkStateEstimate(NetworkStateEstimate msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011154"></a>

## webrtc::GoogCcNetworkController::GetNetworkState

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/goog_cc_network_control.h, строка 74 · prototype

```
NetworkControlUpdate webrtc::GoogCcNetworkController::GetNetworkState(Timestamp at_time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011155"></a>

## webrtc::GoogCcNetworkController::ResetConstraints

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/goog_cc_network_control.h, строка 78 · prototype

```
std::vector<ProbeClusterConfig> webrtc::GoogCcNetworkController::ResetConstraints(TargetRateConstraints new_constraints)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011156"></a>

## webrtc::GoogCcNetworkController::ClampConstraints

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/goog_cc_network_control.h, строка 80 · prototype

```
void webrtc::GoogCcNetworkController::ClampConstraints()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011157"></a>

## webrtc::GoogCcNetworkController::MaybeTriggerOnNetworkChanged

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/goog_cc_network_control.h, строка 81 · prototype

```
void webrtc::GoogCcNetworkController::MaybeTriggerOnNetworkChanged(NetworkControlUpdate * update,Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011158"></a>

## webrtc::GoogCcNetworkController::UpdateCongestionWindowSize

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/goog_cc_network_control.h, строка 83 · prototype

```
void webrtc::GoogCcNetworkController::UpdateCongestionWindowSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011159"></a>

## webrtc::GoogCcNetworkController::GetPacingRates

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/goog_cc_network_control.h, строка 84 · prototype

```
PacerConfig webrtc::GoogCcNetworkController::GetPacingRates(Timestamp at_time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011160"></a>

## webrtc::InterArrivalDelta::InterArrivalDelta

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/inter_arrival_delta.h, строка 33 · prototype

```
webrtc::InterArrivalDelta::InterArrivalDelta(TimeDelta send_time_group_length)
```

Комментарий исходника

```
A send time group is defined as all packets with a send time which are at
most send_time_group_length older than the first timestamp in that
group.
```

<a id="sym-2011161"></a>

## webrtc::InterArrivalDelta::InterArrivalDelta

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/inter_arrival_delta.h, строка 35 · prototype

```
webrtc::InterArrivalDelta::InterArrivalDelta()
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011162"></a>

## webrtc::InterArrivalDelta::InterArrivalDelta

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/inter_arrival_delta.h, строка 36 · prototype

```
webrtc::InterArrivalDelta::InterArrivalDelta(const InterArrivalDelta &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011163"></a>

## webrtc::InterArrivalDelta::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/inter_arrival_delta.h, строка 37 · prototype

```
InterArrivalDelta & webrtc::InterArrivalDelta::operator =(const InterArrivalDelta &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011164"></a>

## webrtc::InterArrivalDelta::ComputeDeltas

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/inter_arrival_delta.h, строка 47 · prototype

```
bool webrtc::InterArrivalDelta::ComputeDeltas(Timestamp send_time,Timestamp arrival_time,Timestamp system_time,size_t packet_size,TimeDelta * send_time_delta,TimeDelta * arrival_time_delta,int * packet_size_delta)
```

Комментарий исходника

```
This function returns true if a delta was computed, or false if the current
group is still incomplete or if only one group has been completed.
`send_time` is the send time.
`arrival_time` is the time at which the packet arrived.
`packet_size` is the size of the packet.
`timestamp_delta` (output) is the computed send time delta.
`arrival_time_delta` (output) is the computed arrival-time delta.
`packet_size_delta` (output) is the computed size delta.
```

<a id="sym-2011165"></a>

## webrtc::InterArrivalDelta::SendTimeGroup::SendTimeGroup

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/inter_arrival_delta.h, строка 57 · function

```
webrtc::InterArrivalDelta::SendTimeGroup::SendTimeGroup()
```

AST · строки 57–63

```
58 Инициализирует — : size(0), first_send_time(Timestamp::MinusInfinity()), send_time(Timestamp::MinusInfinity()), first_arrival(Timestamp::MinusInfinity()), complete_time(Timestamp::MinusInfinity()), last_system_time(Timestamp::MinusInfinity())
63 Пустое тело функции.
```

<a id="sym-2011166"></a>

## webrtc::InterArrivalDelta::SendTimeGroup::IsFirstPacket

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/inter_arrival_delta.h, строка 65 · function

```
bool webrtc::InterArrivalDelta::SendTimeGroup::IsFirstPacket() const
```

Возвращает результат complete_time.IsInfinite без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает complete_time.IsInfinite()
```

<a id="sym-2011167"></a>

## webrtc::InterArrivalDelta::NewTimestampGroup

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/inter_arrival_delta.h, строка 77 · prototype

```
bool webrtc::InterArrivalDelta::NewTimestampGroup(Timestamp arrival_time,Timestamp send_time) const
```

Комментарий исходника

```
Returns true if the last packet was the end of the current batch and the
packet with `send_time` is the first of a new batch.
```

<a id="sym-2011168"></a>

## webrtc::InterArrivalDelta::BelongsToBurst

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/inter_arrival_delta.h, строка 79 · prototype

```
bool webrtc::InterArrivalDelta::BelongsToBurst(Timestamp arrival_time,Timestamp send_time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011169"></a>

## webrtc::InterArrivalDelta::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/inter_arrival_delta.h, строка 81 · prototype

```
void webrtc::InterArrivalDelta::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011170"></a>

## webrtc::LinkCapacityEstimator::LinkCapacityEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/link_capacity_estimator.h, строка 19 · prototype

```
webrtc::LinkCapacityEstimator::LinkCapacityEstimator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011171"></a>

## webrtc::LinkCapacityEstimator::UpperBound

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/link_capacity_estimator.h, строка 20 · prototype

```
DataRate webrtc::LinkCapacityEstimator::UpperBound() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011172"></a>

## webrtc::LinkCapacityEstimator::LowerBound

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/link_capacity_estimator.h, строка 21 · prototype

```
DataRate webrtc::LinkCapacityEstimator::LowerBound() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011173"></a>

## webrtc::LinkCapacityEstimator::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/link_capacity_estimator.h, строка 22 · prototype

```
void webrtc::LinkCapacityEstimator::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011174"></a>

## webrtc::LinkCapacityEstimator::OnOveruseDetected

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/link_capacity_estimator.h, строка 23 · prototype

```
void webrtc::LinkCapacityEstimator::OnOveruseDetected(DataRate acknowledged_rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011175"></a>

## webrtc::LinkCapacityEstimator::OnProbeRate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/link_capacity_estimator.h, строка 24 · prototype

```
void webrtc::LinkCapacityEstimator::OnProbeRate(DataRate probe_rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011176"></a>

## webrtc::LinkCapacityEstimator::has_estimate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/link_capacity_estimator.h, строка 25 · prototype

```
bool webrtc::LinkCapacityEstimator::has_estimate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011177"></a>

## webrtc::LinkCapacityEstimator::estimate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/link_capacity_estimator.h, строка 26 · prototype

```
DataRate webrtc::LinkCapacityEstimator::estimate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011178"></a>

## webrtc::LinkCapacityEstimator::Update

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/link_capacity_estimator.h, строка 30 · prototype

```
void webrtc::LinkCapacityEstimator::Update(DataRate capacity_sample,double alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011179"></a>

## webrtc::LinkCapacityEstimator::deviation_estimate_kbps

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/link_capacity_estimator.h, строка 32 · prototype

```
double webrtc::LinkCapacityEstimator::deviation_estimate_kbps() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011180"></a>

## webrtc::LossBasedControlConfig::LossBasedControlConfig

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bandwidth_estimation.h, строка 26 · prototype

```
webrtc::LossBasedControlConfig::LossBasedControlConfig(const FieldTrialsView * key_value_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011181"></a>

## webrtc::LossBasedControlConfig::LossBasedControlConfig

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bandwidth_estimation.h, строка 27 · prototype

```
webrtc::LossBasedControlConfig::LossBasedControlConfig(const LossBasedControlConfig &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011182"></a>

## webrtc::LossBasedControlConfig::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bandwidth_estimation.h, строка 28 · prototype

```
LossBasedControlConfig & webrtc::LossBasedControlConfig::operator =(const LossBasedControlConfig &)
```

Явное объявление · строки 28–28

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2011183"></a>

## webrtc::LossBasedControlConfig::~LossBasedControlConfig

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bandwidth_estimation.h, строка 29 · prototype

```
webrtc::LossBasedControlConfig::~LossBasedControlConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011184"></a>

## webrtc::LossBasedBandwidthEstimation::LossBasedBandwidthEstimation

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bandwidth_estimation.h, строка 54 · prototype

```
webrtc::LossBasedBandwidthEstimation::LossBasedBandwidthEstimation(const FieldTrialsView * key_value_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011185"></a>

## webrtc::LossBasedBandwidthEstimation::Update

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bandwidth_estimation.h, строка 57 · prototype

```
DataRate webrtc::LossBasedBandwidthEstimation::Update(Timestamp at_time,DataRate min_bitrate,DataRate wanted_bitrate,TimeDelta last_round_trip_time)
```

Комментарий исходника

```
Returns the new estimate.
```

<a id="sym-2011186"></a>

## webrtc::LossBasedBandwidthEstimation::UpdateAcknowledgedBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bandwidth_estimation.h, строка 61 · prototype

```
void webrtc::LossBasedBandwidthEstimation::UpdateAcknowledgedBitrate(DataRate acknowledged_bitrate,Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011187"></a>

## webrtc::LossBasedBandwidthEstimation::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bandwidth_estimation.h, строка 63 · prototype

```
void webrtc::LossBasedBandwidthEstimation::Initialize(DataRate bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011188"></a>

## webrtc::LossBasedBandwidthEstimation::Enabled

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bandwidth_estimation.h, строка 64 · function

```
bool webrtc::LossBasedBandwidthEstimation::Enabled() const
```

AST · строки 64–64

```
64 Возвращает config_.enabled
```

<a id="sym-2011189"></a>

## webrtc::LossBasedBandwidthEstimation::InUse

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bandwidth_estimation.h, строка 67 · function

```
bool webrtc::LossBasedBandwidthEstimation::InUse() const
```

AST · строки 67–69

```
68 Возвращает Enabled() && last_loss_packet_report_.IsFinite()
```

<a id="sym-2011190"></a>

## webrtc::LossBasedBandwidthEstimation::UpdateLossStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bandwidth_estimation.h, строка 70 · prototype

```
void webrtc::LossBasedBandwidthEstimation::UpdateLossStatistics(const std::vector<PacketResult> & packet_results,Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011191"></a>

## webrtc::LossBasedBandwidthEstimation::GetEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bandwidth_estimation.h, строка 72 · function

```
DataRate webrtc::LossBasedBandwidthEstimation::GetEstimate() const
```

AST · строки 72–72

```
72 Возвращает loss_based_bitrate_
```

<a id="sym-2011192"></a>

## webrtc::LossBasedBandwidthEstimation::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bandwidth_estimation.h, строка 76 · prototype

```
void webrtc::LossBasedBandwidthEstimation::Reset(DataRate bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011193"></a>

## webrtc::LossBasedBandwidthEstimation::loss_increase_threshold

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bandwidth_estimation.h, строка 77 · prototype

```
double webrtc::LossBasedBandwidthEstimation::loss_increase_threshold() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011194"></a>

## webrtc::LossBasedBandwidthEstimation::loss_decrease_threshold

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bandwidth_estimation.h, строка 78 · prototype

```
double webrtc::LossBasedBandwidthEstimation::loss_decrease_threshold() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011195"></a>

## webrtc::LossBasedBandwidthEstimation::loss_reset_threshold

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bandwidth_estimation.h, строка 79 · prototype

```
double webrtc::LossBasedBandwidthEstimation::loss_reset_threshold() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011196"></a>

## webrtc::LossBasedBandwidthEstimation::decreased_bitrate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bandwidth_estimation.h, строка 81 · prototype

```
DataRate webrtc::LossBasedBandwidthEstimation::decreased_bitrate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011197"></a>

## webrtc::LossBasedBweV2::Result::~Result

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 41 · prototype

```
webrtc::LossBasedBweV2::Result::~Result()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2011198"></a>

## webrtc::LossBasedBweV2::LossBasedBweV2

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 47 · prototype

```
webrtc::LossBasedBweV2::LossBasedBweV2(const FieldTrialsView * key_value_config)
```

Комментарий исходника

```
Creates a disabled `LossBasedBweV2` if the
`key_value_config` is not valid.
```

<a id="sym-2011199"></a>

## webrtc::LossBasedBweV2::LossBasedBweV2

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 49 · prototype

```
webrtc::LossBasedBweV2::LossBasedBweV2(const LossBasedBweV2 &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011200"></a>

## webrtc::LossBasedBweV2::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 50 · prototype

```
LossBasedBweV2 & webrtc::LossBasedBweV2::operator =(const LossBasedBweV2 &)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011201"></a>

## webrtc::LossBasedBweV2::~LossBasedBweV2

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 52 · prototype

```
webrtc::LossBasedBweV2::~LossBasedBweV2()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2011202"></a>

## webrtc::LossBasedBweV2::IsEnabled

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 54 · prototype

```
bool webrtc::LossBasedBweV2::IsEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011203"></a>

## webrtc::LossBasedBweV2::IsReady

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 57 · prototype

```
bool webrtc::LossBasedBweV2::IsReady() const
```

Комментарий исходника

```
Returns true iff a BWE can be calculated, i.e., the estimator has been
initialized with a BWE and then has received enough `PacketResult`s.
```

<a id="sym-2011204"></a>

## webrtc::LossBasedBweV2::GetLossBasedResult

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 60 · prototype

```
Result webrtc::LossBasedBweV2::GetLossBasedResult() const
```

Комментарий исходника

```
Returns `DataRate::PlusInfinity` if no BWE can be calculated.
```

<a id="sym-2011205"></a>

## webrtc::LossBasedBweV2::SetAcknowledgedBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 62 · prototype

```
void webrtc::LossBasedBweV2::SetAcknowledgedBitrate(DataRate acknowledged_bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011206"></a>

## webrtc::LossBasedBweV2::SetBandwidthEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 63 · prototype

```
void webrtc::LossBasedBweV2::SetBandwidthEstimate(DataRate bandwidth_estimate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011207"></a>

## webrtc::LossBasedBweV2::SetMinMaxBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 64 · prototype

```
void webrtc::LossBasedBweV2::SetMinMaxBitrate(DataRate min_bitrate,DataRate max_bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011208"></a>

## webrtc::LossBasedBweV2::UpdateBandwidthEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 65 · prototype

```
void webrtc::LossBasedBweV2::UpdateBandwidthEstimate(rtc::ArrayView<const PacketResult> packet_results,DataRate delay_based_estimate,BandwidthUsage delay_detector_state,absl::optional<DataRate> probe_bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011209"></a>

## webrtc::LossBasedBweV2::Observation::IsInitialized

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 121 · function

```
bool webrtc::LossBasedBweV2::Observation::IsInitialized() const
```

Результат определяет оператор != для левого операнда id и правого операнда -1.

AST · строки 121–121

```
121 Возвращает id != -1
```

<a id="sym-2011210"></a>

## webrtc::LossBasedBweV2::CreateConfig

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 136 · prototype

```
absl::optional<Config> webrtc::LossBasedBweV2::CreateConfig(const FieldTrialsView * key_value_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011211"></a>

## webrtc::LossBasedBweV2::IsConfigValid

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 138 · prototype

```
bool webrtc::LossBasedBweV2::IsConfigValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011212"></a>

## webrtc::LossBasedBweV2::GetAverageReportedLossRatio

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 141 · prototype

```
double webrtc::LossBasedBweV2::GetAverageReportedLossRatio() const
```

Комментарий исходника

```
Returns `0.0` if not enough loss statistics have been received.
```

<a id="sym-2011213"></a>

## webrtc::LossBasedBweV2::GetCandidates

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 142 · prototype

```
std::vector<ChannelParameters> webrtc::LossBasedBweV2::GetCandidates() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011214"></a>

## webrtc::LossBasedBweV2::GetCandidateBandwidthUpperBound

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 143 · prototype

```
DataRate webrtc::LossBasedBweV2::GetCandidateBandwidthUpperBound() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011215"></a>

## webrtc::LossBasedBweV2::GetDerivatives

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 144 · prototype

```
Derivatives webrtc::LossBasedBweV2::GetDerivatives(const ChannelParameters & channel_parameters) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011216"></a>

## webrtc::LossBasedBweV2::GetFeasibleInherentLoss

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 145 · prototype

```
double webrtc::LossBasedBweV2::GetFeasibleInherentLoss(const ChannelParameters & channel_parameters) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011217"></a>

## webrtc::LossBasedBweV2::GetInherentLossUpperBound

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 147 · prototype

```
double webrtc::LossBasedBweV2::GetInherentLossUpperBound(DataRate bandwidth) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011218"></a>

## webrtc::LossBasedBweV2::AdjustBiasFactor

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 148 · prototype

```
double webrtc::LossBasedBweV2::AdjustBiasFactor(double loss_rate,double bias_factor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011219"></a>

## webrtc::LossBasedBweV2::GetHighBandwidthBias

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 149 · prototype

```
double webrtc::LossBasedBweV2::GetHighBandwidthBias(DataRate bandwidth) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011220"></a>

## webrtc::LossBasedBweV2::GetObjective

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 150 · prototype

```
double webrtc::LossBasedBweV2::GetObjective(const ChannelParameters & channel_parameters) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011221"></a>

## webrtc::LossBasedBweV2::GetSendingRate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 151 · prototype

```
DataRate webrtc::LossBasedBweV2::GetSendingRate(DataRate instantaneous_sending_rate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011222"></a>

## webrtc::LossBasedBweV2::GetInstantUpperBound

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 152 · prototype

```
DataRate webrtc::LossBasedBweV2::GetInstantUpperBound() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011223"></a>

## webrtc::LossBasedBweV2::CalculateInstantUpperBound

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 153 · prototype

```
void webrtc::LossBasedBweV2::CalculateInstantUpperBound()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011224"></a>

## webrtc::LossBasedBweV2::CalculateTemporalWeights

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 155 · prototype

```
void webrtc::LossBasedBweV2::CalculateTemporalWeights()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011225"></a>

## webrtc::LossBasedBweV2::NewtonsMethodUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 156 · prototype

```
void webrtc::LossBasedBweV2::NewtonsMethodUpdate(ChannelParameters & channel_parameters) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011226"></a>

## webrtc::LossBasedBweV2::TrendlineEsimateAllowBitrateIncrease

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 160 · prototype

```
bool webrtc::LossBasedBweV2::TrendlineEsimateAllowBitrateIncrease() const
```

Комментарий исходника

```
Returns false if there exists a kBwOverusing or kBwUnderusing in the
window.
```

<a id="sym-2011227"></a>

## webrtc::LossBasedBweV2::TrendlineEsimateAllowEmergencyBackoff

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 163 · prototype

```
bool webrtc::LossBasedBweV2::TrendlineEsimateAllowEmergencyBackoff() const
```

Комментарий исходника

```
Returns true if there exists an overusing state in the window.
```

<a id="sym-2011228"></a>

## webrtc::LossBasedBweV2::PushBackObservation

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 166 · prototype

```
bool webrtc::LossBasedBweV2::PushBackObservation(rtc::ArrayView<const PacketResult> packet_results,BandwidthUsage delay_detector_state)
```

Комментарий исходника

```
Returns false if no observation was created.
```

<a id="sym-2011229"></a>

## webrtc::LossBasedBweV2::UpdateTrendlineEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 168 · prototype

```
void webrtc::LossBasedBweV2::UpdateTrendlineEstimator(const std::vector<PacketResult> & packet_feedbacks,Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011230"></a>

## webrtc::LossBasedBweV2::UpdateDelayDetector

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 171 · prototype

```
void webrtc::LossBasedBweV2::UpdateDelayDetector(BandwidthUsage delay_detector_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011231"></a>

## webrtc::LossBasedBweV2::IsEstimateIncreasingWhenLossLimited

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 172 · prototype

```
bool webrtc::LossBasedBweV2::IsEstimateIncreasingWhenLossLimited(const ChannelParameters & best_candidate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011232"></a>

## webrtc::LossBasedBweV2::IsBandwidthLimitedDueToLoss

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 174 · prototype

```
bool webrtc::LossBasedBweV2::IsBandwidthLimitedDueToLoss() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011233"></a>

## webrtc::LossBasedBweV2::SetProbeBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/loss_based_bwe_v2.h, строка 175 · prototype

```
void webrtc::LossBasedBweV2::SetProbeBitrate(absl::optional<DataRate> probe_bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011234"></a>

## webrtc::ProbeBitrateEstimator::ProbeBitrateEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_bitrate_estimator.h, строка 26 · prototype

```
webrtc::ProbeBitrateEstimator::ProbeBitrateEstimator(RtcEventLog * event_log)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011235"></a>

## webrtc::ProbeBitrateEstimator::~ProbeBitrateEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_bitrate_estimator.h, строка 27 · prototype

```
webrtc::ProbeBitrateEstimator::~ProbeBitrateEstimator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011236"></a>

## webrtc::ProbeBitrateEstimator::HandleProbeAndEstimateBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_bitrate_estimator.h, строка 31 · prototype

```
absl::optional<DataRate> webrtc::ProbeBitrateEstimator::HandleProbeAndEstimateBitrate(const PacketResult & packet_feedback)
```

Комментарий исходника

```
Should be called for every probe packet we receive feedback about.
Returns the estimated bitrate if the probe completes a valid cluster.
```

<a id="sym-2011237"></a>

## webrtc::ProbeBitrateEstimator::FetchAndResetLastEstimatedBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_bitrate_estimator.h, строка 34 · prototype

```
absl::optional<DataRate> webrtc::ProbeBitrateEstimator::FetchAndResetLastEstimatedBitrate()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011238"></a>

## webrtc::ProbeBitrateEstimator::EraseOldClusters

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_bitrate_estimator.h, строка 49 · prototype

```
void webrtc::ProbeBitrateEstimator::EraseOldClusters(Timestamp timestamp)
```

Комментарий исходника

```
Erases old cluster data that was seen before `timestamp`.
```

<a id="sym-2011239"></a>

## webrtc::ProbeControllerConfig::ProbeControllerConfig

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_controller.h, строка 32 · prototype

```
webrtc::ProbeControllerConfig::ProbeControllerConfig(const FieldTrialsView * key_value_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011240"></a>

## webrtc::ProbeControllerConfig::ProbeControllerConfig

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_controller.h, строка 33 · prototype

```
webrtc::ProbeControllerConfig::ProbeControllerConfig(const ProbeControllerConfig &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011241"></a>

## webrtc::ProbeControllerConfig::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_controller.h, строка 34 · prototype

```
ProbeControllerConfig & webrtc::ProbeControllerConfig::operator =(const ProbeControllerConfig &)
```

Явное объявление · строки 34–34

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2011242"></a>

## webrtc::ProbeControllerConfig::~ProbeControllerConfig

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_controller.h, строка 35 · prototype

```
webrtc::ProbeControllerConfig::~ProbeControllerConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011243"></a>

## webrtc::ProbeController::ProbeController

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_controller.h, строка 88 · prototype

```
webrtc::ProbeController::ProbeController(const FieldTrialsView * key_value_config,RtcEventLog * event_log)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011244"></a>

## webrtc::ProbeController::~ProbeController

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_controller.h, строка 90 · prototype

```
webrtc::ProbeController::~ProbeController()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011245"></a>

## webrtc::ProbeController::ProbeController

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_controller.h, строка 92 · prototype

```
webrtc::ProbeController::ProbeController(const ProbeController &)
```

Явное объявление · строки 92–92

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011246"></a>

## webrtc::ProbeController::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_controller.h, строка 93 · prototype

```
ProbeController & webrtc::ProbeController::operator =(const ProbeController &)
```

Явное объявление · строки 93–93

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011247"></a>

## webrtc::ProbeController::SetBitrates

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_controller.h, строка 95 · prototype

```
ABSL_MUST_USE_RESULT std::vector<ProbeClusterConfig> webrtc::ProbeController::SetBitrates(DataRate min_bitrate,DataRate start_bitrate,DataRate max_bitrate,Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011248"></a>

## webrtc::ProbeController::OnMaxTotalAllocatedBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_controller.h, строка 104 · prototype

```
ABSL_MUST_USE_RESULT std::vector<ProbeClusterConfig> webrtc::ProbeController::OnMaxTotalAllocatedBitrate(DataRate max_total_allocated_bitrate,Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011249"></a>

## webrtc::ProbeController::OnNetworkAvailability

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_controller.h, строка 107 · prototype

```
ABSL_MUST_USE_RESULT std::vector<ProbeClusterConfig> webrtc::ProbeController::OnNetworkAvailability(NetworkAvailability msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011250"></a>

## webrtc::ProbeController::SetEstimatedBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_controller.h, строка 110 · prototype

```
ABSL_MUST_USE_RESULT std::vector<ProbeClusterConfig> webrtc::ProbeController::SetEstimatedBitrate(DataRate bitrate,bool bwe_limited_due_to_packet_loss,Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011251"></a>

## webrtc::ProbeController::EnablePeriodicAlrProbing

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_controller.h, строка 115 · prototype

```
void webrtc::ProbeController::EnablePeriodicAlrProbing(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011252"></a>

## webrtc::ProbeController::SetAlrStartTimeMs

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_controller.h, строка 117 · prototype

```
void webrtc::ProbeController::SetAlrStartTimeMs(absl::optional<int64_t> alr_start_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011253"></a>

## webrtc::ProbeController::SetAlrEndedTimeMs

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_controller.h, строка 118 · prototype

```
void webrtc::ProbeController::SetAlrEndedTimeMs(int64_t alr_end_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011254"></a>

## webrtc::ProbeController::RequestProbe

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_controller.h, строка 120 · prototype

```
ABSL_MUST_USE_RESULT std::vector<ProbeClusterConfig> webrtc::ProbeController::RequestProbe(Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011255"></a>

## webrtc::ProbeController::SetNetworkStateEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_controller.h, строка 123 · prototype

```
void webrtc::ProbeController::SetNetworkStateEstimate(webrtc::NetworkStateEstimate estimate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011256"></a>

## webrtc::ProbeController::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_controller.h, строка 127 · prototype

```
void webrtc::ProbeController::Reset(Timestamp at_time)
```

Комментарий исходника

```
Resets the ProbeController to a state equivalent to as if it was just
created EXCEPT for `enable_periodic_alr_probing_`.
```

<a id="sym-2011257"></a>

## webrtc::ProbeController::Process

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_controller.h, строка 129 · prototype

```
ABSL_MUST_USE_RESULT std::vector<ProbeClusterConfig> webrtc::ProbeController::Process(Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011258"></a>

## webrtc::ProbeController::InitiateExponentialProbing

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_controller.h, строка 143 · prototype

```
ABSL_MUST_USE_RESULT std::vector<ProbeClusterConfig> webrtc::ProbeController::InitiateExponentialProbing(Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011259"></a>

## webrtc::ProbeController::InitiateProbing

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_controller.h, строка 144 · prototype

```
ABSL_MUST_USE_RESULT std::vector<ProbeClusterConfig> webrtc::ProbeController::InitiateProbing(Timestamp now,std::vector<DataRate> bitrates_to_probe,bool probe_further)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011260"></a>

## webrtc::ProbeController::TimeForAlrProbe

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_controller.h, строка 148 · prototype

```
bool webrtc::ProbeController::TimeForAlrProbe(Timestamp at_time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011261"></a>

## webrtc::ProbeController::TimeForNetworkStateProbe

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/probe_controller.h, строка 149 · prototype

```
bool webrtc::ProbeController::TimeForNetworkStateProbe(Timestamp at_time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011262"></a>

## webrtc::RobustThroughputEstimator::RobustThroughputEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/robust_throughput_estimator.h, строка 27 · prototype

```
webrtc::RobustThroughputEstimator::RobustThroughputEstimator(const RobustThroughputEstimatorSettings & settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011263"></a>

## webrtc::RobustThroughputEstimator::IncomingPacketFeedbackVector

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/robust_throughput_estimator.h, строка 31 · prototype

```
void webrtc::RobustThroughputEstimator::IncomingPacketFeedbackVector(const std::vector<PacketResult> & packet_feedback_vector)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011264"></a>

## webrtc::RobustThroughputEstimator::bitrate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/robust_throughput_estimator.h, строка 34 · prototype

```
absl::optional<DataRate> webrtc::RobustThroughputEstimator::bitrate() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 36](symbols-2012.md#sym-2011265)

<a id="sym-2011265"></a>

## webrtc::RobustThroughputEstimator::PeekRate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/robust_throughput_estimator.h, строка 36 · function

```
absl::optional<DataRate> webrtc::RobustThroughputEstimator::PeekRate() const
```

Возвращает результат bitrate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает bitrate()
```

<a id="sym-2011266"></a>

## webrtc::RobustThroughputEstimator::SetAlr

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/robust_throughput_estimator.h, строка 37 · function

```
void webrtc::RobustThroughputEstimator::SetAlr(bool)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-2011267"></a>

## webrtc::RobustThroughputEstimator::SetAlrEndedTime

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/robust_throughput_estimator.h, строка 38 · function

```
void webrtc::RobustThroughputEstimator::SetAlrEndedTime(Timestamp)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-2011268"></a>

## webrtc::RobustThroughputEstimator::FirstPacketOutsideWindow

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/robust_throughput_estimator.h, строка 41 · prototype

```
bool webrtc::RobustThroughputEstimator::FirstPacketOutsideWindow()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011269"></a>

## webrtc::LinkCapacityTracker::LinkCapacityTracker

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 39 · prototype

```
webrtc::LinkCapacityTracker::LinkCapacityTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011270"></a>

## webrtc::LinkCapacityTracker::~LinkCapacityTracker

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 40 · prototype

```
webrtc::LinkCapacityTracker::~LinkCapacityTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011271"></a>

## webrtc::LinkCapacityTracker::UpdateDelayBasedEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 42 · prototype

```
void webrtc::LinkCapacityTracker::UpdateDelayBasedEstimate(Timestamp at_time,DataRate delay_based_bitrate)
```

Комментарий исходника

```
Call when a new delay-based estimate is available.
```

<a id="sym-2011272"></a>

## webrtc::LinkCapacityTracker::OnStartingRate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 44 · prototype

```
void webrtc::LinkCapacityTracker::OnStartingRate(DataRate start_rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011273"></a>

## webrtc::LinkCapacityTracker::OnRateUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 45 · prototype

```
void webrtc::LinkCapacityTracker::OnRateUpdate(absl::optional<DataRate> acknowledged,DataRate target,Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011274"></a>

## webrtc::LinkCapacityTracker::OnRttBackoff

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 48 · prototype

```
void webrtc::LinkCapacityTracker::OnRttBackoff(DataRate backoff_rate,Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011275"></a>

## webrtc::LinkCapacityTracker::estimate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 49 · prototype

```
DataRate webrtc::LinkCapacityTracker::estimate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011276"></a>

## webrtc::RttBasedBackoff::RttBasedBackoff

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 60 · prototype

```
webrtc::RttBasedBackoff::RttBasedBackoff(const FieldTrialsView * key_value_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011277"></a>

## webrtc::RttBasedBackoff::~RttBasedBackoff

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 61 · prototype

```
webrtc::RttBasedBackoff::~RttBasedBackoff()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011278"></a>

## webrtc::RttBasedBackoff::UpdatePropagationRtt

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 62 · prototype

```
void webrtc::RttBasedBackoff::UpdatePropagationRtt(Timestamp at_time,TimeDelta propagation_rtt)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011279"></a>

## webrtc::RttBasedBackoff::CorrectedRtt

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 63 · prototype

```
TimeDelta webrtc::RttBasedBackoff::CorrectedRtt(Timestamp at_time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011280"></a>

## webrtc::SendSideBandwidthEstimation::SendSideBandwidthEstimation

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 80 · prototype

```
webrtc::SendSideBandwidthEstimation::SendSideBandwidthEstimation()
```

Явное объявление · строки 80–80

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011281"></a>

## webrtc::SendSideBandwidthEstimation::SendSideBandwidthEstimation

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 81 · prototype

```
webrtc::SendSideBandwidthEstimation::SendSideBandwidthEstimation(const FieldTrialsView * key_value_config,RtcEventLog * event_log)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011282"></a>

## webrtc::SendSideBandwidthEstimation::~SendSideBandwidthEstimation

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 83 · prototype

```
webrtc::SendSideBandwidthEstimation::~SendSideBandwidthEstimation()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011283"></a>

## webrtc::SendSideBandwidthEstimation::OnRouteChange

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 85 · prototype

```
void webrtc::SendSideBandwidthEstimation::OnRouteChange()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011284"></a>

## webrtc::SendSideBandwidthEstimation::target_rate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 87 · prototype

```
DataRate webrtc::SendSideBandwidthEstimation::target_rate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011285"></a>

## webrtc::SendSideBandwidthEstimation::loss_based_state

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 88 · prototype

```
LossBasedState webrtc::SendSideBandwidthEstimation::loss_based_state() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011286"></a>

## webrtc::SendSideBandwidthEstimation::fraction_loss

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 89 · function

```
uint8_t webrtc::SendSideBandwidthEstimation::fraction_loss() const
```

AST · строки 89–89

```
89 Возвращает last_fraction_loss_
```

<a id="sym-2011287"></a>

## webrtc::SendSideBandwidthEstimation::round_trip_time

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 90 · function

```
TimeDelta webrtc::SendSideBandwidthEstimation::round_trip_time() const
```

AST · строки 90–90

```
90 Возвращает last_round_trip_time_
```

<a id="sym-2011288"></a>

## webrtc::SendSideBandwidthEstimation::GetEstimatedLinkCapacity

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 92 · prototype

```
DataRate webrtc::SendSideBandwidthEstimation::GetEstimatedLinkCapacity() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011289"></a>

## webrtc::SendSideBandwidthEstimation::UpdateEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 94 · prototype

```
void webrtc::SendSideBandwidthEstimation::UpdateEstimate(Timestamp at_time)
```

Комментарий исходника

```
Call periodically to update estimate.
```

<a id="sym-2011290"></a>

## webrtc::SendSideBandwidthEstimation::OnSentPacket

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 95 · prototype

```
void webrtc::SendSideBandwidthEstimation::OnSentPacket(const SentPacket & sent_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011291"></a>

## webrtc::SendSideBandwidthEstimation::UpdatePropagationRtt

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 96 · prototype

```
void webrtc::SendSideBandwidthEstimation::UpdatePropagationRtt(Timestamp at_time,TimeDelta propagation_rtt)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011292"></a>

## webrtc::SendSideBandwidthEstimation::UpdateReceiverEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 99 · prototype

```
void webrtc::SendSideBandwidthEstimation::UpdateReceiverEstimate(Timestamp at_time,DataRate bandwidth)
```

Комментарий исходника

```
Call when we receive a RTCP message with TMMBR or REMB.
```

<a id="sym-2011293"></a>

## webrtc::SendSideBandwidthEstimation::UpdateDelayBasedEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 102 · prototype

```
void webrtc::SendSideBandwidthEstimation::UpdateDelayBasedEstimate(Timestamp at_time,DataRate bitrate)
```

Комментарий исходника

```
Call when a new delay-based estimate is available.
```

<a id="sym-2011294"></a>

## webrtc::SendSideBandwidthEstimation::UpdatePacketsLost

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 105 · prototype

```
void webrtc::SendSideBandwidthEstimation::UpdatePacketsLost(int64_t packets_lost,int64_t number_of_packets,Timestamp at_time)
```

Комментарий исходника

```
Call when we receive a RTCP message with a ReceiveBlock.
```

<a id="sym-2011295"></a>

## webrtc::SendSideBandwidthEstimation::UpdateRtt

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 110 · prototype

```
void webrtc::SendSideBandwidthEstimation::UpdateRtt(TimeDelta rtt,Timestamp at_time)
```

Комментарий исходника

```
Call when we receive a RTCP message with a ReceiveBlock.
```

<a id="sym-2011296"></a>

## webrtc::SendSideBandwidthEstimation::SetBitrates

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 112 · prototype

```
void webrtc::SendSideBandwidthEstimation::SetBitrates(absl::optional<DataRate> send_bitrate,DataRate min_bitrate,DataRate max_bitrate,Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011297"></a>

## webrtc::SendSideBandwidthEstimation::SetSendBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 116 · prototype

```
void webrtc::SendSideBandwidthEstimation::SetSendBitrate(DataRate bitrate,Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011298"></a>

## webrtc::SendSideBandwidthEstimation::SetMinMaxBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 117 · prototype

```
void webrtc::SendSideBandwidthEstimation::SetMinMaxBitrate(DataRate min_bitrate,DataRate max_bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011299"></a>

## webrtc::SendSideBandwidthEstimation::GetMinBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 118 · prototype

```
int webrtc::SendSideBandwidthEstimation::GetMinBitrate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011300"></a>

## webrtc::SendSideBandwidthEstimation::SetAcknowledgedRate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 119 · prototype

```
void webrtc::SendSideBandwidthEstimation::SetAcknowledgedRate(absl::optional<DataRate> acknowledged_rate,Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011301"></a>

## webrtc::SendSideBandwidthEstimation::UpdateLossBasedEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 121 · prototype

```
void webrtc::SendSideBandwidthEstimation::UpdateLossBasedEstimator(const TransportPacketsFeedback & report,BandwidthUsage delay_detector_state,absl::optional<DataRate> probe_bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011302"></a>

## webrtc::SendSideBandwidthEstimation::IsInStartPhase

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 130 · prototype

```
bool webrtc::SendSideBandwidthEstimation::IsInStartPhase(Timestamp at_time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011303"></a>

## webrtc::SendSideBandwidthEstimation::UpdateUmaStatsPacketsLost

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 132 · prototype

```
void webrtc::SendSideBandwidthEstimation::UpdateUmaStatsPacketsLost(Timestamp at_time,int packets_lost)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011304"></a>

## webrtc::SendSideBandwidthEstimation::UpdateMinHistory

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 137 · prototype

```
void webrtc::SendSideBandwidthEstimation::UpdateMinHistory(Timestamp at_time)
```

Комментарий исходника

```
Updates history of min bitrates.
After this method returns min_bitrate_history_.front().second contains the
min bitrate used during last kBweIncreaseIntervalMs.
```

<a id="sym-2011305"></a>

## webrtc::SendSideBandwidthEstimation::GetUpperLimit

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 141 · prototype

```
DataRate webrtc::SendSideBandwidthEstimation::GetUpperLimit() const
```

Комментарий исходника

```
Gets the upper limit for the target bitrate. This is the minimum of the
delay based limit, the receiver limit and the loss based controller limit.
```

<a id="sym-2011306"></a>

## webrtc::SendSideBandwidthEstimation::MaybeLogLowBitrateWarning

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 144 · prototype

```
void webrtc::SendSideBandwidthEstimation::MaybeLogLowBitrateWarning(DataRate bitrate,Timestamp at_time)
```

Комментарий исходника

```
Prints a warning if `bitrate` if sufficiently long time has past since last
warning.
```

<a id="sym-2011307"></a>

## webrtc::SendSideBandwidthEstimation::MaybeLogLossBasedEvent

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 147 · prototype

```
void webrtc::SendSideBandwidthEstimation::MaybeLogLossBasedEvent(Timestamp at_time)
```

Комментарий исходника

```
Stores an update to the event log if the loss rate has changed, the target
has changed, or sufficient time has passed since last stored event.
```

<a id="sym-2011308"></a>

## webrtc::SendSideBandwidthEstimation::UpdateTargetBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 151 · prototype

```
void webrtc::SendSideBandwidthEstimation::UpdateTargetBitrate(DataRate bitrate,Timestamp at_time)
```

Комментарий исходника

```
Cap `bitrate` to [min_bitrate_configured_, max_bitrate_configured_] and
set `current_bitrate_` to the capped value and updates the event log.
```

<a id="sym-2011309"></a>

## webrtc::SendSideBandwidthEstimation::ApplyTargetLimits

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 155 · prototype

```
void webrtc::SendSideBandwidthEstimation::ApplyTargetLimits(Timestamp at_time)
```

Комментарий исходника

```
Applies lower and upper bounds to the current target rate.
TODO(srte): This seems to be called even when limits haven't changed, that
should be cleaned up.
```

<a id="sym-2011310"></a>

## webrtc::SendSideBandwidthEstimation::LossBasedBandwidthEstimatorV1Enabled

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 157 · prototype

```
bool webrtc::SendSideBandwidthEstimation::LossBasedBandwidthEstimatorV1Enabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011311"></a>

## webrtc::SendSideBandwidthEstimation::LossBasedBandwidthEstimatorV2Enabled

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 158 · prototype

```
bool webrtc::SendSideBandwidthEstimation::LossBasedBandwidthEstimatorV2Enabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011312"></a>

## webrtc::SendSideBandwidthEstimation::LossBasedBandwidthEstimatorV1ReadyForUse

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 160 · prototype

```
bool webrtc::SendSideBandwidthEstimation::LossBasedBandwidthEstimatorV1ReadyForUse() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011313"></a>

## webrtc::SendSideBandwidthEstimation::LossBasedBandwidthEstimatorV2ReadyForUse

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/send_side_bandwidth_estimation.h, строка 161 · prototype

```
bool webrtc::SendSideBandwidthEstimation::LossBasedBandwidthEstimatorV2ReadyForUse() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011314"></a>

## webrtc::FieldLogger::~FieldLogger

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/test/goog_cc_printer.h, строка 29 · prototype

```
webrtc::FieldLogger::~FieldLogger()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2011315"></a>

## webrtc::FieldLogger::name

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/test/goog_cc_printer.h, строка 30 · prototype

```
const std::string & webrtc::FieldLogger::name() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011316"></a>

## webrtc::FieldLogger::WriteValue

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/test/goog_cc_printer.h, строка 31 · prototype

```
void webrtc::FieldLogger::WriteValue(RtcEventLogOutput * out)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011317"></a>

## webrtc::GoogCcStatePrinter::GoogCcStatePrinter

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/test/goog_cc_printer.h, строка 36 · prototype

```
webrtc::GoogCcStatePrinter::GoogCcStatePrinter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011318"></a>

## webrtc::GoogCcStatePrinter::GoogCcStatePrinter

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/test/goog_cc_printer.h, строка 37 · prototype

```
webrtc::GoogCcStatePrinter::GoogCcStatePrinter(const GoogCcStatePrinter &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011319"></a>

## webrtc::GoogCcStatePrinter::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/test/goog_cc_printer.h, строка 38 · prototype

```
GoogCcStatePrinter & webrtc::GoogCcStatePrinter::operator =(const GoogCcStatePrinter &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011320"></a>

## webrtc::GoogCcStatePrinter::~GoogCcStatePrinter

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/test/goog_cc_printer.h, строка 39 · prototype

```
webrtc::GoogCcStatePrinter::~GoogCcStatePrinter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011321"></a>

## webrtc::GoogCcStatePrinter::PrintHeaders

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/test/goog_cc_printer.h, строка 41 · prototype

```
void webrtc::GoogCcStatePrinter::PrintHeaders(RtcEventLogOutput * log)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011322"></a>

## webrtc::GoogCcStatePrinter::PrintState

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/test/goog_cc_printer.h, строка 42 · prototype

```
void webrtc::GoogCcStatePrinter::PrintState(RtcEventLogOutput * log,GoogCcNetworkController * controller,Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011323"></a>

## webrtc::GoogCcStatePrinter::CreateLoggers

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/test/goog_cc_printer.h, строка 47 · prototype

```
std::deque<FieldLogger * > webrtc::GoogCcStatePrinter::CreateLoggers()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011324"></a>

## webrtc::GoogCcDebugFactory::GoogCcDebugFactory

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/test/goog_cc_printer.h, строка 59 · prototype

```
webrtc::GoogCcDebugFactory::GoogCcDebugFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011325"></a>

## webrtc::GoogCcDebugFactory::GoogCcDebugFactory

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/test/goog_cc_printer.h, строка 60 · prototype

```
webrtc::GoogCcDebugFactory::GoogCcDebugFactory(GoogCcFactoryConfig config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011326"></a>

## webrtc::GoogCcDebugFactory::Create

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/test/goog_cc_printer.h, строка 61 · prototype

```
std::unique_ptr<NetworkControllerInterface> webrtc::GoogCcDebugFactory::Create(NetworkControllerConfig config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011327"></a>

## webrtc::GoogCcDebugFactory::PrintState

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/test/goog_cc_printer.h, строка 64 · prototype

```
void webrtc::GoogCcDebugFactory::PrintState(Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011328"></a>

## webrtc::GoogCcDebugFactory::AttachWriter

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/test/goog_cc_printer.h, строка 66 · prototype

```
void webrtc::GoogCcDebugFactory::AttachWriter(std::unique_ptr<RtcEventLogOutput> log_writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011329"></a>

## webrtc::TrendlineEstimatorSettings::TrendlineEstimatorSettings

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/trendline_estimator.h, строка 31 · prototype

```
webrtc::TrendlineEstimatorSettings::TrendlineEstimatorSettings()
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011330"></a>

## webrtc::TrendlineEstimatorSettings::TrendlineEstimatorSettings

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/trendline_estimator.h, строка 32 · prototype

```
webrtc::TrendlineEstimatorSettings::TrendlineEstimatorSettings(const FieldTrialsView * key_value_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011331"></a>

## webrtc::TrendlineEstimatorSettings::Parser

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/trendline_estimator.h, строка 48 · prototype

```
std::unique_ptr<StructParametersParser> webrtc::TrendlineEstimatorSettings::Parser()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011332"></a>

## webrtc::TrendlineEstimator::TrendlineEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/trendline_estimator.h, строка 53 · prototype

```
webrtc::TrendlineEstimator::TrendlineEstimator(const FieldTrialsView * key_value_config,NetworkStatePredictor * network_state_predictor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011333"></a>

## webrtc::TrendlineEstimator::TrendlineEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/trendline_estimator.h, строка 58 · prototype

```
webrtc::TrendlineEstimator::TrendlineEstimator(const TrendlineEstimator &)
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011334"></a>

## webrtc::TrendlineEstimator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/trendline_estimator.h, строка 59 · prototype

```
TrendlineEstimator & webrtc::TrendlineEstimator::operator =(const TrendlineEstimator &)
```

Явное объявление · строки 59–59

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011335"></a>

## webrtc::TrendlineEstimator::Update

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/trendline_estimator.h, строка 63 · prototype

```
void webrtc::TrendlineEstimator::Update(double recv_delta_ms,double send_delta_ms,int64_t send_time_ms,int64_t arrival_time_ms,size_t packet_size,bool calculated_deltas)
```

Комментарий исходника

```
Update the estimator with a new sample. The deltas should represent deltas
between timestamp groups as defined by the InterArrival class.
```

<a id="sym-2011336"></a>

## webrtc::TrendlineEstimator::UpdateTrendline

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/trendline_estimator.h, строка 70 · prototype

```
void webrtc::TrendlineEstimator::UpdateTrendline(double recv_delta_ms,double send_delta_ms,int64_t send_time_ms,int64_t arrival_time_ms,size_t packet_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011337"></a>

## webrtc::TrendlineEstimator::State

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/trendline_estimator.h, строка 76 · prototype

```
BandwidthUsage webrtc::TrendlineEstimator::State() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011338"></a>

## webrtc::TrendlineEstimator::PacketTiming::PacketTiming

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/trendline_estimator.h, строка 79 · function

```
webrtc::TrendlineEstimator::PacketTiming::PacketTiming(double arrival_time_ms,double smoothed_delay_ms,double raw_delay_ms)
```

AST · строки 79–84

```
82 Инициализирует — : arrival_time_ms(arrival_time_ms), smoothed_delay_ms(smoothed_delay_ms), raw_delay_ms(raw_delay_ms)
84 Пустое тело функции.
```

<a id="sym-2011339"></a>

## webrtc::TrendlineEstimator::Detect

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/trendline_estimator.h, строка 92 · prototype

```
void webrtc::TrendlineEstimator::Detect(double trend,double ts_delta,int64_t now_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011340"></a>

## webrtc::TrendlineEstimator::UpdateThreshold

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/goog_cc/trendline_estimator.h, строка 94 · prototype

```
void webrtc::TrendlineEstimator::UpdateThreshold(double modified_offset,int64_t now_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011341"></a>

## webrtc::ReceiveSideCongestionController::ReceiveSideCongestionController

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/include/receive_side_congestion_controller.h, строка 37 · prototype

```
webrtc::ReceiveSideCongestionController::ReceiveSideCongestionController(Clock * clock,RemoteEstimatorProxy::TransportFeedbackSender feedback_sender,RembThrottler::RembSender remb_sender,NetworkStateEstimator * network_state_estimator)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011342"></a>

## webrtc::ReceiveSideCongestionController::~ReceiveSideCongestionController

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/include/receive_side_congestion_controller.h, строка 43 · function

```
webrtc::ReceiveSideCongestionController::~ReceiveSideCongestionController()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-2011343"></a>

## webrtc::ReceiveSideCongestionController::OnReceivedPacket

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/include/receive_side_congestion_controller.h, строка 45 · prototype

```
void webrtc::ReceiveSideCongestionController::OnReceivedPacket(int64_t arrival_time_ms,size_t payload_size,const RTPHeader & header)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011344"></a>

## webrtc::ReceiveSideCongestionController::SetSendPeriodicFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/include/receive_side_congestion_controller.h, строка 49 · prototype

```
void webrtc::ReceiveSideCongestionController::SetSendPeriodicFeedback(bool send_periodic_feedback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011345"></a>

## webrtc::ReceiveSideCongestionController::OnRttUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/include/receive_side_congestion_controller.h, строка 52 · prototype

```
void webrtc::ReceiveSideCongestionController::OnRttUpdate(int64_t avg_rtt_ms,int64_t max_rtt_ms)
```

Комментарий исходника

```
Implements CallStatsObserver.
```

<a id="sym-2011346"></a>

## webrtc::ReceiveSideCongestionController::OnBitrateChanged

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/include/receive_side_congestion_controller.h, строка 55 · prototype

```
void webrtc::ReceiveSideCongestionController::OnBitrateChanged(int bitrate_bps)
```

Комментарий исходника

```
This is send bitrate, used to control the rate of feedback messages.
```

<a id="sym-2011347"></a>

## webrtc::ReceiveSideCongestionController::SetMaxDesiredReceiveBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/include/receive_side_congestion_controller.h, строка 59 · prototype

```
void webrtc::ReceiveSideCongestionController::SetMaxDesiredReceiveBitrate(DataRate bitrate)
```

Комментарий исходника

```
Ensures the remote party is notified of the receive bitrate no larger than
`bitrate` using RTCP REMB.
```

<a id="sym-2011348"></a>

## webrtc::ReceiveSideCongestionController::SetTransportOverhead

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/include/receive_side_congestion_controller.h, строка 61 · prototype

```
void webrtc::ReceiveSideCongestionController::SetTransportOverhead(DataSize overhead_per_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011349"></a>

## webrtc::ReceiveSideCongestionController::LatestReceiveSideEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/include/receive_side_congestion_controller.h, строка 65 · prototype

```
DataRate webrtc::ReceiveSideCongestionController::LatestReceiveSideEstimate() const
```

Комментарий исходника

```
Returns latest receive side bandwidth estimation.
Returns zero if receive side bandwidth estimation is unavailable.
```

<a id="sym-2011350"></a>

## webrtc::ReceiveSideCongestionController::RemoveStream

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/include/receive_side_congestion_controller.h, строка 69 · prototype

```
void webrtc::ReceiveSideCongestionController::RemoveStream(uint32_t ssrc)
```

Комментарий исходника

```
Removes stream from receive side bandwidth estimation.
Noop if receive side bwe is not used or stream doesn't participate in it.
```

<a id="sym-2011351"></a>

## webrtc::ReceiveSideCongestionController::MaybeProcess

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/include/receive_side_congestion_controller.h, строка 73 · prototype

```
TimeDelta webrtc::ReceiveSideCongestionController::MaybeProcess()
```

Комментарий исходника

```
Runs periodic tasks if it is time to run them, returns time until next
call to `MaybeProcess` should be non idle.
```

<a id="sym-2011352"></a>

## webrtc::ReceiveSideCongestionController::PickEstimatorFromHeader

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/include/receive_side_congestion_controller.h, строка 76 · prototype

```
void webrtc::ReceiveSideCongestionController::PickEstimatorFromHeader(const RTPHeader & header)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011353"></a>

## webrtc::ReceiveSideCongestionController::PickEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/include/receive_side_congestion_controller.h, строка 78 · prototype

```
void webrtc::ReceiveSideCongestionController::PickEstimator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011354"></a>

## webrtc::ReceiveSideCongestionController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/include/receive_side_congestion_controller.h, строка 86 · prototype

```
std::unique_ptr<RemoteBitrateEstimator> rbe_ webrtc::ReceiveSideCongestionController::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2011355"></a>

## webrtc::ReceiveSideCongestionController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/include/receive_side_congestion_controller.h, строка 87 · prototype

```
bool using_absolute_send_time_ webrtc::ReceiveSideCongestionController::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2011356"></a>

## webrtc::ReceiveSideCongestionController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/include/receive_side_congestion_controller.h, строка 88 · prototype

```
uint32_t packets_since_absolute_send_time_ webrtc::ReceiveSideCongestionController::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2011357"></a>

## webrtc::pcc::PccBitrateController::PccBitrateController

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/bitrate_controller.h, строка 29 · prototype

```
webrtc::pcc::PccBitrateController::PccBitrateController(double initial_conversion_factor,double initial_dynamic_boundary,double dynamic_boundary_increment,double rtt_gradient_coefficient,double loss_coefficient,double throughput_coefficient,double throughput_power,double rtt_gradient_threshold,double delay_gradient_negative_bound)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011358"></a>

## webrtc::pcc::PccBitrateController::PccBitrateController

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/bitrate_controller.h, строка 39 · prototype

```
webrtc::pcc::PccBitrateController::PccBitrateController(double initial_conversion_factor,double initial_dynamic_boundary,double dynamic_boundary_increment,std::unique_ptr<PccUtilityFunctionInterface> utility_function)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011359"></a>

## webrtc::pcc::PccBitrateController::ComputeRateUpdateForSlowStartMode

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/bitrate_controller.h, строка 45 · prototype

```
absl::optional<DataRate> webrtc::pcc::PccBitrateController::ComputeRateUpdateForSlowStartMode(const PccMonitorInterval & monitor_interval)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011360"></a>

## webrtc::pcc::PccBitrateController::ComputeRateUpdateForOnlineLearningMode

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/bitrate_controller.h, строка 48 · prototype

```
DataRate webrtc::pcc::PccBitrateController::ComputeRateUpdateForOnlineLearningMode(const std::vector<PccMonitorInterval> & block,DataRate bandwidth_estimate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011361"></a>

## webrtc::pcc::PccBitrateController::~PccBitrateController

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/bitrate_controller.h, строка 52 · prototype

```
webrtc::pcc::PccBitrateController::~PccBitrateController()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011362"></a>

## webrtc::pcc::PccBitrateController::ApplyDynamicBoundary

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/bitrate_controller.h, строка 55 · prototype

```
double webrtc::pcc::PccBitrateController::ApplyDynamicBoundary(double rate_change,double bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011363"></a>

## webrtc::pcc::PccBitrateController::ComputeStepSize

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/bitrate_controller.h, строка 56 · prototype

```
double webrtc::pcc::PccBitrateController::ComputeStepSize(double utility_gradient)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011364"></a>

## webrtc::pcc::PccMonitorInterval::PccMonitorInterval

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/monitor_interval.h, строка 29 · prototype

```
webrtc::pcc::PccMonitorInterval::PccMonitorInterval(DataRate target_sending_rate,Timestamp start_time,TimeDelta duration)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011365"></a>

## webrtc::pcc::PccMonitorInterval::~PccMonitorInterval

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/monitor_interval.h, строка 32 · prototype

```
webrtc::pcc::PccMonitorInterval::~PccMonitorInterval()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011366"></a>

## webrtc::pcc::PccMonitorInterval::PccMonitorInterval

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/monitor_interval.h, строка 33 · prototype

```
webrtc::pcc::PccMonitorInterval::PccMonitorInterval(const PccMonitorInterval & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011367"></a>

## webrtc::pcc::PccMonitorInterval::OnPacketsFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/monitor_interval.h, строка 34 · prototype

```
void webrtc::pcc::PccMonitorInterval::OnPacketsFeedback(const std::vector<PacketResult> & packets_results)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011368"></a>

## webrtc::pcc::PccMonitorInterval::IsFeedbackCollectionDone

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/monitor_interval.h, строка 39 · prototype

```
bool webrtc::pcc::PccMonitorInterval::IsFeedbackCollectionDone() const
```

Комментарий исходника

```
Returns true if got complete information about packets.
Notice, this only happens when received feedback about the first packet
which were sent after the end of the monitor interval. If such event
doesn't occur, we don't mind anyway and stay in the same state.
```

<a id="sym-2011369"></a>

## webrtc::pcc::PccMonitorInterval::GetEndTime

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/monitor_interval.h, строка 40 · prototype

```
Timestamp webrtc::pcc::PccMonitorInterval::GetEndTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011370"></a>

## webrtc::pcc::PccMonitorInterval::GetLossRate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/monitor_interval.h, строка 42 · prototype

```
double webrtc::pcc::PccMonitorInterval::GetLossRate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011371"></a>

## webrtc::pcc::PccMonitorInterval::ComputeDelayGradient

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/monitor_interval.h, строка 45 · prototype

```
double webrtc::pcc::PccMonitorInterval::ComputeDelayGradient(double delay_gradient_threshold) const
```

Комментарий исходника

```
Estimates the gradient using linear regression on the 2-dimensional
dataset (sampled packets delay, time of sampling).
```

<a id="sym-2011372"></a>

## webrtc::pcc::PccMonitorInterval::GetTargetSendingRate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/monitor_interval.h, строка 46 · prototype

```
DataRate webrtc::pcc::PccMonitorInterval::GetTargetSendingRate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011373"></a>

## webrtc::pcc::PccMonitorInterval::GetTransmittedPacketsRate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/monitor_interval.h, строка 48 · prototype

```
DataRate webrtc::pcc::PccMonitorInterval::GetTransmittedPacketsRate() const
```

Комментарий исходника

```
How fast receiving side gets packets.
```

<a id="sym-2011374"></a>

## webrtc::PccNetworkControllerFactory::PccNetworkControllerFactory

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/pcc_factory.h, строка 23 · prototype

```
webrtc::PccNetworkControllerFactory::PccNetworkControllerFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011375"></a>

## webrtc::PccNetworkControllerFactory::Create

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/pcc_factory.h, строка 24 · prototype

```
std::unique_ptr<NetworkControllerInterface> webrtc::PccNetworkControllerFactory::Create(NetworkControllerConfig config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011376"></a>

## webrtc::PccNetworkControllerFactory::GetProcessInterval

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/pcc_factory.h, строка 26 · prototype

```
TimeDelta webrtc::PccNetworkControllerFactory::GetProcessInterval() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011377"></a>

## webrtc::pcc::PccNetworkController::PccNetworkController

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/pcc_network_controller.h, строка 63 · prototype

```
webrtc::pcc::PccNetworkController::PccNetworkController(NetworkControllerConfig config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011378"></a>

## webrtc::pcc::PccNetworkController::OnNetworkAvailability

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/pcc_network_controller.h, строка 67 · prototype

```
NetworkControlUpdate webrtc::pcc::PccNetworkController::OnNetworkAvailability(NetworkAvailability msg)
```

Комментарий исходника

```
NetworkControllerInterface
```

<a id="sym-2011379"></a>

## webrtc::pcc::PccNetworkController::OnNetworkRouteChange

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/pcc_network_controller.h, строка 68 · prototype

```
NetworkControlUpdate webrtc::pcc::PccNetworkController::OnNetworkRouteChange(NetworkRouteChange msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011380"></a>

## webrtc::pcc::PccNetworkController::OnProcessInterval

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/pcc_network_controller.h, строка 69 · prototype

```
NetworkControlUpdate webrtc::pcc::PccNetworkController::OnProcessInterval(ProcessInterval msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011381"></a>

## webrtc::pcc::PccNetworkController::OnSentPacket

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/pcc_network_controller.h, строка 70 · prototype

```
NetworkControlUpdate webrtc::pcc::PccNetworkController::OnSentPacket(SentPacket msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011382"></a>

## webrtc::pcc::PccNetworkController::OnTargetRateConstraints

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/pcc_network_controller.h, строка 71 · prototype

```
NetworkControlUpdate webrtc::pcc::PccNetworkController::OnTargetRateConstraints(TargetRateConstraints msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011383"></a>

## webrtc::pcc::PccNetworkController::OnTransportPacketsFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/pcc_network_controller.h, строка 73 · prototype

```
NetworkControlUpdate webrtc::pcc::PccNetworkController::OnTransportPacketsFeedback(TransportPacketsFeedback msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011384"></a>

## webrtc::pcc::PccNetworkController::OnStreamsConfig

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/pcc_network_controller.h, строка 77 · prototype

```
NetworkControlUpdate webrtc::pcc::PccNetworkController::OnStreamsConfig(StreamsConfig msg)
```

Комментарий исходника

```
Part of remote bitrate estimation api, not implemented for PCC
```

<a id="sym-2011385"></a>

## webrtc::pcc::PccNetworkController::OnRemoteBitrateReport

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/pcc_network_controller.h, строка 78 · prototype

```
NetworkControlUpdate webrtc::pcc::PccNetworkController::OnRemoteBitrateReport(RemoteBitrateReport msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011386"></a>

## webrtc::pcc::PccNetworkController::OnRoundTripTimeUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/pcc_network_controller.h, строка 79 · prototype

```
NetworkControlUpdate webrtc::pcc::PccNetworkController::OnRoundTripTimeUpdate(RoundTripTimeUpdate msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011387"></a>

## webrtc::pcc::PccNetworkController::OnTransportLossReport

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/pcc_network_controller.h, строка 80 · prototype

```
NetworkControlUpdate webrtc::pcc::PccNetworkController::OnTransportLossReport(TransportLossReport msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011388"></a>

## webrtc::pcc::PccNetworkController::OnReceivedPacket

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/pcc_network_controller.h, строка 81 · prototype

```
NetworkControlUpdate webrtc::pcc::PccNetworkController::OnReceivedPacket(ReceivedPacket msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011389"></a>

## webrtc::pcc::PccNetworkController::OnNetworkStateEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/pcc_network_controller.h, строка 82 · prototype

```
NetworkControlUpdate webrtc::pcc::PccNetworkController::OnNetworkStateEstimate(NetworkStateEstimate msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011390"></a>

## webrtc::pcc::PccNetworkController::UpdateSendingRateAndMode

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/pcc_network_controller.h, строка 86 · prototype

```
void webrtc::pcc::PccNetworkController::UpdateSendingRateAndMode()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011391"></a>

## webrtc::pcc::PccNetworkController::CreateRateUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/pcc_network_controller.h, строка 87 · prototype

```
NetworkControlUpdate webrtc::pcc::PccNetworkController::CreateRateUpdate(Timestamp at_time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011392"></a>

## webrtc::pcc::PccNetworkController::ComputeMonitorIntervalsDuration

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/pcc_network_controller.h, строка 88 · prototype

```
TimeDelta webrtc::pcc::PccNetworkController::ComputeMonitorIntervalsDuration() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011393"></a>

## webrtc::pcc::PccNetworkController::NeedDoubleCheckMeasurments

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/pcc_network_controller.h, строка 89 · prototype

```
bool webrtc::pcc::PccNetworkController::NeedDoubleCheckMeasurments() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011394"></a>

## webrtc::pcc::PccNetworkController::IsTimeoutExpired

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/pcc_network_controller.h, строка 90 · prototype

```
bool webrtc::pcc::PccNetworkController::IsTimeoutExpired(Timestamp current_time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011395"></a>

## webrtc::pcc::PccNetworkController::IsFeedbackCollectionDone

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/pcc_network_controller.h, строка 91 · prototype

```
bool webrtc::pcc::PccNetworkController::IsFeedbackCollectionDone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011396"></a>

## webrtc::pcc::RttTracker::RttTracker

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/rtt_tracker.h, строка 25 · prototype

```
webrtc::pcc::RttTracker::RttTracker(TimeDelta initial_rtt,double alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011397"></a>

## webrtc::pcc::RttTracker::OnPacketsFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/rtt_tracker.h, строка 27 · prototype

```
void webrtc::pcc::RttTracker::OnPacketsFeedback(const std::vector<PacketResult> & packet_feedbacks,Timestamp feedback_received_time)
```

Комментарий исходника

```
Updates RTT estimate.
```

<a id="sym-2011398"></a>

## webrtc::pcc::RttTracker::GetRtt

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/rtt_tracker.h, строка 29 · prototype

```
TimeDelta webrtc::pcc::RttTracker::GetRtt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011399"></a>

## webrtc::pcc::PccUtilityFunctionInterface::Compute

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/utility_function.h, строка 25 · prototype

```
double webrtc::pcc::PccUtilityFunctionInterface::Compute(const PccMonitorInterval & monitor_interval) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011400"></a>

## webrtc::pcc::PccUtilityFunctionInterface::~PccUtilityFunctionInterface

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/utility_function.h, строка 26 · prototype

```
webrtc::pcc::PccUtilityFunctionInterface::~PccUtilityFunctionInterface()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2011401"></a>

## webrtc::pcc::VivaceUtilityFunction::VivaceUtilityFunction

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/utility_function.h, строка 33 · prototype

```
webrtc::pcc::VivaceUtilityFunction::VivaceUtilityFunction(double delay_gradient_coefficient,double loss_coefficient,double throughput_coefficient,double throughput_power,double delay_gradient_threshold,double delay_gradient_negative_bound)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011402"></a>

## webrtc::pcc::VivaceUtilityFunction::Compute

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/utility_function.h, строка 39 · prototype

```
double webrtc::pcc::VivaceUtilityFunction::Compute(const PccMonitorInterval & monitor_interval) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011403"></a>

## webrtc::pcc::ModifiedVivaceUtilityFunction::ModifiedVivaceUtilityFunction

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/utility_function.h, строка 57 · prototype

```
webrtc::pcc::ModifiedVivaceUtilityFunction::ModifiedVivaceUtilityFunction(double delay_gradient_coefficient,double loss_coefficient,double throughput_coefficient,double throughput_power,double delay_gradient_threshold,double delay_gradient_negative_bound)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011404"></a>

## webrtc::pcc::ModifiedVivaceUtilityFunction::Compute

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/pcc/utility_function.h, строка 63 · prototype

```
double webrtc::pcc::ModifiedVivaceUtilityFunction::Compute(const PccMonitorInterval & monitor_interval) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011405"></a>

## webrtc::RembThrottler::RembThrottler

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/remb_throttler.h, строка 30 · prototype

```
webrtc::RembThrottler::RembThrottler(RembSender remb_sender,Clock * clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011406"></a>

## webrtc::RembThrottler::SetMaxDesiredReceiveBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/remb_throttler.h, строка 34 · prototype

```
void webrtc::RembThrottler::SetMaxDesiredReceiveBitrate(DataRate bitrate)
```

Комментарий исходника

```
Ensures the remote party is notified of the receive bitrate no larger than
`bitrate` using RTCP REMB.
```

<a id="sym-2011407"></a>

## webrtc::RembThrottler::OnReceiveBitrateChanged

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/remb_throttler.h, строка 41 · prototype

```
void webrtc::RembThrottler::OnReceiveBitrateChanged(const std::vector<uint32_t> & ssrcs,uint32_t bitrate_bps)
```

Комментарий исходника

```
Implements RemoteBitrateObserver;
Called every time there is a new bitrate estimate for a receive channel
group. This call will trigger a new RTCP REMB packet if the bitrate
estimate has decreased or if no RTCP REMB packet has been sent for
a certain time interval.
```

<a id="sym-2011408"></a>

## webrtc::RembThrottler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/remb_throttler.h, строка 48 · prototype

```
Timestamp last_remb_time_ webrtc::RembThrottler::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2011409"></a>

## webrtc::RembThrottler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/remb_throttler.h, строка 49 · prototype

```
DataRate last_send_remb_bitrate_ webrtc::RembThrottler::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2011410"></a>

## webrtc::RembThrottler::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/remb_throttler.h, строка 50 · prototype

```
DataRate max_remb_bitrate_ webrtc::RembThrottler::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2011411"></a>

## webrtc::CongestionControlHandler::CongestionControlHandler

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/rtp/control_handler.h, строка 31 · prototype

```
webrtc::CongestionControlHandler::CongestionControlHandler()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011412"></a>

## webrtc::CongestionControlHandler::~CongestionControlHandler

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/rtp/control_handler.h, строка 32 · prototype

```
webrtc::CongestionControlHandler::~CongestionControlHandler()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011413"></a>

## webrtc::CongestionControlHandler::CongestionControlHandler

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/rtp/control_handler.h, строка 34 · prototype

```
webrtc::CongestionControlHandler::CongestionControlHandler(const CongestionControlHandler &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011414"></a>

## webrtc::CongestionControlHandler::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/rtp/control_handler.h, строка 35 · prototype

```
CongestionControlHandler & webrtc::CongestionControlHandler::operator =(const CongestionControlHandler &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011415"></a>

## webrtc::CongestionControlHandler::SetTargetRate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/rtp/control_handler.h, строка 37 · prototype

```
void webrtc::CongestionControlHandler::SetTargetRate(TargetTransferRate new_target_rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011416"></a>

## webrtc::CongestionControlHandler::SetNetworkAvailability

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/rtp/control_handler.h, строка 38 · prototype

```
void webrtc::CongestionControlHandler::SetNetworkAvailability(bool network_available)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011417"></a>

## webrtc::CongestionControlHandler::SetPacerQueue

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/rtp/control_handler.h, строка 39 · prototype

```
void webrtc::CongestionControlHandler::SetPacerQueue(TimeDelta expected_queue_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011418"></a>

## webrtc::CongestionControlHandler::GetUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/rtp/control_handler.h, строка 40 · prototype

```
absl::optional<TargetTransferRate> webrtc::CongestionControlHandler::GetUpdate()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011419"></a>

## webrtc::PacketFeedback::PacketFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/rtp/transport_feedback_adapter.h, строка 31 · prototype

```
webrtc::PacketFeedback::PacketFeedback()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2011420"></a>

## webrtc::InFlightBytesTracker::AddInFlightPacketBytes

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/rtp/transport_feedback_adapter.h, строка 46 · prototype

```
void webrtc::InFlightBytesTracker::AddInFlightPacketBytes(const PacketFeedback & packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011421"></a>

## webrtc::InFlightBytesTracker::RemoveInFlightPacketBytes

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/rtp/transport_feedback_adapter.h, строка 47 · prototype

```
void webrtc::InFlightBytesTracker::RemoveInFlightPacketBytes(const PacketFeedback & packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011422"></a>

## webrtc::InFlightBytesTracker::GetOutstandingData

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/rtp/transport_feedback_adapter.h, строка 48 · prototype

```
DataSize webrtc::InFlightBytesTracker::GetOutstandingData(const rtc::NetworkRoute & network_route) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011423"></a>

## webrtc::InFlightBytesTracker::NetworkRouteComparator::operator ()

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/rtp/transport_feedback_adapter.h, строка 52 · prototype

```
bool webrtc::InFlightBytesTracker::NetworkRouteComparator::operator ()(const rtc::NetworkRoute & a,const rtc::NetworkRoute & b) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011424"></a>

## webrtc::TransportFeedbackAdapter::TransportFeedbackAdapter

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/rtp/transport_feedback_adapter.h, строка 60 · prototype

```
webrtc::TransportFeedbackAdapter::TransportFeedbackAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011425"></a>

## webrtc::TransportFeedbackAdapter::AddPacket

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/rtp/transport_feedback_adapter.h, строка 62 · prototype

```
void webrtc::TransportFeedbackAdapter::AddPacket(const RtpPacketSendInfo & packet_info,size_t overhead_bytes,Timestamp creation_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011426"></a>

## webrtc::TransportFeedbackAdapter::ProcessSentPacket

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/rtp/transport_feedback_adapter.h, строка 65 · prototype

```
absl::optional<SentPacket> webrtc::TransportFeedbackAdapter::ProcessSentPacket(const rtc::SentPacket & sent_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011427"></a>

## webrtc::TransportFeedbackAdapter::ProcessTransportFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/rtp/transport_feedback_adapter.h, строка 68 · prototype

```
absl::optional<TransportPacketsFeedback> webrtc::TransportFeedbackAdapter::ProcessTransportFeedback(const rtcp::TransportFeedback & feedback,Timestamp feedback_receive_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011428"></a>

## webrtc::TransportFeedbackAdapter::SetNetworkRoute

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/rtp/transport_feedback_adapter.h, строка 72 · prototype

```
void webrtc::TransportFeedbackAdapter::SetNetworkRoute(const rtc::NetworkRoute & network_route)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011429"></a>

## webrtc::TransportFeedbackAdapter::GetOutstandingData

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/rtp/transport_feedback_adapter.h, строка 74 · prototype

```
DataSize webrtc::TransportFeedbackAdapter::GetOutstandingData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011430"></a>

## webrtc::TransportFeedbackAdapter::ProcessTransportFeedbackInner

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/rtp/transport_feedback_adapter.h, строка 79 · prototype

```
std::vector<PacketResult> webrtc::TransportFeedbackAdapter::ProcessTransportFeedbackInner(const rtcp::TransportFeedback & feedback,Timestamp feedback_receive_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011431"></a>

## webrtc::TransportFeedbackDemuxer::TransportFeedbackDemuxer

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/rtp/transport_feedback_demuxer.h, строка 35 · prototype

```
webrtc::TransportFeedbackDemuxer::TransportFeedbackDemuxer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011432"></a>

## webrtc::TransportFeedbackDemuxer::RegisterStreamFeedbackObserver

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/rtp/transport_feedback_demuxer.h, строка 38 · prototype

```
void webrtc::TransportFeedbackDemuxer::RegisterStreamFeedbackObserver(std::vector<uint32_t> ssrcs,StreamFeedbackObserver * observer)
```

Комментарий исходника

```
Implements StreamFeedbackProvider interface
```

<a id="sym-2011433"></a>

## webrtc::TransportFeedbackDemuxer::DeRegisterStreamFeedbackObserver

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/rtp/transport_feedback_demuxer.h, строка 41 · prototype

```
void webrtc::TransportFeedbackDemuxer::DeRegisterStreamFeedbackObserver(StreamFeedbackObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011434"></a>

## webrtc::TransportFeedbackDemuxer::AddPacket

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/rtp/transport_feedback_demuxer.h, строка 43 · prototype

```
void webrtc::TransportFeedbackDemuxer::AddPacket(const RtpPacketSendInfo & packet_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011435"></a>

## webrtc::TransportFeedbackDemuxer::OnTransportFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/congestion_controller/rtp/transport_feedback_demuxer.h, строка 44 · prototype

```
void webrtc::TransportFeedbackDemuxer::OnTransportFeedback(const rtcp::TransportFeedback & feedback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011436"></a>

## webrtc::BlankDetectorDesktopCapturerWrapper::BlankDetectorDesktopCapturerWrapper

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/blank_detector_desktop_capturer_wrapper.h, строка 36 · prototype

```
webrtc::BlankDetectorDesktopCapturerWrapper::BlankDetectorDesktopCapturerWrapper(std::unique_ptr<DesktopCapturer> capturer,RgbaColor blank_pixel,bool check_per_capture=false)
```

Комментарий исходника

```
Creates BlankDetectorDesktopCapturerWrapper. BlankDesktopCapturerWrapper
takes ownership of `capturer`. The `blank_pixel` is the unmodified color
returned by the `capturer`.
```

<a id="sym-2011437"></a>

## webrtc::BlankDetectorDesktopCapturerWrapper::Start

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/blank_detector_desktop_capturer_wrapper.h, строка 42 · prototype

```
void webrtc::BlankDetectorDesktopCapturerWrapper::Start(DesktopCapturer::Callback * callback)
```

Комментарий исходника

```
DesktopCapturer interface.
```

<a id="sym-2011438"></a>

## webrtc::BlankDetectorDesktopCapturerWrapper::SetSharedMemoryFactory

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/blank_detector_desktop_capturer_wrapper.h, строка 43 · prototype

```
void webrtc::BlankDetectorDesktopCapturerWrapper::SetSharedMemoryFactory(std::unique_ptr<SharedMemoryFactory> shared_memory_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011439"></a>

## webrtc::BlankDetectorDesktopCapturerWrapper::CaptureFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/blank_detector_desktop_capturer_wrapper.h, строка 45 · prototype

```
void webrtc::BlankDetectorDesktopCapturerWrapper::CaptureFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011440"></a>

## webrtc::BlankDetectorDesktopCapturerWrapper::SetExcludedWindow

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/blank_detector_desktop_capturer_wrapper.h, строка 46 · prototype

```
void webrtc::BlankDetectorDesktopCapturerWrapper::SetExcludedWindow(WindowId window)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011441"></a>

## webrtc::BlankDetectorDesktopCapturerWrapper::GetSourceList

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/blank_detector_desktop_capturer_wrapper.h, строка 47 · prototype

```
bool webrtc::BlankDetectorDesktopCapturerWrapper::GetSourceList(SourceList * sources)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011442"></a>

## webrtc::BlankDetectorDesktopCapturerWrapper::SelectSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/blank_detector_desktop_capturer_wrapper.h, строка 48 · prototype

```
bool webrtc::BlankDetectorDesktopCapturerWrapper::SelectSource(SourceId id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011443"></a>

## webrtc::BlankDetectorDesktopCapturerWrapper::FocusOnSelectedSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/blank_detector_desktop_capturer_wrapper.h, строка 49 · prototype

```
bool webrtc::BlankDetectorDesktopCapturerWrapper::FocusOnSelectedSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011444"></a>

## webrtc::BlankDetectorDesktopCapturerWrapper::IsOccluded

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/blank_detector_desktop_capturer_wrapper.h, строка 50 · prototype

```
bool webrtc::BlankDetectorDesktopCapturerWrapper::IsOccluded(const DesktopVector & pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011445"></a>

## webrtc::BlankDetectorDesktopCapturerWrapper::OnCaptureResult

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/blank_detector_desktop_capturer_wrapper.h, строка 54 · prototype

```
void webrtc::BlankDetectorDesktopCapturerWrapper::OnCaptureResult(Result result,std::unique_ptr<DesktopFrame> frame)
```

Комментарий исходника

```
DesktopCapturer::Callback interface.
```

<a id="sym-2011446"></a>

## webrtc::BlankDetectorDesktopCapturerWrapper::IsBlankFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/blank_detector_desktop_capturer_wrapper.h, строка 57 · prototype

```
bool webrtc::BlankDetectorDesktopCapturerWrapper::IsBlankFrame(const DesktopFrame & frame) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011447"></a>

## webrtc::BlankDetectorDesktopCapturerWrapper::IsBlankPixel

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/blank_detector_desktop_capturer_wrapper.h, строка 60 · prototype

```
bool webrtc::BlankDetectorDesktopCapturerWrapper::IsBlankPixel(const DesktopFrame & frame,int x,int y) const
```

Комментарий исходника

```
Detects whether pixel at (x, y) equals to `blank_pixel_`.
```

<a id="sym-2011448"></a>

## webrtc::CreateCroppedDesktopFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/cropped_desktop_frame.h, строка 28 · prototype

```
std::unique_ptr<DesktopFrame> RTC_EXPORT webrtc::CreateCroppedDesktopFrame(std::unique_ptr<DesktopFrame> frame,const DesktopRect & rect)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011449"></a>

## webrtc::CroppingWindowCapturer::CreateCapturer

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/cropping_window_capturer.h, строка 32 · prototype

```
std::unique_ptr<DesktopCapturer> webrtc::CroppingWindowCapturer::CreateCapturer(const DesktopCaptureOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011450"></a>

## webrtc::CroppingWindowCapturer::Start

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/cropping_window_capturer.h, строка 38 · prototype

```
void webrtc::CroppingWindowCapturer::Start(DesktopCapturer::Callback * callback)
```

Комментарий исходника

```
DesktopCapturer implementation.
```

<a id="sym-2011451"></a>

## webrtc::CroppingWindowCapturer::SetSharedMemoryFactory

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/cropping_window_capturer.h, строка 39 · prototype

```
void webrtc::CroppingWindowCapturer::SetSharedMemoryFactory(std::unique_ptr<SharedMemoryFactory> shared_memory_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011452"></a>

## webrtc::CroppingWindowCapturer::CaptureFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/cropping_window_capturer.h, строка 41 · prototype

```
void webrtc::CroppingWindowCapturer::CaptureFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011453"></a>

## webrtc::CroppingWindowCapturer::SetExcludedWindow

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/cropping_window_capturer.h, строка 42 · prototype

```
void webrtc::CroppingWindowCapturer::SetExcludedWindow(WindowId window)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011454"></a>

## webrtc::CroppingWindowCapturer::GetSourceList

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/cropping_window_capturer.h, строка 43 · prototype

```
bool webrtc::CroppingWindowCapturer::GetSourceList(SourceList * sources)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011455"></a>

## webrtc::CroppingWindowCapturer::SelectSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/cropping_window_capturer.h, строка 44 · prototype

```
bool webrtc::CroppingWindowCapturer::SelectSource(SourceId id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011456"></a>

## webrtc::CroppingWindowCapturer::FocusOnSelectedSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/cropping_window_capturer.h, строка 45 · prototype

```
bool webrtc::CroppingWindowCapturer::FocusOnSelectedSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011457"></a>

## webrtc::CroppingWindowCapturer::IsOccluded

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/cropping_window_capturer.h, строка 46 · prototype

```
bool webrtc::CroppingWindowCapturer::IsOccluded(const DesktopVector & pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011458"></a>

## webrtc::CroppingWindowCapturer::OnCaptureResult

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/cropping_window_capturer.h, строка 50 · prototype

```
void webrtc::CroppingWindowCapturer::OnCaptureResult(DesktopCapturer::Result result,std::unique_ptr<DesktopFrame> frame)
```

Комментарий исходника

```
DesktopCapturer::Callback implementation, passed to `screen_capturer_` to
intercept the capture result.
```

<a id="sym-2011459"></a>

## webrtc::CroppingWindowCapturer::CroppingWindowCapturer

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/cropping_window_capturer.h, строка 54 · prototype

```
webrtc::CroppingWindowCapturer::CroppingWindowCapturer(const DesktopCaptureOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011460"></a>

## webrtc::CroppingWindowCapturer::ShouldUseScreenCapturer

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/cropping_window_capturer.h, строка 61 · prototype

```
bool webrtc::CroppingWindowCapturer::ShouldUseScreenCapturer()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011461"></a>

## webrtc::CroppingWindowCapturer::GetWindowRectInVirtualScreen

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/cropping_window_capturer.h, строка 67 · prototype

```
DesktopRect webrtc::CroppingWindowCapturer::GetWindowRectInVirtualScreen()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011462"></a>

## webrtc::CroppingWindowCapturer::selected_window

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/cropping_window_capturer.h, строка 69 · function

```
WindowId webrtc::CroppingWindowCapturer::selected_window() const
```

AST · строки 69–69

```
69 Возвращает selected_window_
```

<a id="sym-2011463"></a>

## webrtc::CroppingWindowCapturer::excluded_window

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/cropping_window_capturer.h, строка 70 · function

```
WindowId webrtc::CroppingWindowCapturer::excluded_window() const
```

AST · строки 70–70

```
70 Возвращает excluded_window_
```

<a id="sym-2011464"></a>

## webrtc::CroppingWindowCapturer::window_capturer

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/cropping_window_capturer.h, строка 71 · function

```
DesktopCapturer * webrtc::CroppingWindowCapturer::window_capturer() const
```

Возвращает результат window_capturer_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает window_capturer_.get()
```

<a id="sym-2011465"></a>

## webrtc::DelegatedSourceListController::Observer::OnSelection

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/delegated_source_list_controller.h, строка 35 · prototype

```
void webrtc::DelegatedSourceListController::Observer::OnSelection()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011466"></a>

## webrtc::DelegatedSourceListController::Observer::OnCancelled

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/delegated_source_list_controller.h, строка 38 · prototype

```
void webrtc::DelegatedSourceListController::Observer::OnCancelled()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011467"></a>

## webrtc::DelegatedSourceListController::Observer::OnError

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/delegated_source_list_controller.h, строка 41 · prototype

```
void webrtc::DelegatedSourceListController::Observer::OnError()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011468"></a>

## webrtc::DelegatedSourceListController::Observer::~Observer

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/delegated_source_list_controller.h, строка 44 · function

```
webrtc::DelegatedSourceListController::Observer::~Observer()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-2011469"></a>

## webrtc::DelegatedSourceListController::Observe

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/delegated_source_list_controller.h, строка 50 · prototype

```
void webrtc::DelegatedSourceListController::Observe(Observer * observer)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011470"></a>

## webrtc::DelegatedSourceListController::EnsureVisible

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/delegated_source_list_controller.h, строка 58 · prototype

```
void webrtc::DelegatedSourceListController::EnsureVisible()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011471"></a>

## webrtc::DelegatedSourceListController::EnsureHidden

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/delegated_source_list_controller.h, строка 62 · prototype

```
void webrtc::DelegatedSourceListController::EnsureHidden()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011472"></a>

## webrtc::DelegatedSourceListController::~DelegatedSourceListController

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/delegated_source_list_controller.h, строка 65 · function

```
webrtc::DelegatedSourceListController::~DelegatedSourceListController()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-2011473"></a>

## webrtc::DesktopAndCursorComposer::DesktopAndCursorComposer

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_and_cursor_composer.h, строка 40 · prototype

```
webrtc::DesktopAndCursorComposer::DesktopAndCursorComposer(std::unique_ptr<DesktopCapturer> desktop_capturer,const DesktopCaptureOptions & options)
```

Комментарий исходника

```
Creates a new composer that captures mouse cursor using
MouseCursorMonitor::Create(options) and renders it into the frames
generated by `desktop_capturer`.
```

<a id="sym-2011474"></a>

## webrtc::DesktopAndCursorComposer::DesktopAndCursorComposer

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_and_cursor_composer.h, строка 45 · prototype

```
webrtc::DesktopAndCursorComposer::DesktopAndCursorComposer(const DesktopAndCursorComposer &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011475"></a>

## webrtc::DesktopAndCursorComposer::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_and_cursor_composer.h, строка 46 · prototype

```
DesktopAndCursorComposer & webrtc::DesktopAndCursorComposer::operator =(const DesktopAndCursorComposer &)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011476"></a>

## webrtc::DesktopAndCursorComposer::CreateWithoutMouseCursorMonitor

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_and_cursor_composer.h, строка 51 · prototype

```
std::unique_ptr<DesktopAndCursorComposer> webrtc::DesktopAndCursorComposer::CreateWithoutMouseCursorMonitor(std::unique_ptr<DesktopCapturer> desktop_capturer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011477"></a>

## webrtc::DesktopAndCursorComposer::Start

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_and_cursor_composer.h, строка 55 · prototype

```
void webrtc::DesktopAndCursorComposer::Start(DesktopCapturer::Callback * callback)
```

Комментарий исходника

```
DesktopCapturer interface.
```

<a id="sym-2011478"></a>

## webrtc::DesktopAndCursorComposer::SetSharedMemoryFactory

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_and_cursor_composer.h, строка 56 · prototype

```
void webrtc::DesktopAndCursorComposer::SetSharedMemoryFactory(std::unique_ptr<SharedMemoryFactory> shared_memory_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011479"></a>

## webrtc::DesktopAndCursorComposer::CaptureFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_and_cursor_composer.h, строка 58 · prototype

```
void webrtc::DesktopAndCursorComposer::CaptureFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011480"></a>

## webrtc::DesktopAndCursorComposer::SetExcludedWindow

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_and_cursor_composer.h, строка 59 · prototype

```
void webrtc::DesktopAndCursorComposer::SetExcludedWindow(WindowId window)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011481"></a>

## webrtc::DesktopAndCursorComposer::GetSourceList

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_and_cursor_composer.h, строка 60 · prototype

```
bool webrtc::DesktopAndCursorComposer::GetSourceList(SourceList * sources)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011482"></a>

## webrtc::DesktopAndCursorComposer::SelectSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_and_cursor_composer.h, строка 61 · prototype

```
bool webrtc::DesktopAndCursorComposer::SelectSource(SourceId id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011483"></a>

## webrtc::DesktopAndCursorComposer::FocusOnSelectedSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_and_cursor_composer.h, строка 62 · prototype

```
bool webrtc::DesktopAndCursorComposer::FocusOnSelectedSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011484"></a>

## webrtc::DesktopAndCursorComposer::IsOccluded

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_and_cursor_composer.h, строка 63 · prototype

```
bool webrtc::DesktopAndCursorComposer::IsOccluded(const DesktopVector & pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011485"></a>

## webrtc::DesktopAndCursorComposer::GetMetadata

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_and_cursor_composer.h, строка 65 · prototype

```
DesktopCaptureMetadata webrtc::DesktopAndCursorComposer::GetMetadata()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011486"></a>

## webrtc::DesktopAndCursorComposer::OnMouseCursor

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_and_cursor_composer.h, строка 69 · prototype

```
void webrtc::DesktopAndCursorComposer::OnMouseCursor(MouseCursor * cursor)
```

Комментарий исходника

```
MouseCursorMonitor::Callback interface.
```

<a id="sym-2011487"></a>

## webrtc::DesktopAndCursorComposer::OnMouseCursorPosition

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_and_cursor_composer.h, строка 70 · prototype

```
void webrtc::DesktopAndCursorComposer::OnMouseCursorPosition(const DesktopVector & position)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011488"></a>

## webrtc::DesktopAndCursorComposer::DesktopAndCursorComposer

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_and_cursor_composer.h, строка 78 · prototype

```
webrtc::DesktopAndCursorComposer::DesktopAndCursorComposer(DesktopCapturer * desktop_capturer,MouseCursorMonitor * mouse_monitor)
```

Комментарий исходника

```
Constructor to delegate both deprecated and new constructors and allows
test cases to use a fake MouseCursorMonitor implementation.
```

<a id="sym-2011489"></a>

## webrtc::DesktopAndCursorComposer::OnCaptureResult

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_and_cursor_composer.h, строка 82 · prototype

```
void webrtc::DesktopAndCursorComposer::OnCaptureResult(DesktopCapturer::Result result,std::unique_ptr<DesktopFrame> frame)
```

Комментарий исходника

```
DesktopCapturer::Callback interface.
```

<a id="sym-2011490"></a>

## webrtc::RecordCapturerImpl

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_metrics_helper.h, строка 18 · prototype

```
void webrtc::RecordCapturerImpl(uint32_t capturer_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011491"></a>

## webrtc::DesktopCaptureOptions::CreateDefault

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 39 · prototype

```
DesktopCaptureOptions webrtc::DesktopCaptureOptions::CreateDefault()
```

Комментарий исходника

```
Returns instance of DesktopCaptureOptions with default parameters. On Linux
also initializes X window connection. x_display() will be set to null if
X11 connection failed (e.g. DISPLAY isn't set).
```

<a id="sym-2011492"></a>

## webrtc::DesktopCaptureOptions::DesktopCaptureOptions

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 41 · prototype

```
webrtc::DesktopCaptureOptions::DesktopCaptureOptions()
```

Вхождение вызова · строки 41–41

```
41 В теле другой функции вызывается DesktopCaptureOptions(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2011493"></a>

## webrtc::DesktopCaptureOptions::DesktopCaptureOptions

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 42 · prototype

```
webrtc::DesktopCaptureOptions::DesktopCaptureOptions(const DesktopCaptureOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011494"></a>

## webrtc::DesktopCaptureOptions::DesktopCaptureOptions

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 43 · prototype

```
webrtc::DesktopCaptureOptions::DesktopCaptureOptions(DesktopCaptureOptions && options)
```

Вхождение вызова · строки 43–43

```
43 В теле другой функции вызывается DesktopCaptureOptions(DesktopCaptureOptions&& options). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2011495"></a>

## webrtc::DesktopCaptureOptions::~DesktopCaptureOptions

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 44 · prototype

```
webrtc::DesktopCaptureOptions::~DesktopCaptureOptions()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011496"></a>

## webrtc::DesktopCaptureOptions::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 46 · prototype

```
DesktopCaptureOptions & webrtc::DesktopCaptureOptions::operator =(const DesktopCaptureOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011497"></a>

## webrtc::DesktopCaptureOptions::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 47 · prototype

```
DesktopCaptureOptions & webrtc::DesktopCaptureOptions::operator =(DesktopCaptureOptions && options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011498"></a>

## webrtc::DesktopCaptureOptions::x_display

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 50 · function

```
const rtc::scoped_refptr<SharedXDisplay> & webrtc::DesktopCaptureOptions::x_display() const
```

Границы Ctags · строки 50–52

```
51 Возвращает x_display_
```

<a id="sym-2011499"></a>

## webrtc::DesktopCaptureOptions::set_x_display

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 53 · function

```
void webrtc::DesktopCaptureOptions::set_x_display(rtc::scoped_refptr<SharedXDisplay> x_display)
```

Выполняет присваивание x_display_ из x_display. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–55

```
54 Записывает в x_display_ значение x_display
```

<a id="sym-2011500"></a>

## webrtc::DesktopCaptureOptions::configuration_monitor

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 62 · function

```
const rtc::scoped_refptr<DesktopConfigurationMonitor> & webrtc::DesktopCaptureOptions::configuration_monitor() const
```

Границы Ctags · строки 62–65

```
64 Возвращает configuration_monitor_
```

<a id="sym-2011501"></a>

## webrtc::DesktopCaptureOptions::set_configuration_monitor

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 68 · function

```
void webrtc::DesktopCaptureOptions::set_configuration_monitor(rtc::scoped_refptr<DesktopConfigurationMonitor> m)
```

Выполняет присваивание configuration_monitor_ из m. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–71

```
70 Записывает в configuration_monitor_ значение m
```

<a id="sym-2011502"></a>

## webrtc::DesktopCaptureOptions::allow_iosurface

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 73 · function

```
bool webrtc::DesktopCaptureOptions::allow_iosurface() const
```

AST · строки 73–73

```
73 Возвращает allow_iosurface_
```

<a id="sym-2011503"></a>

## webrtc::DesktopCaptureOptions::set_allow_iosurface

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 74 · function

```
void webrtc::DesktopCaptureOptions::set_allow_iosurface(bool allow)
```

Выполняет присваивание allow_iosurface_ из allow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–74

```
74 Записывает в allow_iosurface_ значение allow
```

<a id="sym-2011504"></a>

## webrtc::DesktopCaptureOptions::full_screen_window_detector

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 78 · function

```
const rtc::scoped_refptr<FullScreenWindowDetector> & webrtc::DesktopCaptureOptions::full_screen_window_detector() const
```

AST · строки 78–80

```
79 Возвращает full_screen_window_detector_
```

<a id="sym-2011505"></a>

## webrtc::DesktopCaptureOptions::set_full_screen_window_detector

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 81 · function

```
void webrtc::DesktopCaptureOptions::set_full_screen_window_detector(rtc::scoped_refptr<FullScreenWindowDetector> detector)
```

Выполняет присваивание full_screen_window_detector_ из detector. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–84

```
83 Записывает в full_screen_window_detector_ значение detector
```

<a id="sym-2011506"></a>

## webrtc::DesktopCaptureOptions::use_update_notifications

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 88 · function

```
bool webrtc::DesktopCaptureOptions::use_update_notifications() const
```

AST · строки 88–88

```
88 Возвращает use_update_notifications_
```

<a id="sym-2011507"></a>

## webrtc::DesktopCaptureOptions::set_use_update_notifications

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 89 · function

```
void webrtc::DesktopCaptureOptions::set_use_update_notifications(bool use_update_notifications)
```

Выполняет присваивание use_update_notifications_ из use_update_notifications. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–91

```
90 Записывает в use_update_notifications_ значение use_update_notifications
```

<a id="sym-2011508"></a>

## webrtc::DesktopCaptureOptions::disable_effects

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 95 · function

```
bool webrtc::DesktopCaptureOptions::disable_effects() const
```

AST · строки 95–95

```
95 Возвращает disable_effects_
```

<a id="sym-2011509"></a>

## webrtc::DesktopCaptureOptions::set_disable_effects

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 96 · function

```
void webrtc::DesktopCaptureOptions::set_disable_effects(bool disable_effects)
```

Выполняет присваивание disable_effects_ из disable_effects. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–98

```
97 Записывает в disable_effects_ значение disable_effects
```

<a id="sym-2011510"></a>

## webrtc::DesktopCaptureOptions::detect_updated_region

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 103 · function

```
bool webrtc::DesktopCaptureOptions::detect_updated_region() const
```

AST · строки 103–103

```
103 Возвращает detect_updated_region_
```

<a id="sym-2011511"></a>

## webrtc::DesktopCaptureOptions::set_detect_updated_region

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 104 · function

```
void webrtc::DesktopCaptureOptions::set_detect_updated_region(bool detect_updated_region)
```

Выполняет присваивание detect_updated_region_ из detect_updated_region. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–106

```
105 Записывает в detect_updated_region_ значение detect_updated_region
```

<a id="sym-2011512"></a>

## webrtc::DesktopCaptureOptions::enumerate_current_process_windows

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 119 · function

```
bool webrtc::DesktopCaptureOptions::enumerate_current_process_windows() const
```

AST · строки 119–121

```
120 Возвращает enumerate_current_process_windows_
```

<a id="sym-2011513"></a>

## webrtc::DesktopCaptureOptions::set_enumerate_current_process_windows

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 122 · function

```
void webrtc::DesktopCaptureOptions::set_enumerate_current_process_windows(bool enumerate_current_process_windows)
```

Выполняет присваивание enumerate_current_process_windows_ из enumerate_current_process_windows. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 122–125

```
124 Записывает в enumerate_current_process_windows_ значение enumerate_current_process_windows
```

<a id="sym-2011514"></a>

## webrtc::DesktopCaptureOptions::allow_use_magnification_api

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 127 · function

```
bool webrtc::DesktopCaptureOptions::allow_use_magnification_api() const
```

AST · строки 127–129

```
128 Возвращает allow_use_magnification_api_
```

<a id="sym-2011515"></a>

## webrtc::DesktopCaptureOptions::set_allow_use_magnification_api

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 130 · function

```
void webrtc::DesktopCaptureOptions::set_allow_use_magnification_api(bool allow)
```

Выполняет присваивание allow_use_magnification_api_ из allow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 130–132

```
131 Записывает в allow_use_magnification_api_ значение allow
```

<a id="sym-2011516"></a>

## webrtc::DesktopCaptureOptions::allow_directx_capturer

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 135 · function

```
bool webrtc::DesktopCaptureOptions::allow_directx_capturer() const
```

AST · строки 135–135

```
135 Возвращает allow_directx_capturer_
```

<a id="sym-2011517"></a>

## webrtc::DesktopCaptureOptions::set_allow_directx_capturer

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 136 · function

```
void webrtc::DesktopCaptureOptions::set_allow_directx_capturer(bool enabled)
```

Выполняет присваивание allow_directx_capturer_ из enabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–138

```
137 Записывает в allow_directx_capturer_ значение enabled
```

<a id="sym-2011518"></a>

## webrtc::DesktopCaptureOptions::allow_cropping_window_capturer

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 149 · function

```
bool webrtc::DesktopCaptureOptions::allow_cropping_window_capturer() const
```

AST · строки 149–151

```
150 Возвращает allow_cropping_window_capturer_
```

<a id="sym-2011519"></a>

## webrtc::DesktopCaptureOptions::set_allow_cropping_window_capturer

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 152 · function

```
void webrtc::DesktopCaptureOptions::set_allow_cropping_window_capturer(bool allow)
```

Выполняет присваивание allow_cropping_window_capturer_ из allow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 152–154

```
153 Записывает в allow_cropping_window_capturer_ значение allow
```

<a id="sym-2011520"></a>

## webrtc::DesktopCaptureOptions::allow_wgc_capturer

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 164 · function

```
bool webrtc::DesktopCaptureOptions::allow_wgc_capturer() const
```

AST · строки 164–164

```
164 Возвращает allow_wgc_capturer_
```

<a id="sym-2011521"></a>

## webrtc::DesktopCaptureOptions::set_allow_wgc_capturer

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 165 · function

```
void webrtc::DesktopCaptureOptions::set_allow_wgc_capturer(bool allow)
```

Выполняет присваивание allow_wgc_capturer_ из allow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–165

```
165 Записывает в allow_wgc_capturer_ значение allow
```

<a id="sym-2011522"></a>

## webrtc::DesktopCaptureOptions::allow_wgc_capturer_fallback

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 171 · function

```
bool webrtc::DesktopCaptureOptions::allow_wgc_capturer_fallback() const
```

AST · строки 171–173

```
172 Возвращает allow_wgc_capturer_fallback_
```

<a id="sym-2011523"></a>

## webrtc::DesktopCaptureOptions::set_allow_wgc_capturer_fallback

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 174 · function

```
void webrtc::DesktopCaptureOptions::set_allow_wgc_capturer_fallback(bool allow)
```

Выполняет присваивание allow_wgc_capturer_fallback_ из allow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 174–176

```
175 Записывает в allow_wgc_capturer_fallback_ значение allow
```

<a id="sym-2011524"></a>

## webrtc::DesktopCaptureOptions::allow_pipewire

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 181 · function

```
bool webrtc::DesktopCaptureOptions::allow_pipewire() const
```

AST · строки 181–181

```
181 Возвращает allow_pipewire_
```

<a id="sym-2011525"></a>

## webrtc::DesktopCaptureOptions::set_allow_pipewire

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 182 · function

```
void webrtc::DesktopCaptureOptions::set_allow_pipewire(bool allow)
```

Выполняет присваивание allow_pipewire_ из allow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 182–182

```
182 Записывает в allow_pipewire_ значение allow
```

<a id="sym-2011526"></a>

## webrtc::DesktopCaptureOptions::screencast_stream

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 184 · function

```
const rtc::scoped_refptr<SharedScreenCastStream> & webrtc::DesktopCaptureOptions::screencast_stream() const
```

Границы Ctags · строки 184–186

```
185 Возвращает screencast_stream_
```

<a id="sym-2011527"></a>

## webrtc::DesktopCaptureOptions::set_screencast_stream

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 187 · function

```
void webrtc::DesktopCaptureOptions::set_screencast_stream(rtc::scoped_refptr<SharedScreenCastStream> stream)
```

Выполняет присваивание screencast_stream_ из stream. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 187–190

```
189 Записывает в screencast_stream_ значение stream
```

<a id="sym-2011528"></a>

## webrtc::DesktopCaptureOptions::set_width

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 192 · function

```
void webrtc::DesktopCaptureOptions::set_width(uint32_t width)
```

Выполняет присваивание width_ из width. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 192–192

```
192 Записывает в width_ значение width
```

<a id="sym-2011529"></a>

## webrtc::DesktopCaptureOptions::get_width

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 193 · function

```
uint32_t webrtc::DesktopCaptureOptions::get_width() const
```

AST · строки 193–193

```
193 Возвращает width_
```

<a id="sym-2011530"></a>

## webrtc::DesktopCaptureOptions::set_height

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 195 · function

```
void webrtc::DesktopCaptureOptions::set_height(uint32_t height)
```

Выполняет присваивание height_ из height. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 195–195

```
195 Записывает в height_ значение height
```

<a id="sym-2011531"></a>

## webrtc::DesktopCaptureOptions::get_height

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 196 · function

```
uint32_t webrtc::DesktopCaptureOptions::get_height() const
```

AST · строки 196–196

```
196 Возвращает height_
```

<a id="sym-2011532"></a>

## webrtc::DesktopCaptureOptions::set_pipewire_use_damage_region

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 198 · function

```
void webrtc::DesktopCaptureOptions::set_pipewire_use_damage_region(bool use_damage_regions)
```

Выполняет присваивание pipewire_use_damage_region_ из use_damage_regions. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–200

```
199 Записывает в pipewire_use_damage_region_ значение use_damage_regions
```

<a id="sym-2011533"></a>

## webrtc::DesktopCaptureOptions::pipewire_use_damage_region

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_options.h, строка 201 · function

```
bool webrtc::DesktopCaptureOptions::pipewire_use_damage_region() const
```

AST · строки 201–203

```
202 Возвращает pipewire_use_damage_region_
```

<a id="sym-2011534"></a>

## webrtc::DesktopCapturerId::CreateFourCC

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capture_types.h, строка 52 · function

```
uint32_t webrtc::DesktopCapturerId::CreateFourCC(char a,char b,char c,char d)
```

AST · строки 52–55

```
53 Возвращает ((static_cast<uint32_t>(a)) | (static_cast<uint32_t>(b) << 8) | (static_cast<uint32_t>(c) << 16) | (static_cast<uint32_t>(d) << 24))
```

<a id="sym-2011535"></a>

## webrtc::DesktopCapturer::Callback::OnCaptureResult

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer.h, строка 61 · prototype

```
void webrtc::DesktopCapturer::Callback::OnCaptureResult(Result result,std::unique_ptr<DesktopFrame> frame)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011536"></a>

## webrtc::DesktopCapturer::Callback::~Callback

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer.h, строка 65 · function

```
webrtc::DesktopCapturer::Callback::~Callback()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-2011537"></a>

## webrtc::DesktopCapturer::~DesktopCapturer

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer.h, строка 93 · prototype

```
webrtc::DesktopCapturer::~DesktopCapturer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011538"></a>

## webrtc::DesktopCapturer::Start

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer.h, строка 97 · prototype

```
void webrtc::DesktopCapturer::Start(Callback * callback)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011539"></a>

## webrtc::DesktopCapturer::GetDelegatedSourceListController

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer.h, строка 109 · prototype

```
DelegatedSourceListController * webrtc::DesktopCapturer::GetDelegatedSourceListController()
```

Комментарий исходника

```
Returns a valid pointer if the capturer requires the user to make a
selection from a source list provided by the capturer.
Returns nullptr if the capturer does not provide a UI for the user to make
a selection.

Callers should not take ownership of the returned pointer, but it is
guaranteed to be valid as long as the desktop_capturer is valid.
Note that consumers should still use GetSourceList and SelectSource, but
their behavior may be modified if this returns a value. See those methods
for a more in-depth discussion of those potential modifications.
```

<a id="sym-2011540"></a>

## webrtc::DesktopCapturer::SetSharedMemoryFactory

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer.h, строка 116 · prototype

```
void webrtc::DesktopCapturer::SetSharedMemoryFactory(std::unique_ptr<SharedMemoryFactory> shared_memory_factory)
```

Комментарий исходника

```
Sets SharedMemoryFactory that will be used to create buffers for the
captured frames. The factory can be invoked on a thread other than the one
where CaptureFrame() is called. It will be destroyed on the same thread.
Shared memory is currently supported only by some DesktopCapturer
implementations.
```

<a id="sym-2011541"></a>

## webrtc::DesktopCapturer::CaptureFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer.h, строка 121 · prototype

```
void webrtc::DesktopCapturer::CaptureFrame()
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011542"></a>

## webrtc::DesktopCapturer::SetExcludedWindow

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer.h, строка 126 · prototype

```
void webrtc::DesktopCapturer::SetExcludedWindow(WindowId window)
```

Комментарий исходника

```
Sets the window to be excluded from the captured image in the future
Capture calls. Used to exclude the screenshare notification window for
screen capturing.
```

<a id="sym-2011543"></a>

## webrtc::DesktopCapturer::GetSourceList

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer.h, строка 144 · prototype

```
bool webrtc::DesktopCapturer::GetSourceList(SourceList * sources)
```

Комментарий исходника

```
Gets a list of sources current capturer supports. Returns false in case of
a failure.
For DesktopCapturer implementations to capture screens, this function
should return monitors.
For DesktopCapturer implementations to capture windows, this function
should only return root windows owned by applications.

Note that capturers who use a delegated source list will return a
SourceList with exactly one value, but it may not be viable for capture
(e.g. CaptureFrame will return ERROR_TEMPORARY) until a selection has been
made.
```

<a id="sym-2011544"></a>

## webrtc::DesktopCapturer::SelectSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer.h, строка 152 · prototype

```
bool webrtc::DesktopCapturer::SelectSource(SourceId id)
```

Комментарий исходника

```
Selects a source to be captured. Returns false in case of a failure (e.g.
if there is no source with the specified type and id.)

Note that some capturers with delegated source lists may also support
selecting a SourceID that is not in the returned source list as a form of
restore token.
```

<a id="sym-2011545"></a>

## webrtc::DesktopCapturer::FocusOnSelectedSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer.h, строка 157 · prototype

```
bool webrtc::DesktopCapturer::FocusOnSelectedSource()
```

Комментарий исходника

```
Brings the selected source to the front and sets the input focus on it.
Returns false in case of a failure or no source has been selected or the
implementation does not support this functionality.
```

<a id="sym-2011546"></a>

## webrtc::DesktopCapturer::IsOccluded

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer.h, строка 164 · prototype

```
bool webrtc::DesktopCapturer::IsOccluded(const DesktopVector & pos)
```

Комментарий исходника

```
Returns true if the `pos` on the selected source is covered by other
elements on the display, and is not visible to the users.
`pos` is in full desktop coordinates, i.e. the top-left monitor always
starts from (0, 0).
The return value if `pos` is out of the scope of the source is undefined.
```

<a id="sym-2011547"></a>

## webrtc::DesktopCapturer::CreateWindowCapturer

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer.h, строка 167 · prototype

```
std::unique_ptr<DesktopCapturer> webrtc::DesktopCapturer::CreateWindowCapturer(const DesktopCaptureOptions & options)
```

Комментарий исходника

```
Creates a DesktopCapturer instance which targets to capture windows.
```

<a id="sym-2011548"></a>

## webrtc::DesktopCapturer::CreateScreenCapturer

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer.h, строка 171 · prototype

```
std::unique_ptr<DesktopCapturer> webrtc::DesktopCapturer::CreateScreenCapturer(const DesktopCaptureOptions & options)
```

Комментарий исходника

```
Creates a DesktopCapturer instance which targets to capture screens.
```

<a id="sym-2011549"></a>

## webrtc::DesktopCapturer::IsRunningUnderWayland

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer.h, строка 175 · prototype

```
bool webrtc::DesktopCapturer::IsRunningUnderWayland()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011550"></a>

## webrtc::DesktopCapturer::UpdateResolution

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer.h, строка 177 · function

```
void webrtc::DesktopCapturer::UpdateResolution(uint32_t width,uint32_t height)
```

AST · строки 177–177

```
177 Пустое тело функции.
```

<a id="sym-2011551"></a>

## webrtc::DesktopCapturer::GetMetadata

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer.h, строка 183 · function

```
DesktopCaptureMetadata webrtc::DesktopCapturer::GetMetadata()
```

AST · строки 183–183

```
183 Возвращает {}
```

<a id="sym-2011552"></a>

## webrtc::DesktopCapturer::CreateRawWindowCapturer

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer.h, строка 192 · prototype

```
std::unique_ptr<DesktopCapturer> webrtc::DesktopCapturer::CreateRawWindowCapturer(const DesktopCaptureOptions & options)
```

Комментарий исходника

```
Creates a platform specific DesktopCapturer instance which targets to
capture windows.
```

<a id="sym-2011553"></a>

## webrtc::DesktopCapturer::CreateRawScreenCapturer

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer.h, строка 197 · prototype

```
std::unique_ptr<DesktopCapturer> webrtc::DesktopCapturer::CreateRawScreenCapturer(const DesktopCaptureOptions & options)
```

Комментарий исходника

```
Creates a platform specific DesktopCapturer instance which targets to
capture screens.
```

<a id="sym-2011554"></a>

## webrtc::DesktopCapturerDifferWrapper::DesktopCapturerDifferWrapper

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer_differ_wrapper.h, строка 42 · prototype

```
webrtc::DesktopCapturerDifferWrapper::DesktopCapturerDifferWrapper(std::unique_ptr<DesktopCapturer> base_capturer)
```

Комментарий исходника

```
Creates a DesktopCapturerDifferWrapper with a DesktopCapturer
implementation, and takes its ownership.
```

<a id="sym-2011555"></a>

## webrtc::DesktopCapturerDifferWrapper::Start

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer_differ_wrapper.h, строка 48 · prototype

```
void webrtc::DesktopCapturerDifferWrapper::Start(DesktopCapturer::Callback * callback)
```

Комментарий исходника

```
DesktopCapturer interface.
```

<a id="sym-2011556"></a>

## webrtc::DesktopCapturerDifferWrapper::SetSharedMemoryFactory

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer_differ_wrapper.h, строка 49 · prototype

```
void webrtc::DesktopCapturerDifferWrapper::SetSharedMemoryFactory(std::unique_ptr<SharedMemoryFactory> shared_memory_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011557"></a>

## webrtc::DesktopCapturerDifferWrapper::CaptureFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer_differ_wrapper.h, строка 51 · prototype

```
void webrtc::DesktopCapturerDifferWrapper::CaptureFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011558"></a>

## webrtc::DesktopCapturerDifferWrapper::SetExcludedWindow

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer_differ_wrapper.h, строка 52 · prototype

```
void webrtc::DesktopCapturerDifferWrapper::SetExcludedWindow(WindowId window)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011559"></a>

## webrtc::DesktopCapturerDifferWrapper::GetSourceList

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer_differ_wrapper.h, строка 53 · prototype

```
bool webrtc::DesktopCapturerDifferWrapper::GetSourceList(SourceList * screens)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011560"></a>

## webrtc::DesktopCapturerDifferWrapper::SelectSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer_differ_wrapper.h, строка 54 · prototype

```
bool webrtc::DesktopCapturerDifferWrapper::SelectSource(SourceId id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011561"></a>

## webrtc::DesktopCapturerDifferWrapper::FocusOnSelectedSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer_differ_wrapper.h, строка 55 · prototype

```
bool webrtc::DesktopCapturerDifferWrapper::FocusOnSelectedSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011562"></a>

## webrtc::DesktopCapturerDifferWrapper::IsOccluded

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer_differ_wrapper.h, строка 56 · prototype

```
bool webrtc::DesktopCapturerDifferWrapper::IsOccluded(const DesktopVector & pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011563"></a>

## webrtc::DesktopCapturerDifferWrapper::GetMetadata

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer_differ_wrapper.h, строка 58 · prototype

```
DesktopCaptureMetadata webrtc::DesktopCapturerDifferWrapper::GetMetadata()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011564"></a>

## webrtc::DesktopCapturerDifferWrapper::OnCaptureResult

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer_differ_wrapper.h, строка 62 · prototype

```
void webrtc::DesktopCapturerDifferWrapper::OnCaptureResult(Result result,std::unique_ptr<DesktopFrame> frame)
```

Комментарий исходника

```
DesktopCapturer::Callback interface.
```

<a id="sym-2011565"></a>

## webrtc::DesktopCapturerWrapper::DesktopCapturerWrapper

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer_wrapper.h, строка 26 · prototype

```
webrtc::DesktopCapturerWrapper::DesktopCapturerWrapper(std::unique_ptr<DesktopCapturer> base_capturer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011566"></a>

## webrtc::DesktopCapturerWrapper::Start

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer_wrapper.h, строка 31 · prototype

```
void webrtc::DesktopCapturerWrapper::Start(Callback * callback)
```

Комментарий исходника

```
DesktopCapturer implementations.
```

<a id="sym-2011567"></a>

## webrtc::DesktopCapturerWrapper::SetSharedMemoryFactory

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer_wrapper.h, строка 32 · prototype

```
void webrtc::DesktopCapturerWrapper::SetSharedMemoryFactory(std::unique_ptr<SharedMemoryFactory> shared_memory_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011568"></a>

## webrtc::DesktopCapturerWrapper::CaptureFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer_wrapper.h, строка 34 · prototype

```
void webrtc::DesktopCapturerWrapper::CaptureFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011569"></a>

## webrtc::DesktopCapturerWrapper::SetExcludedWindow

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer_wrapper.h, строка 35 · prototype

```
void webrtc::DesktopCapturerWrapper::SetExcludedWindow(WindowId window)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011570"></a>

## webrtc::DesktopCapturerWrapper::GetSourceList

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer_wrapper.h, строка 36 · prototype

```
bool webrtc::DesktopCapturerWrapper::GetSourceList(SourceList * sources)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011571"></a>

## webrtc::DesktopCapturerWrapper::SelectSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer_wrapper.h, строка 37 · prototype

```
bool webrtc::DesktopCapturerWrapper::SelectSource(SourceId id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011572"></a>

## webrtc::DesktopCapturerWrapper::FocusOnSelectedSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer_wrapper.h, строка 38 · prototype

```
bool webrtc::DesktopCapturerWrapper::FocusOnSelectedSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011573"></a>

## webrtc::DesktopCapturerWrapper::IsOccluded

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_capturer_wrapper.h, строка 39 · prototype

```
bool webrtc::DesktopCapturerWrapper::IsOccluded(const DesktopVector & pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011574"></a>

## webrtc::DesktopFrame::~DesktopFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 34 · prototype

```
webrtc::DesktopFrame::~DesktopFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011575"></a>

## webrtc::DesktopFrame::DesktopFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 36 · prototype

```
webrtc::DesktopFrame::DesktopFrame(const DesktopFrame &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011576"></a>

## webrtc::DesktopFrame::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 37 · prototype

```
DesktopFrame & webrtc::DesktopFrame::operator =(const DesktopFrame &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011577"></a>

## webrtc::DesktopFrame::rect

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 41 · prototype

```
DesktopRect webrtc::DesktopFrame::rect() const
```

Комментарий исходника

```
Returns the rectangle in full desktop coordinates to indicate it covers
the area of top_left() to top_letf() + size() / scale_factor().
```

<a id="sym-2011578"></a>

## webrtc::DesktopFrame::scale_factor

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 45 · prototype

```
float webrtc::DesktopFrame::scale_factor() const
```

Комментарий исходника

```
Returns the scale factor from DIPs to physical pixels of the frame.
Assumes same scale in both X and Y directions at present.
```

<a id="sym-2011579"></a>

## webrtc::DesktopFrame::size

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 49 · function

```
const DesktopSize & webrtc::DesktopFrame::size() const
```

Границы Ctags · строки 49–49

```
49 Возвращает size_
```

<a id="sym-2011580"></a>

## webrtc::DesktopFrame::top_left

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 54 · function

```
const DesktopVector & webrtc::DesktopFrame::top_left() const
```

Границы Ctags · строки 54–54

```
54 Возвращает top_left_
```

<a id="sym-2011581"></a>

## webrtc::DesktopFrame::set_top_left

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 55 · function

```
void webrtc::DesktopFrame::set_top_left(const DesktopVector & top_left)
```

Выполняет присваивание top_left_ из top_left. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–55

```
55 Записывает в top_left_ значение top_left
```

<a id="sym-2011582"></a>

## webrtc::DesktopFrame::stride

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 58 · function

```
int webrtc::DesktopFrame::stride() const
```

AST · строки 58–58

```
58 Возвращает stride_
```

<a id="sym-2011583"></a>

## webrtc::DesktopFrame::data

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 61 · function

```
uint8_t * webrtc::DesktopFrame::data() const
```

AST · строки 61–61

```
61 Возвращает data_
```

<a id="sym-2011584"></a>

## webrtc::DesktopFrame::shared_memory

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 66 · function

```
SharedMemory * webrtc::DesktopFrame::shared_memory() const
```

AST · строки 66–66

```
66 Возвращает shared_memory_
```

<a id="sym-2011585"></a>

## webrtc::DesktopFrame::updated_region

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 69 · function

```
const DesktopRegion & webrtc::DesktopFrame::updated_region() const
```

Границы Ctags · строки 69–69

```
69 Возвращает updated_region_
```

<a id="sym-2011586"></a>

## webrtc::DesktopFrame::mutable_updated_region

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 70 · function

```
DesktopRegion * webrtc::DesktopFrame::mutable_updated_region()
```

Применяет унарный оператор & к updated_region_ и возвращает результат.

AST · строки 70–70

```
70 Возвращает &updated_region_
```

<a id="sym-2011587"></a>

## webrtc::DesktopFrame::dpi

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 74 · function

```
const DesktopVector & webrtc::DesktopFrame::dpi() const
```

Границы Ctags · строки 74–74

```
74 Возвращает dpi_
```

<a id="sym-2011588"></a>

## webrtc::DesktopFrame::set_dpi

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 75 · function

```
void webrtc::DesktopFrame::set_dpi(const DesktopVector & dpi)
```

Выполняет присваивание dpi_ из dpi. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–75

```
75 Записывает в dpi_ значение dpi
```

<a id="sym-2011589"></a>

## webrtc::DesktopFrame::may_contain_cursor

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 81 · function

```
bool webrtc::DesktopFrame::may_contain_cursor() const
```

AST · строки 81–81

```
81 Возвращает may_contain_cursor_
```

<a id="sym-2011590"></a>

## webrtc::DesktopFrame::set_may_contain_cursor

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 82 · function

```
void webrtc::DesktopFrame::set_may_contain_cursor(bool may_contain_cursor)
```

Выполняет присваивание may_contain_cursor_ из may_contain_cursor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–84

```
83 Записывает в may_contain_cursor_ значение may_contain_cursor
```

<a id="sym-2011591"></a>

## webrtc::DesktopFrame::capture_time_ms

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 87 · function

```
int64_t webrtc::DesktopFrame::capture_time_ms() const
```

AST · строки 87–87

```
87 Возвращает capture_time_ms_
```

<a id="sym-2011592"></a>

## webrtc::DesktopFrame::set_capture_time_ms

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 88 · function

```
void webrtc::DesktopFrame::set_capture_time_ms(int64_t time_ms)
```

Выполняет присваивание capture_time_ms_ из time_ms. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–88

```
88 Записывает в capture_time_ms_ значение time_ms
```

<a id="sym-2011593"></a>

## webrtc::DesktopFrame::CopyPixelsFrom

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 92 · prototype

```
void webrtc::DesktopFrame::CopyPixelsFrom(const uint8_t * src_buffer,int src_stride,const DesktopRect & dest_rect)
```

Комментарий исходника

```
Copies pixels from a buffer or another frame. `dest_rect` rect must lay
within bounds of this frame.
```

<a id="sym-2011594"></a>

## webrtc::DesktopFrame::CopyPixelsFrom

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 95 · prototype

```
void webrtc::DesktopFrame::CopyPixelsFrom(const DesktopFrame & src_frame,const DesktopVector & src_pos,const DesktopRect & dest_rect)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011595"></a>

## webrtc::DesktopFrame::CopyIntersectingPixelsFrom

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 105 · prototype

```
bool webrtc::DesktopFrame::CopyIntersectingPixelsFrom(const DesktopFrame & src_frame,double horizontal_scale,double vertical_scale)
```

Комментарий исходника

```
Copies pixels from another frame, with the copied & overwritten regions
representing the intersection between the two frames. Returns true if
pixels were copied, or false if there's no intersection. The scale factors
represent the ratios between pixel space & offset coordinate space (e.g.
2.0 would indicate the frames are scaled down by 50% for display, so any
offset between their origins should be doubled).
```

<a id="sym-2011596"></a>

## webrtc::DesktopFrame::GetFrameDataAtPos

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 110 · prototype

```
uint8_t * webrtc::DesktopFrame::GetFrameDataAtPos(const DesktopVector & pos) const
```

Комментарий исходника

```
A helper to return the data pointer of a frame at the specified position.
```

<a id="sym-2011597"></a>

## webrtc::DesktopFrame::capturer_id

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 115 · function

```
uint32_t webrtc::DesktopFrame::capturer_id() const
```

AST · строки 115–115

```
115 Возвращает capturer_id_
```

<a id="sym-2011598"></a>

## webrtc::DesktopFrame::set_capturer_id

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 116 · function

```
void webrtc::DesktopFrame::set_capturer_id(uint32_t capturer_id)
```

Выполняет присваивание capturer_id_ из capturer_id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–116

```
116 Записывает в capturer_id_ значение capturer_id
```

<a id="sym-2011599"></a>

## webrtc::DesktopFrame::CopyFrameInfoFrom

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 123 · prototype

```
void webrtc::DesktopFrame::CopyFrameInfoFrom(const DesktopFrame & other)
```

Комментарий исходника

```
Copies various information from `other`. Anything initialized in
constructor are not copied.
This function is usually used when sharing a source DesktopFrame with
several clients: the original DesktopFrame should be kept unchanged. For
example, BasicDesktopFrame::CopyOf() and SharedDesktopFrame::Share().
```

<a id="sym-2011600"></a>

## webrtc::DesktopFrame::MoveFrameInfoFrom

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 134 · prototype

```
void webrtc::DesktopFrame::MoveFrameInfoFrom(DesktopFrame * other)
```

Комментарий исходника

```
Copies various information from `other`. Anything initialized in
constructor are not copied. Not like CopyFrameInfoFrom() function, this
function uses swap or move constructor to avoid data copy. It won't break
the `other`, but some of its information may be missing after this
operation. E.g. other->updated_region_;
This function is usually used when wrapping a DesktopFrame: the wrapper
instance takes the ownership of `other`, so other components cannot access
`other` anymore. For example, CroppedDesktopFrame and
DesktopFrameWithCursor.
```

<a id="sym-2011601"></a>

## webrtc::DesktopFrame::icc_profile

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 140 · function

```
const std::vector<uint8_t> & webrtc::DesktopFrame::icc_profile() const
```

Границы Ctags · строки 140–140

```
140 Возвращает icc_profile_
```

<a id="sym-2011602"></a>

## webrtc::DesktopFrame::set_icc_profile

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 141 · function

```
void webrtc::DesktopFrame::set_icc_profile(const std::vector<uint8_t> & icc_profile)
```

Выполняет присваивание icc_profile_ из icc_profile. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–143

```
142 Записывает в icc_profile_ значение icc_profile
```

<a id="sym-2011603"></a>

## webrtc::DesktopFrame::DesktopFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 146 · prototype

```
webrtc::DesktopFrame::DesktopFrame(DesktopSize size,int stride,uint8_t * data,SharedMemory * shared_memory)
```

Вхождение вызова · строки 146–149

```
146 В теле другой функции вызывается DesktopFrame(DesktopSize size, int stride, uint8_t* data, SharedMemory* shared_memory). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2011604"></a>

## webrtc::BasicDesktopFrame::BasicDesktopFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 174 · prototype

```
webrtc::BasicDesktopFrame::BasicDesktopFrame(DesktopSize size)
```

Комментарий исходника

```
The entire data buffer used for the frame is initialized with zeros.
```

<a id="sym-2011605"></a>

## webrtc::BasicDesktopFrame::BasicDesktopFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 178 · prototype

```
webrtc::BasicDesktopFrame::BasicDesktopFrame(const BasicDesktopFrame &)
```

Явное объявление · строки 178–178

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011606"></a>

## webrtc::BasicDesktopFrame::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 179 · prototype

```
BasicDesktopFrame & webrtc::BasicDesktopFrame::operator =(const BasicDesktopFrame &)
```

Явное объявление · строки 179–179

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011607"></a>

## webrtc::BasicDesktopFrame::CopyOf

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 183 · prototype

```
DesktopFrame * webrtc::BasicDesktopFrame::CopyOf(const DesktopFrame & frame)
```

Комментарий исходника

```
Creates a BasicDesktopFrame that contains copy of `frame`.
TODO(zijiehe): Return std::unique_ptr<DesktopFrame>
```

<a id="sym-2011608"></a>

## webrtc::SharedMemoryDesktopFrame::Create

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 192 · prototype

```
std::unique_ptr<DesktopFrame> webrtc::SharedMemoryDesktopFrame::Create(DesktopSize size,SharedMemoryFactory * shared_memory_factory)
```

Комментарий исходника

```
May return nullptr if `shared_memory_factory` failed to create a
SharedMemory instance.
`shared_memory_factory` should not be nullptr.
```

<a id="sym-2011609"></a>

## webrtc::SharedMemoryDesktopFrame::SharedMemoryDesktopFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 198 · prototype

```
webrtc::SharedMemoryDesktopFrame::SharedMemoryDesktopFrame(DesktopSize size,int stride,SharedMemory * shared_memory)
```

Комментарий исходника

```
Takes ownership of `shared_memory`.
Deprecated, use the next constructor.
```

<a id="sym-2011610"></a>

## webrtc::SharedMemoryDesktopFrame::SharedMemoryDesktopFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 203 · prototype

```
webrtc::SharedMemoryDesktopFrame::SharedMemoryDesktopFrame(DesktopSize size,int stride,std::unique_ptr<SharedMemory> shared_memory)
```

Комментарий исходника

```
Preferred.
```

<a id="sym-2011611"></a>

## webrtc::SharedMemoryDesktopFrame::SharedMemoryDesktopFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 209 · prototype

```
webrtc::SharedMemoryDesktopFrame::SharedMemoryDesktopFrame(const SharedMemoryDesktopFrame &)
```

Явное объявление · строки 209–209

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011612"></a>

## webrtc::SharedMemoryDesktopFrame::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 210 · prototype

```
SharedMemoryDesktopFrame & webrtc::SharedMemoryDesktopFrame::operator =(const SharedMemoryDesktopFrame &)
```

Явное объявление · строки 210–210

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011613"></a>

## webrtc::SharedMemoryDesktopFrame::SharedMemoryDesktopFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame.h, строка 220 · prototype

```
webrtc::SharedMemoryDesktopFrame::SharedMemoryDesktopFrame(DesktopRect rect,int stride,SharedMemory * shared_memory)
```

Комментарий исходника

```
Avoid unexpected order of parameter evaluation.
Executing both std::unique_ptr<T>::operator->() and
std::unique_ptr<T>::release() in the member initializer list is not safe.
Depends on the order of parameter evaluation,
std::unique_ptr<T>::operator->() may trigger assertion failure if it has
been evaluated after std::unique_ptr<T>::release(). By using this
constructor, std::unique_ptr<T>::operator->() won't be involved anymore.
```

<a id="sym-2011614"></a>

## webrtc::DesktopFrameGenerator::DesktopFrameGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_generator.h, строка 26 · prototype

```
webrtc::DesktopFrameGenerator::DesktopFrameGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011615"></a>

## webrtc::DesktopFrameGenerator::~DesktopFrameGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_generator.h, строка 27 · prototype

```
webrtc::DesktopFrameGenerator::~DesktopFrameGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011616"></a>

## webrtc::DesktopFrameGenerator::GetNextFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_generator.h, строка 29 · prototype

```
std::unique_ptr<DesktopFrame> webrtc::DesktopFrameGenerator::GetNextFrame(SharedMemoryFactory * factory)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011617"></a>

## webrtc::DesktopFramePainter::DesktopFramePainter

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_generator.h, строка 37 · prototype

```
webrtc::DesktopFramePainter::DesktopFramePainter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011618"></a>

## webrtc::DesktopFramePainter::~DesktopFramePainter

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_generator.h, строка 38 · prototype

```
webrtc::DesktopFramePainter::~DesktopFramePainter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011619"></a>

## webrtc::DesktopFramePainter::Paint

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_generator.h, строка 40 · prototype

```
bool webrtc::DesktopFramePainter::Paint(DesktopFrame * frame,DesktopRegion * updated_region)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011620"></a>

## webrtc::PainterDesktopFrameGenerator::PainterDesktopFrameGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_generator.h, строка 48 · prototype

```
webrtc::PainterDesktopFrameGenerator::PainterDesktopFrameGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011621"></a>

## webrtc::PainterDesktopFrameGenerator::GetNextFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_generator.h, строка 51 · prototype

```
std::unique_ptr<DesktopFrame> webrtc::PainterDesktopFrameGenerator::GetNextFrame(SharedMemoryFactory * factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011622"></a>

## webrtc::PainterDesktopFrameGenerator::size

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_generator.h, строка 56 · prototype

```
DesktopSize * webrtc::PainterDesktopFrameGenerator::size()
```

Комментарий исходника

```
Sets the size of the frame which will be returned in next GetNextFrame()
call.
```

<a id="sym-2011623"></a>

## webrtc::PainterDesktopFrameGenerator::set_return_frame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_generator.h, строка 62 · prototype

```
void webrtc::PainterDesktopFrameGenerator::set_return_frame(bool return_frame)
```

Комментарий исходника

```
Decides whether BaseDesktopFrameGenerator returns a frame in next Capture()
callback. If return_frame_ is true, BaseDesktopFrameGenerator will create a
frame according to both size_ and SharedMemoryFactory input, and uses
Paint() function to paint it.
```

<a id="sym-2011624"></a>

## webrtc::PainterDesktopFrameGenerator::set_provide_updated_region_hints

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_generator.h, строка 67 · prototype

```
void webrtc::PainterDesktopFrameGenerator::set_provide_updated_region_hints(bool provide_updated_region_hints)
```

Комментарий исходника

```
Decides whether MockScreenCapturer returns a frame with updated regions.
MockScreenCapturer will keep DesktopFrame::updated_region() empty if this
field is false.
```

<a id="sym-2011625"></a>

## webrtc::PainterDesktopFrameGenerator::set_enlarge_updated_region

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_generator.h, строка 72 · prototype

```
void webrtc::PainterDesktopFrameGenerator::set_enlarge_updated_region(bool enlarge_updated_region)
```

Комментарий исходника

```
Decides whether MockScreenCapturer randomly enlarges updated regions in the
DesktopFrame. Set this field to true to simulate an inaccurate updated
regions' return from OS APIs.
```

<a id="sym-2011626"></a>

## webrtc::PainterDesktopFrameGenerator::set_enlarge_range

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_generator.h, строка 77 · prototype

```
void webrtc::PainterDesktopFrameGenerator::set_enlarge_range(int enlarge_range)
```

Комментарий исходника

```
The range to enlarge a updated region if `enlarge_updated_region_` is true.
If this field is less than zero, it will be treated as zero, and
`enlarge_updated_region_` will be ignored.
```

<a id="sym-2011627"></a>

## webrtc::PainterDesktopFrameGenerator::set_add_random_updated_region

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_generator.h, строка 82 · prototype

```
void webrtc::PainterDesktopFrameGenerator::set_add_random_updated_region(bool add_random_updated_region)
```

Комментарий исходника

```
Decides whether BaseDesktopFrameGenerator randomly add some updated regions
in the DesktopFrame. Set this field to true to simulate an inaccurate
updated regions' return from OS APIs.
```

<a id="sym-2011628"></a>

## webrtc::PainterDesktopFrameGenerator::set_desktop_frame_painter

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_generator.h, строка 88 · prototype

```
void webrtc::PainterDesktopFrameGenerator::set_desktop_frame_painter(DesktopFramePainter * painter)
```

Комментарий исходника

```
Sets the painter object to do the real painting work, if no `painter_` has
been set to this instance, the DesktopFrame returned by GetNextFrame()
function will keep in an undefined but valid state.
PainterDesktopFrameGenerator does not take ownership of the `painter`.
```

<a id="sym-2011629"></a>

## webrtc::BlackWhiteDesktopFramePainter::BlackWhiteDesktopFramePainter

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_generator.h, строка 104 · prototype

```
webrtc::BlackWhiteDesktopFramePainter::BlackWhiteDesktopFramePainter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011630"></a>

## webrtc::BlackWhiteDesktopFramePainter::updated_region

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_generator.h, строка 110 · prototype

```
DesktopRegion * webrtc::BlackWhiteDesktopFramePainter::updated_region()
```

Комментарий исходника

```
The black regions of the frame which will be returned in next Paint()
call. BlackWhiteDesktopFramePainter will draw a white frame, with black
in the updated_region_. Each Paint() call will consume updated_region_.
```

<a id="sym-2011631"></a>

## webrtc::BlackWhiteDesktopFramePainter::Paint

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_generator.h, строка 113 · prototype

```
bool webrtc::BlackWhiteDesktopFramePainter::Paint(DesktopFrame * frame,DesktopRegion * updated_region)
```

Комментарий исходника

```
DesktopFramePainter interface.
```

<a id="sym-2011632"></a>

## webrtc::RotateDesktopFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_rotation.h, строка 34 · prototype

```
void webrtc::RotateDesktopFrame(const DesktopFrame & source,const DesktopRect & source_rect,const Rotation & rotation,const DesktopVector & target_offset,DesktopFrame * target)
```

Комментарий исходника

```
Rotates input DesktopFrame `source`, copies pixel in an unrotated rectangle
`source_rect` into the target rectangle of another DesktopFrame `target`.
Target rectangle here is the rotated `source_rect` plus `target_offset`.
`rotation` specifies `source` to `target` rotation. `source_rect` is in
`source` coordinate. `target_offset` is in `target` coordinate.
This function triggers check failure if `source` does not cover the
`source_rect`, or `target` does not cover the rotated `rect`.
```

<a id="sym-2011633"></a>

## webrtc::ReverseRotation

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_rotation.h, строка 41 · prototype

```
Rotation webrtc::ReverseRotation(Rotation rotation)
```

Комментарий исходника

```
Returns a reverse rotation of `rotation`.
```

<a id="sym-2011634"></a>

## webrtc::RotateSize

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_rotation.h, строка 44 · prototype

```
DesktopSize webrtc::RotateSize(DesktopSize size,Rotation rotation)
```

Комментарий исходника

```
Returns a rotated DesktopSize of `size`.
```

<a id="sym-2011635"></a>

## webrtc::RotateRect

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_rotation.h, строка 48 · prototype

```
DesktopRect webrtc::RotateRect(DesktopRect rect,DesktopSize size,Rotation rotation)
```

Комментарий исходника

```
Returns a rotated DesktopRect of `rect`. The `size` represents the size of
the DesktopFrame which `rect` belongs in.
```

<a id="sym-2011636"></a>

## webrtc::DesktopFrameWin::DesktopFrameWin

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_win.h, строка 28 · prototype

```
webrtc::DesktopFrameWin::DesktopFrameWin(const DesktopFrameWin &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011637"></a>

## webrtc::DesktopFrameWin::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_win.h, строка 29 · prototype

```
DesktopFrameWin & webrtc::DesktopFrameWin::operator =(const DesktopFrameWin &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011638"></a>

## webrtc::DesktopFrameWin::Create

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_win.h, строка 32 · prototype

```
std::unique_ptr<DesktopFrameWin> webrtc::DesktopFrameWin::Create(DesktopSize size,SharedMemoryFactory * shared_memory_factory,HDC hdc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011639"></a>

## webrtc::DesktopFrameWin::bitmap

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_win.h, строка 34 · function

```
HBITMAP webrtc::DesktopFrameWin::bitmap()
```

AST · строки 34–34

```
34 Возвращает bitmap_
```

<a id="sym-2011640"></a>

## webrtc::DesktopFrameWin::DesktopFrameWin

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_frame_win.h, строка 37 · prototype

```
webrtc::DesktopFrameWin::DesktopFrameWin(DesktopSize size,int stride,uint8_t * data,std::unique_ptr<SharedMemory> shared_memory,HBITMAP bitmap)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011641"></a>

## webrtc::DesktopVector::DesktopVector

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 23 · function

```
webrtc::DesktopVector::DesktopVector()
```

AST · строки 23–23

```
23 Инициализирует — : x_(0), y_(0)
23 Пустое тело функции.
```

<a id="sym-2011642"></a>

## webrtc::DesktopVector::DesktopVector

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 24 · function

```
webrtc::DesktopVector::DesktopVector(int32_t x,int32_t y)
```

AST · строки 24–24

```
24 Инициализирует — : x_(x), y_(y)
24 Пустое тело функции.
```

<a id="sym-2011643"></a>

## webrtc::DesktopVector::x

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 26 · function

```
int32_t webrtc::DesktopVector::x() const
```

AST · строки 26–26

```
26 Возвращает x_
```

<a id="sym-2011644"></a>

## webrtc::DesktopVector::y

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 27 · function

```
int32_t webrtc::DesktopVector::y() const
```

AST · строки 27–27

```
27 Возвращает y_
```

<a id="sym-2011645"></a>

## webrtc::DesktopVector::is_zero

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 28 · function

```
bool webrtc::DesktopVector::is_zero() const
```

AST · строки 28–28

```
28 Возвращает x_ == 0 && y_ == 0
```

<a id="sym-2011646"></a>

## webrtc::DesktopVector::equals

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 30 · function

```
bool webrtc::DesktopVector::equals(const DesktopVector & other) const
```

AST · строки 30–32

```
31 Возвращает x_ == other.x_ && y_ == other.y_
```

<a id="sym-2011647"></a>

## webrtc::DesktopVector::set

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 34 · function

```
void webrtc::DesktopVector::set(int32_t x,int32_t y)
```

AST · строки 34–37

```
35 Записывает в x_ значение x
36 Записывает в y_ значение y
```

<a id="sym-2011648"></a>

## webrtc::DesktopVector::add

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 39 · function

```
DesktopVector webrtc::DesktopVector::add(const DesktopVector & other) const
```

AST · строки 39–41

```
40 Возвращает DesktopVector(x() + other.x(), y() + other.y())
```

<a id="sym-2011649"></a>

## webrtc::DesktopVector::subtract

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 42 · function

```
DesktopVector webrtc::DesktopVector::subtract(const DesktopVector & other) const
```

AST · строки 42–44

```
43 Возвращает DesktopVector(x() - other.x(), y() - other.y())
```

<a id="sym-2011650"></a>

## webrtc::DesktopVector::operator -

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 46 · function

```
DesktopVector webrtc::DesktopVector::operator -() const
```

Возвращает результат DesktopVector с аргументами -x_, -y_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает DesktopVector(-x_, -y_)
```

<a id="sym-2011651"></a>

## webrtc::DesktopSize::DesktopSize

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 56 · function

```
webrtc::DesktopSize::DesktopSize()
```

AST · строки 56–56

```
56 Инициализирует — : width_(0), height_(0)
56 Пустое тело функции.
```

<a id="sym-2011652"></a>

## webrtc::DesktopSize::DesktopSize

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 57 · function

```
webrtc::DesktopSize::DesktopSize(int32_t width,int32_t height)
```

AST · строки 57–57

```
57 Инициализирует — : width_(width), height_(height)
57 Пустое тело функции.
```

<a id="sym-2011653"></a>

## webrtc::DesktopSize::width

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 59 · function

```
int32_t webrtc::DesktopSize::width() const
```

AST · строки 59–59

```
59 Возвращает width_
```

<a id="sym-2011654"></a>

## webrtc::DesktopSize::height

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 60 · function

```
int32_t webrtc::DesktopSize::height() const
```

AST · строки 60–60

```
60 Возвращает height_
```

<a id="sym-2011655"></a>

## webrtc::DesktopSize::is_empty

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 62 · function

```
bool webrtc::DesktopSize::is_empty() const
```

AST · строки 62–62

```
62 Возвращает width_ <= 0 || height_ <= 0
```

<a id="sym-2011656"></a>

## webrtc::DesktopSize::equals

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 64 · function

```
bool webrtc::DesktopSize::equals(const DesktopSize & other) const
```

AST · строки 64–66

```
65 Возвращает width_ == other.width_ && height_ == other.height_
```

<a id="sym-2011657"></a>

## webrtc::DesktopSize::set

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 68 · function

```
void webrtc::DesktopSize::set(int32_t width,int32_t height)
```

AST · строки 68–71

```
69 Записывает в width_ значение width
70 Записывает в height_ значение height
```

<a id="sym-2011658"></a>

## webrtc::DesktopRect::MakeSize

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 81 · function

```
DesktopRect webrtc::DesktopRect::MakeSize(const DesktopSize & size)
```

AST · строки 81–83

```
82 Возвращает DesktopRect(0, 0, size.width(), size.height())
```

<a id="sym-2011659"></a>

## webrtc::DesktopRect::MakeWH

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 84 · function

```
DesktopRect webrtc::DesktopRect::MakeWH(int32_t width,int32_t height)
```

Возвращает результат DesktopRect с аргументами 0, 0, width, height. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–86

```
85 Возвращает DesktopRect(0, 0, width, height)
```

<a id="sym-2011660"></a>

## webrtc::DesktopRect::MakeXYWH

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 87 · function

```
DesktopRect webrtc::DesktopRect::MakeXYWH(int32_t x,int32_t y,int32_t width,int32_t height)
```

Возвращает результат DesktopRect с аргументами x, y, x + width, y + height. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–92

```
91 Возвращает DesktopRect(x, y, x + width, y + height)
```

<a id="sym-2011661"></a>

## webrtc::DesktopRect::MakeLTRB

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 93 · function

```
DesktopRect webrtc::DesktopRect::MakeLTRB(int32_t left,int32_t top,int32_t right,int32_t bottom)
```

Возвращает результат DesktopRect с аргументами left, top, right, bottom. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–98

```
97 Возвращает DesktopRect(left, top, right, bottom)
```

<a id="sym-2011662"></a>

## webrtc::DesktopRect::MakeOriginSize

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 99 · function

```
DesktopRect webrtc::DesktopRect::MakeOriginSize(const DesktopVector & origin,const DesktopSize & size)
```

AST · строки 99–102

```
101 Возвращает MakeXYWH(origin.x(), origin.y(), size.width(), size.height())
```

<a id="sym-2011663"></a>

## webrtc::DesktopRect::DesktopRect

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 104 · function

```
webrtc::DesktopRect::DesktopRect()
```

AST · строки 104–104

```
104 Инициализирует — : left_(0), top_(0), right_(0), bottom_(0)
104 Пустое тело функции.
```

<a id="sym-2011664"></a>

## webrtc::DesktopRect::left

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 106 · function

```
int32_t webrtc::DesktopRect::left() const
```

AST · строки 106–106

```
106 Возвращает left_
```

<a id="sym-2011665"></a>

## webrtc::DesktopRect::top

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 107 · function

```
int32_t webrtc::DesktopRect::top() const
```

AST · строки 107–107

```
107 Возвращает top_
```

<a id="sym-2011666"></a>

## webrtc::DesktopRect::right

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 108 · function

```
int32_t webrtc::DesktopRect::right() const
```

AST · строки 108–108

```
108 Возвращает right_
```

<a id="sym-2011667"></a>

## webrtc::DesktopRect::bottom

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 109 · function

```
int32_t webrtc::DesktopRect::bottom() const
```

AST · строки 109–109

```
109 Возвращает bottom_
```

<a id="sym-2011668"></a>

## webrtc::DesktopRect::width

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 110 · function

```
int32_t webrtc::DesktopRect::width() const
```

AST · строки 110–110

```
110 Возвращает right_ - left_
```

<a id="sym-2011669"></a>

## webrtc::DesktopRect::height

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 111 · function

```
int32_t webrtc::DesktopRect::height() const
```

AST · строки 111–111

```
111 Возвращает bottom_ - top_
```

<a id="sym-2011670"></a>

## webrtc::DesktopRect::set_width

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 113 · function

```
void webrtc::DesktopRect::set_width(int32_t width)
```

AST · строки 113–113

```
113 Записывает в right_ значение left_ + width
```

<a id="sym-2011671"></a>

## webrtc::DesktopRect::set_height

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 114 · function

```
void webrtc::DesktopRect::set_height(int32_t height)
```

AST · строки 114–114

```
114 Записывает в bottom_ значение top_ + height
```

<a id="sym-2011672"></a>

## webrtc::DesktopRect::top_left

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 116 · function

```
DesktopVector webrtc::DesktopRect::top_left() const
```

Возвращает результат DesktopVector с аргументами left_, top_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает DesktopVector(left_, top_)
```

<a id="sym-2011673"></a>

## webrtc::DesktopRect::size

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 117 · function

```
DesktopSize webrtc::DesktopRect::size() const
```

AST · строки 117–117

```
117 Возвращает DesktopSize(width(), height())
```

<a id="sym-2011674"></a>

## webrtc::DesktopRect::is_empty

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 119 · function

```
bool webrtc::DesktopRect::is_empty() const
```

AST · строки 119–119

```
119 Возвращает left_ >= right_ || top_ >= bottom_
```

<a id="sym-2011675"></a>

## webrtc::DesktopRect::equals

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 121 · function

```
bool webrtc::DesktopRect::equals(const DesktopRect & other) const
```

AST · строки 121–124

```
122 Возвращает left_ == other.left_ && top_ == other.top_ && right_ == other.right_ && bottom_ == other.bottom_
```

<a id="sym-2011676"></a>

## webrtc::DesktopRect::Contains

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 127 · prototype

```
bool webrtc::DesktopRect::Contains(const DesktopVector & point) const
```

Комментарий исходника

```
Returns true if `point` lies within the rectangle boundaries.
```

<a id="sym-2011677"></a>

## webrtc::DesktopRect::ContainsRect

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 130 · prototype

```
bool webrtc::DesktopRect::ContainsRect(const DesktopRect & rect) const
```

Комментарий исходника

```
Returns true if `rect` lies within the boundaries of this rectangle.
```

<a id="sym-2011678"></a>

## webrtc::DesktopRect::IntersectWith

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 133 · prototype

```
void webrtc::DesktopRect::IntersectWith(const DesktopRect & rect)
```

Комментарий исходника

```
Finds intersection with `rect`.
```

<a id="sym-2011679"></a>

## webrtc::DesktopRect::UnionWith

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 137 · prototype

```
void webrtc::DesktopRect::UnionWith(const DesktopRect & rect)
```

Комментарий исходника

```
Extends the rectangle to cover `rect`. If `this` is empty, replaces `this`
with `rect`; if `rect` is empty, this function takes no effect.
```

<a id="sym-2011680"></a>

## webrtc::DesktopRect::Translate

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 140 · prototype

```
void webrtc::DesktopRect::Translate(int32_t dx,int32_t dy)
```

Комментарий исходника

```
Adds (dx, dy) to the position of the rectangle.
```

<a id="sym-2011681"></a>

## webrtc::DesktopRect::Translate

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 141 · function

```
void webrtc::DesktopRect::Translate(DesktopVector d)
```

AST · строки 141–141

```
141 Вызывает Translate(d.x(), d.y())
```

<a id="sym-2011682"></a>

## webrtc::DesktopRect::Extend

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 148 · prototype

```
void webrtc::DesktopRect::Extend(int32_t left_offset,int32_t top_offset,int32_t right_offset,int32_t bottom_offset)
```

Комментарий исходника

```
Enlarges current DesktopRect by subtracting `left_offset` and `top_offset`
from `left_` and `top_`, and adding `right_offset` and `bottom_offset` to
`right_` and `bottom_`. This function does not normalize the result, so
`left_` and `top_` may be less than zero or larger than `right_` and
`bottom_`.
```

<a id="sym-2011683"></a>

## webrtc::DesktopRect::Scale

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 155 · prototype

```
void webrtc::DesktopRect::Scale(double horizontal,double vertical)
```

Комментарий исходника

```
Scales current DesktopRect. This function does not impact the `top_` and
`left_`.
```

<a id="sym-2011684"></a>

## webrtc::DesktopRect::DesktopRect

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_geometry.h, строка 158 · function

```
webrtc::DesktopRect::DesktopRect(int32_t left,int32_t top,int32_t right,int32_t bottom)
```

AST · строки 158–159

```
159 Инициализирует — : left_(left), top_(top), right_(right), bottom_(bottom)
159 Пустое тело функции.
```

<a id="sym-2011685"></a>

## webrtc::DesktopRegion::RowSpan::RowSpan

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 35 · prototype

```
webrtc::DesktopRegion::RowSpan::RowSpan(int32_t left,int32_t right)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011686"></a>

## webrtc::DesktopRegion::RowSpan::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 38 · function

```
bool webrtc::DesktopRegion::RowSpan::operator ==(const RowSpan & that) const
```

AST · строки 38–40

```
39 Возвращает left == that.left && right == that.right
```

<a id="sym-2011687"></a>

## webrtc::DesktopRegion::Row::Row

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 51 · prototype

```
webrtc::DesktopRegion::Row::Row(const Row &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011688"></a>

## webrtc::DesktopRegion::Row::Row

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 52 · prototype

```
webrtc::DesktopRegion::Row::Row(Row &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011689"></a>

## webrtc::DesktopRegion::Row::Row

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 53 · prototype

```
webrtc::DesktopRegion::Row::Row(int32_t top,int32_t bottom)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011690"></a>

## webrtc::DesktopRegion::Row::~Row

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 54 · prototype

```
webrtc::DesktopRegion::Row::~Row()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011691"></a>

## webrtc::DesktopRegion::Iterator::Iterator

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 72 · prototype

```
webrtc::DesktopRegion::Iterator::Iterator(const DesktopRegion & target)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011692"></a>

## webrtc::DesktopRegion::Iterator::~Iterator

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 73 · prototype

```
webrtc::DesktopRegion::Iterator::~Iterator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011693"></a>

## webrtc::DesktopRegion::Iterator::IsAtEnd

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 75 · prototype

```
bool webrtc::DesktopRegion::Iterator::IsAtEnd() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011694"></a>

## webrtc::DesktopRegion::Iterator::Advance

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 76 · prototype

```
void webrtc::DesktopRegion::Iterator::Advance()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011695"></a>

## webrtc::DesktopRegion::Iterator::rect

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 78 · function

```
const DesktopRect & webrtc::DesktopRegion::Iterator::rect() const
```

Границы Ctags · строки 78–78

```
78 Возвращает rect_
```

<a id="sym-2011696"></a>

## webrtc::DesktopRegion::Iterator::UpdateCurrentRect

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 86 · prototype

```
void webrtc::DesktopRegion::Iterator::UpdateCurrentRect()
```

Комментарий исходника

```
Updates `rect_` based on the current `row_` and `row_span_`. If
`row_span_` matches spans on consecutive rows then they are also merged
into `rect_`, to generate more efficient output.
```

<a id="sym-2011697"></a>

## webrtc::DesktopRegion::DesktopRegion

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 94 · prototype

```
webrtc::DesktopRegion::DesktopRegion()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011698"></a>

## webrtc::DesktopRegion::DesktopRegion

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 95 · prototype

```
webrtc::DesktopRegion::DesktopRegion(const DesktopRect & rect)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011699"></a>

## webrtc::DesktopRegion::DesktopRegion

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 96 · prototype

```
webrtc::DesktopRegion::DesktopRegion(const DesktopRect * rects,int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011700"></a>

## webrtc::DesktopRegion::DesktopRegion

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 97 · prototype

```
webrtc::DesktopRegion::DesktopRegion(const DesktopRegion & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011701"></a>

## webrtc::DesktopRegion::~DesktopRegion

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 98 · prototype

```
webrtc::DesktopRegion::~DesktopRegion()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011702"></a>

## webrtc::DesktopRegion::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 100 · prototype

```
DesktopRegion & webrtc::DesktopRegion::operator =(const DesktopRegion & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011703"></a>

## webrtc::DesktopRegion::is_empty

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 102 · function

```
bool webrtc::DesktopRegion::is_empty() const
```

Возвращает результат rows_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает rows_.empty()
```

<a id="sym-2011704"></a>

## webrtc::DesktopRegion::Equals

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 104 · prototype

```
bool webrtc::DesktopRegion::Equals(const DesktopRegion & region) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011705"></a>

## webrtc::DesktopRegion::Clear

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 107 · prototype

```
void webrtc::DesktopRegion::Clear()
```

Комментарий исходника

```
Reset the region to be empty.
```

<a id="sym-2011706"></a>

## webrtc::DesktopRegion::SetRect

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 110 · prototype

```
void webrtc::DesktopRegion::SetRect(const DesktopRect & rect)
```

Комментарий исходника

```
Reset region to contain just `rect`.
```

<a id="sym-2011707"></a>

## webrtc::DesktopRegion::AddRect

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 113 · prototype

```
void webrtc::DesktopRegion::AddRect(const DesktopRect & rect)
```

Комментарий исходника

```
Adds specified rect(s) or region to the region.
```

<a id="sym-2011708"></a>

## webrtc::DesktopRegion::AddRects

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 114 · prototype

```
void webrtc::DesktopRegion::AddRects(const DesktopRect * rects,int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011709"></a>

## webrtc::DesktopRegion::AddRegion

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 115 · prototype

```
void webrtc::DesktopRegion::AddRegion(const DesktopRegion & region)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011710"></a>

## webrtc::DesktopRegion::Intersect

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 118 · prototype

```
void webrtc::DesktopRegion::Intersect(const DesktopRegion & region1,const DesktopRegion & region2)
```

Комментарий исходника

```
Finds intersection of two regions and stores them in the current region.
```

<a id="sym-2011711"></a>

## webrtc::DesktopRegion::IntersectWith

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 121 · prototype

```
void webrtc::DesktopRegion::IntersectWith(const DesktopRegion & region)
```

Комментарий исходника

```
Same as above but intersects content of the current region with `region`.
```

<a id="sym-2011712"></a>

## webrtc::DesktopRegion::IntersectWith

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 124 · prototype

```
void webrtc::DesktopRegion::IntersectWith(const DesktopRect & rect)
```

Комментарий исходника

```
Clips the region by the `rect`.
```

<a id="sym-2011713"></a>

## webrtc::DesktopRegion::Subtract

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 127 · prototype

```
void webrtc::DesktopRegion::Subtract(const DesktopRegion & region)
```

Комментарий исходника

```
Subtracts `region` from the current content of the region.
```

<a id="sym-2011714"></a>

## webrtc::DesktopRegion::Subtract

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 130 · prototype

```
void webrtc::DesktopRegion::Subtract(const DesktopRect & rect)
```

Комментарий исходника

```
Subtracts `rect` from the current content of the region.
```

<a id="sym-2011715"></a>

## webrtc::DesktopRegion::Translate

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 133 · prototype

```
void webrtc::DesktopRegion::Translate(int32_t dx,int32_t dy)
```

Комментарий исходника

```
Adds (dx, dy) to the position of the region.
```

<a id="sym-2011716"></a>

## webrtc::DesktopRegion::Swap

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 135 · prototype

```
void webrtc::DesktopRegion::Swap(DesktopRegion * region)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011717"></a>

## webrtc::DesktopRegion::CompareSpanLeft

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 140 · prototype

```
bool webrtc::DesktopRegion::CompareSpanLeft(const RowSpan & r,int32_t value)
```

Комментарий исходника

```
Comparison functions used for std::lower_bound(). Compare left or right
edges withs a given `value`.
```

<a id="sym-2011718"></a>

## webrtc::DesktopRegion::CompareSpanRight

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 141 · prototype

```
bool webrtc::DesktopRegion::CompareSpanRight(const RowSpan & r,int32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011719"></a>

## webrtc::DesktopRegion::AddSpanToRow

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 144 · prototype

```
void webrtc::DesktopRegion::AddSpanToRow(Row * row,int32_t left,int32_t right)
```

Комментарий исходника

```
Adds a new span to the row, coalescing spans if necessary.
```

<a id="sym-2011720"></a>

## webrtc::DesktopRegion::IsSpanInRow

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 147 · prototype

```
bool webrtc::DesktopRegion::IsSpanInRow(const Row & row,const RowSpan & rect)
```

Комментарий исходника

```
Returns true if the `span` exists in the given `row`.
```

<a id="sym-2011721"></a>

## webrtc::DesktopRegion::IntersectRows

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 150 · prototype

```
void webrtc::DesktopRegion::IntersectRows(const RowSpanSet & set1,const RowSpanSet & set2,RowSpanSet * output)
```

Комментарий исходника

```
Calculates the intersection of two sets of spans.
```

<a id="sym-2011722"></a>

## webrtc::DesktopRegion::SubtractRows

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 154 · prototype

```
void webrtc::DesktopRegion::SubtractRows(const RowSpanSet & set_a,const RowSpanSet & set_b,RowSpanSet * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011723"></a>

## webrtc::DesktopRegion::MergeWithPrecedingRow

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/desktop_region.h, строка 162 · prototype

```
void webrtc::DesktopRegion::MergeWithPrecedingRow(Rows::iterator row)
```

Комментарий исходника

```
Merges `row` with the row above it if they contain the same spans. Doesn't
do anything if called with `row` set to rows_.begin() (i.e. first row of
the region). If the rows were merged `row` remains a valid iterator to the
merged row.
```

<a id="sym-2011724"></a>

## webrtc::VectorDifference

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/differ_block.h, строка 27 · prototype

```
bool webrtc::VectorDifference(const uint8_t * image1,const uint8_t * image2)
```

Комментарий исходника

```
Low level function to compare 2 vectors of pixels of size kBlockSize. Returns
whether the blocks differ.
```

<a id="sym-2011725"></a>

## webrtc::BlockDifference

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/differ_block.h, строка 31 · prototype

```
bool webrtc::BlockDifference(const uint8_t * image1,const uint8_t * image2,int height,int stride)
```

Комментарий исходника

```
Low level function to compare 2 blocks of pixels of size
(kBlockSize, `height`).  Returns whether the blocks differ.
```

<a id="sym-2011726"></a>

## webrtc::BlockDifference

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/differ_block.h, строка 38 · prototype

```
bool webrtc::BlockDifference(const uint8_t * image1,const uint8_t * image2,int stride)
```

Комментарий исходника

```
Low level function to compare 2 blocks of pixels of size
(kBlockSize, kBlockSize).  Returns whether the blocks differ.
```

<a id="sym-2011727"></a>

## webrtc::VectorDifference_SSE2_W16

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/differ_vector_sse2.h, строка 22 · prototype

```
bool webrtc::VectorDifference_SSE2_W16(const uint8_t * image1,const uint8_t * image2)
```

Комментарий исходника

```
Find vector difference of dimension 16.
```

<a id="sym-2011728"></a>

## webrtc::VectorDifference_SSE2_W32

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/differ_vector_sse2.h, строка 26 · prototype

```
bool webrtc::VectorDifference_SSE2_W32(const uint8_t * image1,const uint8_t * image2)
```

Комментарий исходника

```
Find vector difference of dimension 32.
```

<a id="sym-2011729"></a>

## webrtc::FakeDesktopCapturer::FakeDesktopCapturer

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/fake_desktop_capturer.h, строка 36 · prototype

```
webrtc::FakeDesktopCapturer::FakeDesktopCapturer()
```

Вхождение вызова · строки 36–36

```
36 В теле другой функции вызывается FakeDesktopCapturer(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2011730"></a>

## webrtc::FakeDesktopCapturer::set_result

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/fake_desktop_capturer.h, строка 40 · prototype

```
void webrtc::FakeDesktopCapturer::set_result(DesktopCapturer::Result result)
```

Комментарий исходника

```
Decides the result which will be returned in next Capture() callback.
```

<a id="sym-2011731"></a>

## webrtc::FakeDesktopCapturer::set_frame_generator

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/fake_desktop_capturer.h, строка 44 · prototype

```
void webrtc::FakeDesktopCapturer::set_frame_generator(DesktopFrameGenerator * generator)
```

Комментарий исходника

```
Uses the `generator` provided as DesktopFrameGenerator, FakeDesktopCapturer
does not take the ownership of `generator`.
```

<a id="sym-2011732"></a>

## webrtc::FakeDesktopCapturer::num_frames_captured

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/fake_desktop_capturer.h, строка 48 · prototype

```
int webrtc::FakeDesktopCapturer::num_frames_captured() const
```

Комментарий исходника

```
Count of DesktopFrame(s) have been returned by this instance. This field
would never be negative.
```

<a id="sym-2011733"></a>

## webrtc::FakeDesktopCapturer::num_capture_attempts

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/fake_desktop_capturer.h, строка 52 · prototype

```
int webrtc::FakeDesktopCapturer::num_capture_attempts() const
```

Комментарий исходника

```
Count of CaptureFrame() calls have been made. This field would never be
negative.
```

<a id="sym-2011734"></a>

## webrtc::FakeDesktopCapturer::Start

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/fake_desktop_capturer.h, строка 55 · prototype

```
void webrtc::FakeDesktopCapturer::Start(DesktopCapturer::Callback * callback)
```

Комментарий исходника

```
DesktopCapturer interface
```

<a id="sym-2011735"></a>

## webrtc::FakeDesktopCapturer::CaptureFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/fake_desktop_capturer.h, строка 56 · prototype

```
void webrtc::FakeDesktopCapturer::CaptureFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011736"></a>

## webrtc::FakeDesktopCapturer::SetSharedMemoryFactory

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/fake_desktop_capturer.h, строка 57 · prototype

```
void webrtc::FakeDesktopCapturer::SetSharedMemoryFactory(std::unique_ptr<SharedMemoryFactory> shared_memory_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011737"></a>

## webrtc::FakeDesktopCapturer::GetSourceList

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/fake_desktop_capturer.h, строка 59 · prototype

```
bool webrtc::FakeDesktopCapturer::GetSourceList(DesktopCapturer::SourceList * sources)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011738"></a>

## webrtc::FakeDesktopCapturer::SelectSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/fake_desktop_capturer.h, строка 60 · prototype

```
bool webrtc::FakeDesktopCapturer::SelectSource(DesktopCapturer::SourceId id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011739"></a>

## webrtc::FallbackDesktopCapturerWrapper::FallbackDesktopCapturerWrapper

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/fallback_desktop_capturer_wrapper.h, строка 34 · prototype

```
webrtc::FallbackDesktopCapturerWrapper::FallbackDesktopCapturerWrapper(std::unique_ptr<DesktopCapturer> main_capturer,std::unique_ptr<DesktopCapturer> secondary_capturer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011740"></a>

## webrtc::FallbackDesktopCapturerWrapper::Start

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/fallback_desktop_capturer_wrapper.h, строка 40 · prototype

```
void webrtc::FallbackDesktopCapturerWrapper::Start(DesktopCapturer::Callback * callback)
```

Комментарий исходника

```
DesktopCapturer interface.
```

<a id="sym-2011741"></a>

## webrtc::FallbackDesktopCapturerWrapper::SetSharedMemoryFactory

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/fallback_desktop_capturer_wrapper.h, строка 41 · prototype

```
void webrtc::FallbackDesktopCapturerWrapper::SetSharedMemoryFactory(std::unique_ptr<SharedMemoryFactory> shared_memory_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011742"></a>

## webrtc::FallbackDesktopCapturerWrapper::CaptureFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/fallback_desktop_capturer_wrapper.h, строка 43 · prototype

```
void webrtc::FallbackDesktopCapturerWrapper::CaptureFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011743"></a>

## webrtc::FallbackDesktopCapturerWrapper::SetExcludedWindow

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/fallback_desktop_capturer_wrapper.h, строка 44 · prototype

```
void webrtc::FallbackDesktopCapturerWrapper::SetExcludedWindow(WindowId window)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011744"></a>

## webrtc::FallbackDesktopCapturerWrapper::GetSourceList

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/fallback_desktop_capturer_wrapper.h, строка 45 · prototype

```
bool webrtc::FallbackDesktopCapturerWrapper::GetSourceList(SourceList * sources)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011745"></a>

## webrtc::FallbackDesktopCapturerWrapper::SelectSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/fallback_desktop_capturer_wrapper.h, строка 46 · prototype

```
bool webrtc::FallbackDesktopCapturerWrapper::SelectSource(SourceId id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011746"></a>

## webrtc::FallbackDesktopCapturerWrapper::FocusOnSelectedSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/fallback_desktop_capturer_wrapper.h, строка 47 · prototype

```
bool webrtc::FallbackDesktopCapturerWrapper::FocusOnSelectedSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011747"></a>

## webrtc::FallbackDesktopCapturerWrapper::IsOccluded

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/fallback_desktop_capturer_wrapper.h, строка 48 · prototype

```
bool webrtc::FallbackDesktopCapturerWrapper::IsOccluded(const DesktopVector & pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011748"></a>

## webrtc::FallbackDesktopCapturerWrapper::OnCaptureResult

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/fallback_desktop_capturer_wrapper.h, строка 52 · prototype

```
void webrtc::FallbackDesktopCapturerWrapper::OnCaptureResult(Result result,std::unique_ptr<DesktopFrame> frame)
```

Комментарий исходника

```
DesktopCapturer::Callback interface.
```

<a id="sym-2011749"></a>

## webrtc::FullScreenApplicationHandler::~FullScreenApplicationHandler

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/full_screen_application_handler.h, строка 26 · function

```
webrtc::FullScreenApplicationHandler::~FullScreenApplicationHandler()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-2011750"></a>

## webrtc::FullScreenApplicationHandler::FullScreenApplicationHandler

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/full_screen_application_handler.h, строка 28 · prototype

```
webrtc::FullScreenApplicationHandler::FullScreenApplicationHandler(const FullScreenApplicationHandler &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011751"></a>

## webrtc::FullScreenApplicationHandler::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/full_screen_application_handler.h, строка 29 · prototype

```
FullScreenApplicationHandler & webrtc::FullScreenApplicationHandler::operator =(const FullScreenApplicationHandler &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011752"></a>

## webrtc::FullScreenApplicationHandler::FullScreenApplicationHandler

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/full_screen_application_handler.h, строка 32 · prototype

```
webrtc::FullScreenApplicationHandler::FullScreenApplicationHandler(DesktopCapturer::SourceId sourceId)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011753"></a>

## webrtc::FullScreenApplicationHandler::FindFullScreenWindow

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/full_screen_application_handler.h, строка 36 · prototype

```
DesktopCapturer::SourceId webrtc::FullScreenApplicationHandler::FindFullScreenWindow(const DesktopCapturer::SourceList & window_list,int64_t timestamp) const
```

Комментарий исходника

```
Returns the full-screen window in place of the original window if all the
criteria are met, or 0 if no such window found.
```

<a id="sym-2011754"></a>

## webrtc::FullScreenApplicationHandler::GetSourceId

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/full_screen_application_handler.h, строка 42 · prototype

```
DesktopCapturer::SourceId webrtc::FullScreenApplicationHandler::GetSourceId() const
```

Комментарий исходника

```
Returns source id of original window associated with
FullScreenApplicationHandler
```

<a id="sym-2011755"></a>

## webrtc::FullScreenWindowDetector::FullScreenWindowDetector

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/full_screen_window_detector.h, строка 42 · prototype

```
webrtc::FullScreenWindowDetector::FullScreenWindowDetector(ApplicationHandlerFactory application_handler_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011756"></a>

## webrtc::FullScreenWindowDetector::FullScreenWindowDetector

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/full_screen_window_detector.h, строка 45 · prototype

```
webrtc::FullScreenWindowDetector::FullScreenWindowDetector(const FullScreenWindowDetector &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011757"></a>

## webrtc::FullScreenWindowDetector::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/full_screen_window_detector.h, строка 46 · prototype

```
FullScreenWindowDetector & webrtc::FullScreenWindowDetector::operator =(const FullScreenWindowDetector &)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011758"></a>

## webrtc::FullScreenWindowDetector::FindFullScreenWindow

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/full_screen_window_detector.h, строка 51 · prototype

```
DesktopCapturer::SourceId webrtc::FullScreenWindowDetector::FindFullScreenWindow(DesktopCapturer::SourceId original_source_id)
```

Комментарий исходника

```
Returns the full-screen window in place of the original window if all the
criteria provided by FullScreenApplicationHandler are met, or 0 if no such
window found.
```

<a id="sym-2011759"></a>

## webrtc::FullScreenWindowDetector::UpdateWindowListIfNeeded

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/full_screen_window_detector.h, строка 56 · prototype

```
void webrtc::FullScreenWindowDetector::UpdateWindowListIfNeeded(DesktopCapturer::SourceId original_source_id,rtc::FunctionView<bool (DesktopCapturer::SourceList *)> get_sources)
```

Комментарий исходника

```
The caller should call this function periodically, implementation will
update internal state no often than twice per second
```

<a id="sym-2011760"></a>

## webrtc::FullScreenWindowDetector::CreateFullScreenWindowDetector

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/full_screen_window_detector.h, строка 61 · prototype

```
rtc::scoped_refptr<FullScreenWindowDetector> webrtc::FullScreenWindowDetector::CreateFullScreenWindowDetector()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011761"></a>

## webrtc::FullScreenWindowDetector::CreateApplicationHandlerIfNeeded

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/full_screen_window_detector.h, строка 67 · prototype

```
void webrtc::FullScreenWindowDetector::CreateApplicationHandlerIfNeeded(DesktopCapturer::SourceId source_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011762"></a>

## webrtc::MacDisplayConfiguration::MacDisplayConfiguration

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_configuration.h, строка 25 · prototype

```
webrtc::MacDisplayConfiguration::MacDisplayConfiguration()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011763"></a>

## webrtc::MacDisplayConfiguration::MacDisplayConfiguration

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_configuration.h, строка 26 · prototype

```
webrtc::MacDisplayConfiguration::MacDisplayConfiguration(const MacDisplayConfiguration & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011764"></a>

## webrtc::MacDisplayConfiguration::MacDisplayConfiguration

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_configuration.h, строка 27 · prototype

```
webrtc::MacDisplayConfiguration::MacDisplayConfiguration(MacDisplayConfiguration && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011765"></a>

## webrtc::MacDisplayConfiguration::~MacDisplayConfiguration

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_configuration.h, строка 28 · prototype

```
webrtc::MacDisplayConfiguration::~MacDisplayConfiguration()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011766"></a>

## webrtc::MacDisplayConfiguration::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_configuration.h, строка 30 · prototype

```
MacDisplayConfiguration & webrtc::MacDisplayConfiguration::operator =(const MacDisplayConfiguration & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011767"></a>

## webrtc::MacDisplayConfiguration::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_configuration.h, строка 31 · prototype

```
MacDisplayConfiguration & webrtc::MacDisplayConfiguration::operator =(MacDisplayConfiguration && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011768"></a>

## webrtc::MacDesktopConfiguration::MacDesktopConfiguration

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_configuration.h, строка 56 · prototype

```
webrtc::MacDesktopConfiguration::MacDesktopConfiguration()
```

Вхождение вызова · строки 56–56

```
56 В теле другой функции вызывается MacDesktopConfiguration(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2011769"></a>

## webrtc::MacDesktopConfiguration::MacDesktopConfiguration

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_configuration.h, строка 57 · prototype

```
webrtc::MacDesktopConfiguration::MacDesktopConfiguration(const MacDesktopConfiguration & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011770"></a>

## webrtc::MacDesktopConfiguration::MacDesktopConfiguration

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_configuration.h, строка 58 · prototype

```
webrtc::MacDesktopConfiguration::MacDesktopConfiguration(MacDesktopConfiguration && other)
```

Вхождение вызова · строки 58–58

```
58 В теле другой функции вызывается MacDesktopConfiguration(MacDesktopConfiguration&& other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2011771"></a>

## webrtc::MacDesktopConfiguration::~MacDesktopConfiguration

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_configuration.h, строка 59 · prototype

```
webrtc::MacDesktopConfiguration::~MacDesktopConfiguration()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011772"></a>

## webrtc::MacDesktopConfiguration::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_configuration.h, строка 61 · prototype

```
MacDesktopConfiguration & webrtc::MacDesktopConfiguration::operator =(const MacDesktopConfiguration & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011773"></a>

## webrtc::MacDesktopConfiguration::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_configuration.h, строка 62 · prototype

```
MacDesktopConfiguration & webrtc::MacDesktopConfiguration::operator =(MacDesktopConfiguration && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011774"></a>

## webrtc::MacDesktopConfiguration::GetCurrent

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_configuration.h, строка 69 · prototype

```
MacDesktopConfiguration webrtc::MacDesktopConfiguration::GetCurrent(Origin origin)
```

Комментарий исходника

```
Returns the desktop & display configurations.
If BottomLeftOrigin is used, the output is in Cocoa-style "bottom-up"
(the origin is the bottom-left of the primary monitor, and coordinates
increase as you move up the screen). Otherwise, the configuration will be
converted to follow top-left coordinate system as Windows and X11.
```

<a id="sym-2011775"></a>

## webrtc::MacDesktopConfiguration::Equals

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_configuration.h, строка 72 · prototype

```
bool webrtc::MacDesktopConfiguration::Equals(const MacDesktopConfiguration & other)
```

Комментарий исходника

```
Returns true if the given desktop configuration equals this one.
```

<a id="sym-2011776"></a>

## webrtc::MacDesktopConfiguration::FindDisplayConfigurationById

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_configuration.h, строка 77 · prototype

```
const MacDisplayConfiguration * webrtc::MacDesktopConfiguration::FindDisplayConfigurationById(CGDirectDisplayID id)
```

Комментарий исходника

```
If `id` corresponds to the built-in display, return its configuration,
otherwise return the configuration for the display with the specified id,
or nullptr if no such display exists.
```

<a id="sym-2011777"></a>

## webrtc::DesktopConfigurationMonitor::DesktopConfigurationMonitor

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_configuration_monitor.h, строка 30 · prototype

```
webrtc::DesktopConfigurationMonitor::DesktopConfigurationMonitor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011778"></a>

## webrtc::DesktopConfigurationMonitor::~DesktopConfigurationMonitor

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_configuration_monitor.h, строка 31 · prototype

```
webrtc::DesktopConfigurationMonitor::~DesktopConfigurationMonitor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011779"></a>

## webrtc::DesktopConfigurationMonitor::DesktopConfigurationMonitor

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_configuration_monitor.h, строка 33 · prototype

```
webrtc::DesktopConfigurationMonitor::DesktopConfigurationMonitor(const DesktopConfigurationMonitor &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011780"></a>

## webrtc::DesktopConfigurationMonitor::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_configuration_monitor.h, строка 34 · prototype

```
DesktopConfigurationMonitor & webrtc::DesktopConfigurationMonitor::operator =(const DesktopConfigurationMonitor &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011781"></a>

## webrtc::DesktopConfigurationMonitor::desktop_configuration

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_configuration_monitor.h, строка 38 · prototype

```
MacDesktopConfiguration webrtc::DesktopConfigurationMonitor::desktop_configuration()
```

Комментарий исходника

```
Returns the current desktop configuration.
```

<a id="sym-2011782"></a>

## webrtc::DesktopConfigurationMonitor::DisplaysReconfiguredCallback

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_configuration_monitor.h, строка 41 · prototype

```
void webrtc::DesktopConfigurationMonitor::DisplaysReconfiguredCallback(CGDirectDisplayID display,CGDisplayChangeSummaryFlags flags,void * user_parameter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011783"></a>

## webrtc::DesktopConfigurationMonitor::DisplaysReconfigured

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_configuration_monitor.h, строка 44 · prototype

```
void webrtc::DesktopConfigurationMonitor::DisplaysReconfigured(CGDirectDisplayID display,CGDisplayChangeSummaryFlags flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011784"></a>

## webrtc::DesktopFrameCGImage::CreateForDisplay

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_frame_cgimage.h, строка 27 · prototype

```
std::unique_ptr<DesktopFrameCGImage> webrtc::DesktopFrameCGImage::CreateForDisplay(CGDirectDisplayID display_id)
```

Комментарий исходника

```
Create an image containing a snapshot of the display at the time this is
being called.
```

<a id="sym-2011785"></a>

## webrtc::DesktopFrameCGImage::CreateForWindow

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_frame_cgimage.h, строка 33 · prototype

```
std::unique_ptr<DesktopFrameCGImage> webrtc::DesktopFrameCGImage::CreateForWindow(CGWindowID window_id)
```

Комментарий исходника

```
Create an image containing a snaphot of the given window at the time this
is being called. This also works when the window is overlapped or in
another workspace.
```

<a id="sym-2011786"></a>

## webrtc::DesktopFrameCGImage::DesktopFrameCGImage

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_frame_cgimage.h, строка 38 · prototype

```
webrtc::DesktopFrameCGImage::DesktopFrameCGImage(const DesktopFrameCGImage &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011787"></a>

## webrtc::DesktopFrameCGImage::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_frame_cgimage.h, строка 39 · prototype

```
DesktopFrameCGImage & webrtc::DesktopFrameCGImage::operator =(const DesktopFrameCGImage &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011788"></a>

## webrtc::DesktopFrameCGImage::CreateFromCGImage

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_frame_cgimage.h, строка 42 · prototype

```
std::unique_ptr<DesktopFrameCGImage> webrtc::DesktopFrameCGImage::CreateFromCGImage(rtc::ScopedCFTypeRef<CGImageRef> cg_image)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011789"></a>

## webrtc::DesktopFrameCGImage::DesktopFrameCGImage

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_frame_cgimage.h, строка 46 · prototype

```
webrtc::DesktopFrameCGImage::DesktopFrameCGImage(DesktopSize size,int stride,uint8_t * data,rtc::ScopedCFTypeRef<CGImageRef> cg_image,rtc::ScopedCFTypeRef<CFDataRef> cg_data)
```

Комментарий исходника

```
This constructor expects `cg_image` to hold a non-null CGImageRef.
```

<a id="sym-2011790"></a>

## webrtc::DesktopFrameIOSurface::Wrap

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_frame_iosurface.h, строка 28 · prototype

```
std::unique_ptr<DesktopFrameIOSurface> webrtc::DesktopFrameIOSurface::Wrap(rtc::ScopedCFTypeRef<IOSurfaceRef> io_surface)
```

Комментарий исходника

```
Lock an IOSurfaceRef containing a snapshot of a display. Return NULL if
failed to lock.
```

<a id="sym-2011791"></a>

## webrtc::DesktopFrameIOSurface::DesktopFrameIOSurface

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_frame_iosurface.h, строка 33 · prototype

```
webrtc::DesktopFrameIOSurface::DesktopFrameIOSurface(const DesktopFrameIOSurface &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011792"></a>

## webrtc::DesktopFrameIOSurface::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_frame_iosurface.h, строка 34 · prototype

```
DesktopFrameIOSurface & webrtc::DesktopFrameIOSurface::operator =(const DesktopFrameIOSurface &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011793"></a>

## webrtc::DesktopFrameIOSurface::DesktopFrameIOSurface

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_frame_iosurface.h, строка 38 · prototype

```
webrtc::DesktopFrameIOSurface::DesktopFrameIOSurface(rtc::ScopedCFTypeRef<IOSurfaceRef> io_surface)
```

Комментарий исходника

```
This constructor expects `io_surface` to hold a non-null IOSurfaceRef.
```

<a id="sym-2011794"></a>

## webrtc::DesktopFrameProvider::DesktopFrameProvider

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_frame_provider.h, строка 28 · prototype

```
webrtc::DesktopFrameProvider::DesktopFrameProvider(bool allow_iosurface)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011795"></a>

## webrtc::DesktopFrameProvider::~DesktopFrameProvider

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_frame_provider.h, строка 29 · prototype

```
webrtc::DesktopFrameProvider::~DesktopFrameProvider()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011796"></a>

## webrtc::DesktopFrameProvider::DesktopFrameProvider

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_frame_provider.h, строка 31 · prototype

```
webrtc::DesktopFrameProvider::DesktopFrameProvider(const DesktopFrameProvider &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011797"></a>

## webrtc::DesktopFrameProvider::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_frame_provider.h, строка 32 · prototype

```
DesktopFrameProvider & webrtc::DesktopFrameProvider::operator =(const DesktopFrameProvider &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011798"></a>

## webrtc::DesktopFrameProvider::TakeLatestFrameForDisplay

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_frame_provider.h, строка 38 · prototype

```
std::unique_ptr<DesktopFrame> webrtc::DesktopFrameProvider::TakeLatestFrameForDisplay(CGDirectDisplayID display_id)
```

Комментарий исходника

```
The caller takes ownership of the returned desktop frame. Otherwise
returns null if `display_id` is invalid or not ready. Note that this
function does not remove the frame from the internal container. Caller
has to call the Release function.
```

<a id="sym-2011799"></a>

## webrtc::DesktopFrameProvider::InvalidateIOSurface

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_frame_provider.h, строка 43 · prototype

```
void webrtc::DesktopFrameProvider::InvalidateIOSurface(CGDirectDisplayID display_id,rtc::ScopedCFTypeRef<IOSurfaceRef> io_surface)
```

Комментарий исходника

```
OS sends the latest IOSurfaceRef through
CGDisplayStreamFrameAvailableHandler callback; we store it here.
```

<a id="sym-2011800"></a>

## webrtc::DesktopFrameProvider::Release

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/desktop_frame_provider.h, строка 47 · prototype

```
void webrtc::DesktopFrameProvider::Release()
```

Комментарий исходника

```
Expected to be called before stopping the CGDisplayStreamRef streams.
```

<a id="sym-2011801"></a>

## webrtc::CreateFullScreenMacApplicationHandler

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/full_screen_mac_application_handler.h, строка 20 · prototype

```
std::unique_ptr<FullScreenApplicationHandler> webrtc::CreateFullScreenMacApplicationHandler(DesktopCapturer::SourceId sourceId)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011802"></a>

## webrtc::ScreenCapturerMac::ScreenCapturerMac

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/screen_capturer_mac.h, строка 39 · prototype

```
webrtc::ScreenCapturerMac::ScreenCapturerMac(rtc::scoped_refptr<DesktopConfigurationMonitor> desktop_config_monitor,bool detect_updated_region,bool allow_iosurface)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011803"></a>

## webrtc::ScreenCapturerMac::ScreenCapturerMac

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/screen_capturer_mac.h, строка 45 · prototype

```
webrtc::ScreenCapturerMac::ScreenCapturerMac(const ScreenCapturerMac &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011804"></a>

## webrtc::ScreenCapturerMac::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/screen_capturer_mac.h, строка 46 · prototype

```
ScreenCapturerMac & webrtc::ScreenCapturerMac::operator =(const ScreenCapturerMac &)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011805"></a>

## webrtc::ScreenCapturerMac::Init

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/screen_capturer_mac.h, строка 49 · prototype

```
bool webrtc::ScreenCapturerMac::Init()
```

Комментарий исходника

```
TODO(julien.isorce): Remove Init() or make it private.
```

<a id="sym-2011806"></a>

## webrtc::ScreenCapturerMac::Start

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/screen_capturer_mac.h, строка 52 · prototype

```
void webrtc::ScreenCapturerMac::Start(Callback * callback)
```

Комментарий исходника

```
DesktopCapturer interface.
```

<a id="sym-2011807"></a>

## webrtc::ScreenCapturerMac::CaptureFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/screen_capturer_mac.h, строка 53 · prototype

```
void webrtc::ScreenCapturerMac::CaptureFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011808"></a>

## webrtc::ScreenCapturerMac::SetExcludedWindow

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/screen_capturer_mac.h, строка 54 · prototype

```
void webrtc::ScreenCapturerMac::SetExcludedWindow(WindowId window)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011809"></a>

## webrtc::ScreenCapturerMac::GetSourceList

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/screen_capturer_mac.h, строка 55 · prototype

```
bool webrtc::ScreenCapturerMac::GetSourceList(SourceList * screens)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011810"></a>

## webrtc::ScreenCapturerMac::SelectSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/screen_capturer_mac.h, строка 56 · prototype

```
bool webrtc::ScreenCapturerMac::SelectSource(SourceId id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011811"></a>

## webrtc::ScreenCapturerMac::CgBlit

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/screen_capturer_mac.h, строка 60 · prototype

```
bool webrtc::ScreenCapturerMac::CgBlit(const DesktopFrame & frame,const DesktopRegion & region)
```

Комментарий исходника

```
Returns false if the selected screen is no longer valid.
```

<a id="sym-2011812"></a>

## webrtc::ScreenCapturerMac::ScreenConfigurationChanged

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/screen_capturer_mac.h, строка 63 · prototype

```
void webrtc::ScreenCapturerMac::ScreenConfigurationChanged()
```

Комментарий исходника

```
Called when the screen configuration is changed.
```

<a id="sym-2011813"></a>

## webrtc::ScreenCapturerMac::RegisterRefreshAndMoveHandlers

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/screen_capturer_mac.h, строка 65 · prototype

```
bool webrtc::ScreenCapturerMac::RegisterRefreshAndMoveHandlers()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011814"></a>

## webrtc::ScreenCapturerMac::UnregisterRefreshAndMoveHandlers

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/screen_capturer_mac.h, строка 66 · prototype

```
void webrtc::ScreenCapturerMac::UnregisterRefreshAndMoveHandlers()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011815"></a>

## webrtc::ScreenCapturerMac::ScreenRefresh

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/screen_capturer_mac.h, строка 68 · prototype

```
void webrtc::ScreenCapturerMac::ScreenRefresh(CGDirectDisplayID display_id,CGRectCount count,const CGRect * rect_array,DesktopVector display_origin,IOSurfaceRef io_surface)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011816"></a>

## webrtc::ScreenCapturerMac::ReleaseBuffers

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/screen_capturer_mac.h, строка 73 · prototype

```
void webrtc::ScreenCapturerMac::ReleaseBuffers()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011817"></a>

## webrtc::ScreenCapturerMac::CreateFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/screen_capturer_mac.h, строка 75 · prototype

```
std::unique_ptr<DesktopFrame> webrtc::ScreenCapturerMac::CreateFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011818"></a>

## webrtc::GetWindowList

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/window_list_utils.h, строка 31 · prototype

```
bool webrtc::GetWindowList(rtc::FunctionView<bool (CFDictionaryRef)> on_window,bool ignore_minimized,bool only_zero_layer)
```

Комментарий исходника

```
Iterates all on-screen windows in decreasing z-order and sends them
one-by-one to `on_window` function. If `on_window` returns false, this
function returns immediately. GetWindowList() returns false if native APIs
failed. Menus, dock (if `only_zero_layer`), minimized windows (if
`ignore_minimized` is true) and any windows which do not have a valid window
id or title will be ignored.
```

<a id="sym-2011819"></a>

## webrtc::GetWindowList

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/window_list_utils.h, строка 36 · prototype

```
bool webrtc::GetWindowList(DesktopCapturer::SourceList * windows,bool ignore_minimized,bool only_zero_layer)
```

Комментарий исходника

```
Another helper function to get the on-screen windows.
```

<a id="sym-2011820"></a>

## webrtc::IsWindowFullScreen

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/window_list_utils.h, строка 41 · prototype

```
bool webrtc::IsWindowFullScreen(const MacDesktopConfiguration & desktop_config,CFDictionaryRef window)
```

Комментарий исходника

```
Returns true if the window is occupying a full screen.
```

<a id="sym-2011821"></a>

## webrtc::IsWindowFullScreen

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/window_list_utils.h, строка 45 · prototype

```
bool webrtc::IsWindowFullScreen(const MacDesktopConfiguration & desktop_config,CGWindowID id)
```

Комментарий исходника

```
Returns true if the window is occupying a full screen.
```

<a id="sym-2011822"></a>

## webrtc::IsWindowOnScreen

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/window_list_utils.h, строка 50 · prototype

```
bool webrtc::IsWindowOnScreen(CFDictionaryRef window)
```

Комментарий исходника

```
Returns true if the `window` is on screen. This function returns false if
native APIs fail.
```

<a id="sym-2011823"></a>

## webrtc::IsWindowOnScreen

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/window_list_utils.h, строка 54 · prototype

```
bool webrtc::IsWindowOnScreen(CGWindowID id)
```

Комментарий исходника

```
Returns true if the window is on screen. This function returns false if
native APIs fail or `id` cannot be found.
```

<a id="sym-2011824"></a>

## webrtc::GetWindowTitle

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/window_list_utils.h, строка 58 · prototype

```
std::string webrtc::GetWindowTitle(CFDictionaryRef window)
```

Комментарий исходника

```
Returns utf-8 encoded title of `window`. If `window` is not a window or no
valid title can be retrieved, this function returns an empty string.
```

<a id="sym-2011825"></a>

## webrtc::GetWindowTitle

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/window_list_utils.h, строка 62 · prototype

```
std::string webrtc::GetWindowTitle(CGWindowID id)
```

Комментарий исходника

```
Returns utf-8 encoded title of window `id`. If `id` cannot be found or no
valid title can be retrieved, this function returns an empty string.
```

<a id="sym-2011826"></a>

## webrtc::GetWindowOwnerName

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/window_list_utils.h, строка 66 · prototype

```
std::string webrtc::GetWindowOwnerName(CFDictionaryRef window)
```

Комментарий исходника

```
Returns utf-8 encoded owner name of `window`. If `window` is not a window or
if no valid owner name can be retrieved, returns an empty string.
```

<a id="sym-2011827"></a>

## webrtc::GetWindowOwnerName

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/window_list_utils.h, строка 70 · prototype

```
std::string webrtc::GetWindowOwnerName(CGWindowID id)
```

Комментарий исходника

```
Returns utf-8 encoded owner name of the given window `id`. If `id` cannot be
found or if no valid owner name can be retrieved, returns an empty string.
```

<a id="sym-2011828"></a>

## webrtc::GetWindowId

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/window_list_utils.h, строка 74 · prototype

```
WindowId webrtc::GetWindowId(CFDictionaryRef window)
```

Комментарий исходника

```
Returns id of `window`. If `window` is not a window or the window id cannot
be retrieved, this function returns kNullWindowId.
```

<a id="sym-2011829"></a>

## webrtc::GetWindowOwnerPid

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/window_list_utils.h, строка 78 · prototype

```
int webrtc::GetWindowOwnerPid(CFDictionaryRef window)
```

Комментарий исходника

```
Returns the pid of the process owning `window`. Return 0 if `window` is not
a window or no valid owner can be retrieved.
```

<a id="sym-2011830"></a>

## webrtc::GetWindowOwnerPid

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/window_list_utils.h, строка 82 · prototype

```
int webrtc::GetWindowOwnerPid(CGWindowID id)
```

Комментарий исходника

```
Returns the pid of the process owning the window `id`. Return 0 if `id`
cannot be found or no valid owner can be retrieved.
```

<a id="sym-2011831"></a>

## webrtc::GetScaleFactorAtPosition

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/window_list_utils.h, строка 88 · prototype

```
float webrtc::GetScaleFactorAtPosition(const MacDesktopConfiguration & desktop_config,DesktopVector position)
```

Комментарий исходника

```
Returns the DIP to physical pixel scale at `position`. `position` is in
*unscaled* system coordinate, i.e. it's device-independent and the primary
monitor starts from (0, 0). If `position` is out of the system display, this
function returns 1.
```

<a id="sym-2011832"></a>

## webrtc::GetWindowScaleFactor

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/window_list_utils.h, строка 98 · prototype

```
float webrtc::GetWindowScaleFactor(CGWindowID id,DesktopSize size)
```

Комментарий исходника

```
Returns the DIP to physical pixel scale factor of the window with `id`.
The bounds of the window with `id` is in DIP coordinates and `size` is the
CGImage size of the window with `id` in physical coordinates. Comparing them
can give the current scale factor.
If the window overlaps multiple monitors, OS will decide on which monitor the
window is displayed and use its scale factor to the window. So this method
still works.
```

<a id="sym-2011833"></a>

## webrtc::GetWindowBounds

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/window_list_utils.h, строка 106 · prototype

```
DesktopRect webrtc::GetWindowBounds(CFDictionaryRef window)
```

Комментарий исходника

```
Returns the bounds of `window`. If `window` is not a window or the bounds
cannot be retrieved, this function returns an empty DesktopRect. The returned
DesktopRect is in system coordinate, i.e. the primary monitor always starts
from (0, 0).
Deprecated: This function should be avoided in favor of the overload with
MacDesktopConfiguration.
```

<a id="sym-2011834"></a>

## webrtc::GetWindowBounds

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mac/window_list_utils.h, строка 113 · prototype

```
DesktopRect webrtc::GetWindowBounds(CGWindowID id)
```

Комментарий исходника

```
Returns the bounds of window with `id`. If `id` does not represent a window
or the bounds cannot be retrieved, this function returns an empty
DesktopRect. The returned DesktopRect is in system coordinates.
Deprecated: This function should be avoided in favor of the overload with
MacDesktopConfiguration.
```

<a id="sym-2011835"></a>

## webrtc::MockDesktopCapturerCallback::MockDesktopCapturerCallback

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mock_desktop_capturer_callback.h, строка 22 · prototype

```
webrtc::MockDesktopCapturerCallback::MockDesktopCapturerCallback()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011836"></a>

## webrtc::MockDesktopCapturerCallback::MockDesktopCapturerCallback

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mock_desktop_capturer_callback.h, строка 25 · prototype

```
webrtc::MockDesktopCapturerCallback::MockDesktopCapturerCallback(const MockDesktopCapturerCallback &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011837"></a>

## webrtc::MockDesktopCapturerCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mock_desktop_capturer_callback.h, строка 26 · prototype

```
MockDesktopCapturerCallback & webrtc::MockDesktopCapturerCallback::operator =(const MockDesktopCapturerCallback &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011838"></a>

## webrtc::MockDesktopCapturerCallback::OnCaptureResult

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mock_desktop_capturer_callback.h, строка 33 · prototype

```
void webrtc::MockDesktopCapturerCallback::OnCaptureResult(DesktopCapturer::Result result,std::unique_ptr<DesktopFrame> frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011839"></a>

## webrtc::MouseCursor::MouseCursor

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mouse_cursor.h, строка 24 · prototype

```
webrtc::MouseCursor::MouseCursor()
```

Вхождение вызова · строки 24–24

```
24 В теле другой функции вызывается MouseCursor(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2011840"></a>

## webrtc::MouseCursor::MouseCursor

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mouse_cursor.h, строка 27 · prototype

```
webrtc::MouseCursor::MouseCursor(DesktopFrame * image,const DesktopVector & hotspot)
```

Комментарий исходника

```
Takes ownership of `image`. `hotspot` must be within `image` boundaries.
```

<a id="sym-2011841"></a>

## webrtc::MouseCursor::~MouseCursor

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mouse_cursor.h, строка 29 · prototype

```
webrtc::MouseCursor::~MouseCursor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011842"></a>

## webrtc::MouseCursor::MouseCursor

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mouse_cursor.h, строка 31 · prototype

```
webrtc::MouseCursor::MouseCursor(const MouseCursor &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011843"></a>

## webrtc::MouseCursor::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mouse_cursor.h, строка 32 · prototype

```
MouseCursor & webrtc::MouseCursor::operator =(const MouseCursor &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011844"></a>

## webrtc::MouseCursor::CopyOf

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mouse_cursor.h, строка 34 · prototype

```
MouseCursor * webrtc::MouseCursor::CopyOf(const MouseCursor & cursor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011845"></a>

## webrtc::MouseCursor::set_image

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mouse_cursor.h, строка 36 · function

```
void webrtc::MouseCursor::set_image(DesktopFrame * image)
```

Передаёт управление image_.reset с аргументами image. Сам вызов записан как отдельная инструкция.

AST · строки 36–36

```
36 Вызывает image_.reset(image)
```

<a id="sym-2011846"></a>

## webrtc::MouseCursor::image

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mouse_cursor.h, строка 37 · function

```
const DesktopFrame * webrtc::MouseCursor::image() const
```

Возвращает результат image_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает image_.get()
```

<a id="sym-2011847"></a>

## webrtc::MouseCursor::set_hotspot

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mouse_cursor.h, строка 39 · function

```
void webrtc::MouseCursor::set_hotspot(const DesktopVector & hotspot)
```

Выполняет присваивание hotspot_ из hotspot. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в hotspot_ значение hotspot
```

<a id="sym-2011848"></a>

## webrtc::MouseCursor::hotspot

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mouse_cursor.h, строка 40 · function

```
const DesktopVector & webrtc::MouseCursor::hotspot() const
```

Границы Ctags · строки 40–40

```
40 Возвращает hotspot_
```

<a id="sym-2011849"></a>

## webrtc::MouseCursorMonitor::Callback::OnMouseCursor

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mouse_cursor_monitor.h, строка 51 · prototype

```
void webrtc::MouseCursorMonitor::Callback::OnMouseCursor(MouseCursor * cursor)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011850"></a>

## webrtc::MouseCursorMonitor::Callback::OnMouseCursorPosition

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mouse_cursor_monitor.h, строка 56 · function

```
void webrtc::MouseCursorMonitor::Callback::OnMouseCursorPosition(CursorState state,const DesktopVector & position)
```

AST · строки 56–57

```
57 Пустое тело функции.
```

<a id="sym-2011851"></a>

## webrtc::MouseCursorMonitor::Callback::OnMouseCursorPosition

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mouse_cursor_monitor.h, строка 67 · function

```
void webrtc::MouseCursorMonitor::Callback::OnMouseCursorPosition(const DesktopVector & position)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-2011852"></a>

## webrtc::MouseCursorMonitor::Callback::~Callback

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mouse_cursor_monitor.h, строка 70 · function

```
webrtc::MouseCursorMonitor::Callback::~Callback()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-2011853"></a>

## webrtc::MouseCursorMonitor::~MouseCursorMonitor

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mouse_cursor_monitor.h, строка 73 · function

```
webrtc::MouseCursorMonitor::~MouseCursorMonitor()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-2011854"></a>

## webrtc::MouseCursorMonitor::CreateForWindow

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mouse_cursor_monitor.h, строка 79 · prototype

```
MouseCursorMonitor * webrtc::MouseCursorMonitor::CreateForWindow(const DesktopCaptureOptions & options,WindowId window)
```

Комментарий исходника

```
Creates a capturer that notifies of mouse cursor events while the cursor is
over the specified window.

Deprecated: use Create() function.
```

<a id="sym-2011855"></a>

## webrtc::MouseCursorMonitor::CreateForScreen

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mouse_cursor_monitor.h, строка 87 · prototype

```
RTC_EXPORT MouseCursorMonitor * webrtc::MouseCursorMonitor::CreateForScreen(const DesktopCaptureOptions & options,ScreenId screen)
```

Комментарий исходника

```
Creates a capturer that monitors the mouse cursor shape and position over
the specified screen.

Deprecated: use Create() function.
```

<a id="sym-2011856"></a>

## webrtc::MouseCursorMonitor::Create

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mouse_cursor_monitor.h, строка 94 · prototype

```
std::unique_ptr<MouseCursorMonitor> webrtc::MouseCursorMonitor::Create(const DesktopCaptureOptions & options)
```

Комментарий исходника

```
Creates a capturer that monitors the mouse cursor shape and position across
the entire desktop. The capturer ensures that the top-left monitor starts
from (0, 0).
```

<a id="sym-2011857"></a>

## webrtc::MouseCursorMonitor::Init

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mouse_cursor_monitor.h, строка 99 · prototype

```
void webrtc::MouseCursorMonitor::Init(Callback * callback,Mode mode)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011858"></a>

## webrtc::MouseCursorMonitor::Capture

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/mouse_cursor_monitor.h, строка 106 · prototype

```
void webrtc::MouseCursorMonitor::Capture()
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011859"></a>

## webrtc::ResolutionTracker::SetResolution

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/resolution_tracker.h, строка 22 · prototype

```
bool webrtc::ResolutionTracker::SetResolution(DesktopSize size)
```

Комментарий исходника

```
Sets the resolution to `size`. Returns true if a previous size was recorded
and differs from `size`.
```

<a id="sym-2011860"></a>

## webrtc::ResolutionTracker::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/resolution_tracker.h, строка 25 · prototype

```
void webrtc::ResolutionTracker::Reset()
```

Комментарий исходника

```
Resets to the initial state.
```

<a id="sym-2011861"></a>

## webrtc::RgbaColor::RgbaColor

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/rgba_color.h, строка 26 · prototype

```
webrtc::RgbaColor::RgbaColor(uint8_t blue,uint8_t green,uint8_t red,uint8_t alpha)
```

Комментарий исходника

```
Creates a color with BGRA channels.
```

<a id="sym-2011862"></a>

## webrtc::RgbaColor::RgbaColor

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/rgba_color.h, строка 29 · prototype

```
webrtc::RgbaColor::RgbaColor(uint8_t blue,uint8_t green,uint8_t red)
```

Комментарий исходника

```
Creates a color with BGR channels, and set alpha channel to 255 (opaque).
```

<a id="sym-2011863"></a>

## webrtc::RgbaColor::RgbaColor

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/rgba_color.h, строка 32 · prototype

```
webrtc::RgbaColor::RgbaColor(const uint8_t * bgra)
```

Комментарий исходника

```
Creates a color from four-byte in BGRA order, i.e. DesktopFrame::data().
```

<a id="sym-2011864"></a>

## webrtc::RgbaColor::RgbaColor

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/rgba_color.h, строка 38 · prototype

```
webrtc::RgbaColor::RgbaColor(uint32_t bgra)
```

Комментарий исходника

```
Creates a color from BGRA channels in a uint format. Consumers should make
sure the memory order of the uint32_t is always BGRA from left to right, no
matter the system endian. This function creates an equivalent RgbaColor
instance from the ToUInt32() result of another RgbaColor instance.
```

<a id="sym-2011865"></a>

## webrtc::RgbaColor::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/rgba_color.h, строка 41 · prototype

```
bool webrtc::RgbaColor::operator ==(const RgbaColor & right) const
```

Комментарий исходника

```
Returns true if `this` and `right` is the same color.
```

<a id="sym-2011866"></a>

## webrtc::RgbaColor::operator !=

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/rgba_color.h, строка 44 · prototype

```
bool webrtc::RgbaColor::operator !=(const RgbaColor & right) const
```

Комментарий исходника

```
Returns true if `this` and `right` are different colors.
```

<a id="sym-2011867"></a>

## webrtc::RgbaColor::ToUInt32

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/rgba_color.h, строка 46 · prototype

```
uint32_t webrtc::RgbaColor::ToUInt32() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2011868"></a>

## webrtc::ScreenCaptureFrameQueue::ScreenCaptureFrameQueue

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capture_frame_queue.h, строка 34 · prototype

```
webrtc::ScreenCaptureFrameQueue::ScreenCaptureFrameQueue()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2011869"></a>

## webrtc::ScreenCaptureFrameQueue::~ScreenCaptureFrameQueue

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capture_frame_queue.h, строка 35 · prototype

```
webrtc::ScreenCaptureFrameQueue::~ScreenCaptureFrameQueue()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2011870"></a>

## webrtc::ScreenCaptureFrameQueue::ScreenCaptureFrameQueue

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capture_frame_queue.h, строка 37 · prototype

```
webrtc::ScreenCaptureFrameQueue::ScreenCaptureFrameQueue(const ScreenCaptureFrameQueue &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011871"></a>

## webrtc::ScreenCaptureFrameQueue::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capture_frame_queue.h, строка 38 · prototype

```
ScreenCaptureFrameQueue & webrtc::ScreenCaptureFrameQueue::operator =(const ScreenCaptureFrameQueue &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011872"></a>

## webrtc::ScreenCaptureFrameQueue::MoveToNextFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capture_frame_queue.h, строка 42 · function

```
void webrtc::ScreenCaptureFrameQueue::MoveToNextFrame()
```

AST · строки 42–42

```
42 Записывает в current_ значение (current_ + 1) % kQueueLength
```

<a id="sym-2011873"></a>

## webrtc::ScreenCaptureFrameQueue::ReplaceCurrentFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capture_frame_queue.h, строка 46 · function

```
void webrtc::ScreenCaptureFrameQueue::ReplaceCurrentFrame(std::unique_ptr<FrameType> frame)
```

AST · строки 46–48

```
47 Записывает в frames_[current_] значение std::move(frame)
```

<a id="sym-2011874"></a>

## webrtc::ScreenCaptureFrameQueue::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capture_frame_queue.h, строка 52 · function

```
void webrtc::ScreenCaptureFrameQueue::Reset()
```

AST · строки 52–57

```
53 Цикл — for (int i = 0; i < kQueueLength; i++)
54   Вызывает frames_[i].reset()
56 Записывает в current_ значение 0
```

<a id="sym-2011875"></a>

## webrtc::ScreenCaptureFrameQueue::current_frame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capture_frame_queue.h, строка 59 · function

```
FrameType * webrtc::ScreenCaptureFrameQueue::current_frame() const
```

AST · строки 59–59

```
59 Возвращает frames_[current_].get()
```

<a id="sym-2011876"></a>

## webrtc::ScreenCaptureFrameQueue::previous_frame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capture_frame_queue.h, строка 61 · function

```
FrameType * webrtc::ScreenCaptureFrameQueue::previous_frame() const
```

AST · строки 61–63

```
62 Возвращает frames_[(current_ + kQueueLength - 1) % kQueueLength].get()
```

<a id="sym-2011877"></a>

## webrtc::ScreenCapturerFuchsia::ScreenCapturerFuchsia

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capturer_fuchsia.h, строка 29 · prototype

```
webrtc::ScreenCapturerFuchsia::ScreenCapturerFuchsia()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011878"></a>

## webrtc::ScreenCapturerFuchsia::CheckRequirements

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capturer_fuchsia.h, строка 32 · prototype

```
bool webrtc::ScreenCapturerFuchsia::CheckRequirements()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011879"></a>

## webrtc::ScreenCapturerFuchsia::Start

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capturer_fuchsia.h, строка 35 · prototype

```
void webrtc::ScreenCapturerFuchsia::Start(Callback * callback)
```

Комментарий исходника

```
DesktopCapturer interface.
```

<a id="sym-2011880"></a>

## webrtc::ScreenCapturerFuchsia::CaptureFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capturer_fuchsia.h, строка 36 · prototype

```
void webrtc::ScreenCapturerFuchsia::CaptureFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011881"></a>

## webrtc::ScreenCapturerFuchsia::GetSourceList

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capturer_fuchsia.h, строка 37 · prototype

```
bool webrtc::ScreenCapturerFuchsia::GetSourceList(SourceList * screens)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011882"></a>

## webrtc::ScreenCapturerFuchsia::SelectSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capturer_fuchsia.h, строка 38 · prototype

```
bool webrtc::ScreenCapturerFuchsia::SelectSource(SourceId id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011883"></a>

## webrtc::ScreenCapturerFuchsia::GetBufferConstraints

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capturer_fuchsia.h, строка 41 · prototype

```
fuchsia::sysmem::BufferCollectionConstraints webrtc::ScreenCapturerFuchsia::GetBufferConstraints()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011884"></a>

## webrtc::ScreenCapturerFuchsia::SetupBuffers

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capturer_fuchsia.h, строка 42 · prototype

```
void webrtc::ScreenCapturerFuchsia::SetupBuffers()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011885"></a>

## webrtc::ScreenCapturerFuchsia::GetPixelsPerRow

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capturer_fuchsia.h, строка 43 · prototype

```
uint32_t webrtc::ScreenCapturerFuchsia::GetPixelsPerRow(const fuchsia::sysmem::ImageFormatConstraints & constraints)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011886"></a>

## webrtc::ScreenCapturerHelper::ScreenCapturerHelper

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capturer_helper.h, строка 29 · prototype

```
webrtc::ScreenCapturerHelper::ScreenCapturerHelper()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2011887"></a>

## webrtc::ScreenCapturerHelper::~ScreenCapturerHelper

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capturer_helper.h, строка 30 · prototype

```
webrtc::ScreenCapturerHelper::~ScreenCapturerHelper()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2011888"></a>

## webrtc::ScreenCapturerHelper::ScreenCapturerHelper

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capturer_helper.h, строка 32 · prototype

```
webrtc::ScreenCapturerHelper::ScreenCapturerHelper(const ScreenCapturerHelper &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011889"></a>

## webrtc::ScreenCapturerHelper::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capturer_helper.h, строка 33 · prototype

```
ScreenCapturerHelper & webrtc::ScreenCapturerHelper::operator =(const ScreenCapturerHelper &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011890"></a>

## webrtc::ScreenCapturerHelper::ClearInvalidRegion

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capturer_helper.h, строка 36 · prototype

```
void webrtc::ScreenCapturerHelper::ClearInvalidRegion()
```

Комментарий исходника

```
Clear out the invalid region.
```

<a id="sym-2011891"></a>

## webrtc::ScreenCapturerHelper::InvalidateRegion

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capturer_helper.h, строка 39 · prototype

```
void webrtc::ScreenCapturerHelper::InvalidateRegion(const DesktopRegion & invalid_region)
```

Комментарий исходника

```
Invalidate the specified region.
```

<a id="sym-2011892"></a>

## webrtc::ScreenCapturerHelper::InvalidateScreen

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capturer_helper.h, строка 42 · prototype

```
void webrtc::ScreenCapturerHelper::InvalidateScreen(const DesktopSize & size)
```

Комментарий исходника

```
Invalidate the entire screen, of a given size.
```

<a id="sym-2011893"></a>

## webrtc::ScreenCapturerHelper::TakeInvalidRegion

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capturer_helper.h, строка 46 · prototype

```
void webrtc::ScreenCapturerHelper::TakeInvalidRegion(DesktopRegion * invalid_region)
```

Комментарий исходника

```
Copies current invalid region to `invalid_region` clears invalid region
storage for the next frame.
```

<a id="sym-2011894"></a>

## webrtc::ScreenCapturerHelper::size_most_recent

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capturer_helper.h, строка 49 · prototype

```
const DesktopSize & webrtc::ScreenCapturerHelper::size_most_recent() const
```

Комментарий исходника

```
Access the size of the most recently captured screen.
```

<a id="sym-2011895"></a>

## webrtc::ScreenCapturerHelper::set_size_most_recent

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capturer_helper.h, строка 50 · prototype

```
void webrtc::ScreenCapturerHelper::set_size_most_recent(const DesktopSize & size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011896"></a>

## webrtc::ScreenCapturerHelper::SetLogGridSize

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capturer_helper.h, строка 63 · prototype

```
void webrtc::ScreenCapturerHelper::SetLogGridSize(int log_grid_size)
```

Комментарий исходника

```
Lossy compression can result in color values leaking between pixels in one
block. If part of a block changes, then unchanged parts of that block can
be changed in the compressed output. So we need to re-render an entire
block whenever part of the block changes.

If `log_grid_size` is >= 1, then this function makes TakeInvalidRegion()
produce an invalid region expanded so that its vertices lie on a grid of
size 2 ^ `log_grid_size`. The expanded region is then clipped to the size
of the most recently captured screen, as previously set by
set_size_most_recent().
If `log_grid_size` is <= 0, then the invalid region is not expanded.
```

<a id="sym-2011897"></a>

## webrtc::ScreenCapturerHelper::ExpandToGrid

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capturer_helper.h, строка 67 · prototype

```
void webrtc::ScreenCapturerHelper::ExpandToGrid(const DesktopRegion & region,int log_grid_size,DesktopRegion * result)
```

Комментарий исходника

```
Expands a region so that its vertices all lie on a grid.
The grid size must be >= 2, so `log_grid_size` must be >= 1.
```

<a id="sym-2011898"></a>

## webrtc::ScreenCapturerHelper::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_capturer_helper.h, строка 75 · prototype

```
DesktopRegion invalid_region_ webrtc::ScreenCapturerHelper::RTC_GUARDED_BY(invalid_region_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
A region that has been manually invalidated (through InvalidateRegion).
These will be returned as dirty_region in the capture data during the next
capture.
```

<a id="sym-2011899"></a>

## webrtc::ScreenDrawerLock::~ScreenDrawerLock

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_drawer.h, строка 24 · prototype

```
webrtc::ScreenDrawerLock::~ScreenDrawerLock()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011900"></a>

## webrtc::ScreenDrawerLock::Create

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_drawer.h, строка 26 · prototype

```
std::unique_ptr<ScreenDrawerLock> webrtc::ScreenDrawerLock::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011901"></a>

## webrtc::ScreenDrawerLock::ScreenDrawerLock

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_drawer.h, строка 29 · prototype

```
webrtc::ScreenDrawerLock::ScreenDrawerLock()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011902"></a>

## webrtc::ScreenDrawer::Create

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_drawer.h, строка 41 · prototype

```
std::unique_ptr<ScreenDrawer> webrtc::ScreenDrawer::Create()
```

Комментарий исходника

```
Creates a ScreenDrawer for the current platform, returns nullptr if no
ScreenDrawer implementation available.
If the implementation cannot guarantee two ScreenDrawer instances won't
impact each other, this function may block current thread until another
ScreenDrawer has been destroyed.
```

<a id="sym-2011903"></a>

## webrtc::ScreenDrawer::ScreenDrawer

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_drawer.h, строка 43 · prototype

```
webrtc::ScreenDrawer::ScreenDrawer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011904"></a>

## webrtc::ScreenDrawer::~ScreenDrawer

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_drawer.h, строка 44 · prototype

```
webrtc::ScreenDrawer::~ScreenDrawer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011905"></a>

## webrtc::ScreenDrawer::DrawableRegion

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_drawer.h, строка 51 · prototype

```
DesktopRect webrtc::ScreenDrawer::DrawableRegion()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011906"></a>

## webrtc::ScreenDrawer::DrawRectangle

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_drawer.h, строка 56 · prototype

```
void webrtc::ScreenDrawer::DrawRectangle(DesktopRect rect,RgbaColor color)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011907"></a>

## webrtc::ScreenDrawer::Clear

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_drawer.h, строка 59 · prototype

```
void webrtc::ScreenDrawer::Clear()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011908"></a>

## webrtc::ScreenDrawer::WaitForPendingDraws

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_drawer.h, строка 64 · prototype

```
void webrtc::ScreenDrawer::WaitForPendingDraws()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011909"></a>

## webrtc::ScreenDrawer::MayDrawIncompleteShapes

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_drawer.h, строка 70 · prototype

```
bool webrtc::ScreenDrawer::MayDrawIncompleteShapes()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011910"></a>

## webrtc::ScreenDrawer::window_id

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_drawer.h, строка 74 · prototype

```
WindowId webrtc::ScreenDrawer::window_id() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011911"></a>

## webrtc::ScreenDrawerLockPosix::ScreenDrawerLockPosix

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_drawer_lock_posix.h, строка 23 · prototype

```
webrtc::ScreenDrawerLockPosix::ScreenDrawerLockPosix()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011912"></a>

## webrtc::ScreenDrawerLockPosix::ScreenDrawerLockPosix

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_drawer_lock_posix.h, строка 25 · prototype

```
webrtc::ScreenDrawerLockPosix::ScreenDrawerLockPosix(const char * name)
```

Комментарий исходника

```
Provides a name other than the default one for test only.
```

<a id="sym-2011913"></a>

## webrtc::ScreenDrawerLockPosix::Unlink

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/screen_drawer_lock_posix.h, строка 31 · prototype

```
void webrtc::ScreenDrawerLockPosix::Unlink(absl::string_view name)
```

Комментарий исходника

```
Unlinks the named semaphore actively. This will remove the sem_t object in
the system and allow others to create a different sem_t object with the
same/ name.
```

<a id="sym-2011914"></a>

## webrtc::SharedDesktopFrame::SharedDesktopFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/shared_desktop_frame.h, строка 29 · prototype

```
webrtc::SharedDesktopFrame::SharedDesktopFrame(const SharedDesktopFrame &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011915"></a>

## webrtc::SharedDesktopFrame::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/shared_desktop_frame.h, строка 30 · prototype

```
SharedDesktopFrame & webrtc::SharedDesktopFrame::operator =(const SharedDesktopFrame &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011916"></a>

## webrtc::SharedDesktopFrame::Wrap

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/shared_desktop_frame.h, строка 32 · prototype

```
std::unique_ptr<SharedDesktopFrame> webrtc::SharedDesktopFrame::Wrap(std::unique_ptr<DesktopFrame> desktop_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011917"></a>

## webrtc::SharedDesktopFrame::Wrap

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/shared_desktop_frame.h, строка 37 · prototype

```
SharedDesktopFrame * webrtc::SharedDesktopFrame::Wrap(DesktopFrame * desktop_frame)
```

Комментарий исходника

```
Deprecated.
TODO(sergeyu): remove this method.
```

<a id="sym-2011918"></a>

## webrtc::SharedDesktopFrame::GetUnderlyingFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/shared_desktop_frame.h, строка 43 · prototype

```
DesktopFrame * webrtc::SharedDesktopFrame::GetUnderlyingFrame()
```

Комментарий исходника

```
Deprecated. Clients do not need to know the underlying DesktopFrame
instance.
TODO(zijiehe): Remove this method.
Returns the underlying instance of DesktopFrame.
```

<a id="sym-2011919"></a>

## webrtc::SharedDesktopFrame::ShareFrameWith

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/shared_desktop_frame.h, строка 46 · prototype

```
bool webrtc::SharedDesktopFrame::ShareFrameWith(const SharedDesktopFrame & other) const
```

Комментарий исходника

```
Returns whether `this` and `other` share the underlying DesktopFrame.
```

<a id="sym-2011920"></a>

## webrtc::SharedDesktopFrame::Share

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/shared_desktop_frame.h, строка 49 · prototype

```
std::unique_ptr<SharedDesktopFrame> webrtc::SharedDesktopFrame::Share()
```

Комментарий исходника

```
Creates a clone of this object.
```

<a id="sym-2011921"></a>

## webrtc::SharedDesktopFrame::IsShared

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/shared_desktop_frame.h, строка 53 · prototype

```
bool webrtc::SharedDesktopFrame::IsShared()
```

Комментарий исходника

```
Checks if the frame is currently shared. If it returns false it's
guaranteed that there are no clones of the object.
```

<a id="sym-2011922"></a>

## webrtc::SharedDesktopFrame::SharedDesktopFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/shared_desktop_frame.h, строка 58 · prototype

```
webrtc::SharedDesktopFrame::SharedDesktopFrame(rtc::scoped_refptr<Core> core)
```

Вхождение вызова · строки 58–58

```
58 В теле другой функции вызывается SharedDesktopFrame(rtc::scoped_refptr<Core> core). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2011923"></a>

## webrtc::SharedMemory::data

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/shared_memory.h, строка 44 · function

```
void * webrtc::SharedMemory::data() const
```

AST · строки 44–44

```
44 Возвращает data_
```

<a id="sym-2011924"></a>

## webrtc::SharedMemory::size

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/shared_memory.h, строка 45 · function

```
size_t webrtc::SharedMemory::size() const
```

AST · строки 45–45

```
45 Возвращает size_
```

<a id="sym-2011925"></a>

## webrtc::SharedMemory::handle

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/shared_memory.h, строка 48 · function

```
Handle webrtc::SharedMemory::handle() const
```

AST · строки 48–48

```
48 Возвращает handle_
```

<a id="sym-2011926"></a>

## webrtc::SharedMemory::id

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/shared_memory.h, строка 52 · function

```
int webrtc::SharedMemory::id() const
```

AST · строки 52–52

```
52 Возвращает id_
```

<a id="sym-2011927"></a>

## webrtc::SharedMemory::~SharedMemory

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/shared_memory.h, строка 54 · function

```
webrtc::SharedMemory::~SharedMemory()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-2011928"></a>

## webrtc::SharedMemory::SharedMemory

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/shared_memory.h, строка 56 · prototype

```
webrtc::SharedMemory::SharedMemory(const SharedMemory &)
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011929"></a>

## webrtc::SharedMemory::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/shared_memory.h, строка 57 · prototype

```
SharedMemory & webrtc::SharedMemory::operator =(const SharedMemory &)
```

Явное объявление · строки 57–57

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011930"></a>

## webrtc::SharedMemory::SharedMemory

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/shared_memory.h, строка 60 · prototype

```
webrtc::SharedMemory::SharedMemory(void * data,size_t size,Handle handle,int id)
```

Вхождение вызова · строки 60–60

```
60 В теле другой функции вызывается SharedMemory(void* data, size_t size, Handle handle, int id). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2011931"></a>

## webrtc::SharedMemoryFactory::SharedMemoryFactory

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/shared_memory.h, строка 71 · function

```
webrtc::SharedMemoryFactory::SharedMemoryFactory()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-2011932"></a>

## webrtc::SharedMemoryFactory::~SharedMemoryFactory

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/shared_memory.h, строка 72 · function

```
webrtc::SharedMemoryFactory::~SharedMemoryFactory()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-2011933"></a>

## webrtc::SharedMemoryFactory::SharedMemoryFactory

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/shared_memory.h, строка 74 · prototype

```
webrtc::SharedMemoryFactory::SharedMemoryFactory(const SharedMemoryFactory &)
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011934"></a>

## webrtc::SharedMemoryFactory::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/shared_memory.h, строка 75 · prototype

```
SharedMemoryFactory & webrtc::SharedMemoryFactory::operator =(const SharedMemoryFactory &)
```

Явное объявление · строки 75–75

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011935"></a>

## webrtc::SharedMemoryFactory::CreateSharedMemory

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/shared_memory.h, строка 77 · prototype

```
std::unique_ptr<SharedMemory> webrtc::SharedMemoryFactory::CreateSharedMemory(size_t size)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2011936"></a>

## webrtc::ClearDesktopFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/test_utils.h, строка 19 · prototype

```
void webrtc::ClearDesktopFrame(DesktopFrame * frame)
```

Комментарий исходника

```
Clears a DesktopFrame `frame` by setting its data() into 0.
```

<a id="sym-2011937"></a>

## webrtc::DesktopFrameDataEquals

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/test_utils.h, строка 22 · prototype

```
bool webrtc::DesktopFrameDataEquals(const DesktopFrame & left,const DesktopFrame & right)
```

Комментарий исходника

```
Compares size() and data() of two DesktopFrames `left` and `right`.
```

<a id="sym-2011938"></a>

## webrtc::CreateMouseCursorFromHCursor

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/cursor.h, строка 21 · prototype

```
MouseCursor * webrtc::CreateMouseCursorFromHCursor(HDC dc,HCURSOR cursor)
```

Комментарий исходника

```
Converts an HCURSOR into a `MouseCursor` instance.
```

<a id="sym-2011939"></a>

## webrtc::D3dDevice::D3dDevice

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/d3d_device.h, строка 27 · prototype

```
webrtc::D3dDevice::D3dDevice(const D3dDevice & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011940"></a>

## webrtc::D3dDevice::D3dDevice

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/d3d_device.h, строка 28 · prototype

```
webrtc::D3dDevice::D3dDevice(D3dDevice && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011941"></a>

## webrtc::D3dDevice::~D3dDevice

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/d3d_device.h, строка 29 · prototype

```
webrtc::D3dDevice::~D3dDevice()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011942"></a>

## webrtc::D3dDevice::d3d_device

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/d3d_device.h, строка 31 · function

```
ID3D11Device * webrtc::D3dDevice::d3d_device() const
```

Возвращает результат d3d_device_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает d3d_device_.Get()
```

<a id="sym-2011943"></a>

## webrtc::D3dDevice::context

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/d3d_device.h, строка 33 · function

```
ID3D11DeviceContext * webrtc::D3dDevice::context() const
```

Возвращает результат context_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает context_.Get()
```

<a id="sym-2011944"></a>

## webrtc::D3dDevice::dxgi_device

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/d3d_device.h, строка 35 · function

```
IDXGIDevice * webrtc::D3dDevice::dxgi_device() const
```

Возвращает результат dxgi_device_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает dxgi_device_.Get()
```

<a id="sym-2011945"></a>

## webrtc::D3dDevice::dxgi_adapter

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/d3d_device.h, строка 37 · function

```
IDXGIAdapter * webrtc::D3dDevice::dxgi_adapter() const
```

Возвращает результат dxgi_adapter_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает dxgi_adapter_.Get()
```

<a id="sym-2011946"></a>

## webrtc::D3dDevice::EnumDevices

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/d3d_device.h, строка 41 · prototype

```
std::vector<D3dDevice> webrtc::D3dDevice::EnumDevices()
```

Комментарий исходника

```
Returns all D3dDevice instances on the system. Returns an empty vector if
anything wrong.
```

<a id="sym-2011947"></a>

## webrtc::D3dDevice::D3dDevice

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/d3d_device.h, строка 46 · prototype

```
webrtc::D3dDevice::D3dDevice()
```

Комментарий исходника

```
Instances of D3dDevice should only be created by EnumDevices() static
function.
```

<a id="sym-2011948"></a>

## webrtc::D3dDevice::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/d3d_device.h, строка 49 · prototype

```
bool webrtc::D3dDevice::Initialize(const Microsoft::WRL::ComPtr<IDXGIAdapter> & adapter)
```

Комментарий исходника

```
Initializes the D3dDevice from an IDXGIAdapter.
```

<a id="sym-2011949"></a>

## webrtc::Desktop::~Desktop

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/desktop.h, строка 24 · prototype

```
webrtc::Desktop::~Desktop()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011950"></a>

## webrtc::Desktop::Desktop

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/desktop.h, строка 26 · prototype

```
webrtc::Desktop::Desktop(const Desktop &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2011951"></a>

## webrtc::Desktop::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/desktop.h, строка 27 · prototype

```
Desktop & webrtc::Desktop::operator =(const Desktop &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2011952"></a>

## webrtc::Desktop::GetName

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/desktop.h, строка 31 · prototype

```
bool webrtc::Desktop::GetName(std::wstring * desktop_name_out) const
```

Комментарий исходника

```
Returns the name of the desktop represented by the object. Return false if
quering the name failed for any reason.
```

<a id="sym-2011953"></a>

## webrtc::Desktop::IsSame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/desktop.h, строка 36 · prototype

```
bool webrtc::Desktop::IsSame(const Desktop & other) const
```

Комментарий исходника

```
Returns true if `other` has the same name as this desktop. Returns false
in any other case including failing Win32 APIs and uninitialized desktop
handles.
```

<a id="sym-2011954"></a>

## webrtc::Desktop::SetThreadDesktop

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/desktop.h, строка 40 · prototype

```
bool webrtc::Desktop::SetThreadDesktop() const
```

Комментарий исходника

```
Assigns the desktop to the current thread. Returns false is the operation
failed for any reason.
```

<a id="sym-2011955"></a>

## webrtc::Desktop::GetDesktop

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/desktop.h, строка 43 · prototype

```
Desktop * webrtc::Desktop::GetDesktop(const wchar_t * desktop_name)
```

Комментарий исходника

```
Returns the desktop by its name or NULL if an error occurs.
```

<a id="sym-2011956"></a>

## webrtc::Desktop::GetInputDesktop

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/desktop.h, строка 47 · prototype

```
Desktop * webrtc::Desktop::GetInputDesktop()
```

Комментарий исходника

```
Returns the desktop currently receiving user input or NULL if an error
occurs.
```

<a id="sym-2011957"></a>

## webrtc::Desktop::GetThreadDesktop

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/desktop.h, строка 51 · prototype

```
Desktop * webrtc::Desktop::GetThreadDesktop()
```

Комментарий исходника

```
Returns the desktop currently assigned to the calling thread or NULL if
an error occurs.
```

<a id="sym-2011958"></a>

## webrtc::Desktop::Desktop

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/desktop.h, строка 54 · prototype

```
webrtc::Desktop::Desktop(HDESK desktop,bool own)
```

Вхождение вызова · строки 54–54

```
54 В теле другой функции вызывается Desktop(HDESK desktop, bool own). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2011959"></a>

## webrtc::desktop_capture::utils::ComErrorToString

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/desktop_capture_utils.h, строка 23 · prototype

```
std::string webrtc::desktop_capture::utils::ComErrorToString(const _com_error & error)
```

Комментарий исходника

```
Generates a human-readable string from a COM error.
```

<a id="sym-2011960"></a>

## webrtc::DisplayConfigurationMonitor::IsChanged

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/display_configuration_monitor.h, строка 26 · prototype

```
bool webrtc::DisplayConfigurationMonitor::IsChanged()
```

Комментарий исходника

```
Checks whether the change of display configuration has happened after last
IsChanged() call. This function won't return true for the first time after
constructor or Reset() call.
```

<a id="sym-2011961"></a>

## webrtc::DisplayConfigurationMonitor::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/display_configuration_monitor.h, строка 29 · prototype

```
void webrtc::DisplayConfigurationMonitor::Reset()
```

Комментарий исходника

```
Resets to the initial state.
```

<a id="sym-2011962"></a>

## webrtc::DxgiAdapterDuplicator::DxgiAdapterDuplicator

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_adapter_duplicator.h, строка 34 · prototype

```
webrtc::DxgiAdapterDuplicator::DxgiAdapterDuplicator(const D3dDevice & device)
```

Комментарий исходника

```
Creates an instance of DxgiAdapterDuplicator from a D3dDevice. Only
DxgiDuplicatorController can create an instance.
```

<a id="sym-2011963"></a>

## webrtc::DxgiAdapterDuplicator::DxgiAdapterDuplicator

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_adapter_duplicator.h, строка 38 · prototype

```
webrtc::DxgiAdapterDuplicator::DxgiAdapterDuplicator(DxgiAdapterDuplicator && other)
```

Комментарий исходника

```
Move constructor, to make it possible to store instances of
DxgiAdapterDuplicator in std::vector<>.
```

<a id="sym-2011964"></a>

## webrtc::DxgiAdapterDuplicator::~DxgiAdapterDuplicator

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_adapter_duplicator.h, строка 40 · prototype

```
webrtc::DxgiAdapterDuplicator::~DxgiAdapterDuplicator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011965"></a>

## webrtc::DxgiAdapterDuplicator::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_adapter_duplicator.h, строка 43 · prototype

```
bool webrtc::DxgiAdapterDuplicator::Initialize()
```

Комментарий исходника

```
Initializes the DxgiAdapterDuplicator from a D3dDevice.
```

<a id="sym-2011966"></a>

## webrtc::DxgiAdapterDuplicator::Duplicate

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_adapter_duplicator.h, строка 47 · prototype

```
bool webrtc::DxgiAdapterDuplicator::Duplicate(Context * context,SharedDesktopFrame * target)
```

Комментарий исходника

```
Sequentially calls Duplicate function of all the DxgiOutputDuplicator
instances owned by this instance, and writes into `target`.
```

<a id="sym-2011967"></a>

## webrtc::DxgiAdapterDuplicator::DuplicateMonitor

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_adapter_duplicator.h, строка 51 · prototype

```
bool webrtc::DxgiAdapterDuplicator::DuplicateMonitor(Context * context,int monitor_id,SharedDesktopFrame * target)
```

Комментарий исходника

```
Captures one monitor and writes into `target`. `monitor_id` should be
between [0, screen_count()).
```

<a id="sym-2011968"></a>

## webrtc::DxgiAdapterDuplicator::desktop_rect

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_adapter_duplicator.h, строка 56 · function

```
DesktopRect webrtc::DxgiAdapterDuplicator::desktop_rect() const
```

AST · строки 56–56

```
56 Возвращает desktop_rect_
```

<a id="sym-2011969"></a>

## webrtc::DxgiAdapterDuplicator::ScreenRect

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_adapter_duplicator.h, строка 60 · prototype

```
DesktopRect webrtc::DxgiAdapterDuplicator::ScreenRect(int id) const
```

Комментарий исходника

```
Returns the size of one screen owned by this DxgiAdapterDuplicator. `id`
should be between [0, screen_count()).
```

<a id="sym-2011970"></a>

## webrtc::DxgiAdapterDuplicator::GetDeviceName

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_adapter_duplicator.h, строка 64 · prototype

```
const std::string & webrtc::DxgiAdapterDuplicator::GetDeviceName(int id) const
```

Комментарий исходника

```
Returns the device name of one screen owned by this DxgiAdapterDuplicator
in utf8 encoding. `id` should be between [0, screen_count()).
```

<a id="sym-2011971"></a>

## webrtc::DxgiAdapterDuplicator::screen_count

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_adapter_duplicator.h, строка 69 · prototype

```
int webrtc::DxgiAdapterDuplicator::screen_count() const
```

Комментарий исходника

```
Returns the count of screens owned by this DxgiAdapterDuplicator. These
screens can be retrieved by an interger in the range of
[0, screen_count()).
```

<a id="sym-2011972"></a>

## webrtc::DxgiAdapterDuplicator::Setup

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_adapter_duplicator.h, строка 71 · prototype

```
void webrtc::DxgiAdapterDuplicator::Setup(Context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011973"></a>

## webrtc::DxgiAdapterDuplicator::Unregister

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_adapter_duplicator.h, строка 73 · prototype

```
void webrtc::DxgiAdapterDuplicator::Unregister(const Context * const context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011974"></a>

## webrtc::DxgiAdapterDuplicator::GetNumFramesCaptured

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_adapter_duplicator.h, строка 76 · prototype

```
int64_t webrtc::DxgiAdapterDuplicator::GetNumFramesCaptured() const
```

Комментарий исходника

```
The minimum num_frames_captured() returned by `duplicators_`.
```

<a id="sym-2011975"></a>

## webrtc::DxgiAdapterDuplicator::TranslateRect

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_adapter_duplicator.h, строка 80 · prototype

```
void webrtc::DxgiAdapterDuplicator::TranslateRect(const DesktopVector & position)
```

Комментарий исходника

```
Moves `desktop_rect_` and all underlying `duplicators_`. See
DxgiDuplicatorController::TranslateRect().
```

<a id="sym-2011976"></a>

## webrtc::DxgiAdapterDuplicator::DoInitialize

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_adapter_duplicator.h, строка 83 · prototype

```
bool webrtc::DxgiAdapterDuplicator::DoInitialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011977"></a>

## webrtc::DxgiAdapterContext::DxgiAdapterContext

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_context.h, строка 31 · prototype

```
webrtc::DxgiAdapterContext::DxgiAdapterContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011978"></a>

## webrtc::DxgiAdapterContext::DxgiAdapterContext

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_context.h, строка 32 · prototype

```
webrtc::DxgiAdapterContext::DxgiAdapterContext(const DxgiAdapterContext & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011979"></a>

## webrtc::DxgiAdapterContext::~DxgiAdapterContext

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_context.h, строка 33 · prototype

```
webrtc::DxgiAdapterContext::~DxgiAdapterContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011980"></a>

## webrtc::DxgiFrameContext::DxgiFrameContext

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_context.h, строка 43 · prototype

```
webrtc::DxgiFrameContext::DxgiFrameContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011981"></a>

## webrtc::DxgiFrameContext::~DxgiFrameContext

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_context.h, строка 46 · prototype

```
webrtc::DxgiFrameContext::~DxgiFrameContext()
```

Комментарий исходника

```
Unregister this Context instance from DxgiDuplicatorController during
destructing.
```

<a id="sym-2011982"></a>

## webrtc::DxgiFrameContext::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_context.h, строка 49 · prototype

```
void webrtc::DxgiFrameContext::Reset()
```

Комментарий исходника

```
Reset current Context, so it will be reinitialized next time.
```

<a id="sym-2011983"></a>

## webrtc::DxgiDuplicatorController::ResultName

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 78 · prototype

```
std::string webrtc::DxgiDuplicatorController::ResultName(Result result)
```

Комментарий исходника

```
Converts `result` into user-friendly string representation. The return
value should not be used to identify error types.
```

<a id="sym-2011984"></a>

## webrtc::DxgiDuplicatorController::Instance

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 81 · prototype

```
rtc::scoped_refptr<DxgiDuplicatorController> webrtc::DxgiDuplicatorController::Instance()
```

Комментарий исходника

```
Returns the singleton instance of DxgiDuplicatorController.
```

<a id="sym-2011985"></a>

## webrtc::DxgiDuplicatorController::IsCurrentSessionSupported

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 84 · prototype

```
bool webrtc::DxgiDuplicatorController::IsCurrentSessionSupported()
```

Комментарий исходника

```
See ScreenCapturerWinDirectx::IsCurrentSessionSupported().
```

<a id="sym-2011986"></a>

## webrtc::DxgiDuplicatorController::IsSupported

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 89 · prototype

```
bool webrtc::DxgiDuplicatorController::IsSupported()
```

Комментарий исходника

```
Detects whether the system supports DXGI based capturer.
```

<a id="sym-2011987"></a>

## webrtc::DxgiDuplicatorController::RetrieveD3dInfo

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 94 · prototype

```
bool webrtc::DxgiDuplicatorController::RetrieveD3dInfo(D3dInfo * info)
```

Комментарий исходника

```
Returns a copy of D3dInfo composed by last Initialize() function call. This
function always copies the latest information into `info`. But once the
function returns false, the information in `info` may not accurate.
```

<a id="sym-2011988"></a>

## webrtc::DxgiDuplicatorController::Duplicate

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 102 · prototype

```
Result webrtc::DxgiDuplicatorController::Duplicate(DxgiFrame * frame)
```

Комментарий исходника

```
Captures current screen and writes into `frame`. May retain a reference to
`frame`'s underlying |SharedDesktopFrame|.
TODO(zijiehe): Windows cannot guarantee the frames returned by each
IDXGIOutputDuplication are synchronized. But we are using a totally
different threading model than the way Windows suggested, it's hard to
synchronize them manually. We should find a way to do it.
```

<a id="sym-2011989"></a>

## webrtc::DxgiDuplicatorController::DuplicateMonitor

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 108 · prototype

```
Result webrtc::DxgiDuplicatorController::DuplicateMonitor(DxgiFrame * frame,int monitor_id)
```

Комментарий исходника

```
Captures one monitor and writes into target. `monitor_id` should >= 0. If
`monitor_id` is greater than the total screen count of all the Duplicators,
this function returns false. May retain a reference to `frame`'s underlying
|SharedDesktopFrame|.
```

<a id="sym-2011990"></a>

## webrtc::DxgiDuplicatorController::dpi

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 112 · prototype

```
DesktopVector webrtc::DxgiDuplicatorController::dpi()
```

Комментарий исходника

```
Returns dpi of current system. Returns an empty DesktopVector if system
does not support DXGI based capturer.
```

<a id="sym-2011991"></a>

## webrtc::DxgiDuplicatorController::ScreenCount

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 117 · prototype

```
int webrtc::DxgiDuplicatorController::ScreenCount()
```

Комментарий исходника

```
Returns the count of screens on the system. These screens can be retrieved
by an integer in the range of [0, ScreenCount()). If system does not
support DXGI based capturer, this function returns 0.
```

<a id="sym-2011992"></a>

## webrtc::DxgiDuplicatorController::GetDeviceNames

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 123 · prototype

```
bool webrtc::DxgiDuplicatorController::GetDeviceNames(std::vector<std::string> * output)
```

Комментарий исходника

```
Returns the device names of all screens on the system in utf8 encoding.
These screens can be retrieved by an integer in the range of
[0, output->size()). If system does not support DXGI based capturer, this
function returns false.
```

<a id="sym-2011993"></a>

## webrtc::DxgiDuplicatorController::DxgiDuplicatorController

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 135 · prototype

```
webrtc::DxgiDuplicatorController::DxgiDuplicatorController()
```

Комментарий исходника

```
A private constructor to ensure consumers to use
DxgiDuplicatorController::Instance().
```

<a id="sym-2011994"></a>

## webrtc::DxgiDuplicatorController::~DxgiDuplicatorController

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 139 · prototype

```
webrtc::DxgiDuplicatorController::~DxgiDuplicatorController()
```

Комментарий исходника

```
Not implemented: The singleton DxgiDuplicatorController instance should not
be deleted.
```

<a id="sym-2011995"></a>

## webrtc::DxgiDuplicatorController::AddRef

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 142 · prototype

```
void webrtc::DxgiDuplicatorController::AddRef()
```

Комментарий исходника

```
RefCountedInterface implementations.
```

<a id="sym-2011996"></a>

## webrtc::DxgiDuplicatorController::Release

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 143 · prototype

```
void webrtc::DxgiDuplicatorController::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-2011997"></a>

## webrtc::DxgiDuplicatorController::DoDuplicate

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 149 · prototype

```
Result webrtc::DxgiDuplicatorController::DoDuplicate(DxgiFrame * frame,int monitor_id)
```

Комментарий исходника

```
Does the real duplication work. Setting `monitor_id` < 0 to capture entire
screen. This function calls Initialize(). And if the duplication failed,
this function calls Deinitialize() to ensure the Dxgi components can be
reinitialized next time.
```

<a id="sym-2011998"></a>

## webrtc::DxgiDuplicatorController::Unload

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 153 · prototype

```
void webrtc::DxgiDuplicatorController::Unload()
```

Комментарий исходника

```
Unload all the DXGI components and releases the resources. This function
wraps Deinitialize() with `mutex_`.
```

<a id="sym-2011999"></a>

## webrtc::DxgiDuplicatorController::Unregister

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 157 · prototype

```
void webrtc::DxgiDuplicatorController::Unregister(const Context * const context)
```

Комментарий исходника

```
Unregisters Context from this instance and all DxgiAdapterDuplicator(s)
it owns.
```

<a id="sym-2012000"></a>

## webrtc::DxgiDuplicatorController::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 165 · prototype

```
bool webrtc::DxgiDuplicatorController::Initialize()
```

Комментарий исходника

```
If current instance has not been initialized, executes DoInitialize()
function, and returns initialize result. Otherwise directly returns true.
This function may calls Deinitialize() if initialization failed.
```

