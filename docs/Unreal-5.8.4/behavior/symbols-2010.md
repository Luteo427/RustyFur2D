# Записи 2009001–2010000

[По модулям](README.md) · [Предыдущий том](symbols-2009.md) · [Следующий том](symbols-2011.md)

<a id="sym-2009001"></a>

## webrtc::AudioMixerImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/audio_mixer_impl.h, строка 93 · prototype

```
const std::unique_ptr<HelperContainers> helper_containers_ webrtc::AudioMixerImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2009002"></a>

## webrtc::DefaultOutputRateCalculator::CalculateOutputRateFromRange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/default_output_rate_calculator.h, строка 29 · prototype

```
int webrtc::DefaultOutputRateCalculator::CalculateOutputRateFromRange(rtc::ArrayView<const int> preferred_sample_rates)
```

Комментарий исходника

```
Produces the least native rate greater or equal to the preferred
sample rates. A native rate is one in
AudioProcessing::NativeRate. If `preferred_sample_rates` is
empty, returns `kDefaultFrequency`.
```

<a id="sym-2009003"></a>

## webrtc::DefaultOutputRateCalculator::~DefaultOutputRateCalculator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/default_output_rate_calculator.h, строка 31 · function

```
webrtc::DefaultOutputRateCalculator::~DefaultOutputRateCalculator()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-2009004"></a>

## webrtc::FrameCombiner::FrameCombiner

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/frame_combiner.h, строка 27 · prototype

```
webrtc::FrameCombiner::FrameCombiner(bool use_limiter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009005"></a>

## webrtc::FrameCombiner::~FrameCombiner

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/frame_combiner.h, строка 28 · prototype

```
webrtc::FrameCombiner::~FrameCombiner()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009006"></a>

## webrtc::FrameCombiner::Combine

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/frame_combiner.h, строка 36 · prototype

```
void webrtc::FrameCombiner::Combine(rtc::ArrayView<AudioFrame * const> mix_list,size_t number_of_channels,int sample_rate,size_t number_of_streams,AudioFrame * audio_frame_for_mixing)
```

Комментарий исходника

```
Combine several frames into one. Assumes sample_rate,
samples_per_channel of the input frames match the parameters. The
parameters 'number_of_channels' and 'sample_rate' are needed
because 'mix_list' can be empty. The parameter
'number_of_streams' is used for determining whether to pass the
data through a limiter.
```

<a id="sym-2009007"></a>

## webrtc::FrameCombiner::LogMixingStats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/frame_combiner.h, строка 50 · prototype

```
void webrtc::FrameCombiner::LogMixingStats(rtc::ArrayView<const AudioFrame * const> mix_list,int sample_rate,size_t number_of_streams) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009008"></a>

## webrtc::GainChangeCalculator::CalculateGainChange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/gain_change_calculator.h, строка 25 · prototype

```
float webrtc::GainChangeCalculator::CalculateGainChange(rtc::ArrayView<const int16_t> in,rtc::ArrayView<const int16_t> out)
```

Комментарий исходника

```
The 'out' signal is assumed to be produced from 'in' by applying
a smoothly varying gain. This method computes variations of the
gain and handles special cases when the samples are small.
```

<a id="sym-2009009"></a>

## webrtc::GainChangeCalculator::LatestGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/gain_change_calculator.h, строка 28 · prototype

```
float webrtc::GainChangeCalculator::LatestGain() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009010"></a>

## webrtc::GainChangeCalculator::CalculateGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/gain_change_calculator.h, строка 31 · prototype

```
void webrtc::GainChangeCalculator::CalculateGain(rtc::ArrayView<const int16_t> in,rtc::ArrayView<const int16_t> out,rtc::ArrayView<float> gain)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009011"></a>

## webrtc::GainChangeCalculator::CalculateDifferences

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/gain_change_calculator.h, строка 35 · prototype

```
float webrtc::GainChangeCalculator::CalculateDifferences(rtc::ArrayView<const float> values)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009012"></a>

## webrtc::OutputRateCalculator::CalculateOutputRateFromRange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/output_rate_calculator.h, строка 24 · prototype

```
int webrtc::OutputRateCalculator::CalculateOutputRateFromRange(rtc::ArrayView<const int> preferred_sample_rates)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009013"></a>

## webrtc::OutputRateCalculator::~OutputRateCalculator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/output_rate_calculator.h, строка 27 · function

```
webrtc::OutputRateCalculator::~OutputRateCalculator()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-2009014"></a>

## webrtc::SineWaveGenerator::SineWaveGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/sine_wave_generator.h, строка 23 · function

```
webrtc::SineWaveGenerator::SineWaveGenerator(float wave_frequency_hz,int16_t amplitude)
```

AST · строки 23–26

```
24 Инициализирует — : wave_frequency_hz_(wave_frequency_hz), amplitude_(amplitude)
25 Вызывает RTC_DCHECK_GT(wave_frequency_hz, 0)
```

<a id="sym-2009015"></a>

## webrtc::SineWaveGenerator::GenerateNextFrame

Source/ThirdParty/WebRTC/5414/Include/modules/audio_mixer/sine_wave_generator.h, строка 30 · prototype

```
void webrtc::SineWaveGenerator::GenerateNextFrame(AudioFrame * frame)
```

Комментарий исходника

```
Produces appropriate output based on frame->num_channels_,
frame->sample_rate_hz_.
```

<a id="sym-2009016"></a>

## webrtc::aec3::ComputeFrequencyResponse

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 31 · prototype

```
void webrtc::aec3::ComputeFrequencyResponse(size_t num_partitions,const std::vector<std::vector<FftData>> & H,std::vector<std::array<float,kFftLengthBy2Plus1>> * H2)
```

Комментарий исходника

```
Computes and stores the frequency response of the filter.
```

<a id="sym-2009017"></a>

## webrtc::aec3::ComputeFrequencyResponse_Neon

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 36 · prototype

```
void webrtc::aec3::ComputeFrequencyResponse_Neon(size_t num_partitions,const std::vector<std::vector<FftData>> & H,std::vector<std::array<float,kFftLengthBy2Plus1>> * H2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009018"></a>

## webrtc::aec3::ComputeFrequencyResponse_Sse2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 42 · prototype

```
void webrtc::aec3::ComputeFrequencyResponse_Sse2(size_t num_partitions,const std::vector<std::vector<FftData>> & H,std::vector<std::array<float,kFftLengthBy2Plus1>> * H2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009019"></a>

## webrtc::aec3::ComputeFrequencyResponse_Avx2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 47 · prototype

```
void webrtc::aec3::ComputeFrequencyResponse_Avx2(size_t num_partitions,const std::vector<std::vector<FftData>> & H,std::vector<std::array<float,kFftLengthBy2Plus1>> * H2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009020"></a>

## webrtc::aec3::AdaptPartitions

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 54 · prototype

```
void webrtc::aec3::AdaptPartitions(const RenderBuffer & render_buffer,const FftData & G,size_t num_partitions,std::vector<std::vector<FftData>> * H)
```

Комментарий исходника

```
Adapts the filter partitions.
```

<a id="sym-2009021"></a>

## webrtc::aec3::AdaptPartitions_Neon

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 59 · prototype

```
void webrtc::aec3::AdaptPartitions_Neon(const RenderBuffer & render_buffer,const FftData & G,size_t num_partitions,std::vector<std::vector<FftData>> * H)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009022"></a>

## webrtc::aec3::AdaptPartitions_Sse2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 65 · prototype

```
void webrtc::aec3::AdaptPartitions_Sse2(const RenderBuffer & render_buffer,const FftData & G,size_t num_partitions,std::vector<std::vector<FftData>> * H)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009023"></a>

## webrtc::aec3::AdaptPartitions_Avx2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 70 · prototype

```
void webrtc::aec3::AdaptPartitions_Avx2(const RenderBuffer & render_buffer,const FftData & G,size_t num_partitions,std::vector<std::vector<FftData>> * H)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009024"></a>

## webrtc::aec3::ApplyFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 77 · prototype

```
void webrtc::aec3::ApplyFilter(const RenderBuffer & render_buffer,size_t num_partitions,const std::vector<std::vector<FftData>> & H,FftData * S)
```

Комментарий исходника

```
Produces the filter output.
```

<a id="sym-2009025"></a>

## webrtc::aec3::ApplyFilter_Neon

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 82 · prototype

```
void webrtc::aec3::ApplyFilter_Neon(const RenderBuffer & render_buffer,size_t num_partitions,const std::vector<std::vector<FftData>> & H,FftData * S)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009026"></a>

## webrtc::aec3::ApplyFilter_Sse2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 88 · prototype

```
void webrtc::aec3::ApplyFilter_Sse2(const RenderBuffer & render_buffer,size_t num_partitions,const std::vector<std::vector<FftData>> & H,FftData * S)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009027"></a>

## webrtc::aec3::ApplyFilter_Avx2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 93 · prototype

```
void webrtc::aec3::ApplyFilter_Avx2(const RenderBuffer & render_buffer,size_t num_partitions,const std::vector<std::vector<FftData>> & H,FftData * S)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009028"></a>

## webrtc::AdaptiveFirFilter::AdaptiveFirFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 104 · prototype

```
webrtc::AdaptiveFirFilter::AdaptiveFirFilter(size_t max_size_partitions,size_t initial_size_partitions,size_t size_change_duration_blocks,size_t num_render_channels,Aec3Optimization optimization,ApmDataDumper * data_dumper)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009029"></a>

## webrtc::AdaptiveFirFilter::~AdaptiveFirFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 111 · prototype

```
webrtc::AdaptiveFirFilter::~AdaptiveFirFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009030"></a>

## webrtc::AdaptiveFirFilter::AdaptiveFirFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 113 · prototype

```
webrtc::AdaptiveFirFilter::AdaptiveFirFilter(const AdaptiveFirFilter &)
```

Явное объявление · строки 113–113

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009031"></a>

## webrtc::AdaptiveFirFilter::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 114 · prototype

```
AdaptiveFirFilter & webrtc::AdaptiveFirFilter::operator =(const AdaptiveFirFilter &)
```

Явное объявление · строки 114–114

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009032"></a>

## webrtc::AdaptiveFirFilter::Filter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 117 · prototype

```
void webrtc::AdaptiveFirFilter::Filter(const RenderBuffer & render_buffer,FftData * S) const
```

Комментарий исходника

```
Produces the output of the filter.
```

<a id="sym-2009033"></a>

## webrtc::AdaptiveFirFilter::Adapt

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 121 · prototype

```
void webrtc::AdaptiveFirFilter::Adapt(const RenderBuffer & render_buffer,const FftData & G,std::vector<float> * impulse_response)
```

Комментарий исходника

```
Adapts the filter and updates an externally stored impulse response
estimate.
```

<a id="sym-2009034"></a>

## webrtc::AdaptiveFirFilter::Adapt

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 126 · prototype

```
void webrtc::AdaptiveFirFilter::Adapt(const RenderBuffer & render_buffer,const FftData & G)
```

Комментарий исходника

```
Adapts the filter.
```

<a id="sym-2009035"></a>

## webrtc::AdaptiveFirFilter::HandleEchoPathChange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 130 · prototype

```
void webrtc::AdaptiveFirFilter::HandleEchoPathChange()
```

Комментарий исходника

```
Receives reports that known echo path changes have occured and adjusts
the filter adaptation accordingly.
```

<a id="sym-2009036"></a>

## webrtc::AdaptiveFirFilter::SizePartitions

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 133 · function

```
size_t webrtc::AdaptiveFirFilter::SizePartitions() const
```

AST · строки 133–133

```
133 Возвращает current_size_partitions_
```

<a id="sym-2009037"></a>

## webrtc::AdaptiveFirFilter::SetSizePartitions

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 136 · prototype

```
void webrtc::AdaptiveFirFilter::SetSizePartitions(size_t size,bool immediate_effect)
```

Комментарий исходника

```
Sets the filter size.
```

<a id="sym-2009038"></a>

## webrtc::AdaptiveFirFilter::ComputeFrequencyResponse

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 139 · prototype

```
void webrtc::AdaptiveFirFilter::ComputeFrequencyResponse(std::vector<std::array<float,kFftLengthBy2Plus1>> * H2) const
```

Комментарий исходника

```
Computes the frequency responses for the filter partitions.
```

<a id="sym-2009039"></a>

## webrtc::AdaptiveFirFilter::max_filter_size_partitions

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 143 · function

```
size_t webrtc::AdaptiveFirFilter::max_filter_size_partitions() const
```

AST · строки 143–143

```
143 Возвращает max_size_partitions_
```

<a id="sym-2009040"></a>

## webrtc::AdaptiveFirFilter::DumpFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 145 · function

```
void webrtc::AdaptiveFirFilter::DumpFilter(absl::string_view name_frequency_domain)
```

AST · строки 145–150

```
146 Цикл — for (size_t p = 0; p < max_size_partitions_; ++p)
147   Вызывает data_dumper_->DumpRaw(name_frequency_domain, H_[p][0].re)
148   Вызывает data_dumper_->DumpRaw(name_frequency_domain, H_[p][0].im)
```

<a id="sym-2009041"></a>

## webrtc::AdaptiveFirFilter::ScaleFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 153 · prototype

```
void webrtc::AdaptiveFirFilter::ScaleFilter(float factor)
```

Комментарий исходника

```
Scale the filter impulse response and spectrum by a factor.
```

<a id="sym-2009042"></a>

## webrtc::AdaptiveFirFilter::SetFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 156 · prototype

```
void webrtc::AdaptiveFirFilter::SetFilter(size_t num_partitions,const std::vector<std::vector<FftData>> & H)
```

Комментарий исходника

```
Set the filter coefficients.
```

<a id="sym-2009043"></a>

## webrtc::AdaptiveFirFilter::GetFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 160 · function

```
const std::vector<std::vector<FftData>> & webrtc::AdaptiveFirFilter::GetFilter() const
```

Границы Ctags · строки 160–160

```
160 Возвращает H_
```

<a id="sym-2009044"></a>

## webrtc::AdaptiveFirFilter::AdaptAndUpdateSize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 164 · prototype

```
void webrtc::AdaptiveFirFilter::AdaptAndUpdateSize(const RenderBuffer & render_buffer,const FftData & G)
```

Комментарий исходника

```
Adapts the filter and updates the filter size.
```

<a id="sym-2009045"></a>

## webrtc::AdaptiveFirFilter::Constrain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 167 · prototype

```
void webrtc::AdaptiveFirFilter::Constrain()
```

Комментарий исходника

```
Constrain the filter partitions in a cyclic manner.
```

<a id="sym-2009046"></a>

## webrtc::AdaptiveFirFilter::ConstrainAndUpdateImpulseResponse

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 170 · prototype

```
void webrtc::AdaptiveFirFilter::ConstrainAndUpdateImpulseResponse(std::vector<float> * impulse_response)
```

Комментарий исходника

```
Constrains the filter in a cyclic manner and updates the corresponding
values in the supplied impulse response.
```

<a id="sym-2009047"></a>

## webrtc::AdaptiveFirFilter::UpdateSize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter.h, строка 173 · prototype

```
void webrtc::AdaptiveFirFilter::UpdateSize()
```

Комментарий исходника

```
Gradually Updates the current filter size towards the target size.
```

<a id="sym-2009048"></a>

## webrtc::aec3::ErlComputer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter_erl.h, строка 28 · prototype

```
void webrtc::aec3::ErlComputer(const std::vector<std::array<float,kFftLengthBy2Plus1>> & H2,rtc::ArrayView<float> erl)
```

Комментарий исходника

```
Computes and stores the echo return loss estimate of the filter, which is the
sum of the partition frequency responses.
```

<a id="sym-2009049"></a>

## webrtc::aec3::ErlComputer_NEON

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter_erl.h, строка 31 · prototype

```
void webrtc::aec3::ErlComputer_NEON(const std::vector<std::array<float,kFftLengthBy2Plus1>> & H2,rtc::ArrayView<float> erl)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009050"></a>

## webrtc::aec3::ErlComputer_SSE2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter_erl.h, строка 36 · prototype

```
void webrtc::aec3::ErlComputer_SSE2(const std::vector<std::array<float,kFftLengthBy2Plus1>> & H2,rtc::ArrayView<float> erl)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009051"></a>

## webrtc::aec3::ErlComputer_AVX2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter_erl.h, строка 40 · prototype

```
void webrtc::aec3::ErlComputer_AVX2(const std::vector<std::array<float,kFftLengthBy2Plus1>> & H2,rtc::ArrayView<float> erl)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009052"></a>

## webrtc::ComputeErl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/adaptive_fir_filter_erl.h, строка 48 · prototype

```
void webrtc::ComputeErl(const Aec3Optimization & optimization,const std::vector<std::array<float,kFftLengthBy2Plus1>> & H2,rtc::ArrayView<float> erl)
```

Комментарий исходника

```
Computes the echo return loss based on a frequency response.
```

<a id="sym-2009053"></a>

## webrtc::NumBandsForRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec3_common.h, строка 56 · function

```
size_t webrtc::NumBandsForRate(int sample_rate_hz)
```

AST · строки 56–58

```
57 Возвращает static_cast<size_t>(sample_rate_hz / 16000)
```

<a id="sym-2009054"></a>

## webrtc::ValidFullBandRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec3_common.h, строка 60 · function

```
bool webrtc::ValidFullBandRate(int sample_rate_hz)
```

AST · строки 60–63

```
61 Возвращает sample_rate_hz == 16000 || sample_rate_hz == 32000 || sample_rate_hz == 48000
```

<a id="sym-2009055"></a>

## webrtc::GetTimeDomainLength

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec3_common.h, строка 65 · function

```
int webrtc::GetTimeDomainLength(int filter_length_blocks)
```

AST · строки 65–67

```
66 Возвращает filter_length_blocks * kFftLengthBy2
```

<a id="sym-2009056"></a>

## webrtc::GetDownSampledBufferSize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec3_common.h, строка 69 · function

```
size_t webrtc::GetDownSampledBufferSize(size_t down_sampling_factor,size_t num_matched_filters)
```

AST · строки 69–74

```
71 Возвращает kBlockSize / down_sampling_factor * (kMatchedFilterAlignmentShiftSizeSubBlocks * num_matched_filters + kMatchedFilterWindowSizeSubBlocks + 1)
```

<a id="sym-2009057"></a>

## webrtc::GetRenderDelayBufferSize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec3_common.h, строка 76 · function

```
size_t webrtc::GetRenderDelayBufferSize(size_t down_sampling_factor,size_t num_matched_filters,size_t filter_length_blocks)
```

AST · строки 76–82

```
79 Возвращает GetDownSampledBufferSize(down_sampling_factor, num_matched_filters) / (kBlockSize / down_sampling_factor) + filter_length_blocks + 1
```

<a id="sym-2009058"></a>

## webrtc::DetectOptimization

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec3_common.h, строка 85 · prototype

```
Aec3Optimization webrtc::DetectOptimization()
```

Комментарий исходника

```
Detects what kind of optimizations to use for the code.
```

<a id="sym-2009059"></a>

## webrtc::FastApproxLog2f

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec3_common.h, строка 88 · prototype

```
float webrtc::FastApproxLog2f(float in)
```

Комментарий исходника

```
Computes the log2 of the input in a fast an approximate manner.
```

<a id="sym-2009060"></a>

## webrtc::Log2TodB

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec3_common.h, строка 91 · prototype

```
float webrtc::Log2TodB(float in_log2)
```

Комментарий исходника

```
Returns dB from a power quantity expressed in log2.
```

<a id="sym-2009061"></a>

## webrtc::Aec3Fft::Aec3Fft

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec3_fft.h, строка 30 · prototype

```
webrtc::Aec3Fft::Aec3Fft()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009062"></a>

## webrtc::Aec3Fft::Aec3Fft

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec3_fft.h, строка 32 · prototype

```
webrtc::Aec3Fft::Aec3Fft(const Aec3Fft &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009063"></a>

## webrtc::Aec3Fft::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec3_fft.h, строка 33 · prototype

```
Aec3Fft & webrtc::Aec3Fft::operator =(const Aec3Fft &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009064"></a>

## webrtc::Aec3Fft::Fft

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec3_fft.h, строка 36 · function

```
void webrtc::Aec3Fft::Fft(std::array<float,kFftLength> * x,FftData * X) const
```

AST · строки 36–41

```
37 Вызывает RTC_DCHECK(x)
38 Вызывает RTC_DCHECK(X)
39 Вызывает ooura_fft_.Fft(x->data())
40 Вызывает X->CopyFromPackedArray(*x)
```

<a id="sym-2009065"></a>

## webrtc::Aec3Fft::Ifft

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec3_fft.h, строка 43 · function

```
void webrtc::Aec3Fft::Ifft(const FftData & X,std::array<float,kFftLength> * x) const
```

AST · строки 43–47

```
44 Вызывает RTC_DCHECK(x)
45 Вызывает X.CopyToPackedArray(x)
46 Вызывает ooura_fft_.InverseFft(x->data())
```

<a id="sym-2009066"></a>

## webrtc::Aec3Fft::ZeroPaddedFft

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec3_fft.h, строка 51 · prototype

```
void webrtc::Aec3Fft::ZeroPaddedFft(rtc::ArrayView<const float> x,Window window,FftData * X) const
```

Комментарий исходника

```
Windows the input using a Hanning window, and then adds padding of
kFftLengthBy2 initial zeros before computing the Fft.
```

<a id="sym-2009067"></a>

## webrtc::Aec3Fft::PaddedFft

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec3_fft.h, строка 57 · function

```
void webrtc::Aec3Fft::PaddedFft(rtc::ArrayView<const float> x,rtc::ArrayView<const float> x_old,FftData * X) const
```

Передаёт управление PaddedFft с аргументами x, x_old, Window::kRectangular, X. Сам вызов записан как отдельная инструкция.

AST · строки 57–61

```
60 Вызывает PaddedFft(x, x_old, Window::kRectangular, X)
```

<a id="sym-2009068"></a>

## webrtc::Aec3Fft::PaddedFft

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec3_fft.h, строка 64 · prototype

```
void webrtc::Aec3Fft::PaddedFft(rtc::ArrayView<const float> x,rtc::ArrayView<const float> x_old,Window window,FftData * X) const
```

Комментарий исходника

```
Padded Fft using a time-domain window.
```

<a id="sym-2009069"></a>

## webrtc::AecState::AecState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 44 · prototype

```
webrtc::AecState::AecState(const EchoCanceller3Config & config,size_t num_capture_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009070"></a>

## webrtc::AecState::~AecState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 45 · prototype

```
webrtc::AecState::~AecState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009071"></a>

## webrtc::AecState::UsableLinearEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 49 · function

```
bool webrtc::AecState::UsableLinearEstimate() const
```

AST · строки 49–52

```
50 Возвращает filter_quality_state_.LinearFilterUsable() && config_.filter.use_linear_filter
```

<a id="sym-2009072"></a>

## webrtc::AecState::UseLinearFilterOutput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 55 · function

```
bool webrtc::AecState::UseLinearFilterOutput() const
```

AST · строки 55–58

```
56 Возвращает filter_quality_state_.LinearFilterUsable() && config_.filter.use_linear_filter
```

<a id="sym-2009073"></a>

## webrtc::AecState::ActiveRender

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 61 · function

```
bool webrtc::AecState::ActiveRender() const
```

Результат определяет оператор > для левого операнда blocks_with_active_render_ и правого операнда 200.

AST · строки 61–61

```
61 Возвращает blocks_with_active_render_ > 200
```

<a id="sym-2009074"></a>

## webrtc::AecState::GetResidualEchoScaling

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 65 · prototype

```
void webrtc::AecState::GetResidualEchoScaling(rtc::ArrayView<float> residual_scaling) const
```

Комментарий исходника

```
Returns the appropriate scaling of the residual echo to match the
audibility.
```

<a id="sym-2009075"></a>

## webrtc::AecState::UseStationarityProperties

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 69 · function

```
bool webrtc::AecState::UseStationarityProperties() const
```

AST · строки 69–71

```
70 Возвращает config_.echo_audibility.use_stationarity_properties
```

<a id="sym-2009076"></a>

## webrtc::AecState::Erle

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 74 · function

```
rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> webrtc::AecState::Erle(bool onset_compensated) const
```

Возвращает результат erle_estimator_.Erle с аргументами onset_compensated. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает erle_estimator_.Erle(onset_compensated)
```

<a id="sym-2009077"></a>

## webrtc::AecState::ErleUnbounded

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 80 · function

```
rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> webrtc::AecState::ErleUnbounded() const
```

Возвращает результат erle_estimator_.ErleUnbounded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает erle_estimator_.ErleUnbounded()
```

<a id="sym-2009078"></a>

## webrtc::AecState::FullBandErleLog2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 86 · function

```
float webrtc::AecState::FullBandErleLog2() const
```

Возвращает результат erle_estimator_.FullbandErleLog2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает erle_estimator_.FullbandErleLog2()
```

<a id="sym-2009079"></a>

## webrtc::AecState::Erl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 89 · function

```
const std::array<float,kFftLengthBy2Plus1> & webrtc::AecState::Erl() const
```

Возвращает результат erl_estimator_.Erl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 89–91

```
90 Возвращает erl_estimator_.Erl()
```

<a id="sym-2009080"></a>

## webrtc::AecState::ErlTimeDomain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 94 · function

```
float webrtc::AecState::ErlTimeDomain() const
```

Возвращает результат erl_estimator_.ErlTimeDomain без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает erl_estimator_.ErlTimeDomain()
```

<a id="sym-2009081"></a>

## webrtc::AecState::MinDirectPathFilterDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 97 · function

```
int webrtc::AecState::MinDirectPathFilterDelay() const
```

Возвращает результат delay_state_.MinDirectPathFilterDelay без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–99

```
98 Возвращает delay_state_.MinDirectPathFilterDelay()
```

<a id="sym-2009082"></a>

## webrtc::AecState::SaturatedCapture

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 102 · function

```
bool webrtc::AecState::SaturatedCapture() const
```

AST · строки 102–102

```
102 Возвращает capture_signal_saturation_
```

<a id="sym-2009083"></a>

## webrtc::AecState::SaturatedEcho

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 105 · function

```
bool webrtc::AecState::SaturatedEcho() const
```

Возвращает результат saturation_detector_.SaturatedEcho без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает saturation_detector_.SaturatedEcho()
```

<a id="sym-2009084"></a>

## webrtc::AecState::UpdateCaptureSaturation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 108 · function

```
void webrtc::AecState::UpdateCaptureSaturation(bool capture_signal_saturation)
```

Выполняет присваивание capture_signal_saturation_ из capture_signal_saturation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–110

```
109 Записывает в capture_signal_saturation_ значение capture_signal_saturation
```

<a id="sym-2009085"></a>

## webrtc::AecState::TransparentModeActive

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 113 · function

```
bool webrtc::AecState::TransparentModeActive() const
```

AST · строки 113–115

```
114 Возвращает transparent_state_ && transparent_state_->Active()
```

<a id="sym-2009086"></a>

## webrtc::AecState::HandleEchoPathChange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 118 · prototype

```
void webrtc::AecState::HandleEchoPathChange(const EchoPathVariability & echo_path_variability)
```

Комментарий исходника

```
Takes appropriate action at an echo path change.
```

<a id="sym-2009087"></a>

## webrtc::AecState::ReverbDecay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 123 · function

```
float webrtc::AecState::ReverbDecay(bool mild) const
```

Возвращает результат reverb_model_estimator_.ReverbDecay с аргументами mild. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–125

```
124 Возвращает reverb_model_estimator_.ReverbDecay(mild)
```

<a id="sym-2009088"></a>

## webrtc::AecState::GetReverbFrequencyResponse

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 128 · function

```
rtc::ArrayView<const float> webrtc::AecState::GetReverbFrequencyResponse() const
```

Возвращает результат reverb_model_estimator_.GetReverbFrequencyResponse без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–130

```
129 Возвращает reverb_model_estimator_.GetReverbFrequencyResponse()
```

<a id="sym-2009089"></a>

## webrtc::AecState::TransitionTriggered

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 134 · function

```
bool webrtc::AecState::TransitionTriggered() const
```

Возвращает результат initial_state_.TransitionTriggered без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–136

```
135 Возвращает initial_state_.TransitionTriggered()
```

<a id="sym-2009090"></a>

## webrtc::AecState::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 140 · prototype

```
void webrtc::AecState::Update(const absl::optional<DelayEstimate> & external_delay,rtc::ArrayView<const std::vector<std::array<float,kFftLengthBy2Plus1>>> adaptive_filter_frequency_responses,rtc::ArrayView<const std::vector<float>> adaptive_filter_impulse_responses,const RenderBuffer & render_buffer,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> E2_refined,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> Y2,rtc::ArrayView<const SubtractorOutput> subtractor_output)
```

Комментарий исходника

```
Updates the aec state.
TODO(bugs.webrtc.org/10913): Compute multi-channel ERL.
```

<a id="sym-2009091"></a>

## webrtc::AecState::FilterLengthBlocks

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 152 · function

```
int webrtc::AecState::FilterLengthBlocks() const
```

Возвращает результат filter_analyzer_.FilterLengthBlocks без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает filter_analyzer_.FilterLengthBlocks()
```

<a id="sym-2009092"></a>

## webrtc::AecState::InitialState::InitialState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 170 · prototype

```
webrtc::AecState::InitialState::InitialState(const EchoCanceller3Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009093"></a>

## webrtc::AecState::InitialState::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 172 · prototype

```
void webrtc::AecState::InitialState::Reset()
```

Комментарий исходника

```
Resets the state to again begin in the initial state.
```

<a id="sym-2009094"></a>

## webrtc::AecState::InitialState::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 175 · prototype

```
void webrtc::AecState::InitialState::Update(bool active_render,bool saturated_capture)
```

Комментарий исходника

```
Updates the state based on new data.
```

<a id="sym-2009095"></a>

## webrtc::AecState::InitialState::InitialStateActive

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 178 · function

```
bool webrtc::AecState::InitialState::InitialStateActive() const
```

AST · строки 178–178

```
178 Возвращает initial_state_
```

<a id="sym-2009096"></a>

## webrtc::AecState::InitialState::TransitionTriggered

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 181 · function

```
bool webrtc::AecState::InitialState::TransitionTriggered() const
```

AST · строки 181–181

```
181 Возвращает transition_triggered_
```

<a id="sym-2009097"></a>

## webrtc::AecState::FilterDelay::FilterDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 196 · prototype

```
webrtc::AecState::FilterDelay::FilterDelay(const EchoCanceller3Config & config,size_t num_capture_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009098"></a>

## webrtc::AecState::FilterDelay::ExternalDelayReported

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 201 · function

```
bool webrtc::AecState::FilterDelay::ExternalDelayReported() const
```

AST · строки 201–201

```
201 Возвращает external_delay_reported_
```

<a id="sym-2009099"></a>

## webrtc::AecState::FilterDelay::DirectPathFilterDelays

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 205 · function

```
rtc::ArrayView<const int> webrtc::AecState::FilterDelay::DirectPathFilterDelays() const
```

AST · строки 205–207

```
206 Возвращает filter_delays_blocks_
```

<a id="sym-2009100"></a>

## webrtc::AecState::FilterDelay::MinDirectPathFilterDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 211 · function

```
int webrtc::AecState::FilterDelay::MinDirectPathFilterDelay() const
```

AST · строки 211–211

```
211 Возвращает min_filter_delay_
```

<a id="sym-2009101"></a>

## webrtc::AecState::FilterDelay::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 214 · prototype

```
void webrtc::AecState::FilterDelay::Update(rtc::ArrayView<const int> analyzer_filter_delay_estimates_blocks,const absl::optional<DelayEstimate> & external_delay,size_t blocks_with_proper_filter_adaptation)
```

Комментарий исходника

```
Updates the delay estimates based on new data.
```

<a id="sym-2009102"></a>

## webrtc::AecState::FilteringQualityAnalyzer::FilteringQualityAnalyzer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 236 · prototype

```
webrtc::AecState::FilteringQualityAnalyzer::FilteringQualityAnalyzer(const EchoCanceller3Config & config,size_t num_capture_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009103"></a>

## webrtc::AecState::FilteringQualityAnalyzer::LinearFilterUsable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 241 · function

```
bool webrtc::AecState::FilteringQualityAnalyzer::LinearFilterUsable() const
```

AST · строки 241–241

```
241 Возвращает overall_usable_linear_estimates_
```

<a id="sym-2009104"></a>

## webrtc::AecState::FilteringQualityAnalyzer::UsableLinearFilterOutputs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 245 · function

```
const std::vector<bool> & webrtc::AecState::FilteringQualityAnalyzer::UsableLinearFilterOutputs() const
```

Границы Ctags · строки 245–247

```
246 Возвращает usable_linear_filter_estimates_
```

<a id="sym-2009105"></a>

## webrtc::AecState::FilteringQualityAnalyzer::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 250 · prototype

```
void webrtc::AecState::FilteringQualityAnalyzer::Reset()
```

Комментарий исходника

```
Resets the state of the analyzer.
```

<a id="sym-2009106"></a>

## webrtc::AecState::FilteringQualityAnalyzer::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 253 · prototype

```
void webrtc::AecState::FilteringQualityAnalyzer::Update(bool active_render,bool transparent_mode,bool saturated_capture,const absl::optional<DelayEstimate> & external_delay,bool any_filter_converged)
```

Комментарий исходника

```
Updates the analysis based on new data.
```

<a id="sym-2009107"></a>

## webrtc::AecState::SaturationDetector::SaturatedEcho

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 273 · function

```
bool webrtc::AecState::SaturationDetector::SaturatedEcho() const
```

AST · строки 273–273

```
273 Возвращает saturated_echo_
```

<a id="sym-2009108"></a>

## webrtc::AecState::SaturationDetector::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/aec_state.h, строка 276 · prototype

```
void webrtc::AecState::SaturationDetector::Update(const Block & x,bool saturated_capture,bool usable_linear_estimate,rtc::ArrayView<const SubtractorOutput> subtractor_output,float echo_path_gain)
```

Комментарий исходника

```
Updates the detection decision based on new data.
```

<a id="sym-2009109"></a>

## webrtc::AlignmentMixer::AlignmentMixer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/alignment_mixer.h, строка 28 · prototype

```
webrtc::AlignmentMixer::AlignmentMixer(size_t num_channels,const EchoCanceller3Config::Delay::AlignmentMixing & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009110"></a>

## webrtc::AlignmentMixer::AlignmentMixer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/alignment_mixer.h, строка 31 · prototype

```
webrtc::AlignmentMixer::AlignmentMixer(size_t num_channels,bool downmix,bool adaptive_selection,float excitation_limit,bool prefer_first_two_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009111"></a>

## webrtc::AlignmentMixer::ProduceOutput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/alignment_mixer.h, строка 37 · prototype

```
void webrtc::AlignmentMixer::ProduceOutput(const Block & x,rtc::ArrayView<float,kBlockSize> y)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009112"></a>

## webrtc::AlignmentMixer::Downmix

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/alignment_mixer.h, строка 52 · prototype

```
void webrtc::AlignmentMixer::Downmix(const Block & x,rtc::ArrayView<float,kBlockSize> y) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009113"></a>

## webrtc::AlignmentMixer::SelectChannel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/alignment_mixer.h, строка 53 · prototype

```
int webrtc::AlignmentMixer::SelectChannel(const Block & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009114"></a>

## webrtc::ApiCallJitterMetrics::Jitter::Jitter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/api_call_jitter_metrics.h, строка 21 · prototype

```
webrtc::ApiCallJitterMetrics::Jitter::Jitter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009115"></a>

## webrtc::ApiCallJitterMetrics::Jitter::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/api_call_jitter_metrics.h, строка 22 · prototype

```
void webrtc::ApiCallJitterMetrics::Jitter::Update(int num_api_calls_in_a_row)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009116"></a>

## webrtc::ApiCallJitterMetrics::Jitter::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/api_call_jitter_metrics.h, строка 23 · prototype

```
void webrtc::ApiCallJitterMetrics::Jitter::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009117"></a>

## webrtc::ApiCallJitterMetrics::Jitter::min

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/api_call_jitter_metrics.h, строка 25 · function

```
int webrtc::ApiCallJitterMetrics::Jitter::min() const
```

AST · строки 25–25

```
25 Возвращает min_
```

<a id="sym-2009118"></a>

## webrtc::ApiCallJitterMetrics::Jitter::max

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/api_call_jitter_metrics.h, строка 26 · function

```
int webrtc::ApiCallJitterMetrics::Jitter::max() const
```

AST · строки 26–26

```
26 Возвращает max_
```

<a id="sym-2009119"></a>

## webrtc::ApiCallJitterMetrics::ApiCallJitterMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/api_call_jitter_metrics.h, строка 33 · function

```
webrtc::ApiCallJitterMetrics::ApiCallJitterMetrics()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–33

```
33 Вызывает Reset()
```

<a id="sym-2009120"></a>

## webrtc::ApiCallJitterMetrics::ReportRenderCall

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/api_call_jitter_metrics.h, строка 36 · prototype

```
void webrtc::ApiCallJitterMetrics::ReportRenderCall()
```

Комментарий исходника

```
Update metrics for render API call.
```

<a id="sym-2009121"></a>

## webrtc::ApiCallJitterMetrics::ReportCaptureCall

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/api_call_jitter_metrics.h, строка 39 · prototype

```
void webrtc::ApiCallJitterMetrics::ReportCaptureCall()
```

Комментарий исходника

```
Update and periodically report metrics for capture API call.
```

<a id="sym-2009122"></a>

## webrtc::ApiCallJitterMetrics::render_jitter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/api_call_jitter_metrics.h, строка 42 · function

```
const Jitter & webrtc::ApiCallJitterMetrics::render_jitter() const
```

Границы Ctags · строки 42–42

```
42 Возвращает render_jitter_
```

<a id="sym-2009123"></a>

## webrtc::ApiCallJitterMetrics::capture_jitter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/api_call_jitter_metrics.h, строка 43 · function

```
const Jitter & webrtc::ApiCallJitterMetrics::capture_jitter() const
```

Границы Ctags · строки 43–43

```
43 Возвращает capture_jitter_
```

<a id="sym-2009124"></a>

## webrtc::ApiCallJitterMetrics::WillReportMetricsAtNextCapture

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/api_call_jitter_metrics.h, строка 44 · prototype

```
bool webrtc::ApiCallJitterMetrics::WillReportMetricsAtNextCapture() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009125"></a>

## webrtc::ApiCallJitterMetrics::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/api_call_jitter_metrics.h, строка 47 · prototype

```
void webrtc::ApiCallJitterMetrics::Reset()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 33](symbols-2010.md#sym-2009119)

<a id="sym-2009126"></a>

## webrtc::Block::Block

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block.h, строка 27 · function

```
webrtc::Block::Block(int num_bands,int num_channels,float default_value=0.0f)
```

AST · строки 27–30

```
28 Инициализирует — : num_bands_(num_bands), num_channels_(num_channels), data_(num_bands * num_channels * kBlockSize, default_value)
30 Пустое тело функции.
```

<a id="sym-2009127"></a>

## webrtc::Block::NumBands

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block.h, строка 33 · function

```
int webrtc::Block::NumBands() const
```

AST · строки 33–33

```
33 Возвращает num_bands_
```

<a id="sym-2009128"></a>

## webrtc::Block::NumChannels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block.h, строка 36 · function

```
int webrtc::Block::NumChannels() const
```

AST · строки 36–36

```
36 Возвращает num_channels_
```

<a id="sym-2009129"></a>

## webrtc::Block::SetNumChannels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block.h, строка 39 · function

```
void webrtc::Block::SetNumChannels(int num_channels)
```

AST · строки 39–43

```
40 Записывает в num_channels_ значение num_channels
41 Вызывает data_.resize(num_bands_ * num_channels_ * kBlockSize)
42 Вызывает std::fill(data_.begin(), data_.end(), 0.0f)
```

<a id="sym-2009130"></a>

## webrtc::Block::begin

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block.h, строка 46 · function

```
auto webrtc::Block::begin(int band,int channel)
```

AST · строки 46–48

```
47 Возвращает data_.begin() + GetIndex(band, channel)
```

<a id="sym-2009131"></a>

## webrtc::Block::begin

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block.h, строка 50 · function

```
auto webrtc::Block::begin(int band,int channel) const
```

AST · строки 50–52

```
51 Возвращает data_.begin() + GetIndex(band, channel)
```

<a id="sym-2009132"></a>

## webrtc::Block::end

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block.h, строка 54 · function

```
auto webrtc::Block::end(int band,int channel)
```

AST · строки 54–54

```
54 Возвращает begin(band, channel) + kBlockSize
```

<a id="sym-2009133"></a>

## webrtc::Block::end

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block.h, строка 56 · function

```
auto webrtc::Block::end(int band,int channel) const
```

AST · строки 56–58

```
57 Возвращает begin(band, channel) + kBlockSize
```

<a id="sym-2009134"></a>

## webrtc::Block::View

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block.h, строка 61 · function

```
rtc::ArrayView<float,kBlockSize> webrtc::Block::View(int band,int channel)
```

AST · строки 61–64

```
62 Возвращает rtc::ArrayView<float, kBlockSize>(&data_[GetIndex(band, channel)], kBlockSize)
```

<a id="sym-2009135"></a>

## webrtc::Block::View

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block.h, строка 66 · function

```
rtc::ArrayView<const float,kBlockSize> webrtc::Block::View(int band,int channel) const
```

AST · строки 66–69

```
67 Возвращает rtc::ArrayView<const float, kBlockSize>( &data_[GetIndex(band, channel)], kBlockSize)
```

<a id="sym-2009136"></a>

## webrtc::Block::Swap

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block.h, строка 72 · function

```
void webrtc::Block::Swap(Block & b)
```

AST · строки 72–76

```
73 Вызывает std::swap(num_bands_, b.num_bands_)
74 Вызывает std::swap(num_channels_, b.num_channels_)
75 Вызывает data_.swap(b.data_)
```

<a id="sym-2009137"></a>

## webrtc::Block::GetIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block.h, строка 81 · function

```
int webrtc::Block::GetIndex(int band,int channel) const
```

AST · строки 81–83

```
82 Возвращает (band * num_channels_ + channel) * kBlockSize
```

<a id="sym-2009138"></a>

## webrtc::BlockBuffer::BlockBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_buffer.h, строка 26 · prototype

```
webrtc::BlockBuffer::BlockBuffer(size_t size,size_t num_bands,size_t num_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009139"></a>

## webrtc::BlockBuffer::~BlockBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_buffer.h, строка 27 · prototype

```
webrtc::BlockBuffer::~BlockBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009140"></a>

## webrtc::BlockBuffer::IncIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_buffer.h, строка 29 · function

```
int webrtc::BlockBuffer::IncIndex(int index) const
```

AST · строки 29–32

```
30 Вызывает RTC_DCHECK_EQ(buffer.size(), static_cast<size_t>(size))
31 Возвращает index < size - 1 ? index + 1 : 0
```

<a id="sym-2009141"></a>

## webrtc::BlockBuffer::DecIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_buffer.h, строка 34 · function

```
int webrtc::BlockBuffer::DecIndex(int index) const
```

AST · строки 34–37

```
35 Вызывает RTC_DCHECK_EQ(buffer.size(), static_cast<size_t>(size))
36 Возвращает index > 0 ? index - 1 : size - 1
```

<a id="sym-2009142"></a>

## webrtc::BlockBuffer::OffsetIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_buffer.h, строка 39 · function

```
int webrtc::BlockBuffer::OffsetIndex(int index,int offset) const
```

AST · строки 39–43

```
40 Вызывает RTC_DCHECK_EQ(buffer.size(), static_cast<size_t>(size))
41 Вызывает RTC_DCHECK_GE(size, offset)
42 Возвращает (size + index + offset) % size
```

<a id="sym-2009143"></a>

## webrtc::BlockBuffer::UpdateWriteIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_buffer.h, строка 45 · function

```
void webrtc::BlockBuffer::UpdateWriteIndex(int offset)
```

AST · строки 45–45

```
45 Записывает в write значение OffsetIndex(write, offset)
```

<a id="sym-2009144"></a>

## webrtc::BlockBuffer::IncWriteIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_buffer.h, строка 46 · function

```
void webrtc::BlockBuffer::IncWriteIndex()
```

AST · строки 46–46

```
46 Записывает в write значение IncIndex(write)
```

<a id="sym-2009145"></a>

## webrtc::BlockBuffer::DecWriteIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_buffer.h, строка 47 · function

```
void webrtc::BlockBuffer::DecWriteIndex()
```

AST · строки 47–47

```
47 Записывает в write значение DecIndex(write)
```

<a id="sym-2009146"></a>

## webrtc::BlockBuffer::UpdateReadIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_buffer.h, строка 48 · function

```
void webrtc::BlockBuffer::UpdateReadIndex(int offset)
```

AST · строки 48–48

```
48 Записывает в read значение OffsetIndex(read, offset)
```

<a id="sym-2009147"></a>

## webrtc::BlockBuffer::IncReadIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_buffer.h, строка 49 · function

```
void webrtc::BlockBuffer::IncReadIndex()
```

AST · строки 49–49

```
49 Записывает в read значение IncIndex(read)
```

<a id="sym-2009148"></a>

## webrtc::BlockBuffer::DecReadIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_buffer.h, строка 50 · function

```
void webrtc::BlockBuffer::DecReadIndex()
```

AST · строки 50–50

```
50 Записывает в read значение DecIndex(read)
```

<a id="sym-2009149"></a>

## webrtc::BlockDelayBuffer::BlockDelayBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_delay_buffer.h, строка 26 · prototype

```
webrtc::BlockDelayBuffer::BlockDelayBuffer(size_t num_channels,size_t num_bands,size_t frame_length,size_t delay_samples)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009150"></a>

## webrtc::BlockDelayBuffer::~BlockDelayBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_delay_buffer.h, строка 30 · prototype

```
webrtc::BlockDelayBuffer::~BlockDelayBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009151"></a>

## webrtc::BlockDelayBuffer::DelaySignal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_delay_buffer.h, строка 33 · prototype

```
void webrtc::BlockDelayBuffer::DelaySignal(AudioBuffer * frame)
```

Комментарий исходника

```
Delays the samples by the specified delay.
```

<a id="sym-2009152"></a>

## webrtc::BlockFramer::BlockFramer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_framer.h, строка 30 · prototype

```
webrtc::BlockFramer::BlockFramer(size_t num_bands,size_t num_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009153"></a>

## webrtc::BlockFramer::~BlockFramer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_framer.h, строка 31 · prototype

```
webrtc::BlockFramer::~BlockFramer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009154"></a>

## webrtc::BlockFramer::BlockFramer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_framer.h, строка 32 · prototype

```
webrtc::BlockFramer::BlockFramer(const BlockFramer &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009155"></a>

## webrtc::BlockFramer::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_framer.h, строка 33 · prototype

```
BlockFramer & webrtc::BlockFramer::operator =(const BlockFramer &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009156"></a>

## webrtc::BlockFramer::InsertBlock

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_framer.h, строка 36 · prototype

```
void webrtc::BlockFramer::InsertBlock(const Block & block)
```

Комментарий исходника

```
Adds a 64 sample block into the data that will form the next output frame.
```

<a id="sym-2009157"></a>

## webrtc::BlockFramer::InsertBlockAndExtractSubFrame

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_framer.h, строка 38 · prototype

```
void webrtc::BlockFramer::InsertBlockAndExtractSubFrame(const Block & block,std::vector<std::vector<rtc::ArrayView<float>>> * sub_frame)
```

Комментарий исходника

```
Adds a 64 sample block and extracts an 80 sample subframe.
```

<a id="sym-2009158"></a>

## webrtc::BlockProcessor::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_processor.h, строка 31 · prototype

```
BlockProcessor * webrtc::BlockProcessor::Create(const EchoCanceller3Config & config,int sample_rate_hz,size_t num_render_channels,size_t num_capture_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009159"></a>

## webrtc::BlockProcessor::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_processor.h, строка 36 · prototype

```
BlockProcessor * webrtc::BlockProcessor::Create(const EchoCanceller3Config & config,int sample_rate_hz,size_t num_render_channels,size_t num_capture_channels,std::unique_ptr<RenderDelayBuffer> render_buffer)
```

Комментарий исходника

```
Only used for testing purposes.
```

<a id="sym-2009160"></a>

## webrtc::BlockProcessor::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_processor.h, строка 42 · prototype

```
BlockProcessor * webrtc::BlockProcessor::Create(const EchoCanceller3Config & config,int sample_rate_hz,size_t num_render_channels,size_t num_capture_channels,std::unique_ptr<RenderDelayBuffer> render_buffer,std::unique_ptr<RenderDelayController> delay_controller,std::unique_ptr<EchoRemover> echo_remover)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009161"></a>

## webrtc::BlockProcessor::~BlockProcessor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_processor.h, строка 51 · prototype

```
webrtc::BlockProcessor::~BlockProcessor()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2009162"></a>

## webrtc::BlockProcessor::GetMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_processor.h, строка 54 · prototype

```
void webrtc::BlockProcessor::GetMetrics(EchoControl::Metrics * metrics) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009163"></a>

## webrtc::BlockProcessor::SetAudioBufferDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_processor.h, строка 57 · prototype

```
void webrtc::BlockProcessor::SetAudioBufferDelay(int delay_ms)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009164"></a>

## webrtc::BlockProcessor::ProcessCapture

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_processor.h, строка 60 · prototype

```
void webrtc::BlockProcessor::ProcessCapture(bool echo_path_gain_change,bool capture_signal_saturation,Block * linear_output,Block * capture_block)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009165"></a>

## webrtc::BlockProcessor::BufferRender

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_processor.h, строка 66 · prototype

```
void webrtc::BlockProcessor::BufferRender(const Block & render_block)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009166"></a>

## webrtc::BlockProcessor::UpdateEchoLeakageStatus

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_processor.h, строка 70 · prototype

```
void webrtc::BlockProcessor::UpdateEchoLeakageStatus(bool leakage_detected)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009167"></a>

## webrtc::BlockProcessor::SetCaptureOutputUsage

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_processor.h, строка 76 · prototype

```
void webrtc::BlockProcessor::SetCaptureOutputUsage(bool capture_output_used)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009168"></a>

## webrtc::BlockProcessorMetrics::BlockProcessorMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_processor_metrics.h, строка 19 · prototype

```
webrtc::BlockProcessorMetrics::BlockProcessorMetrics()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2009169"></a>

## webrtc::BlockProcessorMetrics::BlockProcessorMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_processor_metrics.h, строка 21 · prototype

```
webrtc::BlockProcessorMetrics::BlockProcessorMetrics(const BlockProcessorMetrics &)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009170"></a>

## webrtc::BlockProcessorMetrics::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_processor_metrics.h, строка 22 · prototype

```
BlockProcessorMetrics & webrtc::BlockProcessorMetrics::operator =(const BlockProcessorMetrics &)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009171"></a>

## webrtc::BlockProcessorMetrics::UpdateCapture

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_processor_metrics.h, строка 25 · prototype

```
void webrtc::BlockProcessorMetrics::UpdateCapture(bool underrun)
```

Комментарий исходника

```
Updates the metric with new capture data.
```

<a id="sym-2009172"></a>

## webrtc::BlockProcessorMetrics::UpdateRender

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_processor_metrics.h, строка 28 · prototype

```
void webrtc::BlockProcessorMetrics::UpdateRender(bool overrun)
```

Комментарий исходника

```
Updates the metric with new render data.
```

<a id="sym-2009173"></a>

## webrtc::BlockProcessorMetrics::MetricsReported

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_processor_metrics.h, строка 31 · function

```
bool webrtc::BlockProcessorMetrics::MetricsReported()
```

AST · строки 31–31

```
31 Возвращает metrics_reported_
```

<a id="sym-2009174"></a>

## webrtc::BlockProcessorMetrics::ResetMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/block_processor_metrics.h, строка 35 · prototype

```
void webrtc::BlockProcessorMetrics::ResetMetrics()
```

Комментарий исходника

```
Resets the metrics.
```

<a id="sym-2009175"></a>

## webrtc::ClockdriftDetector::ClockdriftDetector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/clockdrift_detector.h, строка 28 · prototype

```
webrtc::ClockdriftDetector::ClockdriftDetector()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009176"></a>

## webrtc::ClockdriftDetector::~ClockdriftDetector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/clockdrift_detector.h, строка 29 · prototype

```
webrtc::ClockdriftDetector::~ClockdriftDetector()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009177"></a>

## webrtc::ClockdriftDetector::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/clockdrift_detector.h, строка 30 · prototype

```
void webrtc::ClockdriftDetector::Update(int delay_estimate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009178"></a>

## webrtc::ClockdriftDetector::ClockdriftLevel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/clockdrift_detector.h, строка 31 · function

```
Level webrtc::ClockdriftDetector::ClockdriftLevel() const
```

AST · строки 31–31

```
31 Возвращает level_
```

<a id="sym-2009179"></a>

## webrtc::CoarseFilterUpdateGain::CoarseFilterUpdateGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/coarse_filter_update_gain.h, строка 28 · prototype

```
webrtc::CoarseFilterUpdateGain::CoarseFilterUpdateGain(const EchoCanceller3Config::Filter::CoarseConfiguration & config,size_t config_change_duration_blocks)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009180"></a>

## webrtc::CoarseFilterUpdateGain::HandleEchoPathChange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/coarse_filter_update_gain.h, строка 33 · prototype

```
void webrtc::CoarseFilterUpdateGain::HandleEchoPathChange()
```

Комментарий исходника

```
Takes action in the case of a known echo path change.
```

<a id="sym-2009181"></a>

## webrtc::CoarseFilterUpdateGain::Compute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/coarse_filter_update_gain.h, строка 36 · prototype

```
void webrtc::CoarseFilterUpdateGain::Compute(const std::array<float,kFftLengthBy2Plus1> & render_power,const RenderSignalAnalyzer & render_signal_analyzer,const FftData & E_coarse,size_t size_partitions,bool saturated_capture_signal,FftData * G)
```

Комментарий исходника

```
Computes the gain.
```

<a id="sym-2009182"></a>

## webrtc::CoarseFilterUpdateGain::SetConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/coarse_filter_update_gain.h, строка 44 · function

```
void webrtc::CoarseFilterUpdateGain::SetConfig(const EchoCanceller3Config::Filter::CoarseConfiguration & config,bool immediate_effect)
```

AST · строки 44–55

```
47 Если (immediate_effect)
48   Записывает в old_target_config_ значение current_config_ = target_config_ = config
49   Записывает в config_change_counter_ значение 0
50 Иначе
51   Записывает в old_target_config_ значение current_config_
52   Записывает в target_config_ значение config
53   Записывает в config_change_counter_ значение config_change_duration_blocks_
```

<a id="sym-2009183"></a>

## webrtc::CoarseFilterUpdateGain::UpdateCurrentConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/coarse_filter_update_gain.h, строка 69 · prototype

```
void webrtc::CoarseFilterUpdateGain::UpdateCurrentConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009184"></a>

## webrtc::aec3::EstimateComfortNoise_SSE2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/comfort_noise_generator.h, строка 28 · prototype

```
void webrtc::aec3::EstimateComfortNoise_SSE2(const std::array<float,kFftLengthBy2Plus1> & N2,uint32_t * seed,FftData * lower_band_noise,FftData * upper_band_noise)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009185"></a>

## webrtc::aec3::EstimateComfortNoise

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/comfort_noise_generator.h, строка 33 · prototype

```
void webrtc::aec3::EstimateComfortNoise(const std::array<float,kFftLengthBy2Plus1> & N2,uint32_t * seed,FftData * lower_band_noise,FftData * upper_band_noise)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009186"></a>

## webrtc::ComfortNoiseGenerator::ComfortNoiseGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/comfort_noise_generator.h, строка 43 · prototype

```
webrtc::ComfortNoiseGenerator::ComfortNoiseGenerator(const EchoCanceller3Config & config,Aec3Optimization optimization,size_t num_capture_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009187"></a>

## webrtc::ComfortNoiseGenerator::ComfortNoiseGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/comfort_noise_generator.h, строка 46 · prototype

```
webrtc::ComfortNoiseGenerator::ComfortNoiseGenerator()
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009188"></a>

## webrtc::ComfortNoiseGenerator::~ComfortNoiseGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/comfort_noise_generator.h, строка 47 · prototype

```
webrtc::ComfortNoiseGenerator::~ComfortNoiseGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009189"></a>

## webrtc::ComfortNoiseGenerator::ComfortNoiseGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/comfort_noise_generator.h, строка 48 · prototype

```
webrtc::ComfortNoiseGenerator::ComfortNoiseGenerator(const ComfortNoiseGenerator &)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009190"></a>

## webrtc::ComfortNoiseGenerator::Compute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/comfort_noise_generator.h, строка 51 · prototype

```
void webrtc::ComfortNoiseGenerator::Compute(bool saturated_capture,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> capture_spectrum,rtc::ArrayView<FftData> lower_band_noise,rtc::ArrayView<FftData> upper_band_noise)
```

Комментарий исходника

```
Computes the comfort noise.
```

<a id="sym-2009191"></a>

## webrtc::ComfortNoiseGenerator::NoiseSpectrum

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/comfort_noise_generator.h, строка 58 · function

```
rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> webrtc::ComfortNoiseGenerator::NoiseSpectrum() const
```

AST · строки 58–61

```
60 Возвращает N2_
```

<a id="sym-2009192"></a>

## webrtc::ConfigSelector::ConfigSelector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/config_selector.h, строка 22 · prototype

```
webrtc::ConfigSelector::ConfigSelector(const EchoCanceller3Config & config,const absl::optional<EchoCanceller3Config> & multichannel_config,int num_render_input_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009193"></a>

## webrtc::ConfigSelector::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/config_selector.h, строка 29 · prototype

```
void webrtc::ConfigSelector::Update(bool multichannel_content)
```

Комментарий исходника

```
Updates the config selection based on the detection of multichannel
content.
```

<a id="sym-2009194"></a>

## webrtc::ConfigSelector::active_config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/config_selector.h, строка 31 · function

```
const EchoCanceller3Config & webrtc::ConfigSelector::active_config() const
```

Границы Ctags · строки 31–31

```
31 Возвращает *active_config_
```

<a id="sym-2009195"></a>

## webrtc::Decimator::Decimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/decimator.h, строка 26 · prototype

```
webrtc::Decimator::Decimator(size_t down_sampling_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009196"></a>

## webrtc::Decimator::Decimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/decimator.h, строка 28 · prototype

```
webrtc::Decimator::Decimator(const Decimator &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009197"></a>

## webrtc::Decimator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/decimator.h, строка 29 · prototype

```
Decimator & webrtc::Decimator::operator =(const Decimator &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009198"></a>

## webrtc::Decimator::Decimate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/decimator.h, строка 32 · prototype

```
void webrtc::Decimator::Decimate(rtc::ArrayView<const float> in,rtc::ArrayView<float> out)
```

Комментарий исходника

```
Downsamples the signal.
```

<a id="sym-2009199"></a>

## webrtc::DelayEstimate::DelayEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/delay_estimate.h, строка 22 · function

```
webrtc::DelayEstimate::DelayEstimate(Quality quality,size_t delay)
```

AST · строки 22–23

```
23 Инициализирует — : quality(quality), delay(delay)
23 Пустое тело функции.
```

<a id="sym-2009200"></a>

## webrtc::DominantNearendDetector::DominantNearendDetector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/dominant_nearend_detector.h, строка 24 · prototype

```
webrtc::DominantNearendDetector::DominantNearendDetector(const EchoCanceller3Config::Suppressor::DominantNearendDetection & config,size_t num_capture_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009201"></a>

## webrtc::DominantNearendDetector::IsNearendState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/dominant_nearend_detector.h, строка 29 · function

```
bool webrtc::DominantNearendDetector::IsNearendState() const
```

AST · строки 29–29

```
29 Возвращает nearend_state_
```

<a id="sym-2009202"></a>

## webrtc::DominantNearendDetector::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/dominant_nearend_detector.h, строка 32 · prototype

```
void webrtc::DominantNearendDetector::Update(rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> nearend_spectrum,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> residual_echo_spectrum,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> comfort_noise_spectrum,bool initial_state)
```

Комментарий исходника

```
Updates the state selection based on latest spectral estimates.
```

<a id="sym-2009203"></a>

## webrtc::DownsampledRenderBuffer::DownsampledRenderBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/downsampled_render_buffer.h, строка 24 · prototype

```
webrtc::DownsampledRenderBuffer::DownsampledRenderBuffer(size_t downsampled_buffer_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009204"></a>

## webrtc::DownsampledRenderBuffer::~DownsampledRenderBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/downsampled_render_buffer.h, строка 25 · prototype

```
webrtc::DownsampledRenderBuffer::~DownsampledRenderBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009205"></a>

## webrtc::DownsampledRenderBuffer::IncIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/downsampled_render_buffer.h, строка 27 · function

```
int webrtc::DownsampledRenderBuffer::IncIndex(int index) const
```

AST · строки 27–30

```
28 Вызывает RTC_DCHECK_EQ(buffer.size(), static_cast<size_t>(size))
29 Возвращает index < size - 1 ? index + 1 : 0
```

<a id="sym-2009206"></a>

## webrtc::DownsampledRenderBuffer::DecIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/downsampled_render_buffer.h, строка 32 · function

```
int webrtc::DownsampledRenderBuffer::DecIndex(int index) const
```

AST · строки 32–35

```
33 Вызывает RTC_DCHECK_EQ(buffer.size(), static_cast<size_t>(size))
34 Возвращает index > 0 ? index - 1 : size - 1
```

<a id="sym-2009207"></a>

## webrtc::DownsampledRenderBuffer::OffsetIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/downsampled_render_buffer.h, строка 37 · function

```
int webrtc::DownsampledRenderBuffer::OffsetIndex(int index,int offset) const
```

AST · строки 37–41

```
38 Вызывает RTC_DCHECK_GE(buffer.size(), offset)
39 Вызывает RTC_DCHECK_EQ(buffer.size(), static_cast<size_t>(size))
40 Возвращает (size + index + offset) % size
```

<a id="sym-2009208"></a>

## webrtc::DownsampledRenderBuffer::UpdateWriteIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/downsampled_render_buffer.h, строка 43 · function

```
void webrtc::DownsampledRenderBuffer::UpdateWriteIndex(int offset)
```

AST · строки 43–43

```
43 Записывает в write значение OffsetIndex(write, offset)
```

<a id="sym-2009209"></a>

## webrtc::DownsampledRenderBuffer::IncWriteIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/downsampled_render_buffer.h, строка 44 · function

```
void webrtc::DownsampledRenderBuffer::IncWriteIndex()
```

AST · строки 44–44

```
44 Записывает в write значение IncIndex(write)
```

<a id="sym-2009210"></a>

## webrtc::DownsampledRenderBuffer::DecWriteIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/downsampled_render_buffer.h, строка 45 · function

```
void webrtc::DownsampledRenderBuffer::DecWriteIndex()
```

AST · строки 45–45

```
45 Записывает в write значение DecIndex(write)
```

<a id="sym-2009211"></a>

## webrtc::DownsampledRenderBuffer::UpdateReadIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/downsampled_render_buffer.h, строка 46 · function

```
void webrtc::DownsampledRenderBuffer::UpdateReadIndex(int offset)
```

AST · строки 46–46

```
46 Записывает в read значение OffsetIndex(read, offset)
```

<a id="sym-2009212"></a>

## webrtc::DownsampledRenderBuffer::IncReadIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/downsampled_render_buffer.h, строка 47 · function

```
void webrtc::DownsampledRenderBuffer::IncReadIndex()
```

AST · строки 47–47

```
47 Записывает в read значение IncIndex(read)
```

<a id="sym-2009213"></a>

## webrtc::DownsampledRenderBuffer::DecReadIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/downsampled_render_buffer.h, строка 48 · function

```
void webrtc::DownsampledRenderBuffer::DecReadIndex()
```

AST · строки 48–48

```
48 Записывает в read значение DecIndex(read)
```

<a id="sym-2009214"></a>

## webrtc::EchoAudibility::EchoAudibility

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_audibility.h, строка 27 · prototype

```
webrtc::EchoAudibility::EchoAudibility(bool use_render_stationarity_at_init)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009215"></a>

## webrtc::EchoAudibility::~EchoAudibility

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_audibility.h, строка 28 · prototype

```
webrtc::EchoAudibility::~EchoAudibility()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009216"></a>

## webrtc::EchoAudibility::EchoAudibility

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_audibility.h, строка 30 · prototype

```
webrtc::EchoAudibility::EchoAudibility(const EchoAudibility &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009217"></a>

## webrtc::EchoAudibility::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_audibility.h, строка 31 · prototype

```
EchoAudibility & webrtc::EchoAudibility::operator =(const EchoAudibility &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009218"></a>

## webrtc::EchoAudibility::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_audibility.h, строка 34 · prototype

```
void webrtc::EchoAudibility::Update(const RenderBuffer & render_buffer,rtc::ArrayView<const float> average_reverb,int min_channel_delay_blocks,bool external_delay_seen)
```

Комментарий исходника

```
Feed new render data to the echo audibility estimator.
```

<a id="sym-2009219"></a>

## webrtc::EchoAudibility::GetResidualEchoScaling

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_audibility.h, строка 39 · function

```
void webrtc::EchoAudibility::GetResidualEchoScaling(bool filter_has_had_time_to_converge,rtc::ArrayView<float> residual_scaling) const
```

AST · строки 39–50

```
41 Цикл — for (size_t band = 0; band < residual_scaling.size(); ++band)
42   Если (render_stationarity_.IsBandStationary(band) && (filter_has_had_time_to_converge || use_render_stationarity_at_init_))
45     Записывает в residual_scaling[band] значение 0.f
46   Иначе
47     Записывает в residual_scaling[band] значение 1.0f
```

<a id="sym-2009220"></a>

## webrtc::EchoAudibility::IsBlockStationary

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_audibility.h, строка 53 · function

```
bool webrtc::EchoAudibility::IsBlockStationary() const
```

Возвращает результат render_stationarity_.IsBlockStationary без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–55

```
54 Возвращает render_stationarity_.IsBlockStationary()
```

<a id="sym-2009221"></a>

## webrtc::EchoAudibility::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_audibility.h, строка 59 · prototype

```
void webrtc::EchoAudibility::Reset()
```

Комментарий исходника

```
Reset the EchoAudibility class.
```

<a id="sym-2009222"></a>

## webrtc::EchoAudibility::UpdateRenderStationarityFlags

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_audibility.h, строка 62 · prototype

```
void webrtc::EchoAudibility::UpdateRenderStationarityFlags(const RenderBuffer & render_buffer,rtc::ArrayView<const float> average_reverb,int delay_blocks)
```

Комментарий исходника

```
Updates the render stationarity flags for the current frame.
```

<a id="sym-2009223"></a>

## webrtc::EchoAudibility::UpdateRenderNoiseEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_audibility.h, строка 68 · prototype

```
void webrtc::EchoAudibility::UpdateRenderNoiseEstimator(const SpectrumBuffer & spectrum_buffer,const BlockBuffer & block_buffer,bool external_delay_seen)
```

Комментарий исходника

```
Updates the noise estimator with the new render data since the previous
call to this method.
```

<a id="sym-2009224"></a>

## webrtc::EchoAudibility::IsRenderTooLow

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_audibility.h, строка 74 · prototype

```
bool webrtc::EchoAudibility::IsRenderTooLow(const BlockBuffer & block_buffer)
```

Комментарий исходника

```
Returns a bool being true if the render signal contains just close to zero
values.
```

<a id="sym-2009225"></a>

## webrtc::AdjustConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 43 · prototype

```
EchoCanceller3Config webrtc::AdjustConfig(const EchoCanceller3Config & config)
```

Комментарий исходника

```
Method for adjusting config parameter dependencies.
Only to be used externally to AEC3 for testing purposes.
TODO(webrtc:5298): Move this to a separate file.
```

<a id="sym-2009226"></a>

## webrtc::Aec3RenderQueueItemVerifier::Aec3RenderQueueItemVerifier

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 49 · function

```
webrtc::Aec3RenderQueueItemVerifier::Aec3RenderQueueItemVerifier(size_t num_bands,size_t num_channels,size_t frame_length)
```

AST · строки 49–54

```
52 Инициализирует — : num_bands_(num_bands), num_channels_(num_channels), frame_length_(frame_length)
54 Пустое тело функции.
```

<a id="sym-2009227"></a>

## webrtc::Aec3RenderQueueItemVerifier::operator ()

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 56 · function

```
bool webrtc::Aec3RenderQueueItemVerifier::operator ()(const std::vector<std::vector<std::vector<float>>> & v) const
```

AST · строки 56–71

```
57 Если (v.size() != num_bands_)
58   Возвращает false
60 Перебор — for (const auto& band : v)
61   Если (band.size() != num_channels_)
62     Возвращает false
64   Перебор — for (const auto& channel : band)
65     Если (channel.size() != frame_length_)
66       Возвращает false
70 Возвращает true
```

<a id="sym-2009228"></a>

## webrtc::EchoCanceller3::EchoCanceller3

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 91 · prototype

```
webrtc::EchoCanceller3::EchoCanceller3(const EchoCanceller3Config & config,const absl::optional<EchoCanceller3Config> & multichannel_config,int sample_rate_hz,size_t num_render_channels,size_t num_capture_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009229"></a>

## webrtc::EchoCanceller3::EchoCanceller3

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 100 · prototype

```
webrtc::EchoCanceller3::EchoCanceller3(const EchoCanceller3 &)
```

Явное объявление · строки 100–100

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009230"></a>

## webrtc::EchoCanceller3::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 101 · prototype

```
EchoCanceller3 & webrtc::EchoCanceller3::operator =(const EchoCanceller3 &)
```

Явное объявление · строки 101–101

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009231"></a>

## webrtc::EchoCanceller3::AnalyzeRender

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 105 · function

```
void webrtc::EchoCanceller3::AnalyzeRender(AudioBuffer * render)
```

Передаёт управление AnalyzeRender с аргументами *render. Сам вызов записан как отдельная инструкция.

AST · строки 105–105

```
105 Вызывает AnalyzeRender(*render)
```

<a id="sym-2009232"></a>

## webrtc::EchoCanceller3::AnalyzeCapture

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 107 · function

```
void webrtc::EchoCanceller3::AnalyzeCapture(AudioBuffer * capture)
```

Передаёт управление AnalyzeCapture с аргументами *capture. Сам вызов записан как отдельная инструкция.

AST · строки 107–109

```
108 Вызывает AnalyzeCapture(*capture)
```

<a id="sym-2009233"></a>

## webrtc::EchoCanceller3::ProcessCapture

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 112 · prototype

```
void webrtc::EchoCanceller3::ProcessCapture(AudioBuffer * capture,bool level_change)
```

Комментарий исходника

```
Processes the split-band domain capture signal in order to remove any echo
present in the signal.
```

<a id="sym-2009234"></a>

## webrtc::EchoCanceller3::ProcessCapture

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 114 · prototype

```
void webrtc::EchoCanceller3::ProcessCapture(AudioBuffer * capture,AudioBuffer * linear_output,bool level_change)
```

Комментарий исходника

```
As above, but also returns the linear filter output.
```

<a id="sym-2009235"></a>

## webrtc::EchoCanceller3::GetMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 118 · prototype

```
Metrics webrtc::EchoCanceller3::GetMetrics() const
```

Комментарий исходника

```
Collect current metrics from the echo canceller.
```

<a id="sym-2009236"></a>

## webrtc::EchoCanceller3::SetAudioBufferDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 120 · prototype

```
void webrtc::EchoCanceller3::SetAudioBufferDelay(int delay_ms)
```

Комментарий исходника

```
Provides an optional external estimate of the audio buffer delay.
```

<a id="sym-2009237"></a>

## webrtc::EchoCanceller3::SetCaptureOutputUsage

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 126 · prototype

```
void webrtc::EchoCanceller3::SetCaptureOutputUsage(bool capture_output_used)
```

Комментарий исходника

```
Specifies whether the capture output will be used. The purpose of this is
to allow the echo controller to deactivate some of the processing when the
resulting output is anyway not used, for instance when the endpoint is
muted.
```

<a id="sym-2009238"></a>

## webrtc::EchoCanceller3::ActiveProcessing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 128 · prototype

```
bool webrtc::EchoCanceller3::ActiveProcessing() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009239"></a>

## webrtc::EchoCanceller3::UpdateEchoLeakageStatus

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 134 · function

```
void webrtc::EchoCanceller3::UpdateEchoLeakageStatus(bool leakage_detected)
```

AST · строки 134–137

```
135 Вызывает RTC_DCHECK_RUNS_SERIALIZED(&capture_race_checker_)
136 Вызывает block_processor_->UpdateEchoLeakageStatus(leakage_detected)
```

<a id="sym-2009240"></a>

## webrtc::EchoCanceller3::CreateDefaultMultichannelConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 140 · prototype

```
EchoCanceller3Config webrtc::EchoCanceller3::CreateDefaultMultichannelConfig()
```

Комментарий исходника

```
Produces a default configuration for multichannel.
```

<a id="sym-2009241"></a>

## webrtc::EchoCanceller3::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 144 · prototype

```
webrtc::EchoCanceller3::FRIEND_TEST_ALL_PREFIXES(EchoCanceller3,DetectionOfProperStereo)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009242"></a>

## webrtc::EchoCanceller3::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 145 · prototype

```
webrtc::EchoCanceller3::FRIEND_TEST_ALL_PREFIXES(EchoCanceller3,DetectionOfProperStereoUsingThreshold)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009243"></a>

## webrtc::EchoCanceller3::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 147 · prototype

```
webrtc::EchoCanceller3::FRIEND_TEST_ALL_PREFIXES(EchoCanceller3,DetectionOfProperStereoUsingHysteresis)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009244"></a>

## webrtc::EchoCanceller3::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 149 · prototype

```
webrtc::EchoCanceller3::FRIEND_TEST_ALL_PREFIXES(EchoCanceller3,StereoContentDetectionForMonoSignals)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009245"></a>

## webrtc::EchoCanceller3::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 156 · prototype

```
void webrtc::EchoCanceller3::Initialize()
```

Комментарий исходника

```
(Re-)Initializes the selected subset of the EchoCanceller3 fields, at
creation as well as during reconfiguration.
```

<a id="sym-2009246"></a>

## webrtc::EchoCanceller3::SetBlockProcessorForTesting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 159 · prototype

```
void webrtc::EchoCanceller3::SetBlockProcessorForTesting(std::unique_ptr<BlockProcessor> block_processor)
```

Комментарий исходника

```
Only for testing. Replaces the internal block processor.
```

<a id="sym-2009247"></a>

## webrtc::EchoCanceller3::StereoRenderProcessingActiveForTesting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 163 · function

```
bool webrtc::EchoCanceller3::StereoRenderProcessingActiveForTesting() const
```

Возвращает результат multichannel_content_detector_.IsProperMultiChannelContentDetected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–165

```
164 Возвращает multichannel_content_detector_.IsProperMultiChannelContentDetected()
```

<a id="sym-2009248"></a>

## webrtc::EchoCanceller3::GetActiveConfigForTesting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 168 · function

```
const EchoCanceller3Config & webrtc::EchoCanceller3::GetActiveConfigForTesting() const
```

Возвращает результат config_selector_.active_config без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 168–170

```
169 Возвращает config_selector_.active_config()
```

<a id="sym-2009249"></a>

## webrtc::EchoCanceller3::EmptyRenderQueue

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 173 · prototype

```
void webrtc::EchoCanceller3::EmptyRenderQueue()
```

Комментарий исходника

```
Empties the render SwapQueue.
```

<a id="sym-2009250"></a>

## webrtc::EchoCanceller3::AnalyzeRender

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 177 · prototype

```
void webrtc::EchoCanceller3::AnalyzeRender(const AudioBuffer & render)
```

Комментарий исходника

```
Analyzes and stores an internal copy of the split-band domain render
signal.
```

<a id="sym-2009251"></a>

## webrtc::EchoCanceller3::AnalyzeCapture

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 179 · prototype

```
void webrtc::EchoCanceller3::AnalyzeCapture(const AudioBuffer & capture)
```

Комментарий исходника

```
Analyzes the full-band domain capture signal to detect signal saturation.
```

<a id="sym-2009252"></a>

## webrtc::EchoCanceller3::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 186 · prototype

```
std::unique_ptr<RenderWriter> render_writer_ webrtc::EchoCanceller3::RTC_GUARDED_BY(render_race_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2009253"></a>

## webrtc::EchoCanceller3::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 200 · prototype

```
std::unique_ptr<BlockFramer> linear_output_framer_ webrtc::EchoCanceller3::RTC_GUARDED_BY(capture_race_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2009254"></a>

## webrtc::EchoCanceller3::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 201 · prototype

```
BlockFramer output_framer_ webrtc::EchoCanceller3::RTC_GUARDED_BY(capture_race_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2009255"></a>

## webrtc::EchoCanceller3::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 202 · prototype

```
FrameBlocker capture_blocker_ webrtc::EchoCanceller3::RTC_GUARDED_BY(capture_race_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2009256"></a>

## webrtc::EchoCanceller3::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 204 · prototype

```
std::unique_ptr<FrameBlocker> render_blocker_ webrtc::EchoCanceller3::RTC_GUARDED_BY(capture_race_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2009257"></a>

## webrtc::EchoCanceller3::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 209 · prototype

```
std::unique_ptr<BlockProcessor> block_processor_ webrtc::EchoCanceller3::RTC_GUARDED_BY(capture_race_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2009258"></a>

## webrtc::EchoCanceller3::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 211 · prototype

```
std::vector<std::vector<std::vector<float>>> render_queue_output_frame_ webrtc::EchoCanceller3::RTC_GUARDED_BY(capture_race_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2009259"></a>

## webrtc::EchoCanceller3::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 212 · prototype

```
bool saturated_microphone_signal_ webrtc::EchoCanceller3::RTC_GUARDED_BY(capture_race_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2009260"></a>

## webrtc::EchoCanceller3::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 214 · prototype

```
Block render_block_ webrtc::EchoCanceller3::RTC_GUARDED_BY(capture_race_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2009261"></a>

## webrtc::EchoCanceller3::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 216 · prototype

```
std::unique_ptr<Block> linear_output_block_ webrtc::EchoCanceller3::RTC_GUARDED_BY(capture_race_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2009262"></a>

## webrtc::EchoCanceller3::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 217 · prototype

```
Block capture_block_ webrtc::EchoCanceller3::RTC_GUARDED_BY(capture_race_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2009263"></a>

## webrtc::EchoCanceller3::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 219 · prototype

```
std::vector<std::vector<rtc::ArrayView<float>>> render_sub_frame_view_ webrtc::EchoCanceller3::RTC_GUARDED_BY(capture_race_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2009264"></a>

## webrtc::EchoCanceller3::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 221 · prototype

```
std::vector<std::vector<rtc::ArrayView<float>>> linear_output_sub_frame_view_ webrtc::EchoCanceller3::RTC_GUARDED_BY(capture_race_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2009265"></a>

## webrtc::EchoCanceller3::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 223 · prototype

```
std::vector<std::vector<rtc::ArrayView<float>>> capture_sub_frame_view_ webrtc::EchoCanceller3::RTC_GUARDED_BY(capture_race_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2009266"></a>

## webrtc::EchoCanceller3::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 225 · prototype

```
std::unique_ptr<BlockDelayBuffer> block_delay_buffer_ webrtc::EchoCanceller3::RTC_GUARDED_BY(capture_race_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2009267"></a>

## webrtc::EchoCanceller3::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_canceller3.h, строка 226 · prototype

```
ApiCallJitterMetrics api_call_metrics_ webrtc::EchoCanceller3::RTC_GUARDED_BY(capture_race_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2009268"></a>

## webrtc::EchoPathDelayEstimator::EchoPathDelayEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_path_delay_estimator.h, строка 35 · prototype

```
webrtc::EchoPathDelayEstimator::EchoPathDelayEstimator(ApmDataDumper * data_dumper,const EchoCanceller3Config & config,size_t num_capture_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009269"></a>

## webrtc::EchoPathDelayEstimator::~EchoPathDelayEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_path_delay_estimator.h, строка 38 · prototype

```
webrtc::EchoPathDelayEstimator::~EchoPathDelayEstimator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009270"></a>

## webrtc::EchoPathDelayEstimator::EchoPathDelayEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_path_delay_estimator.h, строка 40 · prototype

```
webrtc::EchoPathDelayEstimator::EchoPathDelayEstimator(const EchoPathDelayEstimator &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009271"></a>

## webrtc::EchoPathDelayEstimator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_path_delay_estimator.h, строка 41 · prototype

```
EchoPathDelayEstimator & webrtc::EchoPathDelayEstimator::operator =(const EchoPathDelayEstimator &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009272"></a>

## webrtc::EchoPathDelayEstimator::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_path_delay_estimator.h, строка 45 · prototype

```
void webrtc::EchoPathDelayEstimator::Reset(bool reset_delay_confidence)
```

Комментарий исходника

```
Resets the estimation. If the delay confidence is reset, the reset behavior
is as if the call is restarted.
```

<a id="sym-2009273"></a>

## webrtc::EchoPathDelayEstimator::EstimateDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_path_delay_estimator.h, строка 48 · prototype

```
absl::optional<DelayEstimate> webrtc::EchoPathDelayEstimator::EstimateDelay(const DownsampledRenderBuffer & render_buffer,const Block & capture)
```

Комментарий исходника

```
Produce a delay estimate if such is avaliable.
```

<a id="sym-2009274"></a>

## webrtc::EchoPathDelayEstimator::LogDelayEstimationProperties

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_path_delay_estimator.h, строка 53 · function

```
void webrtc::EchoPathDelayEstimator::LogDelayEstimationProperties(int sample_rate_hz,size_t shift) const
```

Передаёт управление matched_filter_.LogFilterProperties с аргументами sample_rate_hz, shift, down_sampling_factor_. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
54 Вызывает matched_filter_.LogFilterProperties(sample_rate_hz, shift, down_sampling_factor_)
```

<a id="sym-2009275"></a>

## webrtc::EchoPathDelayEstimator::Clockdrift

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_path_delay_estimator.h, строка 59 · function

```
ClockdriftDetector::Level webrtc::EchoPathDelayEstimator::Clockdrift() const
```

Возвращает результат clockdrift_detector_.ClockdriftLevel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–61

```
60 Возвращает clockdrift_detector_.ClockdriftLevel()
```

<a id="sym-2009276"></a>

## webrtc::EchoPathDelayEstimator::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_path_delay_estimator.h, строка 76 · prototype

```
void webrtc::EchoPathDelayEstimator::Reset(bool reset_lag_aggregator,bool reset_delay_confidence)
```

Комментарий исходника

```
Internal reset method with more granularity.
```

<a id="sym-2009277"></a>

## webrtc::EchoPathVariability::EchoPathVariability

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_path_variability.h, строка 23 · prototype

```
webrtc::EchoPathVariability::EchoPathVariability(bool gain_change,DelayAdjustment delay_change,bool clock_drift)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009278"></a>

## webrtc::EchoPathVariability::AudioPathChanged

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_path_variability.h, строка 27 · function

```
bool webrtc::EchoPathVariability::AudioPathChanged() const
```

AST · строки 27–29

```
28 Возвращает gain_change || delay_change != DelayAdjustment::kNone
```

<a id="sym-2009279"></a>

## webrtc::EchoRemover::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_remover.h, строка 29 · prototype

```
EchoRemover * webrtc::EchoRemover::Create(const EchoCanceller3Config & config,int sample_rate_hz,size_t num_render_channels,size_t num_capture_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009280"></a>

## webrtc::EchoRemover::~EchoRemover

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_remover.h, строка 33 · prototype

```
webrtc::EchoRemover::~EchoRemover()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2009281"></a>

## webrtc::EchoRemover::GetMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_remover.h, строка 36 · prototype

```
void webrtc::EchoRemover::GetMetrics(EchoControl::Metrics * metrics) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009282"></a>

## webrtc::EchoRemover::ProcessCapture

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_remover.h, строка 41 · prototype

```
void webrtc::EchoRemover::ProcessCapture(EchoPathVariability echo_path_variability,bool capture_signal_saturation,const absl::optional<DelayEstimate> & external_delay,RenderBuffer * render_buffer,Block * linear_output,Block * capture)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009283"></a>

## webrtc::EchoRemover::UpdateEchoLeakageStatus

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_remover.h, строка 51 · prototype

```
void webrtc::EchoRemover::UpdateEchoLeakageStatus(bool leakage_detected)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009284"></a>

## webrtc::EchoRemover::SetCaptureOutputUsage

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_remover.h, строка 57 · prototype

```
void webrtc::EchoRemover::SetCaptureOutputUsage(bool capture_output_used)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009285"></a>

## webrtc::EchoRemoverMetrics::DbMetric::DbMetric

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_remover_metrics.h, строка 25 · prototype

```
webrtc::EchoRemoverMetrics::DbMetric::DbMetric()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009286"></a>

## webrtc::EchoRemoverMetrics::DbMetric::DbMetric

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_remover_metrics.h, строка 26 · prototype

```
webrtc::EchoRemoverMetrics::DbMetric::DbMetric(float sum_value,float floor_value,float ceil_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009287"></a>

## webrtc::EchoRemoverMetrics::DbMetric::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_remover_metrics.h, строка 27 · prototype

```
void webrtc::EchoRemoverMetrics::DbMetric::Update(float value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009288"></a>

## webrtc::EchoRemoverMetrics::DbMetric::UpdateInstant

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_remover_metrics.h, строка 28 · prototype

```
void webrtc::EchoRemoverMetrics::DbMetric::UpdateInstant(float value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009289"></a>

## webrtc::EchoRemoverMetrics::EchoRemoverMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_remover_metrics.h, строка 34 · prototype

```
webrtc::EchoRemoverMetrics::EchoRemoverMetrics()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009290"></a>

## webrtc::EchoRemoverMetrics::EchoRemoverMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_remover_metrics.h, строка 36 · prototype

```
webrtc::EchoRemoverMetrics::EchoRemoverMetrics(const EchoRemoverMetrics &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009291"></a>

## webrtc::EchoRemoverMetrics::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_remover_metrics.h, строка 37 · prototype

```
EchoRemoverMetrics & webrtc::EchoRemoverMetrics::operator =(const EchoRemoverMetrics &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009292"></a>

## webrtc::EchoRemoverMetrics::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_remover_metrics.h, строка 40 · prototype

```
void webrtc::EchoRemoverMetrics::Update(const AecState & aec_state,const std::array<float,kFftLengthBy2Plus1> & comfort_noise_spectrum,const std::array<float,kFftLengthBy2Plus1> & suppressor_gain)
```

Комментарий исходника

```
Updates the metric with new data.
```

<a id="sym-2009293"></a>

## webrtc::EchoRemoverMetrics::MetricsReported

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_remover_metrics.h, строка 46 · function

```
bool webrtc::EchoRemoverMetrics::MetricsReported()
```

AST · строки 46–46

```
46 Возвращает metrics_reported_
```

<a id="sym-2009294"></a>

## webrtc::EchoRemoverMetrics::ResetMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_remover_metrics.h, строка 50 · prototype

```
void webrtc::EchoRemoverMetrics::ResetMetrics()
```

Комментарий исходника

```
Resets the metrics.
```

<a id="sym-2009295"></a>

## webrtc::aec3::UpdateDbMetric

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_remover_metrics.h, строка 63 · prototype

```
void webrtc::aec3::UpdateDbMetric(const std::array<float,kFftLengthBy2Plus1> & value,std::array<EchoRemoverMetrics::DbMetric,2> * statistic)
```

Комментарий исходника

```
Updates a banded metric of type DbMetric with the values in the supplied
array.
```

<a id="sym-2009296"></a>

## webrtc::aec3::TransformDbMetricForReporting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/echo_remover_metrics.h, строка 67 · prototype

```
int webrtc::aec3::TransformDbMetricForReporting(bool negate,float min_value,float max_value,float offset,float scaling,float value)
```

Комментарий исходника

```
Transforms a DbMetric from the linear domain into the logarithmic domain.
```

<a id="sym-2009297"></a>

## webrtc::ErlEstimator::ErlEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/erl_estimator.h, строка 27 · prototype

```
webrtc::ErlEstimator::ErlEstimator(size_t startup_phase_length_blocks_)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009298"></a>

## webrtc::ErlEstimator::~ErlEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/erl_estimator.h, строка 28 · prototype

```
webrtc::ErlEstimator::~ErlEstimator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009299"></a>

## webrtc::ErlEstimator::ErlEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/erl_estimator.h, строка 30 · prototype

```
webrtc::ErlEstimator::ErlEstimator(const ErlEstimator &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009300"></a>

## webrtc::ErlEstimator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/erl_estimator.h, строка 31 · prototype

```
ErlEstimator & webrtc::ErlEstimator::operator =(const ErlEstimator &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009301"></a>

## webrtc::ErlEstimator::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/erl_estimator.h, строка 34 · prototype

```
void webrtc::ErlEstimator::Reset()
```

Комментарий исходника

```
Resets the ERL estimation.
```

<a id="sym-2009302"></a>

## webrtc::ErlEstimator::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/erl_estimator.h, строка 37 · prototype

```
void webrtc::ErlEstimator::Update(const std::vector<bool> & converged_filters,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> render_spectra,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> capture_spectra)
```

Комментарий исходника

```
Updates the ERL estimate.
```

<a id="sym-2009303"></a>

## webrtc::ErlEstimator::Erl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/erl_estimator.h, строка 44 · function

```
const std::array<float,kFftLengthBy2Plus1> & webrtc::ErlEstimator::Erl() const
```

Границы Ctags · строки 44–44

```
44 Возвращает erl_
```

<a id="sym-2009304"></a>

## webrtc::ErlEstimator::ErlTimeDomain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/erl_estimator.h, строка 45 · function

```
float webrtc::ErlEstimator::ErlTimeDomain() const
```

AST · строки 45–45

```
45 Возвращает erl_time_domain_
```

<a id="sym-2009305"></a>

## webrtc::ErleEstimator::ErleEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/erle_estimator.h, строка 36 · prototype

```
webrtc::ErleEstimator::ErleEstimator(size_t startup_phase_length_blocks,const EchoCanceller3Config & config,size_t num_capture_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009306"></a>

## webrtc::ErleEstimator::~ErleEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/erle_estimator.h, строка 39 · prototype

```
webrtc::ErleEstimator::~ErleEstimator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009307"></a>

## webrtc::ErleEstimator::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/erle_estimator.h, строка 42 · prototype

```
void webrtc::ErleEstimator::Reset(bool delay_change)
```

Комментарий исходника

```
Resets the fullband ERLE estimator and the subbands ERLE estimators.
```

<a id="sym-2009308"></a>

## webrtc::ErleEstimator::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/erle_estimator.h, строка 45 · prototype

```
void webrtc::ErleEstimator::Update(const RenderBuffer & render_buffer,rtc::ArrayView<const std::vector<std::array<float,kFftLengthBy2Plus1>>> filter_frequency_responses,rtc::ArrayView<const float,kFftLengthBy2Plus1> avg_render_spectrum_with_reverb,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> capture_spectra,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> subtractor_spectra,const std::vector<bool> & converged_filters)
```

Комментарий исходника

```
Updates the ERLE estimates.
```

<a id="sym-2009309"></a>

## webrtc::ErleEstimator::Erle

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/erle_estimator.h, строка 58 · function

```
rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> webrtc::ErleEstimator::Erle(bool onset_compensated) const
```

AST · строки 58–63

```
60 Возвращает signal_dependent_erle_estimator_ ? signal_dependent_erle_estimator_->Erle(onset_compensated) : subband_erle_estimator_.Erle(onset_compensated)
```

<a id="sym-2009310"></a>

## webrtc::ErleEstimator::ErleUnbounded

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/erle_estimator.h, строка 66 · function

```
rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> webrtc::ErleEstimator::ErleUnbounded() const
```

AST · строки 66–75

```
71 Возвращает !signal_dependent_erle_estimator_ ? subband_erle_estimator_.ErleUnbounded() : signal_dependent_erle_estimator_->Erle( /*onset_compensated=*/false)
```

<a id="sym-2009311"></a>

## webrtc::ErleEstimator::ErleDuringOnsets

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/erle_estimator.h, строка 79 · function

```
rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> webrtc::ErleEstimator::ErleDuringOnsets() const
```

Возвращает результат subband_erle_estimator_.ErleDuringOnsets без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает subband_erle_estimator_.ErleDuringOnsets()
```

<a id="sym-2009312"></a>

## webrtc::ErleEstimator::FullbandErleLog2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/erle_estimator.h, строка 85 · function

```
float webrtc::ErleEstimator::FullbandErleLog2() const
```

Возвращает результат fullband_erle_estimator_.FullbandErleLog2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–87

```
86 Возвращает fullband_erle_estimator_.FullbandErleLog2()
```

<a id="sym-2009313"></a>

## webrtc::ErleEstimator::GetInstLinearQualityEstimates

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/erle_estimator.h, строка 94 · function

```
rtc::ArrayView<const absl::optional<float>> webrtc::ErleEstimator::GetInstLinearQualityEstimates() const
```

Возвращает результат fullband_erle_estimator_.GetInstLinearQualityEstimates без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает fullband_erle_estimator_.GetInstLinearQualityEstimates()
```

<a id="sym-2009314"></a>

## webrtc::ErleEstimator::Dump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/erle_estimator.h, строка 99 · prototype

```
void webrtc::ErleEstimator::Dump(const std::unique_ptr<ApmDataDumper> & data_dumper) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009315"></a>

## webrtc::FftBuffer::FftBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fft_buffer.h, строка 26 · prototype

```
webrtc::FftBuffer::FftBuffer(size_t size,size_t num_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009316"></a>

## webrtc::FftBuffer::~FftBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fft_buffer.h, строка 27 · prototype

```
webrtc::FftBuffer::~FftBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009317"></a>

## webrtc::FftBuffer::IncIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fft_buffer.h, строка 29 · function

```
int webrtc::FftBuffer::IncIndex(int index) const
```

AST · строки 29–32

```
30 Вызывает RTC_DCHECK_EQ(buffer.size(), static_cast<size_t>(size))
31 Возвращает index < size - 1 ? index + 1 : 0
```

<a id="sym-2009318"></a>

## webrtc::FftBuffer::DecIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fft_buffer.h, строка 34 · function

```
int webrtc::FftBuffer::DecIndex(int index) const
```

AST · строки 34–37

```
35 Вызывает RTC_DCHECK_EQ(buffer.size(), static_cast<size_t>(size))
36 Возвращает index > 0 ? index - 1 : size - 1
```

<a id="sym-2009319"></a>

## webrtc::FftBuffer::OffsetIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fft_buffer.h, строка 39 · function

```
int webrtc::FftBuffer::OffsetIndex(int index,int offset) const
```

AST · строки 39–43

```
40 Вызывает RTC_DCHECK_GE(buffer.size(), offset)
41 Вызывает RTC_DCHECK_EQ(buffer.size(), static_cast<size_t>(size))
42 Возвращает (size + index + offset) % size
```

<a id="sym-2009320"></a>

## webrtc::FftBuffer::UpdateWriteIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fft_buffer.h, строка 45 · function

```
void webrtc::FftBuffer::UpdateWriteIndex(int offset)
```

AST · строки 45–45

```
45 Записывает в write значение OffsetIndex(write, offset)
```

<a id="sym-2009321"></a>

## webrtc::FftBuffer::IncWriteIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fft_buffer.h, строка 46 · function

```
void webrtc::FftBuffer::IncWriteIndex()
```

AST · строки 46–46

```
46 Записывает в write значение IncIndex(write)
```

<a id="sym-2009322"></a>

## webrtc::FftBuffer::DecWriteIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fft_buffer.h, строка 47 · function

```
void webrtc::FftBuffer::DecWriteIndex()
```

AST · строки 47–47

```
47 Записывает в write значение DecIndex(write)
```

<a id="sym-2009323"></a>

## webrtc::FftBuffer::UpdateReadIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fft_buffer.h, строка 48 · function

```
void webrtc::FftBuffer::UpdateReadIndex(int offset)
```

AST · строки 48–48

```
48 Записывает в read значение OffsetIndex(read, offset)
```

<a id="sym-2009324"></a>

## webrtc::FftBuffer::IncReadIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fft_buffer.h, строка 49 · function

```
void webrtc::FftBuffer::IncReadIndex()
```

AST · строки 49–49

```
49 Записывает в read значение IncIndex(read)
```

<a id="sym-2009325"></a>

## webrtc::FftBuffer::DecReadIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fft_buffer.h, строка 50 · function

```
void webrtc::FftBuffer::DecReadIndex()
```

AST · строки 50–50

```
50 Записывает в read значение DecIndex(read)
```

<a id="sym-2009326"></a>

## webrtc::FftData::Assign

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fft_data.h, строка 31 · function

```
void webrtc::FftData::Assign(const FftData & src)
```

AST · строки 31–35

```
32 Вызывает std::copy(src.re.begin(), src.re.end(), re.begin())
33 Вызывает std::copy(src.im.begin(), src.im.end(), im.begin())
34 Записывает в im[0] значение im[kFftLengthBy2] = 0
```

<a id="sym-2009327"></a>

## webrtc::FftData::Clear

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fft_data.h, строка 38 · function

```
void webrtc::FftData::Clear()
```

AST · строки 38–41

```
39 Вызывает re.fill(0.f)
40 Вызывает im.fill(0.f)
```

<a id="sym-2009328"></a>

## webrtc::FftData::SpectrumAVX2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fft_data.h, строка 44 · prototype

```
void webrtc::FftData::SpectrumAVX2(rtc::ArrayView<float> power_spectrum) const
```

Комментарий исходника

```
Computes the power spectrum of the data.
```

<a id="sym-2009329"></a>

## webrtc::FftData::Spectrum

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fft_data.h, строка 47 · function

```
void webrtc::FftData::Spectrum(Aec3Optimization optimization,rtc::ArrayView<float> power_spectrum) const
```

AST · строки 47–74

```
49 Вызывает RTC_DCHECK_EQ(kFftLengthBy2Plus1, power_spectrum.size())
50 Выбор ветви — switch (optimization)
51   Ветка препроцессора — #if defined(WEBRTC_ARCH_X86_FAMILY)
52     Ветка Aec3Optimization::kSse2
53       Объявляет — constexpr int kNumFourBinBands = kFftLengthBy2 / 4;
54       Объявляет — constexpr int kLimit = kNumFourBinBands * 4;
55       Цикл — for (size_t k = 0; k < kLimit; k += 4)
56         Объявляет — const __m128 r = _mm_loadu_ps(&re[k]);
57         Объявляет — const __m128 i = _mm_loadu_ps(&im[k]);
58         Объявляет — const __m128 ii = _mm_mul_ps(i, i);
59         Объявляет — const __m128 rr = _mm_mul_ps(r, r);
60         Объявляет — const __m128 rrii = _mm_add_ps(rr, ii);
61         Вызывает _mm_storeu_ps(&power_spectrum[k], rrii)
63       Записывает в power_spectrum[kFftLengthBy2] значение re[kFftLengthBy2] * re[kFftLengthBy2] + im[kFftLengthBy2] * im[kFftLengthBy2]
65       Выходит из ближайшего цикла или switch — break;
66     Ветка Aec3Optimization::kAvx2
67       Вызывает SpectrumAVX2(power_spectrum)
68       Выходит из ближайшего цикла или switch — break;
70   Ветка default
71     Вызывает std::transform(re.begin(), re.end(), im.begin(), power_spectrum.begin(), [](float a, float b) { return a * a + b * b; })
```

<a id="sym-2009330"></a>

## webrtc::FftData::Spectrum::__anon9b3ae1840102

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fft_data.h, строка 72 · function

```
webrtc::FftData::Spectrum::__anon9b3ae1840102(float a, float b)
```

Лямбда AST · строки 72–72

```
72 Захват лямбды — []
72 Возвращает a * a + b * b
```

<a id="sym-2009331"></a>

## webrtc::FftData::CopyFromPackedArray

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fft_data.h, строка 77 · function

```
void webrtc::FftData::CopyFromPackedArray(const std::array<float,kFftLength> & v)
```

AST · строки 77–85

```
78 Записывает в re[0] значение v[0]
79 Записывает в re[kFftLengthBy2] значение v[1]
80 Записывает в im[0] значение im[kFftLengthBy2] = 0
81 Цикл — for (size_t k = 1, j = 2; k < kFftLengthBy2; ++k)
82   Записывает в re[k] значение v[j++]
83   Записывает в im[k] значение v[j++]
```

<a id="sym-2009332"></a>

## webrtc::FftData::CopyToPackedArray

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fft_data.h, строка 88 · function

```
void webrtc::FftData::CopyToPackedArray(std::array<float,kFftLength> * v) const
```

AST · строки 88–96

```
89 Вызывает RTC_DCHECK(v)
90 Записывает в (*v)[0] значение re[0]
91 Записывает в (*v)[1] значение re[kFftLengthBy2]
92 Цикл — for (size_t k = 1, j = 2; k < kFftLengthBy2; ++k)
93   Записывает в (*v)[j++] значение re[k]
94   Записывает в (*v)[j++] значение im[k]
```

<a id="sym-2009333"></a>

## webrtc::FilterAnalyzer::FilterAnalyzer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/filter_analyzer.h, строка 34 · prototype

```
webrtc::FilterAnalyzer::FilterAnalyzer(const EchoCanceller3Config & config,size_t num_capture_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009334"></a>

## webrtc::FilterAnalyzer::~FilterAnalyzer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/filter_analyzer.h, строка 36 · prototype

```
webrtc::FilterAnalyzer::~FilterAnalyzer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009335"></a>

## webrtc::FilterAnalyzer::FilterAnalyzer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/filter_analyzer.h, строка 38 · prototype

```
webrtc::FilterAnalyzer::FilterAnalyzer(const FilterAnalyzer &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009336"></a>

## webrtc::FilterAnalyzer::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/filter_analyzer.h, строка 39 · prototype

```
FilterAnalyzer & webrtc::FilterAnalyzer::operator =(const FilterAnalyzer &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009337"></a>

## webrtc::FilterAnalyzer::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/filter_analyzer.h, строка 42 · prototype

```
void webrtc::FilterAnalyzer::Reset()
```

Комментарий исходника

```
Resets the analysis.
```

<a id="sym-2009338"></a>

## webrtc::FilterAnalyzer::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/filter_analyzer.h, строка 45 · prototype

```
void webrtc::FilterAnalyzer::Update(rtc::ArrayView<const std::vector<float>> filters_time_domain,const RenderBuffer & render_buffer,bool * any_filter_consistent,float * max_echo_path_gain)
```

Комментарий исходника

```
Updates the estimates with new input data.
```

<a id="sym-2009339"></a>

## webrtc::FilterAnalyzer::FilterDelaysBlocks

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/filter_analyzer.h, строка 51 · function

```
rtc::ArrayView<const int> webrtc::FilterAnalyzer::FilterDelaysBlocks() const
```

AST · строки 51–53

```
52 Возвращает filter_delays_blocks_
```

<a id="sym-2009340"></a>

## webrtc::FilterAnalyzer::MinFilterDelayBlocks

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/filter_analyzer.h, строка 56 · function

```
int webrtc::FilterAnalyzer::MinFilterDelayBlocks() const
```

AST · строки 56–56

```
56 Возвращает min_filter_delay_blocks_
```

<a id="sym-2009341"></a>

## webrtc::FilterAnalyzer::FilterLengthBlocks

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/filter_analyzer.h, строка 59 · function

```
int webrtc::FilterAnalyzer::FilterLengthBlocks() const
```

AST · строки 59–61

```
60 Возвращает filter_analysis_states_[0].filter_length_blocks
```

<a id="sym-2009342"></a>

## webrtc::FilterAnalyzer::GetAdjustedFilters

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/filter_analyzer.h, строка 64 · function

```
rtc::ArrayView<const std::vector<float>> webrtc::FilterAnalyzer::GetAdjustedFilters() const
```

AST · строки 64–66

```
65 Возвращает h_highpass_
```

<a id="sym-2009343"></a>

## webrtc::FilterAnalyzer::SetRegionToAnalyze

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/filter_analyzer.h, строка 69 · prototype

```
void webrtc::FilterAnalyzer::SetRegionToAnalyze(size_t filter_size)
```

Комментарий исходника

```
Public for testing purposes only.
```

<a id="sym-2009344"></a>

## webrtc::FilterAnalyzer::AnalyzeRegion

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/filter_analyzer.h, строка 74 · prototype

```
void webrtc::FilterAnalyzer::AnalyzeRegion(rtc::ArrayView<const std::vector<float>> filters_time_domain,const RenderBuffer & render_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009345"></a>

## webrtc::FilterAnalyzer::UpdateFilterGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/filter_analyzer.h, строка 78 · prototype

```
void webrtc::FilterAnalyzer::UpdateFilterGain(rtc::ArrayView<const float> filters_time_domain,FilterAnalysisState * st)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009346"></a>

## webrtc::FilterAnalyzer::PreProcessFilters

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/filter_analyzer.h, строка 80 · prototype

```
void webrtc::FilterAnalyzer::PreProcessFilters(rtc::ArrayView<const std::vector<float>> filters_time_domain)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009347"></a>

## webrtc::FilterAnalyzer::ResetRegion

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/filter_analyzer.h, строка 83 · prototype

```
void webrtc::FilterAnalyzer::ResetRegion()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009348"></a>

## webrtc::FilterAnalyzer::ConsistentFilterDetector::ConsistentFilterDetector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/filter_analyzer.h, строка 94 · prototype

```
webrtc::FilterAnalyzer::ConsistentFilterDetector::ConsistentFilterDetector(const EchoCanceller3Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009349"></a>

## webrtc::FilterAnalyzer::ConsistentFilterDetector::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/filter_analyzer.h, строка 95 · prototype

```
void webrtc::FilterAnalyzer::ConsistentFilterDetector::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009350"></a>

## webrtc::FilterAnalyzer::ConsistentFilterDetector::Detect

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/filter_analyzer.h, строка 96 · prototype

```
bool webrtc::FilterAnalyzer::ConsistentFilterDetector::Detect(rtc::ArrayView<const float> filter_to_analyze,const FilterRegion & region,const Block & x_block,size_t peak_index,int delay_blocks)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009351"></a>

## webrtc::FilterAnalyzer::FilterAnalysisState::FilterAnalysisState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/filter_analyzer.h, строка 114 · function

```
webrtc::FilterAnalyzer::FilterAnalysisState::FilterAnalysisState(const EchoCanceller3Config & config)
```

AST · строки 114–118

```
115 Инициализирует — : filter_length_blocks(config.filter.refined_initial.length_blocks), consistent_filter_detector(config)
117 Вызывает Reset(config.ep_strength.default_gain)
```

<a id="sym-2009352"></a>

## webrtc::FilterAnalyzer::FilterAnalysisState::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/filter_analyzer.h, строка 120 · function

```
void webrtc::FilterAnalyzer::FilterAnalysisState::Reset(float default_gain)
```

AST · строки 120–124

```
121 Записывает в peak_index значение 0
122 Записывает в gain значение default_gain
123 Вызывает consistent_filter_detector.Reset()
```

<a id="sym-2009353"></a>

## webrtc::FrameBlocker::FrameBlocker

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/frame_blocker.h, строка 28 · prototype

```
webrtc::FrameBlocker::FrameBlocker(size_t num_bands,size_t num_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009354"></a>

## webrtc::FrameBlocker::~FrameBlocker

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/frame_blocker.h, строка 29 · prototype

```
webrtc::FrameBlocker::~FrameBlocker()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009355"></a>

## webrtc::FrameBlocker::FrameBlocker

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/frame_blocker.h, строка 30 · prototype

```
webrtc::FrameBlocker::FrameBlocker(const FrameBlocker &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009356"></a>

## webrtc::FrameBlocker::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/frame_blocker.h, строка 31 · prototype

```
FrameBlocker & webrtc::FrameBlocker::operator =(const FrameBlocker &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009357"></a>

## webrtc::FrameBlocker::InsertSubFrameAndExtractBlock

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/frame_blocker.h, строка 35 · prototype

```
void webrtc::FrameBlocker::InsertSubFrameAndExtractBlock(const std::vector<std::vector<rtc::ArrayView<float>>> & sub_frame,Block * block)
```

Комментарий исходника

```
Inserts one 80 sample multiband subframe from the multiband frame and
extracts one 64 sample multiband block.
```

<a id="sym-2009358"></a>

## webrtc::FrameBlocker::IsBlockAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/frame_blocker.h, строка 40 · prototype

```
bool webrtc::FrameBlocker::IsBlockAvailable() const
```

Комментарий исходника

```
Reports whether a multiband block of 64 samples is available for
extraction.
```

<a id="sym-2009359"></a>

## webrtc::FrameBlocker::ExtractBlock

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/frame_blocker.h, строка 42 · prototype

```
void webrtc::FrameBlocker::ExtractBlock(Block * block)
```

Комментарий исходника

```
Extracts a multiband block of 64 samples.
```

<a id="sym-2009360"></a>

## webrtc::FullBandErleEstimator::FullBandErleEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fullband_erle_estimator.h, строка 29 · prototype

```
webrtc::FullBandErleEstimator::FullBandErleEstimator(const EchoCanceller3Config::Erle & config,size_t num_capture_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009361"></a>

## webrtc::FullBandErleEstimator::~FullBandErleEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fullband_erle_estimator.h, строка 31 · prototype

```
webrtc::FullBandErleEstimator::~FullBandErleEstimator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009362"></a>

## webrtc::FullBandErleEstimator::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fullband_erle_estimator.h, строка 33 · prototype

```
void webrtc::FullBandErleEstimator::Reset()
```

Комментарий исходника

```
Resets the ERLE estimator.
```

<a id="sym-2009363"></a>

## webrtc::FullBandErleEstimator::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fullband_erle_estimator.h, строка 36 · prototype

```
void webrtc::FullBandErleEstimator::Update(rtc::ArrayView<const float> X2,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> Y2,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> E2,const std::vector<bool> & converged_filters)
```

Комментарий исходника

```
Updates the ERLE estimator.
```

<a id="sym-2009364"></a>

## webrtc::FullBandErleEstimator::FullbandErleLog2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fullband_erle_estimator.h, строка 42 · function

```
float webrtc::FullBandErleEstimator::FullbandErleLog2() const
```

AST · строки 42–48

```
43 Объявляет — float min_erle = erle_time_domain_log2_[0];
44 Цикл — for (size_t ch = 1; ch < erle_time_domain_log2_.size(); ++ch)
45   Записывает в min_erle значение std::min(min_erle, erle_time_domain_log2_[ch])
47 Возвращает min_erle
```

<a id="sym-2009365"></a>

## webrtc::FullBandErleEstimator::GetInstLinearQualityEstimates

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fullband_erle_estimator.h, строка 52 · function

```
rtc::ArrayView<const absl::optional<float>> webrtc::FullBandErleEstimator::GetInstLinearQualityEstimates() const
```

AST · строки 52–55

```
54 Возвращает linear_filters_qualities_
```

<a id="sym-2009366"></a>

## webrtc::FullBandErleEstimator::Dump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fullband_erle_estimator.h, строка 57 · prototype

```
void webrtc::FullBandErleEstimator::Dump(const std::unique_ptr<ApmDataDumper> & data_dumper) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009367"></a>

## webrtc::FullBandErleEstimator::UpdateQualityEstimates

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fullband_erle_estimator.h, строка 60 · prototype

```
void webrtc::FullBandErleEstimator::UpdateQualityEstimates()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009368"></a>

## webrtc::FullBandErleEstimator::ErleInstantaneous::ErleInstantaneous

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fullband_erle_estimator.h, строка 64 · prototype

```
webrtc::FullBandErleEstimator::ErleInstantaneous::ErleInstantaneous(const EchoCanceller3Config::Erle & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009369"></a>

## webrtc::FullBandErleEstimator::ErleInstantaneous::~ErleInstantaneous

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fullband_erle_estimator.h, строка 65 · prototype

```
webrtc::FullBandErleEstimator::ErleInstantaneous::~ErleInstantaneous()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009370"></a>

## webrtc::FullBandErleEstimator::ErleInstantaneous::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fullband_erle_estimator.h, строка 70 · prototype

```
bool webrtc::FullBandErleEstimator::ErleInstantaneous::Update(float Y2_sum,float E2_sum)
```

Комментарий исходника

```
Updates the estimator with a new point, returns true
if the instantaneous ERLE was updated due to having enough
points for performing the estimate.
```

<a id="sym-2009371"></a>

## webrtc::FullBandErleEstimator::ErleInstantaneous::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fullband_erle_estimator.h, строка 72 · prototype

```
void webrtc::FullBandErleEstimator::ErleInstantaneous::Reset()
```

Комментарий исходника

```
Resets the instantaneous ERLE estimator to its initial state.
```

<a id="sym-2009372"></a>

## webrtc::FullBandErleEstimator::ErleInstantaneous::ResetAccumulators

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fullband_erle_estimator.h, строка 74 · prototype

```
void webrtc::FullBandErleEstimator::ErleInstantaneous::ResetAccumulators()
```

Комментарий исходника

```
Resets the members related with an instantaneous estimate.
```

<a id="sym-2009373"></a>

## webrtc::FullBandErleEstimator::ErleInstantaneous::GetInstErleLog2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fullband_erle_estimator.h, строка 76 · function

```
absl::optional<float> webrtc::FullBandErleEstimator::ErleInstantaneous::GetInstErleLog2() const
```

AST · строки 76–76

```
76 Возвращает erle_log2_
```

<a id="sym-2009374"></a>

## webrtc::FullBandErleEstimator::ErleInstantaneous::GetQualityEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fullband_erle_estimator.h, строка 79 · function

```
absl::optional<float> webrtc::FullBandErleEstimator::ErleInstantaneous::GetQualityEstimate() const
```

AST · строки 79–91

```
80 Если (erle_log2_)
81   Объявляет — float value = inst_quality_estimate_;
82   Если (clamp_inst_quality_to_zero_)
83     Записывает в value значение std::max(0.f, value)
85   Если (clamp_inst_quality_to_one_)
86     Записывает в value значение std::min(1.f, value)
88   Возвращает absl::optional<float>(value)
90 Возвращает absl::nullopt
```

<a id="sym-2009375"></a>

## webrtc::FullBandErleEstimator::ErleInstantaneous::Dump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fullband_erle_estimator.h, строка 92 · prototype

```
void webrtc::FullBandErleEstimator::ErleInstantaneous::Dump(const std::unique_ptr<ApmDataDumper> & data_dumper) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009376"></a>

## webrtc::FullBandErleEstimator::ErleInstantaneous::UpdateMaxMin

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fullband_erle_estimator.h, строка 95 · prototype

```
void webrtc::FullBandErleEstimator::ErleInstantaneous::UpdateMaxMin()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009377"></a>

## webrtc::FullBandErleEstimator::ErleInstantaneous::UpdateQualityEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/fullband_erle_estimator.h, строка 96 · prototype

```
void webrtc::FullBandErleEstimator::ErleInstantaneous::UpdateQualityEstimate()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009378"></a>

## webrtc::aec3::MatchedFilterCore_NEON

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter.h, строка 34 · prototype

```
void webrtc::aec3::MatchedFilterCore_NEON(size_t x_start_index,float x2_sum_threshold,float smoothing,rtc::ArrayView<const float> x,rtc::ArrayView<const float> y,rtc::ArrayView<float> h,bool * filters_updated,float * error_sum,bool compute_accumulation_error,rtc::ArrayView<float> accumulated_error,rtc::ArrayView<float> scratch_memory)
```

Комментарий исходника

```
Filter core for the matched filter that is optimized for NEON.
```

<a id="sym-2009379"></a>

## webrtc::aec3::MatchedFilterCore_SSE2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter.h, строка 51 · prototype

```
void webrtc::aec3::MatchedFilterCore_SSE2(size_t x_start_index,float x2_sum_threshold,float smoothing,rtc::ArrayView<const float> x,rtc::ArrayView<const float> y,rtc::ArrayView<float> h,bool * filters_updated,float * error_sum,bool compute_accumulated_error,rtc::ArrayView<float> accumulated_error,rtc::ArrayView<float> scratch_memory)
```

Комментарий исходника

```
Filter core for the matched filter that is optimized for SSE2.
```

<a id="sym-2009380"></a>

## webrtc::aec3::MatchedFilterCore_AVX2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter.h, строка 64 · prototype

```
void webrtc::aec3::MatchedFilterCore_AVX2(size_t x_start_index,float x2_sum_threshold,float smoothing,rtc::ArrayView<const float> x,rtc::ArrayView<const float> y,rtc::ArrayView<float> h,bool * filters_updated,float * error_sum,bool compute_accumulated_error,rtc::ArrayView<float> accumulated_error,rtc::ArrayView<float> scratch_memory)
```

Комментарий исходника

```
Filter core for the matched filter that is optimized for AVX2.
```

<a id="sym-2009381"></a>

## webrtc::aec3::MatchedFilterCore

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter.h, строка 79 · prototype

```
void webrtc::aec3::MatchedFilterCore(size_t x_start_index,float x2_sum_threshold,float smoothing,rtc::ArrayView<const float> x,rtc::ArrayView<const float> y,rtc::ArrayView<float> h,bool * filters_updated,float * error_sum,bool compute_accumulation_error,rtc::ArrayView<float> accumulated_error)
```

Комментарий исходника

```
Filter core for the matched filter.
```

<a id="sym-2009382"></a>

## webrtc::aec3::MaxSquarePeakIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter.h, строка 91 · prototype

```
size_t webrtc::aec3::MaxSquarePeakIndex(rtc::ArrayView<const float> h)
```

Комментарий исходника

```
Find largest peak of squared values in array.
```

<a id="sym-2009383"></a>

## webrtc::MatchedFilter::LagEstimate::LagEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter.h, строка 102 · prototype

```
webrtc::MatchedFilter::LagEstimate::LagEstimate()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2009384"></a>

## webrtc::MatchedFilter::LagEstimate::LagEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter.h, строка 103 · function

```
webrtc::MatchedFilter::LagEstimate::LagEstimate(size_t lag,size_t pre_echo_lag)
```

AST · строки 103–104

```
104 Инициализирует — : lag(lag), pre_echo_lag(pre_echo_lag)
104 Пустое тело функции.
```

<a id="sym-2009385"></a>

## webrtc::MatchedFilter::MatchedFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter.h, строка 114 · prototype

```
webrtc::MatchedFilter::MatchedFilter(ApmDataDumper * data_dumper,Aec3Optimization optimization,size_t sub_block_size,size_t window_size_sub_blocks,int num_matched_filters,size_t alignment_shift_sub_blocks,float excitation_limit,float smoothing_fast,float smoothing_slow,float matching_filter_threshold,bool detect_pre_echo)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009386"></a>

## webrtc::MatchedFilter::MatchedFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter.h, строка 126 · prototype

```
webrtc::MatchedFilter::MatchedFilter()
```

Явное объявление · строки 126–126

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009387"></a>

## webrtc::MatchedFilter::MatchedFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter.h, строка 127 · prototype

```
webrtc::MatchedFilter::MatchedFilter(const MatchedFilter &)
```

Явное объявление · строки 127–127

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009388"></a>

## webrtc::MatchedFilter::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter.h, строка 128 · prototype

```
MatchedFilter & webrtc::MatchedFilter::operator =(const MatchedFilter &)
```

Явное объявление · строки 128–128

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009389"></a>

## webrtc::MatchedFilter::~MatchedFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter.h, строка 130 · prototype

```
webrtc::MatchedFilter::~MatchedFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009390"></a>

## webrtc::MatchedFilter::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter.h, строка 133 · prototype

```
void webrtc::MatchedFilter::Update(const DownsampledRenderBuffer & render_buffer,rtc::ArrayView<const float> capture,bool use_slow_smoothing)
```

Комментарий исходника

```
Updates the correlation with the values in the capture buffer.
```

<a id="sym-2009391"></a>

## webrtc::MatchedFilter::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter.h, строка 138 · prototype

```
void webrtc::MatchedFilter::Reset()
```

Комментарий исходника

```
Resets the matched filter.
```

<a id="sym-2009392"></a>

## webrtc::MatchedFilter::GetBestLagEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter.h, строка 141 · function

```
absl::optional<const MatchedFilter::LagEstimate> webrtc::MatchedFilter::GetBestLagEstimate() const
```

AST · строки 141–143

```
142 Возвращает reported_lag_estimate_
```

<a id="sym-2009393"></a>

## webrtc::MatchedFilter::GetMaxFilterLag

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter.h, строка 146 · function

```
size_t webrtc::MatchedFilter::GetMaxFilterLag() const
```

AST · строки 146–148

```
147 Возвращает filters_.size() * filter_intra_lag_shift_ + filters_[0].size()
```

<a id="sym-2009394"></a>

## webrtc::MatchedFilter::LogFilterProperties

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter.h, строка 151 · prototype

```
void webrtc::MatchedFilter::LogFilterProperties(int sample_rate_hz,size_t shift,size_t downsampling_factor) const
```

Комментарий исходника

```
Log matched filter properties.
```

<a id="sym-2009395"></a>

## webrtc::MatchedFilter::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter.h, строка 156 · prototype

```
webrtc::MatchedFilter::FRIEND_TEST_ALL_PREFIXES(MatchedFilterFieldTrialTest,PreEchoConfigurationTest)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009396"></a>

## webrtc::MatchedFilter::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter.h, строка 158 · prototype

```
webrtc::MatchedFilter::FRIEND_TEST_ALL_PREFIXES(MatchedFilterFieldTrialTest,WrongPreEchoConfigurationTest)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009397"></a>

## webrtc::MatchedFilter::GetPreEchoConfiguration

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter.h, строка 162 · function

```
const PreEchoConfiguration & webrtc::MatchedFilter::GetPreEchoConfiguration() const
```

Границы Ctags · строки 162–164

```
163 Возвращает pre_echo_config_
```

<a id="sym-2009398"></a>

## webrtc::MatchedFilter::Dump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter.h, строка 165 · prototype

```
void webrtc::MatchedFilter::Dump()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009399"></a>

## webrtc::MatchedFilterLagAggregator::MatchedFilterLagAggregator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter_lag_aggregator.h, строка 29 · prototype

```
webrtc::MatchedFilterLagAggregator::MatchedFilterLagAggregator(ApmDataDumper * data_dumper,size_t max_filter_lag,const EchoCanceller3Config::Delay & delay_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009400"></a>

## webrtc::MatchedFilterLagAggregator::MatchedFilterLagAggregator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter_lag_aggregator.h, строка 33 · prototype

```
webrtc::MatchedFilterLagAggregator::MatchedFilterLagAggregator()
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009401"></a>

## webrtc::MatchedFilterLagAggregator::MatchedFilterLagAggregator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter_lag_aggregator.h, строка 34 · prototype

```
webrtc::MatchedFilterLagAggregator::MatchedFilterLagAggregator(const MatchedFilterLagAggregator &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009402"></a>

## webrtc::MatchedFilterLagAggregator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter_lag_aggregator.h, строка 35 · prototype

```
MatchedFilterLagAggregator & webrtc::MatchedFilterLagAggregator::operator =(const MatchedFilterLagAggregator &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009403"></a>

## webrtc::MatchedFilterLagAggregator::~MatchedFilterLagAggregator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter_lag_aggregator.h, строка 38 · prototype

```
webrtc::MatchedFilterLagAggregator::~MatchedFilterLagAggregator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009404"></a>

## webrtc::MatchedFilterLagAggregator::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter_lag_aggregator.h, строка 41 · prototype

```
void webrtc::MatchedFilterLagAggregator::Reset(bool hard_reset)
```

Комментарий исходника

```
Resets the aggregator.
```

<a id="sym-2009405"></a>

## webrtc::MatchedFilterLagAggregator::Aggregate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter_lag_aggregator.h, строка 44 · prototype

```
absl::optional<DelayEstimate> webrtc::MatchedFilterLagAggregator::Aggregate(const absl::optional<const MatchedFilter::LagEstimate> & lag_estimate)
```

Комментарий исходника

```
Aggregates the provided lag estimates.
```

<a id="sym-2009406"></a>

## webrtc::MatchedFilterLagAggregator::ReliableDelayFound

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter_lag_aggregator.h, строка 48 · function

```
bool webrtc::MatchedFilterLagAggregator::ReliableDelayFound() const
```

AST · строки 48–48

```
48 Возвращает significant_candidate_found_
```

<a id="sym-2009407"></a>

## webrtc::MatchedFilterLagAggregator::GetDelayAtHighestPeak

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter_lag_aggregator.h, строка 52 · function

```
int webrtc::MatchedFilterLagAggregator::GetDelayAtHighestPeak() const
```

Возвращает результат highest_peak_aggregator_.candidate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–54

```
53 Возвращает highest_peak_aggregator_.candidate()
```

<a id="sym-2009408"></a>

## webrtc::MatchedFilterLagAggregator::PreEchoLagAggregator::PreEchoLagAggregator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter_lag_aggregator.h, строка 59 · prototype

```
webrtc::MatchedFilterLagAggregator::PreEchoLagAggregator::PreEchoLagAggregator(size_t max_filter_lag,size_t down_sampling_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009409"></a>

## webrtc::MatchedFilterLagAggregator::PreEchoLagAggregator::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter_lag_aggregator.h, строка 60 · prototype

```
void webrtc::MatchedFilterLagAggregator::PreEchoLagAggregator::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009410"></a>

## webrtc::MatchedFilterLagAggregator::PreEchoLagAggregator::Aggregate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter_lag_aggregator.h, строка 61 · prototype

```
void webrtc::MatchedFilterLagAggregator::PreEchoLagAggregator::Aggregate(int pre_echo_lag)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009411"></a>

## webrtc::MatchedFilterLagAggregator::PreEchoLagAggregator::pre_echo_candidate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter_lag_aggregator.h, строка 62 · function

```
int webrtc::MatchedFilterLagAggregator::PreEchoLagAggregator::pre_echo_candidate() const
```

AST · строки 62–62

```
62 Возвращает pre_echo_candidate_
```

<a id="sym-2009412"></a>

## webrtc::MatchedFilterLagAggregator::PreEchoLagAggregator::Dump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter_lag_aggregator.h, строка 63 · prototype

```
void webrtc::MatchedFilterLagAggregator::PreEchoLagAggregator::Dump(ApmDataDumper * const data_dumper)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009413"></a>

## webrtc::MatchedFilterLagAggregator::HighestPeakAggregator::HighestPeakAggregator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter_lag_aggregator.h, строка 75 · prototype

```
webrtc::MatchedFilterLagAggregator::HighestPeakAggregator::HighestPeakAggregator(size_t max_filter_lag)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009414"></a>

## webrtc::MatchedFilterLagAggregator::HighestPeakAggregator::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter_lag_aggregator.h, строка 76 · prototype

```
void webrtc::MatchedFilterLagAggregator::HighestPeakAggregator::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009415"></a>

## webrtc::MatchedFilterLagAggregator::HighestPeakAggregator::Aggregate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter_lag_aggregator.h, строка 77 · prototype

```
void webrtc::MatchedFilterLagAggregator::HighestPeakAggregator::Aggregate(int lag)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009416"></a>

## webrtc::MatchedFilterLagAggregator::HighestPeakAggregator::candidate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter_lag_aggregator.h, строка 78 · function

```
int webrtc::MatchedFilterLagAggregator::HighestPeakAggregator::candidate() const
```

AST · строки 78–78

```
78 Возвращает candidate_
```

<a id="sym-2009417"></a>

## webrtc::MatchedFilterLagAggregator::HighestPeakAggregator::histogram

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/matched_filter_lag_aggregator.h, строка 79 · function

```
rtc::ArrayView<const int> webrtc::MatchedFilterLagAggregator::HighestPeakAggregator::histogram() const
```

AST · строки 79–79

```
79 Возвращает histogram_
```

<a id="sym-2009418"></a>

## webrtc::test::MockBlockProcessor::MockBlockProcessor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/mock/mock_block_processor.h, строка 24 · prototype

```
webrtc::test::MockBlockProcessor::MockBlockProcessor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009419"></a>

## webrtc::test::MockBlockProcessor::~MockBlockProcessor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/mock/mock_block_processor.h, строка 25 · prototype

```
webrtc::test::MockBlockProcessor::~MockBlockProcessor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009420"></a>

## webrtc::test::MockEchoRemover::MockEchoRemover

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/mock/mock_echo_remover.h, строка 27 · prototype

```
webrtc::test::MockEchoRemover::MockEchoRemover()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009421"></a>

## webrtc::test::MockEchoRemover::~MockEchoRemover

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/mock/mock_echo_remover.h, строка 28 · prototype

```
webrtc::test::MockEchoRemover::~MockEchoRemover()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009422"></a>

## webrtc::test::MockRenderDelayBuffer::MockRenderDelayBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/mock/mock_render_delay_buffer.h, строка 27 · prototype

```
webrtc::test::MockRenderDelayBuffer::MockRenderDelayBuffer(int sample_rate_hz,size_t num_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009423"></a>

## webrtc::test::MockRenderDelayBuffer::~MockRenderDelayBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/mock/mock_render_delay_buffer.h, строка 28 · prototype

```
webrtc::test::MockRenderDelayBuffer::~MockRenderDelayBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009424"></a>

## webrtc::test::MockRenderDelayBuffer::FakeGetRenderBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/mock/mock_render_delay_buffer.h, строка 53 · function

```
RenderBuffer * webrtc::test::MockRenderDelayBuffer::FakeGetRenderBuffer()
```

Применяет унарный оператор & к render_buffer_ и возвращает результат.

AST · строки 53–53

```
53 Возвращает &render_buffer_
```

<a id="sym-2009425"></a>

## webrtc::test::MockRenderDelayBuffer::FakeGetDownsampledRenderBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/mock/mock_render_delay_buffer.h, строка 54 · function

```
const DownsampledRenderBuffer & webrtc::test::MockRenderDelayBuffer::FakeGetDownsampledRenderBuffer() const
```

Границы Ctags · строки 54–56

```
55 Возвращает downsampled_render_buffer_
```

<a id="sym-2009426"></a>

## webrtc::test::MockRenderDelayController::MockRenderDelayController

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/mock/mock_render_delay_controller.h, строка 25 · prototype

```
webrtc::test::MockRenderDelayController::MockRenderDelayController()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009427"></a>

## webrtc::test::MockRenderDelayController::~MockRenderDelayController

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/mock/mock_render_delay_controller.h, строка 26 · prototype

```
webrtc::test::MockRenderDelayController::~MockRenderDelayController()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009428"></a>

## webrtc::aec3::MovingAverage::MovingAverage

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/moving_average.h, строка 27 · prototype

```
webrtc::aec3::MovingAverage::MovingAverage(size_t num_elem,size_t mem_len)
```

Комментарий исходника

```
Creates an instance of MovingAverage that accepts inputs of length num_elem
and averages over mem_len inputs.
```

<a id="sym-2009429"></a>

## webrtc::aec3::MovingAverage::~MovingAverage

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/moving_average.h, строка 28 · prototype

```
webrtc::aec3::MovingAverage::~MovingAverage()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009430"></a>

## webrtc::aec3::MovingAverage::Average

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/moving_average.h, строка 32 · prototype

```
void webrtc::aec3::MovingAverage::Average(rtc::ArrayView<const float> input,rtc::ArrayView<float> output)
```

Комментарий исходника

```
Computes the average of input and mem_len-1 previous inputs and stores the
result in output.
```

<a id="sym-2009431"></a>

## webrtc::MultiChannelContentDetector::MultiChannelContentDetector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/multi_channel_content_detector.h, строка 33 · prototype

```
webrtc::MultiChannelContentDetector::MultiChannelContentDetector(bool detect_stereo_content,int num_render_input_channels,float detection_threshold,int stereo_detection_timeout_threshold_seconds,float stereo_detection_hysteresis_seconds)
```

Комментарий исходника

```
If |stereo_detection_timeout_threshold_seconds| <= 0, no timeout is
applied: Once multichannel is detected, the detector remains in that state
for its lifetime.
```

<a id="sym-2009432"></a>

## webrtc::MultiChannelContentDetector::UpdateDetection

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/multi_channel_content_detector.h, строка 43 · prototype

```
bool webrtc::MultiChannelContentDetector::UpdateDetection(const std::vector<std::vector<std::vector<float>>> & frame)
```

Комментарий исходника

```
Compares the left and right channels in the render `frame` to determine
whether the signal is a proper multichannel signal. Returns a bool
indicating whether a change in the proper multichannel content was
detected.
```

<a id="sym-2009433"></a>

## webrtc::MultiChannelContentDetector::IsProperMultiChannelContentDetected

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/multi_channel_content_detector.h, строка 46 · function

```
bool webrtc::MultiChannelContentDetector::IsProperMultiChannelContentDetected() const
```

AST · строки 46–48

```
47 Возвращает persistent_multichannel_content_detected_
```

<a id="sym-2009434"></a>

## webrtc::MultiChannelContentDetector::IsTemporaryMultiChannelContentDetected

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/multi_channel_content_detector.h, строка 50 · function

```
bool webrtc::MultiChannelContentDetector::IsTemporaryMultiChannelContentDetected() const
```

AST · строки 50–52

```
51 Возвращает temporary_multichannel_content_detected_
```

<a id="sym-2009435"></a>

## webrtc::MultiChannelContentDetector::MetricsLogger::MetricsLogger

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/multi_channel_content_detector.h, строка 58 · prototype

```
webrtc::MultiChannelContentDetector::MetricsLogger::MetricsLogger()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009436"></a>

## webrtc::MultiChannelContentDetector::MetricsLogger::~MetricsLogger

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/multi_channel_content_detector.h, строка 61 · prototype

```
webrtc::MultiChannelContentDetector::MetricsLogger::~MetricsLogger()
```

Комментарий исходника

```
The destructor logs call summary statistics.
```

<a id="sym-2009437"></a>

## webrtc::MultiChannelContentDetector::MetricsLogger::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/multi_channel_content_detector.h, строка 64 · prototype

```
void webrtc::MultiChannelContentDetector::MetricsLogger::Update(bool persistent_multichannel_content_detected)
```

Комментарий исходника

```
Updates and logs metrics.
```

<a id="sym-2009438"></a>

## webrtc::NearendDetector::~NearendDetector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/nearend_detector.h, строка 24 · function

```
webrtc::NearendDetector::~NearendDetector()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-2009439"></a>

## webrtc::NearendDetector::IsNearendState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/nearend_detector.h, строка 27 · prototype

```
bool webrtc::NearendDetector::IsNearendState() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009440"></a>

## webrtc::NearendDetector::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/nearend_detector.h, строка 30 · prototype

```
void webrtc::NearendDetector::Update(rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> nearend_spectrum,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> residual_echo_spectrum,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> comfort_noise_spectrum,bool initial_state)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009441"></a>

## webrtc::RefinedFilterUpdateGain::RefinedFilterUpdateGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/refined_filter_update_gain.h, строка 37 · prototype

```
webrtc::RefinedFilterUpdateGain::RefinedFilterUpdateGain(const EchoCanceller3Config::Filter::RefinedConfiguration & config,size_t config_change_duration_blocks)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009442"></a>

## webrtc::RefinedFilterUpdateGain::~RefinedFilterUpdateGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/refined_filter_update_gain.h, строка 40 · prototype

```
webrtc::RefinedFilterUpdateGain::~RefinedFilterUpdateGain()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009443"></a>

## webrtc::RefinedFilterUpdateGain::RefinedFilterUpdateGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/refined_filter_update_gain.h, строка 42 · prototype

```
webrtc::RefinedFilterUpdateGain::RefinedFilterUpdateGain(const RefinedFilterUpdateGain &)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009444"></a>

## webrtc::RefinedFilterUpdateGain::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/refined_filter_update_gain.h, строка 43 · prototype

```
RefinedFilterUpdateGain & webrtc::RefinedFilterUpdateGain::operator =(const RefinedFilterUpdateGain &)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009445"></a>

## webrtc::RefinedFilterUpdateGain::HandleEchoPathChange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/refined_filter_update_gain.h, строка 46 · prototype

```
void webrtc::RefinedFilterUpdateGain::HandleEchoPathChange(const EchoPathVariability & echo_path_variability)
```

Комментарий исходника

```
Takes action in the case of a known echo path change.
```

<a id="sym-2009446"></a>

## webrtc::RefinedFilterUpdateGain::Compute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/refined_filter_update_gain.h, строка 49 · prototype

```
void webrtc::RefinedFilterUpdateGain::Compute(const std::array<float,kFftLengthBy2Plus1> & render_power,const RenderSignalAnalyzer & render_signal_analyzer,const SubtractorOutput & subtractor_output,rtc::ArrayView<const float> erl,size_t size_partitions,bool saturated_capture_signal,bool disallow_leakage_diverged,FftData * gain_fft)
```

Комментарий исходника

```
Computes the gain.
```

<a id="sym-2009447"></a>

## webrtc::RefinedFilterUpdateGain::SetConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/refined_filter_update_gain.h, строка 59 · function

```
void webrtc::RefinedFilterUpdateGain::SetConfig(const EchoCanceller3Config::Filter::RefinedConfiguration & config,bool immediate_effect)
```

AST · строки 59–70

```
62 Если (immediate_effect)
63   Записывает в old_target_config_ значение current_config_ = target_config_ = config
64   Записывает в config_change_counter_ значение 0
65 Иначе
66   Записывает в old_target_config_ значение current_config_
67   Записывает в target_config_ значение config
68   Записывает в config_change_counter_ значение config_change_duration_blocks_
```

<a id="sym-2009448"></a>

## webrtc::RefinedFilterUpdateGain::UpdateCurrentConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/refined_filter_update_gain.h, строка 86 · prototype

```
void webrtc::RefinedFilterUpdateGain::UpdateCurrentConfig()
```

Комментарий исходника

```
Updates the current config towards the target config.
```

<a id="sym-2009449"></a>

## webrtc::RenderBuffer::RenderBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_buffer.h, строка 32 · prototype

```
webrtc::RenderBuffer::RenderBuffer(BlockBuffer * block_buffer,SpectrumBuffer * spectrum_buffer,FftBuffer * fft_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009450"></a>

## webrtc::RenderBuffer::RenderBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_buffer.h, строка 36 · prototype

```
webrtc::RenderBuffer::RenderBuffer()
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009451"></a>

## webrtc::RenderBuffer::RenderBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_buffer.h, строка 37 · prototype

```
webrtc::RenderBuffer::RenderBuffer(const RenderBuffer &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009452"></a>

## webrtc::RenderBuffer::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_buffer.h, строка 38 · prototype

```
RenderBuffer & webrtc::RenderBuffer::operator =(const RenderBuffer &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009453"></a>

## webrtc::RenderBuffer::~RenderBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_buffer.h, строка 40 · prototype

```
webrtc::RenderBuffer::~RenderBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009454"></a>

## webrtc::RenderBuffer::GetBlock

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_buffer.h, строка 43 · function

```
const Block & webrtc::RenderBuffer::GetBlock(int buffer_offset_blocks) const
```

Границы Ctags · строки 43–47

```
44 Объявляет — int position = block_buffer_->OffsetIndex(block_buffer_->read, buffer_offset_blocks);
46 Возвращает block_buffer_->buffer[position]
```

<a id="sym-2009455"></a>

## webrtc::RenderBuffer::Spectrum

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_buffer.h, строка 50 · function

```
rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> webrtc::RenderBuffer::Spectrum(int buffer_offset_ffts) const
```

AST · строки 50–55

```
52 Объявляет — int position = spectrum_buffer_->OffsetIndex(spectrum_buffer_->read, buffer_offset_ffts);
54 Возвращает spectrum_buffer_->buffer[position]
```

<a id="sym-2009456"></a>

## webrtc::RenderBuffer::GetFftBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_buffer.h, строка 58 · function

```
rtc::ArrayView<const std::vector<FftData>> webrtc::RenderBuffer::GetFftBuffer() const
```

AST · строки 58–60

```
59 Возвращает fft_buffer_->buffer
```

<a id="sym-2009457"></a>

## webrtc::RenderBuffer::Position

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_buffer.h, строка 63 · function

```
size_t webrtc::RenderBuffer::Position() const
```

AST · строки 63–67

```
64 Вызывает RTC_DCHECK_EQ(spectrum_buffer_->read, fft_buffer_->read)
65 Вызывает RTC_DCHECK_EQ(spectrum_buffer_->write, fft_buffer_->write)
66 Возвращает fft_buffer_->read
```

<a id="sym-2009458"></a>

## webrtc::RenderBuffer::SpectralSum

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_buffer.h, строка 70 · prototype

```
void webrtc::RenderBuffer::SpectralSum(size_t num_spectra,std::array<float,kFftLengthBy2Plus1> * X2) const
```

Комментарий исходника

```
Returns the sum of the spectrums for a certain number of FFTs.
```

<a id="sym-2009459"></a>

## webrtc::RenderBuffer::SpectralSums

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_buffer.h, строка 74 · prototype

```
void webrtc::RenderBuffer::SpectralSums(size_t num_spectra_shorter,size_t num_spectra_longer,std::array<float,kFftLengthBy2Plus1> * X2_shorter,std::array<float,kFftLengthBy2Plus1> * X2_longer) const
```

Комментарий исходника

```
Returns the sums of the spectrums for two numbers of FFTs.
```

<a id="sym-2009460"></a>

## webrtc::RenderBuffer::GetRenderActivity

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_buffer.h, строка 80 · function

```
bool webrtc::RenderBuffer::GetRenderActivity() const
```

AST · строки 80–80

```
80 Возвращает render_activity_
```

<a id="sym-2009461"></a>

## webrtc::RenderBuffer::SetRenderActivity

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_buffer.h, строка 83 · function

```
void webrtc::RenderBuffer::SetRenderActivity(bool activity)
```

Выполняет присваивание render_activity_ из activity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–83

```
83 Записывает в render_activity_ значение activity
```

<a id="sym-2009462"></a>

## webrtc::RenderBuffer::Headroom

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_buffer.h, строка 87 · function

```
int webrtc::RenderBuffer::Headroom() const
```

AST · строки 87–98

```
89 Объявляет — int headroom = fft_buffer_->write < fft_buffer_->read ? fft_buffer_->read - fft_buffer_->write : fft_buffer_->size - fft_buffer_->write + fft_buffer_->read;
94 Вызывает RTC_DCHECK_LE(0, headroom)
95 Вызывает RTC_DCHECK_GE(fft_buffer_->size, headroom)
97 Возвращает headroom
```

<a id="sym-2009463"></a>

## webrtc::RenderBuffer::GetSpectrumBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_buffer.h, строка 101 · function

```
const SpectrumBuffer & webrtc::RenderBuffer::GetSpectrumBuffer() const
```

Границы Ctags · строки 101–101

```
101 Возвращает *spectrum_buffer_
```

<a id="sym-2009464"></a>

## webrtc::RenderBuffer::GetBlockBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_buffer.h, строка 104 · function

```
const BlockBuffer & webrtc::RenderBuffer::GetBlockBuffer() const
```

Границы Ctags · строки 104–104

```
104 Возвращает *block_buffer_
```

<a id="sym-2009465"></a>

## webrtc::RenderDelayBuffer::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_delay_buffer.h, строка 36 · prototype

```
RenderDelayBuffer * webrtc::RenderDelayBuffer::Create(const EchoCanceller3Config & config,int sample_rate_hz,size_t num_render_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009466"></a>

## webrtc::RenderDelayBuffer::~RenderDelayBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_delay_buffer.h, строка 39 · prototype

```
webrtc::RenderDelayBuffer::~RenderDelayBuffer()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2009467"></a>

## webrtc::RenderDelayBuffer::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_delay_buffer.h, строка 42 · prototype

```
void webrtc::RenderDelayBuffer::Reset()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009468"></a>

## webrtc::RenderDelayBuffer::Insert

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_delay_buffer.h, строка 45 · prototype

```
BufferingEvent webrtc::RenderDelayBuffer::Insert(const Block & block)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009469"></a>

## webrtc::RenderDelayBuffer::PrepareCaptureProcessing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_delay_buffer.h, строка 49 · prototype

```
BufferingEvent webrtc::RenderDelayBuffer::PrepareCaptureProcessing()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009470"></a>

## webrtc::RenderDelayBuffer::HandleSkippedCaptureProcessing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_delay_buffer.h, строка 52 · prototype

```
void webrtc::RenderDelayBuffer::HandleSkippedCaptureProcessing()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009471"></a>

## webrtc::RenderDelayBuffer::AlignFromDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_delay_buffer.h, строка 56 · prototype

```
bool webrtc::RenderDelayBuffer::AlignFromDelay(size_t delay)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009472"></a>

## webrtc::RenderDelayBuffer::AlignFromExternalDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_delay_buffer.h, строка 59 · prototype

```
void webrtc::RenderDelayBuffer::AlignFromExternalDelay()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009473"></a>

## webrtc::RenderDelayBuffer::Delay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_delay_buffer.h, строка 62 · prototype

```
size_t webrtc::RenderDelayBuffer::Delay() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009474"></a>

## webrtc::RenderDelayBuffer::MaxDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_delay_buffer.h, строка 65 · prototype

```
size_t webrtc::RenderDelayBuffer::MaxDelay() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009475"></a>

## webrtc::RenderDelayBuffer::GetRenderBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_delay_buffer.h, строка 68 · prototype

```
RenderBuffer * webrtc::RenderDelayBuffer::GetRenderBuffer()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009476"></a>

## webrtc::RenderDelayBuffer::GetDownsampledRenderBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_delay_buffer.h, строка 71 · prototype

```
const DownsampledRenderBuffer & webrtc::RenderDelayBuffer::GetDownsampledRenderBuffer() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009477"></a>

## webrtc::RenderDelayBuffer::DelayEstimatorOffset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_delay_buffer.h, строка 74 · prototype

```
int webrtc::RenderDelayBuffer::DelayEstimatorOffset(const EchoCanceller3Config & config)
```

Комментарий исходника

```
Returns the maximum non calusal offset that can occur in the delay buffer.
```

<a id="sym-2009478"></a>

## webrtc::RenderDelayBuffer::SetAudioBufferDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_delay_buffer.h, строка 77 · prototype

```
void webrtc::RenderDelayBuffer::SetAudioBufferDelay(int delay_ms)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009479"></a>

## webrtc::RenderDelayBuffer::HasReceivedBufferDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_delay_buffer.h, строка 81 · prototype

```
bool webrtc::RenderDelayBuffer::HasReceivedBufferDelay()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009480"></a>

## webrtc::RenderDelayController::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_delay_controller.h, строка 28 · prototype

```
RenderDelayController * webrtc::RenderDelayController::Create(const EchoCanceller3Config & config,int sample_rate_hz,size_t num_capture_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009481"></a>

## webrtc::RenderDelayController::~RenderDelayController

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_delay_controller.h, строка 31 · prototype

```
webrtc::RenderDelayController::~RenderDelayController()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2009482"></a>

## webrtc::RenderDelayController::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_delay_controller.h, строка 35 · prototype

```
void webrtc::RenderDelayController::Reset(bool reset_delay_confidence)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009483"></a>

## webrtc::RenderDelayController::LogRenderCall

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_delay_controller.h, строка 38 · prototype

```
void webrtc::RenderDelayController::LogRenderCall()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009484"></a>

## webrtc::RenderDelayController::GetDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_delay_controller.h, строка 41 · prototype

```
absl::optional<DelayEstimate> webrtc::RenderDelayController::GetDelay(const DownsampledRenderBuffer & render_buffer,size_t render_delay_buffer_delay,const Block & capture)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009485"></a>

## webrtc::RenderDelayController::HasClockdrift

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_delay_controller.h, строка 47 · prototype

```
bool webrtc::RenderDelayController::HasClockdrift() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009486"></a>

## webrtc::RenderDelayControllerMetrics::RenderDelayControllerMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_delay_controller_metrics.h, строка 24 · prototype

```
webrtc::RenderDelayControllerMetrics::RenderDelayControllerMetrics()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009487"></a>

## webrtc::RenderDelayControllerMetrics::RenderDelayControllerMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_delay_controller_metrics.h, строка 26 · prototype

```
webrtc::RenderDelayControllerMetrics::RenderDelayControllerMetrics(const RenderDelayControllerMetrics &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009488"></a>

## webrtc::RenderDelayControllerMetrics::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_delay_controller_metrics.h, строка 27 · prototype

```
RenderDelayControllerMetrics & webrtc::RenderDelayControllerMetrics::operator =(const RenderDelayControllerMetrics &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009489"></a>

## webrtc::RenderDelayControllerMetrics::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_delay_controller_metrics.h, строка 31 · prototype

```
void webrtc::RenderDelayControllerMetrics::Update(absl::optional<size_t> delay_samples,absl::optional<size_t> buffer_delay_blocks,ClockdriftDetector::Level clockdrift)
```

Комментарий исходника

```
Updates the metric with new data.
```

<a id="sym-2009490"></a>

## webrtc::RenderDelayControllerMetrics::ResetMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_delay_controller_metrics.h, строка 37 · prototype

```
void webrtc::RenderDelayControllerMetrics::ResetMetrics()
```

Комментарий исходника

```
Resets the metrics.
```

<a id="sym-2009491"></a>

## webrtc::RenderSignalAnalyzer::RenderSignalAnalyzer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_signal_analyzer.h, строка 29 · prototype

```
webrtc::RenderSignalAnalyzer::RenderSignalAnalyzer(const EchoCanceller3Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009492"></a>

## webrtc::RenderSignalAnalyzer::~RenderSignalAnalyzer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_signal_analyzer.h, строка 30 · prototype

```
webrtc::RenderSignalAnalyzer::~RenderSignalAnalyzer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009493"></a>

## webrtc::RenderSignalAnalyzer::RenderSignalAnalyzer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_signal_analyzer.h, строка 32 · prototype

```
webrtc::RenderSignalAnalyzer::RenderSignalAnalyzer(const RenderSignalAnalyzer &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009494"></a>

## webrtc::RenderSignalAnalyzer::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_signal_analyzer.h, строка 33 · prototype

```
RenderSignalAnalyzer & webrtc::RenderSignalAnalyzer::operator =(const RenderSignalAnalyzer &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009495"></a>

## webrtc::RenderSignalAnalyzer::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_signal_analyzer.h, строка 36 · prototype

```
void webrtc::RenderSignalAnalyzer::Update(const RenderBuffer & render_buffer,const absl::optional<size_t> & delay_partitions)
```

Комментарий исходника

```
Updates the render signal analysis with the most recent render signal.
```

<a id="sym-2009496"></a>

## webrtc::RenderSignalAnalyzer::PoorSignalExcitation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_signal_analyzer.h, строка 40 · function

```
bool webrtc::RenderSignalAnalyzer::PoorSignalExcitation() const
```

AST · строки 40–45

```
41 Вызывает RTC_DCHECK_LT(2, narrow_band_counters_.size())
42 Возвращает std::any_of(narrow_band_counters_.begin(), narrow_band_counters_.end(), [](size_t a) { return a > 10; })
```

<a id="sym-2009497"></a>

## webrtc::RenderSignalAnalyzer::PoorSignalExcitation::__anon67ddb90d0102

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_signal_analyzer.h, строка 44 · function

```
webrtc::RenderSignalAnalyzer::PoorSignalExcitation::__anon67ddb90d0102(size_t a)
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — []
44 Возвращает a > 10
```

<a id="sym-2009498"></a>

## webrtc::RenderSignalAnalyzer::MaskRegionsAroundNarrowBands

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_signal_analyzer.h, строка 48 · prototype

```
void webrtc::RenderSignalAnalyzer::MaskRegionsAroundNarrowBands(std::array<float,kFftLengthBy2Plus1> * v) const
```

Комментарий исходника

```
Zeros the array around regions with narrow bands signal characteristics.
```

<a id="sym-2009499"></a>

## webrtc::RenderSignalAnalyzer::NarrowPeakBand

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/render_signal_analyzer.h, строка 51 · function

```
absl::optional<int> webrtc::RenderSignalAnalyzer::NarrowPeakBand() const
```

AST · строки 51–51

```
51 Возвращает narrow_peak_band_
```

<a id="sym-2009500"></a>

## webrtc::ResidualEchoEstimator::ResidualEchoEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/residual_echo_estimator.h, строка 30 · prototype

```
webrtc::ResidualEchoEstimator::ResidualEchoEstimator(const EchoCanceller3Config & config,size_t num_render_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009501"></a>

## webrtc::ResidualEchoEstimator::~ResidualEchoEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/residual_echo_estimator.h, строка 32 · prototype

```
webrtc::ResidualEchoEstimator::~ResidualEchoEstimator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009502"></a>

## webrtc::ResidualEchoEstimator::ResidualEchoEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/residual_echo_estimator.h, строка 34 · prototype

```
webrtc::ResidualEchoEstimator::ResidualEchoEstimator(const ResidualEchoEstimator &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009503"></a>

## webrtc::ResidualEchoEstimator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/residual_echo_estimator.h, строка 35 · prototype

```
ResidualEchoEstimator & webrtc::ResidualEchoEstimator::operator =(const ResidualEchoEstimator &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009504"></a>

## webrtc::ResidualEchoEstimator::Estimate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/residual_echo_estimator.h, строка 37 · prototype

```
void webrtc::ResidualEchoEstimator::Estimate(const AecState & aec_state,const RenderBuffer & render_buffer,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> S2_linear,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> Y2,bool dominant_nearend,rtc::ArrayView<std::array<float,kFftLengthBy2Plus1>> R2,rtc::ArrayView<std::array<float,kFftLengthBy2Plus1>> R2_unbounded)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009505"></a>

## webrtc::ResidualEchoEstimator::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/residual_echo_estimator.h, строка 50 · prototype

```
void webrtc::ResidualEchoEstimator::Reset()
```

Комментарий исходника

```
Resets the state.
```

<a id="sym-2009506"></a>

## webrtc::ResidualEchoEstimator::UpdateRenderNoisePower

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/residual_echo_estimator.h, строка 54 · prototype

```
void webrtc::ResidualEchoEstimator::UpdateRenderNoisePower(const RenderBuffer & render_buffer)
```

Комментарий исходника

```
Updates estimate for the power of the stationary noise component in the
render signal.
```

<a id="sym-2009507"></a>

## webrtc::ResidualEchoEstimator::UpdateReverb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/residual_echo_estimator.h, строка 57 · prototype

```
void webrtc::ResidualEchoEstimator::UpdateReverb(ReverbType reverb_type,const AecState & aec_state,const RenderBuffer & render_buffer,bool dominant_nearend)
```

Комментарий исходника

```
Updates the reverb estimation.
```

<a id="sym-2009508"></a>

## webrtc::ResidualEchoEstimator::AddReverb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/residual_echo_estimator.h, строка 64 · prototype

```
void webrtc::ResidualEchoEstimator::AddReverb(rtc::ArrayView<std::array<float,kFftLengthBy2Plus1>> R2) const
```

Комментарий исходника

```
Adds the estimated unmodelled echo power to the residual echo power
estimate.
```

<a id="sym-2009509"></a>

## webrtc::ResidualEchoEstimator::GetEchoPathGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/residual_echo_estimator.h, строка 68 · prototype

```
float webrtc::ResidualEchoEstimator::GetEchoPathGain(const AecState & aec_state,bool gain_for_early_reflections) const
```

Комментарий исходника

```
Gets the echo path gain to apply.
```

<a id="sym-2009510"></a>

## webrtc::ReverbDecayEstimator::ReverbDecayEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_decay_estimator.h, строка 29 · prototype

```
webrtc::ReverbDecayEstimator::ReverbDecayEstimator(const EchoCanceller3Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009511"></a>

## webrtc::ReverbDecayEstimator::~ReverbDecayEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_decay_estimator.h, строка 30 · prototype

```
webrtc::ReverbDecayEstimator::~ReverbDecayEstimator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009512"></a>

## webrtc::ReverbDecayEstimator::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_decay_estimator.h, строка 32 · prototype

```
void webrtc::ReverbDecayEstimator::Update(rtc::ArrayView<const float> filter,const absl::optional<float> & filter_quality,int filter_delay_blocks,bool usable_linear_filter,bool stationary_signal)
```

Комментарий исходника

```
Updates the decay estimate.
```

<a id="sym-2009513"></a>

## webrtc::ReverbDecayEstimator::Decay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_decay_estimator.h, строка 39 · function

```
float webrtc::ReverbDecayEstimator::Decay(bool mild) const
```

AST · строки 39–45

```
40 Если (use_adaptive_echo_decay_)
41   Возвращает decay_
42 Иначе
43   Возвращает mild ? mild_decay_ : decay_
```

<a id="sym-2009514"></a>

## webrtc::ReverbDecayEstimator::Dump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_decay_estimator.h, строка 47 · prototype

```
void webrtc::ReverbDecayEstimator::Dump(ApmDataDumper * data_dumper) const
```

Комментарий исходника

```
Dumps debug data.
```

<a id="sym-2009515"></a>

## webrtc::ReverbDecayEstimator::EstimateDecay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_decay_estimator.h, строка 50 · prototype

```
void webrtc::ReverbDecayEstimator::EstimateDecay(rtc::ArrayView<const float> filter,int peak_block)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009516"></a>

## webrtc::ReverbDecayEstimator::AnalyzeFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_decay_estimator.h, строка 51 · prototype

```
void webrtc::ReverbDecayEstimator::AnalyzeFilter(rtc::ArrayView<const float> filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009517"></a>

## webrtc::ReverbDecayEstimator::ResetDecayEstimation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_decay_estimator.h, строка 53 · prototype

```
void webrtc::ReverbDecayEstimator::ResetDecayEstimation()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009518"></a>

## webrtc::ReverbDecayEstimator::LateReverbLinearRegressor::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_decay_estimator.h, строка 59 · prototype

```
void webrtc::ReverbDecayEstimator::LateReverbLinearRegressor::Reset(int num_data_points)
```

Комментарий исходника

```
Resets the estimator to receive a specified number of data points.
```

<a id="sym-2009519"></a>

## webrtc::ReverbDecayEstimator::LateReverbLinearRegressor::Accumulate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_decay_estimator.h, строка 61 · prototype

```
void webrtc::ReverbDecayEstimator::LateReverbLinearRegressor::Accumulate(float z)
```

Комментарий исходника

```
Accumulates estimation data.
```

<a id="sym-2009520"></a>

## webrtc::ReverbDecayEstimator::LateReverbLinearRegressor::Estimate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_decay_estimator.h, строка 63 · prototype

```
float webrtc::ReverbDecayEstimator::LateReverbLinearRegressor::Estimate()
```

Комментарий исходника

```
Estimates the decay.
```

<a id="sym-2009521"></a>

## webrtc::ReverbDecayEstimator::LateReverbLinearRegressor::EstimateAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_decay_estimator.h, строка 65 · function

```
bool webrtc::ReverbDecayEstimator::LateReverbLinearRegressor::EstimateAvailable() const
```

AST · строки 65–65

```
65 Возвращает n_ == N_ && N_ != 0
```

<a id="sym-2009522"></a>

## webrtc::ReverbDecayEstimator::EarlyReverbLengthEstimator::EarlyReverbLengthEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_decay_estimator.h, строка 81 · prototype

```
webrtc::ReverbDecayEstimator::EarlyReverbLengthEstimator::EarlyReverbLengthEstimator(int max_blocks)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009523"></a>

## webrtc::ReverbDecayEstimator::EarlyReverbLengthEstimator::~EarlyReverbLengthEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_decay_estimator.h, строка 82 · prototype

```
webrtc::ReverbDecayEstimator::EarlyReverbLengthEstimator::~EarlyReverbLengthEstimator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009524"></a>

## webrtc::ReverbDecayEstimator::EarlyReverbLengthEstimator::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_decay_estimator.h, строка 85 · prototype

```
void webrtc::ReverbDecayEstimator::EarlyReverbLengthEstimator::Reset()
```

Комментарий исходника

```
Resets the estimator.
```

<a id="sym-2009525"></a>

## webrtc::ReverbDecayEstimator::EarlyReverbLengthEstimator::Accumulate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_decay_estimator.h, строка 87 · prototype

```
void webrtc::ReverbDecayEstimator::EarlyReverbLengthEstimator::Accumulate(float value,float smoothing)
```

Комментарий исходника

```
Accumulates estimation data.
```

<a id="sym-2009526"></a>

## webrtc::ReverbDecayEstimator::EarlyReverbLengthEstimator::Estimate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_decay_estimator.h, строка 89 · prototype

```
int webrtc::ReverbDecayEstimator::EarlyReverbLengthEstimator::Estimate()
```

Комментарий исходника

```
Estimates the size in blocks of the early reverb.
```

<a id="sym-2009527"></a>

## webrtc::ReverbDecayEstimator::EarlyReverbLengthEstimator::Dump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_decay_estimator.h, строка 91 · prototype

```
void webrtc::ReverbDecayEstimator::EarlyReverbLengthEstimator::Dump(ApmDataDumper * data_dumper) const
```

Комментарий исходника

```
Dumps debug data.
```

<a id="sym-2009528"></a>

## webrtc::ReverbFrequencyResponse::ReverbFrequencyResponse

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_frequency_response.h, строка 26 · prototype

```
webrtc::ReverbFrequencyResponse::ReverbFrequencyResponse(bool use_conservative_tail_frequency_response)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009529"></a>

## webrtc::ReverbFrequencyResponse::~ReverbFrequencyResponse

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_frequency_response.h, строка 28 · prototype

```
webrtc::ReverbFrequencyResponse::~ReverbFrequencyResponse()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009530"></a>

## webrtc::ReverbFrequencyResponse::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_frequency_response.h, строка 31 · prototype

```
void webrtc::ReverbFrequencyResponse::Update(const std::vector<std::array<float,kFftLengthBy2Plus1>> & frequency_response,int filter_delay_blocks,const absl::optional<float> & linear_filter_quality,bool stationary_block)
```

Комментарий исходника

```
Updates the frequency response estimate of the reverb.
```

<a id="sym-2009531"></a>

## webrtc::ReverbFrequencyResponse::FrequencyResponse

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_frequency_response.h, строка 38 · function

```
rtc::ArrayView<const float> webrtc::ReverbFrequencyResponse::FrequencyResponse() const
```

AST · строки 38–40

```
39 Возвращает tail_response_
```

<a id="sym-2009532"></a>

## webrtc::ReverbFrequencyResponse::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_frequency_response.h, строка 43 · prototype

```
void webrtc::ReverbFrequencyResponse::Update(const std::vector<std::array<float,kFftLengthBy2Plus1>> & frequency_response,int filter_delay_blocks,float linear_filter_quality)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009533"></a>

## webrtc::ReverbModel::ReverbModel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_model.h, строка 25 · prototype

```
webrtc::ReverbModel::ReverbModel()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009534"></a>

## webrtc::ReverbModel::~ReverbModel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_model.h, строка 26 · prototype

```
webrtc::ReverbModel::~ReverbModel()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009535"></a>

## webrtc::ReverbModel::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_model.h, строка 29 · prototype

```
void webrtc::ReverbModel::Reset()
```

Комментарий исходника

```
Resets the state.
```

<a id="sym-2009536"></a>

## webrtc::ReverbModel::reverb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_model.h, строка 32 · function

```
rtc::ArrayView<const float,kFftLengthBy2Plus1> webrtc::ReverbModel::reverb() const
```

AST · строки 32–34

```
33 Возвращает reverb_
```

<a id="sym-2009537"></a>

## webrtc::ReverbModel::UpdateReverbNoFreqShaping

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_model.h, строка 42 · prototype

```
void webrtc::ReverbModel::UpdateReverbNoFreqShaping(rtc::ArrayView<const float> power_spectrum,float power_spectrum_scaling,float reverb_decay)
```

Комментарий исходника

```
The methods UpdateReverbNoFreqShaping and UpdateReverb update the
estimate of the reverberation contribution to an input/output power
spectrum. Before applying the exponential reverberant model, the input
power spectrum is pre-scaled. Use the method UpdateReverb when a different
scaling should be applied per frequency and UpdateReverb_no_freq_shape if
the same scaling should be used for all the frequencies.
```

<a id="sym-2009538"></a>

## webrtc::ReverbModel::UpdateReverb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_model.h, строка 47 · prototype

```
void webrtc::ReverbModel::UpdateReverb(rtc::ArrayView<const float> power_spectrum,rtc::ArrayView<const float> power_spectrum_scaling,float reverb_decay)
```

Комментарий исходника

```
Update the reverb based on new data.
```

<a id="sym-2009539"></a>

## webrtc::ReverbModelEstimator::ReverbModelEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_model_estimator.h, строка 32 · prototype

```
webrtc::ReverbModelEstimator::ReverbModelEstimator(const EchoCanceller3Config & config,size_t num_capture_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009540"></a>

## webrtc::ReverbModelEstimator::~ReverbModelEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_model_estimator.h, строка 34 · prototype

```
webrtc::ReverbModelEstimator::~ReverbModelEstimator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009541"></a>

## webrtc::ReverbModelEstimator::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_model_estimator.h, строка 37 · prototype

```
void webrtc::ReverbModelEstimator::Update(rtc::ArrayView<const std::vector<float>> impulse_responses,rtc::ArrayView<const std::vector<std::array<float,kFftLengthBy2Plus1>>> frequency_responses,rtc::ArrayView<const absl::optional<float>> linear_filter_qualities,rtc::ArrayView<const int> filter_delays_blocks,const std::vector<bool> & usable_linear_estimates,bool stationary_block)
```

Комментарий исходника

```
Updates the estimates based on new data.
```

<a id="sym-2009542"></a>

## webrtc::ReverbModelEstimator::ReverbDecay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_model_estimator.h, строка 50 · function

```
float webrtc::ReverbModelEstimator::ReverbDecay(bool mild) const
```

AST · строки 50–52

```
51 Возвращает reverb_decay_estimators_[0]->Decay(mild)
```

<a id="sym-2009543"></a>

## webrtc::ReverbModelEstimator::GetReverbFrequencyResponse

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_model_estimator.h, строка 56 · function

```
rtc::ArrayView<const float> webrtc::ReverbModelEstimator::GetReverbFrequencyResponse() const
```

AST · строки 56–58

```
57 Возвращает reverb_frequency_responses_[0].FrequencyResponse()
```

<a id="sym-2009544"></a>

## webrtc::ReverbModelEstimator::Dump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/reverb_model_estimator.h, строка 61 · function

```
void webrtc::ReverbModelEstimator::Dump(ApmDataDumper * data_dumper) const
```

AST · строки 61–63

```
62 Вызывает reverb_decay_estimators_[0]->Dump(data_dumper)
```

<a id="sym-2009545"></a>

## webrtc::SignalDependentErleEstimator::SignalDependentErleEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/signal_dependent_erle_estimator.h, строка 32 · prototype

```
webrtc::SignalDependentErleEstimator::SignalDependentErleEstimator(const EchoCanceller3Config & config,size_t num_capture_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009546"></a>

## webrtc::SignalDependentErleEstimator::~SignalDependentErleEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/signal_dependent_erle_estimator.h, строка 35 · prototype

```
webrtc::SignalDependentErleEstimator::~SignalDependentErleEstimator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009547"></a>

## webrtc::SignalDependentErleEstimator::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/signal_dependent_erle_estimator.h, строка 37 · prototype

```
void webrtc::SignalDependentErleEstimator::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009548"></a>

## webrtc::SignalDependentErleEstimator::Erle

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/signal_dependent_erle_estimator.h, строка 40 · function

```
rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> webrtc::SignalDependentErleEstimator::Erle(bool onset_compensated) const
```

AST · строки 40–44

```
42 Возвращает onset_compensated && use_onset_detection_ ? erle_onset_compensated_ : erle_
```

<a id="sym-2009549"></a>

## webrtc::SignalDependentErleEstimator::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/signal_dependent_erle_estimator.h, строка 48 · prototype

```
void webrtc::SignalDependentErleEstimator::Update(const RenderBuffer & render_buffer,rtc::ArrayView<const std::vector<std::array<float,kFftLengthBy2Plus1>>> filter_frequency_response,rtc::ArrayView<const float,kFftLengthBy2Plus1> X2,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> Y2,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> E2,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> average_erle,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> average_erle_onset_compensated,const std::vector<bool> & converged_filters)
```

Комментарий исходника

```
Updates the Erle estimate. The Erle that is passed as an input is required
to be an estimation of the average Erle achieved by the linear filter.
```

<a id="sym-2009550"></a>

## webrtc::SignalDependentErleEstimator::Dump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/signal_dependent_erle_estimator.h, строка 60 · prototype

```
void webrtc::SignalDependentErleEstimator::Dump(const std::unique_ptr<ApmDataDumper> & data_dumper) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009551"></a>

## webrtc::SignalDependentErleEstimator::ComputeNumberOfActiveFilterSections

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/signal_dependent_erle_estimator.h, строка 65 · prototype

```
void webrtc::SignalDependentErleEstimator::ComputeNumberOfActiveFilterSections(const RenderBuffer & render_buffer,rtc::ArrayView<const std::vector<std::array<float,kFftLengthBy2Plus1>>> filter_frequency_responses)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009552"></a>

## webrtc::SignalDependentErleEstimator::UpdateCorrectionFactors

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/signal_dependent_erle_estimator.h, строка 70 · prototype

```
void webrtc::SignalDependentErleEstimator::UpdateCorrectionFactors(rtc::ArrayView<const float,kFftLengthBy2Plus1> X2,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> Y2,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> E2,const std::vector<bool> & converged_filters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009553"></a>

## webrtc::SignalDependentErleEstimator::ComputeEchoEstimatePerFilterSection

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/signal_dependent_erle_estimator.h, строка 76 · prototype

```
void webrtc::SignalDependentErleEstimator::ComputeEchoEstimatePerFilterSection(const RenderBuffer & render_buffer,rtc::ArrayView<const std::vector<std::array<float,kFftLengthBy2Plus1>>> filter_frequency_responses)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009554"></a>

## webrtc::SignalDependentErleEstimator::ComputeActiveFilterSections

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/signal_dependent_erle_estimator.h, строка 81 · prototype

```
void webrtc::SignalDependentErleEstimator::ComputeActiveFilterSections()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009555"></a>

## webrtc::SpectrumBuffer::SpectrumBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/spectrum_buffer.h, строка 27 · prototype

```
webrtc::SpectrumBuffer::SpectrumBuffer(size_t size,size_t num_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009556"></a>

## webrtc::SpectrumBuffer::~SpectrumBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/spectrum_buffer.h, строка 28 · prototype

```
webrtc::SpectrumBuffer::~SpectrumBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009557"></a>

## webrtc::SpectrumBuffer::IncIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/spectrum_buffer.h, строка 30 · function

```
int webrtc::SpectrumBuffer::IncIndex(int index) const
```

AST · строки 30–33

```
31 Вызывает RTC_DCHECK_EQ(buffer.size(), static_cast<size_t>(size))
32 Возвращает index < size - 1 ? index + 1 : 0
```

<a id="sym-2009558"></a>

## webrtc::SpectrumBuffer::DecIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/spectrum_buffer.h, строка 35 · function

```
int webrtc::SpectrumBuffer::DecIndex(int index) const
```

AST · строки 35–38

```
36 Вызывает RTC_DCHECK_EQ(buffer.size(), static_cast<size_t>(size))
37 Возвращает index > 0 ? index - 1 : size - 1
```

<a id="sym-2009559"></a>

## webrtc::SpectrumBuffer::OffsetIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/spectrum_buffer.h, строка 40 · function

```
int webrtc::SpectrumBuffer::OffsetIndex(int index,int offset) const
```

AST · строки 40–45

```
41 Вызывает RTC_DCHECK_GE(size, offset)
42 Вызывает RTC_DCHECK_EQ(buffer.size(), static_cast<size_t>(size))
43 Вызывает RTC_DCHECK_GE(size + index + offset, 0)
44 Возвращает (size + index + offset) % size
```

<a id="sym-2009560"></a>

## webrtc::SpectrumBuffer::UpdateWriteIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/spectrum_buffer.h, строка 47 · function

```
void webrtc::SpectrumBuffer::UpdateWriteIndex(int offset)
```

AST · строки 47–47

```
47 Записывает в write значение OffsetIndex(write, offset)
```

<a id="sym-2009561"></a>

## webrtc::SpectrumBuffer::IncWriteIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/spectrum_buffer.h, строка 48 · function

```
void webrtc::SpectrumBuffer::IncWriteIndex()
```

AST · строки 48–48

```
48 Записывает в write значение IncIndex(write)
```

<a id="sym-2009562"></a>

## webrtc::SpectrumBuffer::DecWriteIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/spectrum_buffer.h, строка 49 · function

```
void webrtc::SpectrumBuffer::DecWriteIndex()
```

AST · строки 49–49

```
49 Записывает в write значение DecIndex(write)
```

<a id="sym-2009563"></a>

## webrtc::SpectrumBuffer::UpdateReadIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/spectrum_buffer.h, строка 50 · function

```
void webrtc::SpectrumBuffer::UpdateReadIndex(int offset)
```

AST · строки 50–50

```
50 Записывает в read значение OffsetIndex(read, offset)
```

<a id="sym-2009564"></a>

## webrtc::SpectrumBuffer::IncReadIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/spectrum_buffer.h, строка 51 · function

```
void webrtc::SpectrumBuffer::IncReadIndex()
```

AST · строки 51–51

```
51 Записывает в read значение IncIndex(read)
```

<a id="sym-2009565"></a>

## webrtc::SpectrumBuffer::DecReadIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/spectrum_buffer.h, строка 52 · function

```
void webrtc::SpectrumBuffer::DecReadIndex()
```

AST · строки 52–52

```
52 Записывает в read значение DecIndex(read)
```

<a id="sym-2009566"></a>

## webrtc::StationarityEstimator::StationarityEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/stationarity_estimator.h, строка 32 · prototype

```
webrtc::StationarityEstimator::StationarityEstimator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009567"></a>

## webrtc::StationarityEstimator::~StationarityEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/stationarity_estimator.h, строка 33 · prototype

```
webrtc::StationarityEstimator::~StationarityEstimator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009568"></a>

## webrtc::StationarityEstimator::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/stationarity_estimator.h, строка 36 · prototype

```
void webrtc::StationarityEstimator::Reset()
```

Комментарий исходника

```
Reset the stationarity estimator.
```

<a id="sym-2009569"></a>

## webrtc::StationarityEstimator::UpdateNoiseEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/stationarity_estimator.h, строка 39 · prototype

```
void webrtc::StationarityEstimator::UpdateNoiseEstimator(rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> spectrum)
```

Комментарий исходника

```
Update just the noise estimator. Usefull until the delay is known
```

<a id="sym-2009570"></a>

## webrtc::StationarityEstimator::UpdateStationarityFlags

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/stationarity_estimator.h, строка 44 · prototype

```
void webrtc::StationarityEstimator::UpdateStationarityFlags(const SpectrumBuffer & spectrum_buffer,rtc::ArrayView<const float> render_reverb_contribution_spectrum,int idx_current,int num_lookahead)
```

Комментарий исходника

```
Update the flag indicating whether this current frame is stationary. For
getting a more robust estimation, it looks at future and/or past frames.
```

<a id="sym-2009571"></a>

## webrtc::StationarityEstimator::IsBandStationary

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/stationarity_estimator.h, строка 51 · function

```
bool webrtc::StationarityEstimator::IsBandStationary(size_t band) const
```

AST · строки 51–53

```
52 Возвращает stationarity_flags_[band] && (hangovers_[band] == 0)
```

<a id="sym-2009572"></a>

## webrtc::StationarityEstimator::IsBlockStationary

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/stationarity_estimator.h, строка 56 · prototype

```
bool webrtc::StationarityEstimator::IsBlockStationary() const
```

Комментарий исходника

```
Returns true if the current block is estimated as stationary.
```

<a id="sym-2009573"></a>

## webrtc::StationarityEstimator::GetStationarityPowerBand

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/stationarity_estimator.h, строка 61 · function

```
float webrtc::StationarityEstimator::GetStationarityPowerBand(size_t k) const
```

Возвращает результат noise_.Power с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает noise_.Power(k)
```

<a id="sym-2009574"></a>

## webrtc::StationarityEstimator::EstimateBandStationarity

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/stationarity_estimator.h, строка 65 · prototype

```
bool webrtc::StationarityEstimator::EstimateBandStationarity(const SpectrumBuffer & spectrum_buffer,rtc::ArrayView<const float> average_reverb,const std::array<int,kWindowLength> & indexes,size_t band) const
```

Комментарий исходника

```
Get an estimation of the stationarity for the current band by looking
at the past/present/future available data.
```

<a id="sym-2009575"></a>

## webrtc::StationarityEstimator::AreAllBandsStationary

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/stationarity_estimator.h, строка 71 · prototype

```
bool webrtc::StationarityEstimator::AreAllBandsStationary()
```

Комментарий исходника

```
True if all bands at the current point are stationary.
```

<a id="sym-2009576"></a>

## webrtc::StationarityEstimator::UpdateHangover

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/stationarity_estimator.h, строка 75 · prototype

```
void webrtc::StationarityEstimator::UpdateHangover()
```

Комментарий исходника

```
Update the hangover depending on the stationary status of the current
frame.
```

<a id="sym-2009577"></a>

## webrtc::StationarityEstimator::SmoothStationaryPerFreq

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/stationarity_estimator.h, строка 79 · prototype

```
void webrtc::StationarityEstimator::SmoothStationaryPerFreq()
```

Комментарий исходника

```
Smooth the stationarity detection by looking at neighbouring frequency
bands.
```

<a id="sym-2009578"></a>

## webrtc::StationarityEstimator::NoiseSpectrum::NoiseSpectrum

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/stationarity_estimator.h, строка 83 · prototype

```
webrtc::StationarityEstimator::NoiseSpectrum::NoiseSpectrum()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009579"></a>

## webrtc::StationarityEstimator::NoiseSpectrum::~NoiseSpectrum

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/stationarity_estimator.h, строка 84 · prototype

```
webrtc::StationarityEstimator::NoiseSpectrum::~NoiseSpectrum()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009580"></a>

## webrtc::StationarityEstimator::NoiseSpectrum::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/stationarity_estimator.h, строка 87 · prototype

```
void webrtc::StationarityEstimator::NoiseSpectrum::Reset()
```

Комментарий исходника

```
Reset the noise power spectrum estimate state.
```

<a id="sym-2009581"></a>

## webrtc::StationarityEstimator::NoiseSpectrum::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/stationarity_estimator.h, строка 90 · prototype

```
void webrtc::StationarityEstimator::NoiseSpectrum::Update(rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> spectrum)
```

Комментарий исходника

```
Update the noise power spectrum with a new frame.
```

<a id="sym-2009582"></a>

## webrtc::StationarityEstimator::NoiseSpectrum::Spectrum

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/stationarity_estimator.h, строка 94 · function

```
rtc::ArrayView<const float> webrtc::StationarityEstimator::NoiseSpectrum::Spectrum() const
```

AST · строки 94–94

```
94 Возвращает noise_spectrum_
```

<a id="sym-2009583"></a>

## webrtc::StationarityEstimator::NoiseSpectrum::Power

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/stationarity_estimator.h, строка 97 · function

```
float webrtc::StationarityEstimator::NoiseSpectrum::Power(size_t band) const
```

AST · строки 97–100

```
98 Вызывает RTC_DCHECK_LT(band, noise_spectrum_.size())
99 Возвращает noise_spectrum_[band]
```

<a id="sym-2009584"></a>

## webrtc::StationarityEstimator::NoiseSpectrum::GetAlpha

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/stationarity_estimator.h, строка 104 · prototype

```
float webrtc::StationarityEstimator::NoiseSpectrum::GetAlpha() const
```

Комментарий исходника

```
Get the update coefficient to be used for the current frame.
```

<a id="sym-2009585"></a>

## webrtc::StationarityEstimator::NoiseSpectrum::UpdateBandBySmoothing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/stationarity_estimator.h, строка 107 · prototype

```
float webrtc::StationarityEstimator::NoiseSpectrum::UpdateBandBySmoothing(float power_band,float power_band_noise,float alpha) const
```

Комментарий исходника

```
Update the noise power spectrum at a certain band with a new frame.
```

<a id="sym-2009586"></a>

## webrtc::SubbandErleEstimator::SubbandErleEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subband_erle_estimator.h, строка 30 · prototype

```
webrtc::SubbandErleEstimator::SubbandErleEstimator(const EchoCanceller3Config & config,size_t num_capture_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009587"></a>

## webrtc::SubbandErleEstimator::~SubbandErleEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subband_erle_estimator.h, строка 32 · prototype

```
webrtc::SubbandErleEstimator::~SubbandErleEstimator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009588"></a>

## webrtc::SubbandErleEstimator::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subband_erle_estimator.h, строка 35 · prototype

```
void webrtc::SubbandErleEstimator::Reset()
```

Комментарий исходника

```
Resets the ERLE estimator.
```

<a id="sym-2009589"></a>

## webrtc::SubbandErleEstimator::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subband_erle_estimator.h, строка 38 · prototype

```
void webrtc::SubbandErleEstimator::Update(rtc::ArrayView<const float,kFftLengthBy2Plus1> X2,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> Y2,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> E2,const std::vector<bool> & converged_filters)
```

Комментарий исходника

```
Updates the ERLE estimate.
```

<a id="sym-2009590"></a>

## webrtc::SubbandErleEstimator::Erle

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subband_erle_estimator.h, строка 44 · function

```
rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> webrtc::SubbandErleEstimator::Erle(bool onset_compensated) const
```

AST · строки 44–48

```
46 Возвращает onset_compensated && use_onset_detection_ ? erle_onset_compensated_ : erle_
```

<a id="sym-2009591"></a>

## webrtc::SubbandErleEstimator::ErleUnbounded

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subband_erle_estimator.h, строка 51 · function

```
rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> webrtc::SubbandErleEstimator::ErleUnbounded() const
```

AST · строки 51–54

```
53 Возвращает erle_unbounded_
```

<a id="sym-2009592"></a>

## webrtc::SubbandErleEstimator::ErleDuringOnsets

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subband_erle_estimator.h, строка 57 · function

```
rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> webrtc::SubbandErleEstimator::ErleDuringOnsets() const
```

AST · строки 57–60

```
59 Возвращает erle_during_onsets_
```

<a id="sym-2009593"></a>

## webrtc::SubbandErleEstimator::Dump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subband_erle_estimator.h, строка 62 · prototype

```
void webrtc::SubbandErleEstimator::Dump(const std::unique_ptr<ApmDataDumper> & data_dumper) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009594"></a>

## webrtc::SubbandErleEstimator::AccumulatedSpectra::AccumulatedSpectra

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subband_erle_estimator.h, строка 66 · function

```
webrtc::SubbandErleEstimator::AccumulatedSpectra::AccumulatedSpectra(size_t num_capture_channels)
```

AST · строки 66–70

```
67 Инициализирует — : Y2(num_capture_channels), E2(num_capture_channels), low_render_energy(num_capture_channels), num_points(num_capture_channels)
70 Пустое тело функции.
```

<a id="sym-2009595"></a>

## webrtc::SubbandErleEstimator::UpdateAccumulatedSpectra

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subband_erle_estimator.h, строка 77 · prototype

```
void webrtc::SubbandErleEstimator::UpdateAccumulatedSpectra(rtc::ArrayView<const float,kFftLengthBy2Plus1> X2,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> Y2,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> E2,const std::vector<bool> & converged_filters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009596"></a>

## webrtc::SubbandErleEstimator::ResetAccumulatedSpectra

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subband_erle_estimator.h, строка 83 · prototype

```
void webrtc::SubbandErleEstimator::ResetAccumulatedSpectra()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009597"></a>

## webrtc::SubbandErleEstimator::UpdateBands

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subband_erle_estimator.h, строка 85 · prototype

```
void webrtc::SubbandErleEstimator::UpdateBands(const std::vector<bool> & converged_filters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009598"></a>

## webrtc::SubbandErleEstimator::DecreaseErlePerBandForLowRenderSignals

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subband_erle_estimator.h, строка 86 · prototype

```
void webrtc::SubbandErleEstimator::DecreaseErlePerBandForLowRenderSignals()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009599"></a>

## webrtc::SubbandNearendDetector::SubbandNearendDetector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subband_nearend_detector.h, строка 25 · prototype

```
webrtc::SubbandNearendDetector::SubbandNearendDetector(const EchoCanceller3Config::Suppressor::SubbandNearendDetection & config,size_t num_capture_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009600"></a>

## webrtc::SubbandNearendDetector::IsNearendState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subband_nearend_detector.h, строка 30 · function

```
bool webrtc::SubbandNearendDetector::IsNearendState() const
```

AST · строки 30–30

```
30 Возвращает nearend_state_
```

<a id="sym-2009601"></a>

## webrtc::SubbandNearendDetector::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subband_nearend_detector.h, строка 33 · prototype

```
void webrtc::SubbandNearendDetector::Update(rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> nearend_spectrum,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> residual_echo_spectrum,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> comfort_noise_spectrum,bool initial_state)
```

Комментарий исходника

```
Updates the state selection based on latest spectral estimates.
```

<a id="sym-2009602"></a>

## webrtc::Subtractor::Subtractor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subtractor.h, строка 41 · prototype

```
webrtc::Subtractor::Subtractor(const EchoCanceller3Config & config,size_t num_render_channels,size_t num_capture_channels,ApmDataDumper * data_dumper,Aec3Optimization optimization)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009603"></a>

## webrtc::Subtractor::~Subtractor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subtractor.h, строка 46 · prototype

```
webrtc::Subtractor::~Subtractor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009604"></a>

## webrtc::Subtractor::Subtractor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subtractor.h, строка 47 · prototype

```
webrtc::Subtractor::Subtractor(const Subtractor &)
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009605"></a>

## webrtc::Subtractor::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subtractor.h, строка 48 · prototype

```
Subtractor & webrtc::Subtractor::operator =(const Subtractor &)
```

Явное объявление · строки 48–48

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009606"></a>

## webrtc::Subtractor::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subtractor.h, строка 51 · prototype

```
void webrtc::Subtractor::Process(const RenderBuffer & render_buffer,const Block & capture,const RenderSignalAnalyzer & render_signal_analyzer,const AecState & aec_state,rtc::ArrayView<SubtractorOutput> outputs)
```

Комментарий исходника

```
Performs the echo subtraction.
```

<a id="sym-2009607"></a>

## webrtc::Subtractor::HandleEchoPathChange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subtractor.h, строка 57 · prototype

```
void webrtc::Subtractor::HandleEchoPathChange(const EchoPathVariability & echo_path_variability)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009608"></a>

## webrtc::Subtractor::ExitInitialState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subtractor.h, строка 60 · prototype

```
void webrtc::Subtractor::ExitInitialState()
```

Комментарий исходника

```
Exits the initial state.
```

<a id="sym-2009609"></a>

## webrtc::Subtractor::FilterFrequencyResponses

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subtractor.h, строка 65 · function

```
const std::vector<std::vector<std::array<float,kFftLengthBy2Plus1>>> & webrtc::Subtractor::FilterFrequencyResponses() const
```

AST · строки 65–67

```
66 Возвращает refined_frequency_responses_
```

<a id="sym-2009610"></a>

## webrtc::Subtractor::FilterImpulseResponses

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subtractor.h, строка 71 · function

```
const std::vector<std::vector<float>> & webrtc::Subtractor::FilterImpulseResponses() const
```

Границы Ctags · строки 71–73

```
72 Возвращает refined_impulse_responses_
```

<a id="sym-2009611"></a>

## webrtc::Subtractor::DumpFilters

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subtractor.h, строка 75 · function

```
void webrtc::Subtractor::DumpFilters()
```

AST · строки 75–94

```
76 Вызывает data_dumper_->DumpRaw( "aec3_subtractor_h_refined", rtc::ArrayView<const float>( refined_impulse_responses_[0].data(), GetTimeDomainLength( refined_filters_[0]->max_filter_size_partitions())))
82 Если (ApmDataDumper::IsAvailable())
83   Вызывает RTC_DCHECK_GT(coarse_impulse_responses_.size(), 0)
84   Вызывает data_dumper_->DumpRaw( "aec3_subtractor_h_coarse", rtc::ArrayView<const float>( coarse_impulse_responses_[0].data(), GetTimeDomainLength( coarse_filter_[0]->max_filter_size_partitions())))
92 Вызывает refined_filters_[0]->DumpFilter("aec3_subtractor_H_refined")
93 Вызывает coarse_filter_[0]->DumpFilter("aec3_subtractor_H_coarse")
```

<a id="sym-2009612"></a>

## webrtc::Subtractor::FilterMisadjustmentEstimator::FilterMisadjustmentEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subtractor.h, строка 99 · prototype

```
webrtc::Subtractor::FilterMisadjustmentEstimator::FilterMisadjustmentEstimator()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2009613"></a>

## webrtc::Subtractor::FilterMisadjustmentEstimator::~FilterMisadjustmentEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subtractor.h, строка 100 · prototype

```
webrtc::Subtractor::FilterMisadjustmentEstimator::~FilterMisadjustmentEstimator()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2009614"></a>

## webrtc::Subtractor::FilterMisadjustmentEstimator::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subtractor.h, строка 102 · prototype

```
void webrtc::Subtractor::FilterMisadjustmentEstimator::Update(const SubtractorOutput & output)
```

Комментарий исходника

```
Update the misadjustment estimator.
```

<a id="sym-2009615"></a>

## webrtc::Subtractor::FilterMisadjustmentEstimator::GetMisadjustment

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subtractor.h, строка 106 · function

```
float webrtc::Subtractor::FilterMisadjustmentEstimator::GetMisadjustment() const
```

AST · строки 106–111

```
107 Вызывает RTC_DCHECK_GT(inv_misadjustment_, 0.0f)
110 Возвращает 2.f / sqrtf(inv_misadjustment_)
```

<a id="sym-2009616"></a>

## webrtc::Subtractor::FilterMisadjustmentEstimator::IsAdjustmentNeeded

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subtractor.h, строка 115 · function

```
bool webrtc::Subtractor::FilterMisadjustmentEstimator::IsAdjustmentNeeded() const
```

AST · строки 115–115

```
115 Возвращает inv_misadjustment_ > 10.f
```

<a id="sym-2009617"></a>

## webrtc::Subtractor::FilterMisadjustmentEstimator::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subtractor.h, строка 116 · prototype

```
void webrtc::Subtractor::FilterMisadjustmentEstimator::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009618"></a>

## webrtc::Subtractor::FilterMisadjustmentEstimator::Dump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subtractor.h, строка 117 · prototype

```
void webrtc::Subtractor::FilterMisadjustmentEstimator::Dump(ApmDataDumper * data_dumper) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009619"></a>

## webrtc::SubtractorOutput::SubtractorOutput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subtractor_output.h, строка 25 · prototype

```
webrtc::SubtractorOutput::SubtractorOutput()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009620"></a>

## webrtc::SubtractorOutput::~SubtractorOutput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subtractor_output.h, строка 26 · prototype

```
webrtc::SubtractorOutput::~SubtractorOutput()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009621"></a>

## webrtc::SubtractorOutput::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subtractor_output.h, строка 44 · prototype

```
void webrtc::SubtractorOutput::Reset()
```

Комментарий исходника

```
Reset the struct content.
```

<a id="sym-2009622"></a>

## webrtc::SubtractorOutput::ComputeMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subtractor_output.h, строка 47 · prototype

```
void webrtc::SubtractorOutput::ComputeMetrics(rtc::ArrayView<const float> y)
```

Комментарий исходника

```
Updates the powers of the signals.
```

<a id="sym-2009623"></a>

## webrtc::SubtractorOutputAnalyzer::SubtractorOutputAnalyzer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subtractor_output_analyzer.h, строка 23 · prototype

```
webrtc::SubtractorOutputAnalyzer::SubtractorOutputAnalyzer(size_t num_capture_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009624"></a>

## webrtc::SubtractorOutputAnalyzer::~SubtractorOutputAnalyzer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subtractor_output_analyzer.h, строка 24 · prototype

```
webrtc::SubtractorOutputAnalyzer::~SubtractorOutputAnalyzer()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2009625"></a>

## webrtc::SubtractorOutputAnalyzer::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subtractor_output_analyzer.h, строка 27 · prototype

```
void webrtc::SubtractorOutputAnalyzer::Update(rtc::ArrayView<const SubtractorOutput> subtractor_output,bool * any_filter_converged,bool * any_coarse_filter_converged,bool * all_filters_diverged)
```

Комментарий исходника

```
Analyses the subtractor output.
```

<a id="sym-2009626"></a>

## webrtc::SubtractorOutputAnalyzer::ConvergedFilters

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subtractor_output_analyzer.h, строка 32 · function

```
const std::vector<bool> & webrtc::SubtractorOutputAnalyzer::ConvergedFilters() const
```

Границы Ctags · строки 32–34

```
33 Возвращает filters_converged_
```

<a id="sym-2009627"></a>

## webrtc::SubtractorOutputAnalyzer::HandleEchoPathChange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/subtractor_output_analyzer.h, строка 37 · prototype

```
void webrtc::SubtractorOutputAnalyzer::HandleEchoPathChange()
```

Комментарий исходника

```
Handle echo path change.
```

<a id="sym-2009628"></a>

## webrtc::SuppressionFilter::SuppressionFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/suppression_filter.h, строка 26 · prototype

```
webrtc::SuppressionFilter::SuppressionFilter(Aec3Optimization optimization,int sample_rate_hz,size_t num_capture_channels_)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009629"></a>

## webrtc::SuppressionFilter::~SuppressionFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/suppression_filter.h, строка 29 · prototype

```
webrtc::SuppressionFilter::~SuppressionFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009630"></a>

## webrtc::SuppressionFilter::SuppressionFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/suppression_filter.h, строка 31 · prototype

```
webrtc::SuppressionFilter::SuppressionFilter(const SuppressionFilter &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009631"></a>

## webrtc::SuppressionFilter::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/suppression_filter.h, строка 32 · prototype

```
SuppressionFilter & webrtc::SuppressionFilter::operator =(const SuppressionFilter &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009632"></a>

## webrtc::SuppressionFilter::ApplyGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/suppression_filter.h, строка 34 · prototype

```
void webrtc::SuppressionFilter::ApplyGain(rtc::ArrayView<const FftData> comfort_noise,rtc::ArrayView<const FftData> comfort_noise_high_bands,const std::array<float,kFftLengthBy2Plus1> & suppression_gain,float high_bands_gain,rtc::ArrayView<const FftData> E_lowest_band,Block * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009633"></a>

## webrtc::SuppressionGain::SuppressionGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/suppression_gain.h, строка 34 · prototype

```
webrtc::SuppressionGain::SuppressionGain(const EchoCanceller3Config & config,Aec3Optimization optimization,int sample_rate_hz,size_t num_capture_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009634"></a>

## webrtc::SuppressionGain::~SuppressionGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/suppression_gain.h, строка 38 · prototype

```
webrtc::SuppressionGain::~SuppressionGain()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009635"></a>

## webrtc::SuppressionGain::SuppressionGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/suppression_gain.h, строка 40 · prototype

```
webrtc::SuppressionGain::SuppressionGain(const SuppressionGain &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009636"></a>

## webrtc::SuppressionGain::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/suppression_gain.h, строка 41 · prototype

```
SuppressionGain & webrtc::SuppressionGain::operator =(const SuppressionGain &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009637"></a>

## webrtc::SuppressionGain::GetGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/suppression_gain.h, строка 43 · prototype

```
void webrtc::SuppressionGain::GetGain(rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> nearend_spectrum,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> echo_spectrum,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> residual_echo_spectrum,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> residual_echo_spectrum_unbounded,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> comfort_noise_spectrum,const RenderSignalAnalyzer & render_signal_analyzer,const AecState & aec_state,const Block & render,bool clock_drift,float * high_bands_gain,std::array<float,kFftLengthBy2Plus1> * low_band_gain)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009638"></a>

## webrtc::SuppressionGain::IsDominantNearend

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/suppression_gain.h, строка 60 · function

```
bool webrtc::SuppressionGain::IsDominantNearend()
```

Возвращает результат dominant_nearend_detector_->IsNearendState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–62

```
61 Возвращает dominant_nearend_detector_->IsNearendState()
```

<a id="sym-2009639"></a>

## webrtc::SuppressionGain::SetInitialState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/suppression_gain.h, строка 65 · prototype

```
void webrtc::SuppressionGain::SetInitialState(bool state)
```

Комментарий исходника

```
Toggles the usage of the initial state.
```

<a id="sym-2009640"></a>

## webrtc::SuppressionGain::UpperBandsGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/suppression_gain.h, строка 69 · prototype

```
float webrtc::SuppressionGain::UpperBandsGain(rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> echo_spectrum,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> comfort_noise_spectrum,const absl::optional<int> & narrow_peak_band,bool saturated_echo,const Block & render,const std::array<float,kFftLengthBy2Plus1> & low_band_gain) const
```

Комментарий исходника

```
Computes the gain to apply for the bands beyond the first band.
```

<a id="sym-2009641"></a>

## webrtc::SuppressionGain::GainToNoAudibleEcho

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/suppression_gain.h, строка 78 · prototype

```
void webrtc::SuppressionGain::GainToNoAudibleEcho(const std::array<float,kFftLengthBy2Plus1> & nearend,const std::array<float,kFftLengthBy2Plus1> & echo,const std::array<float,kFftLengthBy2Plus1> & masker,std::array<float,kFftLengthBy2Plus1> * gain) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009642"></a>

## webrtc::SuppressionGain::LowerBandGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/suppression_gain.h, строка 83 · prototype

```
void webrtc::SuppressionGain::LowerBandGain(bool stationary_with_low_power,const AecState & aec_state,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> suppressor_input,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> residual_echo,rtc::ArrayView<const std::array<float,kFftLengthBy2Plus1>> comfort_noise,bool clock_drift,std::array<float,kFftLengthBy2Plus1> * gain)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009643"></a>

## webrtc::SuppressionGain::GetMinGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/suppression_gain.h, строка 93 · prototype

```
void webrtc::SuppressionGain::GetMinGain(rtc::ArrayView<const float> weighted_residual_echo,rtc::ArrayView<const float> last_nearend,rtc::ArrayView<const float> last_echo,bool low_noise_render,bool saturated_echo,rtc::ArrayView<float> min_gain) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009644"></a>

## webrtc::SuppressionGain::GetMaxGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/suppression_gain.h, строка 100 · prototype

```
void webrtc::SuppressionGain::GetMaxGain(rtc::ArrayView<float> max_gain) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009645"></a>

## webrtc::SuppressionGain::LowNoiseRenderDetector::Detect

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/suppression_gain.h, строка 104 · prototype

```
bool webrtc::SuppressionGain::LowNoiseRenderDetector::Detect(const Block & render)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009646"></a>

## webrtc::SuppressionGain::GainParameters::GainParameters

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/suppression_gain.h, строка 111 · prototype

```
webrtc::SuppressionGain::GainParameters::GainParameters(int last_lf_band,int first_hf_band,const EchoCanceller3Config::Suppressor::Tuning & tuning)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009647"></a>

## webrtc::TransparentMode::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/transparent_mode.h, строка 25 · prototype

```
std::unique_ptr<TransparentMode> webrtc::TransparentMode::Create(const EchoCanceller3Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009648"></a>

## webrtc::TransparentMode::~TransparentMode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/transparent_mode.h, строка 28 · function

```
webrtc::TransparentMode::~TransparentMode()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-2009649"></a>

## webrtc::TransparentMode::Active

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/transparent_mode.h, строка 31 · prototype

```
bool webrtc::TransparentMode::Active() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009650"></a>

## webrtc::TransparentMode::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/transparent_mode.h, строка 34 · prototype

```
void webrtc::TransparentMode::Reset()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009651"></a>

## webrtc::TransparentMode::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/transparent_mode.h, строка 37 · prototype

```
void webrtc::TransparentMode::Update(int filter_delay_blocks,bool any_filter_consistent,bool any_filter_converged,bool any_coarse_filter_converged,bool all_filters_diverged,bool active_render,bool saturated_capture)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009652"></a>

## webrtc::aec3::VectorMath::VectorMath

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/vector_math.h, строка 39 · function

```
webrtc::aec3::VectorMath::VectorMath(Aec3Optimization optimization)
```

AST · строки 39–40

```
40 Инициализирует — : optimization_(optimization)
40 Пустое тело функции.
```

<a id="sym-2009653"></a>

## webrtc::aec3::VectorMath::SqrtAVX2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/vector_math.h, строка 43 · prototype

```
void webrtc::aec3::VectorMath::SqrtAVX2(rtc::ArrayView<float> x)
```

Комментарий исходника

```
Elementwise square root.
```

<a id="sym-2009654"></a>

## webrtc::aec3::VectorMath::Sqrt

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/vector_math.h, строка 44 · function

```
void webrtc::aec3::VectorMath::Sqrt(rtc::ArrayView<float> x)
```

AST · строки 44–114

```
45 Выбор ветви — switch (optimization_)
46   Ветка препроцессора — #if defined(WEBRTC_ARCH_X86_FAMILY)
47     Ветка Aec3Optimization::kSse2
48       Объявляет — const int x_size = static_cast<int>(x.size());
49       Объявляет — const int vector_limit = x_size >> 2;
51       Объявляет — int j = 0;
52       Цикл — for (; j < vector_limit * 4; j += 4)
53         Объявляет — __m128 g = _mm_loadu_ps(&x[j]);
54         Записывает в g значение _mm_sqrt_ps(g)
55         Вызывает _mm_storeu_ps(&x[j], g)
58       Цикл — for (; j < x_size; ++j)
59         Записывает в x[j] значение sqrtf(x[j])
61       Выходит из ближайшего цикла или switch — break;
62     Ветка Aec3Optimization::kAvx2
63       Вызывает SqrtAVX2(x)
64       Выходит из ближайшего цикла или switch — break;
66   Ветка препроцессора — #if defined(WEBRTC_HAS_NEON)
67     Ветка Aec3Optimization::kNeon
68       Объявляет — const int x_size = static_cast<int>(x.size());
69       Объявляет — const int vector_limit = x_size >> 2;
71       Объявляет — int j = 0;
72       Цикл — for (; j < vector_limit * 4; j += 4)
73         Объявляет — float32x4_t g = vld1q_f32(&x[j]);
74         Ветка препроцессора — #if !defined(WEBRTC_ARCH_ARM64)
75           Объявляет — float32x4_t y = vrsqrteq_f32(g);
81           Объявляет — const uint32x4_t vec_p_inf = vdupq_n_u32(0x7F800000);
83           Объявляет — const uint32x4_t div_by_zero = vceqq_u32(vec_p_inf, vreinterpretq_u32_f32(y));
86           Записывает в y значение vreinterpretq_f32_u32( vandq_u32(vmvnq_u32(div_by_zero), vreinterpretq_u32_f32(y)))
94           Цикл — for (int i = 0; i < 2; i++)
95             Записывает в y значение vmulq_f32(vrsqrtsq_f32(vmulq_f32(y, y), g), y)
98           Записывает в g значение vmulq_f32(g, y)
99           Ветка препроцессора — #else
100             Записывает в g значение vsqrtq_f32(g)
102         Вызывает vst1q_f32(&x[j], g)
105       Цикл — for (; j < x_size; ++j)
106         Записывает в x[j] значение sqrtf(x[j])
110   Выходит из ближайшего цикла или switch — break;
111   Ветка default
112     Вызывает std::for_each(x.begin(), x.end(), [](float& a) { a = sqrtf(a); })
```

<a id="sym-2009655"></a>

## webrtc::aec3::VectorMath::Sqrt::__anonc428dcc70102

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/vector_math.h, строка 112 · function

```
webrtc::aec3::VectorMath::Sqrt::__anonc428dcc70102(float& a)
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — []
112 Записывает в a значение sqrtf(a)
```

<a id="sym-2009656"></a>

## webrtc::aec3::VectorMath::MultiplyAVX2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/vector_math.h, строка 117 · prototype

```
void webrtc::aec3::VectorMath::MultiplyAVX2(rtc::ArrayView<const float> x,rtc::ArrayView<const float> y,rtc::ArrayView<float> z)
```

Комментарий исходника

```
Elementwise vector multiplication z = x * y.
```

<a id="sym-2009657"></a>

## webrtc::aec3::VectorMath::Multiply

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/vector_math.h, строка 120 · function

```
void webrtc::aec3::VectorMath::Multiply(rtc::ArrayView<const float> x,rtc::ArrayView<const float> y,rtc::ArrayView<float> z)
```

AST · строки 120–169

```
123 Вызывает RTC_DCHECK_EQ(z.size(), x.size())
124 Вызывает RTC_DCHECK_EQ(z.size(), y.size())
125 Выбор ветви — switch (optimization_)
126   Ветка препроцессора — #if defined(WEBRTC_ARCH_X86_FAMILY)
127     Ветка Aec3Optimization::kSse2
128       Объявляет — const int x_size = static_cast<int>(x.size());
129       Объявляет — const int vector_limit = x_size >> 2;
131       Объявляет — int j = 0;
132       Цикл — for (; j < vector_limit * 4; j += 4)
133         Объявляет — const __m128 x_j = _mm_loadu_ps(&x[j]);
134         Объявляет — const __m128 y_j = _mm_loadu_ps(&y[j]);
135         Объявляет — const __m128 z_j = _mm_mul_ps(x_j, y_j);
136         Вызывает _mm_storeu_ps(&z[j], z_j)
139       Цикл — for (; j < x_size; ++j)
140         Записывает в z[j] значение x[j] * y[j]
142       Выходит из ближайшего цикла или switch — break;
143     Ветка Aec3Optimization::kAvx2
144       Вызывает MultiplyAVX2(x, y, z)
145       Выходит из ближайшего цикла или switch — break;
147   Ветка препроцессора — #if defined(WEBRTC_HAS_NEON)
148     Ветка Aec3Optimization::kNeon
149       Объявляет — const int x_size = static_cast<int>(x.size());
150       Объявляет — const int vector_limit = x_size >> 2;
152       Объявляет — int j = 0;
153       Цикл — for (; j < vector_limit * 4; j += 4)
154         Объявляет — const float32x4_t x_j = vld1q_f32(&x[j]);
155         Объявляет — const float32x4_t y_j = vld1q_f32(&y[j]);
156         Объявляет — const float32x4_t z_j = vmulq_f32(x_j, y_j);
157         Вызывает vst1q_f32(&z[j], z_j)
160       Цикл — for (; j < x_size; ++j)
161         Записывает в z[j] значение x[j] * y[j]
163       Выходит из ближайшего цикла или switch — break;
165   Ветка default
166     Вызывает std::transform(x.begin(), x.end(), y.begin(), z.begin(), std::multiplies<float>())
```

<a id="sym-2009658"></a>

## webrtc::aec3::VectorMath::AccumulateAVX2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/vector_math.h, строка 172 · prototype

```
void webrtc::aec3::VectorMath::AccumulateAVX2(rtc::ArrayView<const float> x,rtc::ArrayView<float> z)
```

Комментарий исходника

```
Elementwise vector accumulation z += x.
```

<a id="sym-2009659"></a>

## webrtc::aec3::VectorMath::Accumulate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec3/vector_math.h, строка 173 · function

```
void webrtc::aec3::VectorMath::Accumulate(rtc::ArrayView<const float> x,rtc::ArrayView<float> z)
```

AST · строки 173–219

```
174 Вызывает RTC_DCHECK_EQ(z.size(), x.size())
175 Выбор ветви — switch (optimization_)
176   Ветка препроцессора — #if defined(WEBRTC_ARCH_X86_FAMILY)
177     Ветка Aec3Optimization::kSse2
178       Объявляет — const int x_size = static_cast<int>(x.size());
179       Объявляет — const int vector_limit = x_size >> 2;
181       Объявляет — int j = 0;
182       Цикл — for (; j < vector_limit * 4; j += 4)
183         Объявляет — const __m128 x_j = _mm_loadu_ps(&x[j]);
184         Объявляет — __m128 z_j = _mm_loadu_ps(&z[j]);
185         Записывает в z_j значение _mm_add_ps(x_j, z_j)
186         Вызывает _mm_storeu_ps(&z[j], z_j)
189       Цикл — for (; j < x_size; ++j)
190         Обновляет z[j] операцией += с x[j]
192       Выходит из ближайшего цикла или switch — break;
193     Ветка Aec3Optimization::kAvx2
194       Вызывает AccumulateAVX2(x, z)
195       Выходит из ближайшего цикла или switch — break;
197   Ветка препроцессора — #if defined(WEBRTC_HAS_NEON)
198     Ветка Aec3Optimization::kNeon
199       Объявляет — const int x_size = static_cast<int>(x.size());
200       Объявляет — const int vector_limit = x_size >> 2;
202       Объявляет — int j = 0;
203       Цикл — for (; j < vector_limit * 4; j += 4)
204         Объявляет — const float32x4_t x_j = vld1q_f32(&x[j]);
205         Объявляет — float32x4_t z_j = vld1q_f32(&z[j]);
206         Записывает в z_j значение vaddq_f32(z_j, x_j)
207         Вызывает vst1q_f32(&z[j], z_j)
210       Цикл — for (; j < x_size; ++j)
211         Обновляет z[j] операцией += с x[j]
213       Выходит из ближайшего цикла или switch — break;
215   Ветка default
216     Вызывает std::transform(x.begin(), x.end(), z.begin(), z.begin(), std::plus<float>())
```

<a id="sym-2009660"></a>

## webrtc::AecDumpFactory::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/aec_dump_factory.h, строка 35 · prototype

```
std::unique_ptr<AecDump> webrtc::AecDumpFactory::Create(webrtc::FileWrapper file,int64_t max_log_size_bytes,rtc::TaskQueue * worker_queue)
```

Комментарий исходника

```
The `worker_queue` may not be null and must outlive the created
AecDump instance. `max_log_size_bytes == -1` means the log size
will be unlimited. `handle` may not be null. The AecDump takes
responsibility for `handle` and closes it in the destructor. A
non-null return value indicates that the file has been
sucessfully opened.
```

<a id="sym-2009661"></a>

## webrtc::AecDumpFactory::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/aec_dump_factory.h, строка 38 · prototype

```
std::unique_ptr<AecDump> webrtc::AecDumpFactory::Create(absl::string_view file_name,int64_t max_log_size_bytes,rtc::TaskQueue * worker_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009662"></a>

## webrtc::AecDumpFactory::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/aec_dump_factory.h, строка 41 · prototype

```
std::unique_ptr<AecDump> webrtc::AecDumpFactory::Create(FILE * handle,int64_t max_log_size_bytes,rtc::TaskQueue * worker_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009663"></a>

## webrtc::AecDumpImpl::AecDumpImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/aec_dump_impl.h, строка 43 · prototype

```
webrtc::AecDumpImpl::AecDumpImpl(FileWrapper debug_file,int64_t max_log_size_bytes,rtc::TaskQueue * worker_queue)
```

Комментарий исходника

```
`max_log_size_bytes` - maximum number of bytes to write to the debug file,
`max_log_size_bytes == -1` means the log size will be unlimited.
```

<a id="sym-2009664"></a>

## webrtc::AecDumpImpl::AecDumpImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/aec_dump_impl.h, строка 46 · prototype

```
webrtc::AecDumpImpl::AecDumpImpl(const AecDumpImpl &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009665"></a>

## webrtc::AecDumpImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/aec_dump_impl.h, строка 47 · prototype

```
AecDumpImpl & webrtc::AecDumpImpl::operator =(const AecDumpImpl &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009666"></a>

## webrtc::AecDumpImpl::WriteInitMessage

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/aec_dump_impl.h, строка 50 · prototype

```
void webrtc::AecDumpImpl::WriteInitMessage(const ProcessingConfig & api_format,int64_t time_now_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009667"></a>

## webrtc::AecDumpImpl::AddCaptureStreamInput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/aec_dump_impl.h, строка 52 · prototype

```
void webrtc::AecDumpImpl::AddCaptureStreamInput(const AudioFrameView<const float> & src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009668"></a>

## webrtc::AecDumpImpl::AddCaptureStreamOutput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/aec_dump_impl.h, строка 53 · prototype

```
void webrtc::AecDumpImpl::AddCaptureStreamOutput(const AudioFrameView<const float> & src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009669"></a>

## webrtc::AecDumpImpl::AddCaptureStreamInput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/aec_dump_impl.h, строка 54 · prototype

```
void webrtc::AecDumpImpl::AddCaptureStreamInput(const int16_t * const data,int num_channels,int samples_per_channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009670"></a>

## webrtc::AecDumpImpl::AddCaptureStreamOutput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/aec_dump_impl.h, строка 57 · prototype

```
void webrtc::AecDumpImpl::AddCaptureStreamOutput(const int16_t * const data,int num_channels,int samples_per_channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009671"></a>

## webrtc::AecDumpImpl::AddAudioProcessingState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/aec_dump_impl.h, строка 60 · prototype

```
void webrtc::AecDumpImpl::AddAudioProcessingState(const AudioProcessingState & state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009672"></a>

## webrtc::AecDumpImpl::WriteCaptureStreamMessage

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/aec_dump_impl.h, строка 61 · prototype

```
void webrtc::AecDumpImpl::WriteCaptureStreamMessage()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009673"></a>

## webrtc::AecDumpImpl::WriteRenderStreamMessage

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/aec_dump_impl.h, строка 63 · prototype

```
void webrtc::AecDumpImpl::WriteRenderStreamMessage(const int16_t * const data,int num_channels,int samples_per_channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009674"></a>

## webrtc::AecDumpImpl::WriteRenderStreamMessage

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/aec_dump_impl.h, строка 66 · prototype

```
void webrtc::AecDumpImpl::WriteRenderStreamMessage(const AudioFrameView<const float> & src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009675"></a>

## webrtc::AecDumpImpl::WriteConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/aec_dump_impl.h, строка 69 · prototype

```
void webrtc::AecDumpImpl::WriteConfig(const InternalAPMConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009676"></a>

## webrtc::AecDumpImpl::WriteRuntimeSetting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/aec_dump_impl.h, строка 71 · prototype

```
void webrtc::AecDumpImpl::WriteRuntimeSetting(const AudioProcessing::RuntimeSetting & runtime_setting)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009677"></a>

## webrtc::AecDumpImpl::PostWriteToFileTask

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/aec_dump_impl.h, строка 75 · prototype

```
void webrtc::AecDumpImpl::PostWriteToFileTask(std::unique_ptr<audioproc::Event> event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009678"></a>

## webrtc::CaptureStreamInfo::CaptureStreamInfo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/capture_stream_info.h, строка 33 · function

```
webrtc::CaptureStreamInfo::CaptureStreamInfo()
```

Передаёт управление CreateNewEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–33

```
33 Вызывает CreateNewEvent()
```

<a id="sym-2009679"></a>

## webrtc::CaptureStreamInfo::CaptureStreamInfo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/capture_stream_info.h, строка 34 · prototype

```
webrtc::CaptureStreamInfo::CaptureStreamInfo(const CaptureStreamInfo &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009680"></a>

## webrtc::CaptureStreamInfo::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/capture_stream_info.h, строка 35 · prototype

```
CaptureStreamInfo & webrtc::CaptureStreamInfo::operator =(const CaptureStreamInfo &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009681"></a>

## webrtc::CaptureStreamInfo::~CaptureStreamInfo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/capture_stream_info.h, строка 36 · prototype

```
webrtc::CaptureStreamInfo::~CaptureStreamInfo()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2009682"></a>

## webrtc::CaptureStreamInfo::AddInput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/capture_stream_info.h, строка 38 · prototype

```
void webrtc::CaptureStreamInfo::AddInput(const AudioFrameView<const float> & src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009683"></a>

## webrtc::CaptureStreamInfo::AddOutput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/capture_stream_info.h, строка 39 · prototype

```
void webrtc::CaptureStreamInfo::AddOutput(const AudioFrameView<const float> & src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009684"></a>

## webrtc::CaptureStreamInfo::AddInput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/capture_stream_info.h, строка 41 · prototype

```
void webrtc::CaptureStreamInfo::AddInput(const int16_t * const data,int num_channels,int samples_per_channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009685"></a>

## webrtc::CaptureStreamInfo::AddOutput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/capture_stream_info.h, строка 44 · prototype

```
void webrtc::CaptureStreamInfo::AddOutput(const int16_t * const data,int num_channels,int samples_per_channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009686"></a>

## webrtc::CaptureStreamInfo::AddAudioProcessingState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/capture_stream_info.h, строка 48 · prototype

```
void webrtc::CaptureStreamInfo::AddAudioProcessingState(const AecDump::AudioProcessingState & state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009687"></a>

## webrtc::CaptureStreamInfo::FetchEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/capture_stream_info.h, строка 50 · function

```
std::unique_ptr<audioproc::Event> webrtc::CaptureStreamInfo::FetchEvent()
```

AST · строки 50–54

```
51 Объявляет — std::unique_ptr<audioproc::Event> result = std::move(event_);
52 Вызывает CreateNewEvent()
53 Возвращает result
```

<a id="sym-2009688"></a>

## webrtc::CaptureStreamInfo::CreateNewEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/capture_stream_info.h, строка 57 · function

```
void webrtc::CaptureStreamInfo::CreateNewEvent()
```

AST · строки 57–60

```
58 Записывает в event_ значение std::make_unique<audioproc::Event>()
59 Вызывает event_->set_type(audioproc::Event::STREAM)
```

<a id="sym-2009689"></a>

## webrtc::test::MockAecDump::MockAecDump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/mock_aec_dump.h, строка 25 · prototype

```
webrtc::test::MockAecDump::MockAecDump()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009690"></a>

## webrtc::test::MockAecDump::~MockAecDump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aec_dump/mock_aec_dump.h, строка 26 · prototype

```
webrtc::test::MockAecDump::~MockAecDump()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009691"></a>

## webrtc::WebRtcAecm_CreateCore

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/aecm_core.h, строка 147 · prototype

```
AecmCore * webrtc::WebRtcAecm_CreateCore()
```

Комментарий исходника

```

WebRtcAecm_CreateCore()

Allocates the memory needed by the AECM. The memory needs to be
initialized separately using the WebRtcAecm_InitCore() function.
Returns a pointer to the instance and a nullptr at failure.
```

<a id="sym-2009692"></a>

## webrtc::WebRtcAecm_InitCore

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/aecm_core.h, строка 164 · prototype

```
int webrtc::WebRtcAecm_InitCore(AecmCore * const aecm,int samplingFreq)
```

Комментарий исходника

```

WebRtcAecm_InitCore(...)

This function initializes the AECM instant created with
WebRtcAecm_CreateCore()
Input:
- aecm          : Pointer to the AECM instance
- samplingFreq  : Sampling Frequency

Output:
- aecm          : Initialized instance

Return value         :  0 - Ok
-1 - Error
```

<a id="sym-2009693"></a>

## webrtc::WebRtcAecm_FreeCore

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/aecm_core.h, строка 173 · prototype

```
void webrtc::WebRtcAecm_FreeCore(AecmCore * aecm)
```

Комментарий исходника

```

WebRtcAecm_FreeCore(...)

This function releases the memory allocated by WebRtcAecm_CreateCore()
Input:
- aecm          : Pointer to the AECM instance
```

<a id="sym-2009694"></a>

## webrtc::WebRtcAecm_Control

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/aecm_core.h, строка 175 · prototype

```
int webrtc::WebRtcAecm_Control(AecmCore * aecm,int delay,int nlpFlag)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009695"></a>

## webrtc::WebRtcAecm_InitEchoPathCore

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/aecm_core.h, строка 189 · prototype

```
void webrtc::WebRtcAecm_InitEchoPathCore(AecmCore * aecm,const int16_t * echo_path)
```

Комментарий исходника

```

WebRtcAecm_InitEchoPathCore(...)

This function resets the echo channel adaptation with the specified channel.
Input:
- aecm          : Pointer to the AECM instance
- echo_path     : Pointer to the data that should initialize the echo
path

Output:
- aecm          : Initialized instance
```

<a id="sym-2009696"></a>

## webrtc::WebRtcAecm_ProcessFrame

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/aecm_core.h, строка 209 · prototype

```
int webrtc::WebRtcAecm_ProcessFrame(AecmCore * aecm,const int16_t * farend,const int16_t * nearendNoisy,const int16_t * nearendClean,int16_t * out)
```

Комментарий исходника

```

WebRtcAecm_ProcessFrame(...)

This function processes frames and sends blocks to
WebRtcAecm_ProcessBlock(...)

Inputs:
- aecm          : Pointer to the AECM instance
- farend        : In buffer containing one frame of echo signal
- nearendNoisy  : In buffer containing one frame of nearend+echo signal
without NS
- nearendClean  : In buffer containing one frame of nearend+echo signal
with NS

Output:
- out           : Out buffer, one frame of nearend signal          :
```

<a id="sym-2009697"></a>

## webrtc::WebRtcAecm_ProcessBlock

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/aecm_core.h, строка 233 · prototype

```
int webrtc::WebRtcAecm_ProcessBlock(AecmCore * aecm,const int16_t * farend,const int16_t * nearendNoisy,const int16_t * noisyClean,int16_t * out)
```

Комментарий исходника

```

WebRtcAecm_ProcessBlock(...)

This function is called for every block within one frame
This function is called by WebRtcAecm_ProcessFrame(...)

Inputs:
- aecm          : Pointer to the AECM instance
- farend        : In buffer containing one block of echo signal
- nearendNoisy  : In buffer containing one frame of nearend+echo signal
without NS
- nearendClean  : In buffer containing one frame of nearend+echo signal
with NS

Output:
- out           : Out buffer, one block of nearend signal          :
```

<a id="sym-2009698"></a>

## webrtc::WebRtcAecm_BufferFarFrame

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/aecm_core.h, строка 249 · prototype

```
void webrtc::WebRtcAecm_BufferFarFrame(AecmCore * const aecm,const int16_t * const farend,int farLen)
```

Комментарий исходника

```

WebRtcAecm_BufferFarFrame()

Inserts a frame of data into farend buffer.

Inputs:
- aecm          : Pointer to the AECM instance
- farend        : In buffer containing one frame of farend signal
- farLen        : Length of frame
```

<a id="sym-2009699"></a>

## webrtc::WebRtcAecm_FetchFarFrame

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/aecm_core.h, строка 264 · prototype

```
void webrtc::WebRtcAecm_FetchFarFrame(AecmCore * const aecm,int16_t * const farend,int farLen,int knownDelay)
```

Комментарий исходника

```

WebRtcAecm_FetchFarFrame()

Read the farend buffer to account for known delay

Inputs:
- aecm          : Pointer to the AECM instance
- farend        : In buffer containing one frame of farend signal
- farLen        : Length of frame
- knownDelay    : known delay
```

<a id="sym-2009700"></a>

## webrtc::WebRtcAecm_UpdateFarHistory

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/aecm_core.h, строка 282 · prototype

```
void webrtc::WebRtcAecm_UpdateFarHistory(AecmCore * self,uint16_t * far_spectrum,int far_q)
```

Комментарий исходника

```

WebRtcAecm_UpdateFarHistory()

Moves the pointer to the next entry and inserts `far_spectrum` and
corresponding Q-domain in its buffer.

Inputs:
- self          : Pointer to the delay estimation instance
- far_spectrum  : Pointer to the far end spectrum
- far_q         : Q-domain of far end spectrum
```

<a id="sym-2009701"></a>

## webrtc::WebRtcAecm_AlignedFarend

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/aecm_core.h, строка 306 · prototype

```
const uint16_t * webrtc::WebRtcAecm_AlignedFarend(AecmCore * self,int * far_q,int delay)
```

Комментарий исходника

```

WebRtcAecm_AlignedFarend()

Returns a pointer to the far end spectrum aligned to current near end
spectrum. The function WebRtc_DelayEstimatorProcessFix(...) should have been
called before AlignedFarend(...). Otherwise, you get the pointer to the
previous frame. The memory is only valid until the next call of
WebRtc_DelayEstimatorProcessFix(...).

Inputs:
- self              : Pointer to the AECM instance.
- delay             : Current delay estimate.

Output:
- far_q             : The Q-domain of the aligned far end spectrum

Return value:
- far_spectrum      : Pointer to the aligned far end spectrum
NULL - Error
```

<a id="sym-2009702"></a>

## webrtc::WebRtcAecm_CalcSuppressionGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/aecm_core.h, строка 321 · prototype

```
int16_t webrtc::WebRtcAecm_CalcSuppressionGain(AecmCore * const aecm)
```

Комментарий исходника

```

WebRtcAecm_CalcSuppressionGain()

This function calculates the suppression gain that is used in the
Wiener filter.

Inputs:
- aecm              : Pointer to the AECM instance.

Return value:
- supGain           : Suppression gain with which to scale the noise
level (Q14).
```

<a id="sym-2009703"></a>

## webrtc::WebRtcAecm_CalcEnergies

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/aecm_core.h, строка 340 · prototype

```
void webrtc::WebRtcAecm_CalcEnergies(AecmCore * aecm,const uint16_t * far_spectrum,int16_t far_q,uint32_t nearEner,int32_t * echoEst)
```

Комментарий исходника

```

WebRtcAecm_CalcEnergies()

This function calculates the log of energies for nearend, farend and
estimated echoes. There is also an update of energy decision levels,
i.e. internal VAD.

Inputs:
- aecm              : Pointer to the AECM instance.
- far_spectrum      : Pointer to farend spectrum.
- far_q             : Q-domain of farend spectrum.
- nearEner          : Near end energy for current block in
Q(aecm->dfaQDomain).

Output:
- echoEst            : Estimated echo in Q(xfa_q+RESOLUTION_CHANNEL16).
```

<a id="sym-2009704"></a>

## webrtc::WebRtcAecm_CalcStepSize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/aecm_core.h, строка 357 · prototype

```
int16_t webrtc::WebRtcAecm_CalcStepSize(AecmCore * const aecm)
```

Комментарий исходника

```

WebRtcAecm_CalcStepSize()

This function calculates the step size used in channel estimation

Inputs:
- aecm              : Pointer to the AECM instance.

Return value:
- mu                : Stepsize in log2(), i.e. number of shifts.
```

<a id="sym-2009705"></a>

## webrtc::WebRtcAecm_UpdateChannel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/aecm_core.h, строка 375 · prototype

```
void webrtc::WebRtcAecm_UpdateChannel(AecmCore * aecm,const uint16_t * far_spectrum,int16_t far_q,const uint16_t * const dfa,int16_t mu,int32_t * echoEst)
```

Комментарий исходника

```

WebRtcAecm_UpdateChannel(...)

This function performs channel estimation.
NLMS and decision on channel storage.

Inputs:
- aecm              : Pointer to the AECM instance.
- far_spectrum      : Absolute value of the farend signal in Q(far_q)
- far_q             : Q-domain of the farend signal
- dfa               : Absolute value of the nearend signal
(Q[aecm->dfaQDomain])
- mu                : NLMS step size.
Input/Output:
- echoEst           : Estimated echo in Q(far_q+RESOLUTION_CHANNEL16).
```

<a id="sym-2009706"></a>

## webrtc::WebRtcAecm_CalcLinearEnergiesNeon

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/aecm_core.h, строка 409 · prototype

```
void webrtc::WebRtcAecm_CalcLinearEnergiesNeon(AecmCore * aecm,const uint16_t * far_spectrum,int32_t * echo_est,uint32_t * far_energy,uint32_t * echo_energy_adapt,uint32_t * echo_energy_stored)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009707"></a>

## webrtc::WebRtcAecm_StoreAdaptiveChannelNeon

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/aecm_core.h, строка 416 · prototype

```
void webrtc::WebRtcAecm_StoreAdaptiveChannelNeon(AecmCore * aecm,const uint16_t * far_spectrum,int32_t * echo_est)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009708"></a>

## webrtc::WebRtcAecm_ResetAdaptiveChannelNeon

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/aecm_core.h, строка 420 · prototype

```
void webrtc::WebRtcAecm_ResetAdaptiveChannelNeon(AecmCore * aecm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009709"></a>

## webrtc::WebRtcAecm_CalcLinearEnergies_mips

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/aecm_core.h, строка 424 · prototype

```
void webrtc::WebRtcAecm_CalcLinearEnergies_mips(AecmCore * aecm,const uint16_t * far_spectrum,int32_t * echo_est,uint32_t * far_energy,uint32_t * echo_energy_adapt,uint32_t * echo_energy_stored)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009710"></a>

## webrtc::WebRtcAecm_StoreAdaptiveChannel_mips

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/aecm_core.h, строка 431 · prototype

```
void webrtc::WebRtcAecm_StoreAdaptiveChannel_mips(AecmCore * aecm,const uint16_t * far_spectrum,int32_t * echo_est)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009711"></a>

## webrtc::WebRtcAecm_ResetAdaptiveChannel_mips

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/aecm_core.h, строка 435 · prototype

```
void webrtc::WebRtcAecm_ResetAdaptiveChannel_mips(AecmCore * aecm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009712"></a>

## webrtc::WebRtcAecm_Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/echo_control_mobile.h, строка 45 · prototype

```
void * webrtc::WebRtcAecm_Create()
```

Комментарий исходника

```
Allocates the memory needed by the AECM. The memory needs to be
initialized separately using the WebRtcAecm_Init() function.
Returns a pointer to the instance and a nullptr at failure.
```

<a id="sym-2009713"></a>

## webrtc::WebRtcAecm_Free

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/echo_control_mobile.h, строка 54 · prototype

```
void webrtc::WebRtcAecm_Free(void * aecmInst)
```

Комментарий исходника

```
This function releases the memory allocated by WebRtcAecm_Create()

Inputs                       Description
-------------------------------------------------------------------
void*    aecmInst            Pointer to the AECM instance
```

<a id="sym-2009714"></a>

## webrtc::WebRtcAecm_Init

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/echo_control_mobile.h, строка 69 · prototype

```
int32_t webrtc::WebRtcAecm_Init(void * aecmInst,int32_t sampFreq)
```

Комментарий исходника

```
Initializes an AECM instance.

Inputs                       Description
-------------------------------------------------------------------
void*          aecmInst      Pointer to the AECM instance
int32_t        sampFreq      Sampling frequency of data

Outputs                      Description
-------------------------------------------------------------------
int32_t        return        0: OK
                             1200-12004,12100: error/warning
```

<a id="sym-2009715"></a>

## webrtc::WebRtcAecm_BufferFarend

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/echo_control_mobile.h, строка 86 · prototype

```
int32_t webrtc::WebRtcAecm_BufferFarend(void * aecmInst,const int16_t * farend,size_t nrOfSamples)
```

Комментарий исходника

```
Inserts an 80 or 160 sample block of data into the farend buffer.

Inputs                       Description
-------------------------------------------------------------------
void*          aecmInst      Pointer to the AECM instance
int16_t*       farend        In buffer containing one frame of
                             farend signal
int16_t        nrOfSamples   Number of samples in farend buffer

Outputs                      Description
-------------------------------------------------------------------
int32_t        return        0: OK
                             1200-12004,12100: error/warning
```

<a id="sym-2009716"></a>

## webrtc::WebRtcAecm_GetBufferFarendError

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/echo_control_mobile.h, строка 105 · prototype

```
int32_t webrtc::WebRtcAecm_GetBufferFarendError(void * aecmInst,const int16_t * farend,size_t nrOfSamples)
```

Комментарий исходника

```
Reports any errors that would arise when buffering a farend buffer.

Inputs                       Description
-------------------------------------------------------------------
void*          aecmInst      Pointer to the AECM instance
int16_t*       farend        In buffer containing one frame of
                             farend signal
int16_t        nrOfSamples   Number of samples in farend buffer

Outputs                      Description
-------------------------------------------------------------------
int32_t        return        0: OK
                             1200-12004,12100: error/warning
```

<a id="sym-2009717"></a>

## webrtc::WebRtcAecm_Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/echo_control_mobile.h, строка 134 · prototype

```
int32_t webrtc::WebRtcAecm_Process(void * aecmInst,const int16_t * nearendNoisy,const int16_t * nearendClean,int16_t * out,size_t nrOfSamples,int16_t msInSndCardBuf)
```

Комментарий исходника

```
Runs the AECM on an 80 or 160 sample blocks of data.

Inputs                        Description
-------------------------------------------------------------------
void*          aecmInst       Pointer to the AECM instance
int16_t*       nearendNoisy   In buffer containing one frame of
                              reference nearend+echo signal. If
                              noise reduction is active, provide
                              the noisy signal here.
int16_t*       nearendClean   In buffer containing one frame of
                              nearend+echo signal. If noise
                              reduction is active, provide the
                              clean signal here. Otherwise pass a
                              NULL pointer.
int16_t        nrOfSamples    Number of samples in nearend buffer
int16_t        msInSndCardBuf Delay estimate for sound card and
                              system buffers

Outputs                       Description
-------------------------------------------------------------------
int16_t*       out            Out buffer, one frame of processed nearend
int32_t        return         0: OK
                              1200-12004,12100: error/warning
```

<a id="sym-2009718"></a>

## webrtc::WebRtcAecm_set_config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/echo_control_mobile.h, строка 155 · prototype

```
int32_t webrtc::WebRtcAecm_set_config(void * aecmInst,AecmConfig config)
```

Комментарий исходника

```
This function enables the user to set certain parameters on-the-fly

Inputs                       Description
-------------------------------------------------------------------
void*          aecmInst      Pointer to the AECM instance
AecmConfig     config        Config instance that contains all
                             properties to be set

Outputs                      Description
-------------------------------------------------------------------
int32_t        return        0: OK
                             1200-12004,12100: error/warning
```

<a id="sym-2009719"></a>

## webrtc::WebRtcAecm_InitEchoPath

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/echo_control_mobile.h, строка 171 · prototype

```
int32_t webrtc::WebRtcAecm_InitEchoPath(void * aecmInst,const void * echo_path,size_t size_bytes)
```

Комментарий исходника

```
This function enables the user to set the echo path on-the-fly.

Inputs                       Description
-------------------------------------------------------------------
void*        aecmInst        Pointer to the AECM instance
void*        echo_path       Pointer to the echo path to be set
size_t       size_bytes      Size in bytes of the echo path

Outputs                      Description
-------------------------------------------------------------------
int32_t      return          0: OK
                             1200-12004,12100: error/warning
```

<a id="sym-2009720"></a>

## webrtc::WebRtcAecm_GetEchoPath

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/echo_control_mobile.h, строка 190 · prototype

```
int32_t webrtc::WebRtcAecm_GetEchoPath(void * aecmInst,void * echo_path,size_t size_bytes)
```

Комментарий исходника

```
This function enables the user to get the currently used echo path
on-the-fly

Inputs                       Description
-------------------------------------------------------------------
void*        aecmInst        Pointer to the AECM instance
void*        echo_path       Pointer to echo path
size_t       size_bytes      Size in bytes of the echo path

Outputs                      Description
-------------------------------------------------------------------
int32_t      return          0: OK
                             1200-12004,12100: error/warning
```

<a id="sym-2009721"></a>

## webrtc::WebRtcAecm_echo_path_size_bytes

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/aecm/echo_control_mobile.h, строка 201 · prototype

```
size_t webrtc::WebRtcAecm_echo_path_size_bytes()
```

Комментарий исходника

```
This function enables the user to get the echo path size in bytes

Outputs                      Description
-------------------------------------------------------------------
size_t       return          Size in bytes
```

<a id="sym-2009722"></a>

## webrtc::Agc::Agc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc.h, строка 25 · prototype

```
webrtc::Agc::Agc()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009723"></a>

## webrtc::Agc::~Agc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc.h, строка 26 · prototype

```
webrtc::Agc::~Agc()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009724"></a>

## webrtc::Agc::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc.h, строка 30 · prototype

```
void webrtc::Agc::Process(rtc::ArrayView<const int16_t> audio)
```

Комментарий исходника

```
`audio` must be mono; in a multi-channel stream, provide the first (usually
left) channel.
```

<a id="sym-2009725"></a>

## webrtc::Agc::GetRmsErrorDb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc.h, строка 35 · prototype

```
bool webrtc::Agc::GetRmsErrorDb(int * error)
```

Комментарий исходника

```
Retrieves the difference between the target RMS level and the current
signal RMS level in dB. Returns true if an update is available and false
otherwise, in which case `error` should be ignored and no action taken.
```

<a id="sym-2009726"></a>

## webrtc::Agc::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc.h, строка 36 · prototype

```
void webrtc::Agc::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009727"></a>

## webrtc::Agc::set_target_level_dbfs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc.h, строка 38 · prototype

```
int webrtc::Agc::set_target_level_dbfs(int level)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009728"></a>

## webrtc::Agc::target_level_dbfs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc.h, строка 39 · prototype

```
int webrtc::Agc::target_level_dbfs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009729"></a>

## webrtc::Agc::voice_probability

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc.h, строка 40 · prototype

```
float webrtc::Agc::voice_probability() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009730"></a>

## webrtc::AgcManagerDirect::AgcManagerDirect

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 44 · prototype

```
webrtc::AgcManagerDirect::AgcManagerDirect(int num_capture_channels,const AudioProcessing::Config::GainController1::AnalogGainController & analog_config)
```

Комментарий исходника

```
Ctor. `num_capture_channels` specifies the number of channels for the audio
passed to `AnalyzePreProcess()` and `Process()`. Clamps
`analog_config.startup_min_level` in the [12, 255] range.
```

<a id="sym-2009731"></a>

## webrtc::AgcManagerDirect::~AgcManagerDirect

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 49 · prototype

```
webrtc::AgcManagerDirect::~AgcManagerDirect()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009732"></a>

## webrtc::AgcManagerDirect::AgcManagerDirect

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 50 · prototype

```
webrtc::AgcManagerDirect::AgcManagerDirect(const AgcManagerDirect &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009733"></a>

## webrtc::AgcManagerDirect::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 51 · prototype

```
AgcManagerDirect & webrtc::AgcManagerDirect::operator =(const AgcManagerDirect &)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009734"></a>

## webrtc::AgcManagerDirect::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 53 · prototype

```
void webrtc::AgcManagerDirect::Initialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009735"></a>

## webrtc::AgcManagerDirect::SetupDigitalGainControl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 58 · prototype

```
void webrtc::AgcManagerDirect::SetupDigitalGainControl(GainControl & gain_control) const
```

Комментарий исходника

```
Configures `gain_control` to work as a fixed digital controller so that the
adaptive part is only handled by this gain controller. Must be called if
`gain_control` is also used to avoid the side-effects of running two AGCs.
```

<a id="sym-2009736"></a>

## webrtc::AgcManagerDirect::set_stream_analog_level

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 61 · prototype

```
void webrtc::AgcManagerDirect::set_stream_analog_level(int level)
```

Комментарий исходника

```
Sets the applied input volume.
```

<a id="sym-2009737"></a>

## webrtc::AgcManagerDirect::AnalyzePreProcess

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 69 · prototype

```
void webrtc::AgcManagerDirect::AnalyzePreProcess(const AudioBuffer & audio_buffer)
```

Комментарий исходника

```
TODO(bugs.webrtc.org/7494): Add argument for the applied input volume and
remove `set_stream_analog_level()`.
Analyzes `audio` before `Process()` is called so that the analysis can be
performed before external digital processing operations take place (e.g.,
echo cancellation). The analysis consists of input clipping detection and
prediction (if enabled). Must be called after `set_stream_analog_level()`.
```

<a id="sym-2009738"></a>

## webrtc::AgcManagerDirect::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 77 · prototype

```
void webrtc::AgcManagerDirect::Process(const AudioBuffer & audio_buffer,absl::optional<float> speech_probability,absl::optional<float> speech_level_dbfs)
```

Комментарий исходника

```
Processes `audio_buffer`. Chooses a digital compression gain and the new
input volume to recommend. Must be called after `AnalyzePreProcess()`. If
`speech_probability` (range [0.0f, 1.0f]) and `speech_level_dbfs` (range
[-90.f, 30.0f]) are given, uses them to override the estimated RMS error.
TODO(webrtc:7494): This signature is needed for testing purposes, unify
the signatures when the clean-up is done.
```

<a id="sym-2009739"></a>

## webrtc::AgcManagerDirect::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 83 · prototype

```
void webrtc::AgcManagerDirect::Process(const AudioBuffer & audio_buffer)
```

Комментарий исходника

```
Processes `audio_buffer`. Chooses a digital compression gain and the new
input volume to recommend. Must be called after `AnalyzePreProcess()`.
```

<a id="sym-2009740"></a>

## webrtc::AgcManagerDirect::recommended_analog_level

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 91 · function

```
int webrtc::AgcManagerDirect::recommended_analog_level() const
```

AST · строки 91–91

```
91 Возвращает recommended_input_volume_
```

<a id="sym-2009741"></a>

## webrtc::AgcManagerDirect::HandleCaptureOutputUsedChange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 95 · prototype

```
void webrtc::AgcManagerDirect::HandleCaptureOutputUsedChange(bool capture_output_used)
```

Комментарий исходника

```
Call when the capture stream output has been flagged to be used/not-used.
If unused, the manager  disregards all incoming audio.
```

<a id="sym-2009742"></a>

## webrtc::AgcManagerDirect::voice_probability

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 97 · prototype

```
float webrtc::AgcManagerDirect::voice_probability() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009743"></a>

## webrtc::AgcManagerDirect::num_channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 99 · function

```
int webrtc::AgcManagerDirect::num_channels() const
```

AST · строки 99–99

```
99 Возвращает num_capture_channels_
```

<a id="sym-2009744"></a>

## webrtc::AgcManagerDirect::GetDigitalComressionGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 103 · prototype

```
absl::optional<int> webrtc::AgcManagerDirect::GetDigitalComressionGain()
```

Комментарий исходника

```
If available, returns the latest digital compression gain that has been
chosen.
```

<a id="sym-2009745"></a>

## webrtc::AgcManagerDirect::clipping_predictor_enabled

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 106 · function

```
bool webrtc::AgcManagerDirect::clipping_predictor_enabled() const
```

AST · строки 106–106

```
106 Возвращает !!clipping_predictor_
```

<a id="sym-2009746"></a>

## webrtc::AgcManagerDirect::use_clipping_predictor_step

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 109 · function

```
bool webrtc::AgcManagerDirect::use_clipping_predictor_step() const
```

AST · строки 109–111

```
110 Возвращает use_clipping_predictor_step_
```

<a id="sym-2009747"></a>

## webrtc::AgcManagerDirect::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 116 · prototype

```
webrtc::AgcManagerDirect::FRIEND_TEST_ALL_PREFIXES(AgcManagerDirectTest,DisableDigitalDisablesDigital)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009748"></a>

## webrtc::AgcManagerDirect::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 117 · prototype

```
webrtc::AgcManagerDirect::FRIEND_TEST_ALL_PREFIXES(AgcManagerDirectTest,AgcMinMicLevelExperimentDefault)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009749"></a>

## webrtc::AgcManagerDirect::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 119 · prototype

```
webrtc::AgcManagerDirect::FRIEND_TEST_ALL_PREFIXES(AgcManagerDirectTest,AgcMinMicLevelExperimentDisabled)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009750"></a>

## webrtc::AgcManagerDirect::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 121 · prototype

```
webrtc::AgcManagerDirect::FRIEND_TEST_ALL_PREFIXES(AgcManagerDirectTest,AgcMinMicLevelExperimentOutOfRangeAbove)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009751"></a>

## webrtc::AgcManagerDirect::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 123 · prototype

```
webrtc::AgcManagerDirect::FRIEND_TEST_ALL_PREFIXES(AgcManagerDirectTest,AgcMinMicLevelExperimentOutOfRangeBelow)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009752"></a>

## webrtc::AgcManagerDirect::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 125 · prototype

```
webrtc::AgcManagerDirect::FRIEND_TEST_ALL_PREFIXES(AgcManagerDirectTest,AgcMinMicLevelExperimentEnabled50)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009753"></a>

## webrtc::AgcManagerDirect::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 127 · prototype

```
webrtc::AgcManagerDirect::FRIEND_TEST_ALL_PREFIXES(AgcManagerDirectTest,AgcMinMicLevelExperimentEnabledAboveStartupLevel)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009754"></a>

## webrtc::AgcManagerDirect::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 129 · prototype

```
webrtc::AgcManagerDirect::FRIEND_TEST_ALL_PREFIXES(AgcManagerDirectParametrizedTest,ClippingParametersVerified)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009755"></a>

## webrtc::AgcManagerDirect::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 131 · prototype

```
webrtc::AgcManagerDirect::FRIEND_TEST_ALL_PREFIXES(AgcManagerDirectParametrizedTest,DisableClippingPredictorDoesNotLowerVolume)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009756"></a>

## webrtc::AgcManagerDirect::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 133 · prototype

```
webrtc::AgcManagerDirect::FRIEND_TEST_ALL_PREFIXES(AgcManagerDirectParametrizedTest,UsedClippingPredictionsProduceLowerAnalogLevels)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009757"></a>

## webrtc::AgcManagerDirect::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 135 · prototype

```
webrtc::AgcManagerDirect::FRIEND_TEST_ALL_PREFIXES(AgcManagerDirectParametrizedTest,UnusedClippingPredictionsProduceEqualAnalogLevels)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009758"></a>

## webrtc::AgcManagerDirect::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 137 · prototype

```
webrtc::AgcManagerDirect::FRIEND_TEST_ALL_PREFIXES(AgcManagerDirectParametrizedTest,EmptyRmsErrorOverrideHasNoEffect)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009759"></a>

## webrtc::AgcManagerDirect::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 139 · prototype

```
webrtc::AgcManagerDirect::FRIEND_TEST_ALL_PREFIXES(AgcManagerDirectParametrizedTest,NonEmptyRmsErrorOverrideHasEffect)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009760"></a>

## webrtc::AgcManagerDirect::AgcManagerDirect

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 144 · prototype

```
webrtc::AgcManagerDirect::AgcManagerDirect(const AudioProcessing::Config::GainController1::AnalogGainController & analog_config,Agc * agc)
```

Комментарий исходника

```
Ctor that creates a single channel AGC and by injecting `agc`.
`agc` will be owned by this class; hence, do not delete it.
```

<a id="sym-2009761"></a>

## webrtc::AgcManagerDirect::AggregateChannelLevels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 149 · prototype

```
void webrtc::AgcManagerDirect::AggregateChannelLevels()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009762"></a>

## webrtc::MonoAgc::MonoAgc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 191 · prototype

```
webrtc::MonoAgc::MonoAgc(ApmDataDumper * data_dumper,int clipped_level_min,bool disable_digital_adaptive,int min_mic_level)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009763"></a>

## webrtc::MonoAgc::~MonoAgc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 195 · prototype

```
webrtc::MonoAgc::~MonoAgc()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009764"></a>

## webrtc::MonoAgc::MonoAgc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 196 · prototype

```
webrtc::MonoAgc::MonoAgc(const MonoAgc &)
```

Явное объявление · строки 196–196

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009765"></a>

## webrtc::MonoAgc::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 197 · prototype

```
MonoAgc & webrtc::MonoAgc::operator =(const MonoAgc &)
```

Явное объявление · строки 197–197

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009766"></a>

## webrtc::MonoAgc::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 199 · prototype

```
void webrtc::MonoAgc::Initialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009767"></a>

## webrtc::MonoAgc::HandleCaptureOutputUsedChange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 200 · prototype

```
void webrtc::MonoAgc::HandleCaptureOutputUsedChange(bool capture_output_used)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009768"></a>

## webrtc::MonoAgc::set_stream_analog_level

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 203 · function

```
void webrtc::MonoAgc::set_stream_analog_level(int level)
```

Выполняет присваивание recommended_input_volume_ из level. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 203–203

```
203 Записывает в recommended_input_volume_ значение level
```

<a id="sym-2009769"></a>

## webrtc::MonoAgc::HandleClipping

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 208 · prototype

```
void webrtc::MonoAgc::HandleClipping(int clipped_level_step)
```

Комментарий исходника

```
Lowers the recommended input volume in response to clipping based on the
suggested reduction `clipped_level_step`. Must be called after
`set_stream_analog_level()`.
```

<a id="sym-2009770"></a>

## webrtc::MonoAgc::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 215 · prototype

```
void webrtc::MonoAgc::Process(rtc::ArrayView<const int16_t> audio,absl::optional<int> rms_error_override)
```

Комментарий исходника

```
Analyzes `audio`, requests the RMS error from AGC, updates the recommended
input volume based on the estimated speech level and, if enabled, updates
the (digital) compression gain to be applied by `agc_`. Must be called
after `HandleClipping()`. If `rms_error_override` has a value, RMS error
from AGC is overridden by it.
```

<a id="sym-2009771"></a>

## webrtc::MonoAgc::recommended_analog_level

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 219 · function

```
int webrtc::MonoAgc::recommended_analog_level() const
```

AST · строки 219–219

```
219 Возвращает recommended_input_volume_
```

<a id="sym-2009772"></a>

## webrtc::MonoAgc::voice_probability

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 221 · function

```
float webrtc::MonoAgc::voice_probability() const
```

Возвращает результат agc_->voice_probability без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–221

```
221 Возвращает agc_->voice_probability()
```

<a id="sym-2009773"></a>

## webrtc::MonoAgc::ActivateLogging

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 222 · function

```
void webrtc::MonoAgc::ActivateLogging()
```

Выполняет присваивание log_to_histograms_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 222–222

```
222 Записывает в log_to_histograms_ значение true
```

<a id="sym-2009774"></a>

## webrtc::MonoAgc::new_compression

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 223 · function

```
absl::optional<int> webrtc::MonoAgc::new_compression() const
```

AST · строки 223–225

```
224 Возвращает new_compression_to_set_
```

<a id="sym-2009775"></a>

## webrtc::MonoAgc::set_agc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 228 · function

```
void webrtc::MonoAgc::set_agc(Agc * agc)
```

Передаёт управление agc_.reset с аргументами agc. Сам вызов записан как отдельная инструкция.

AST · строки 228–228

```
228 Вызывает agc_.reset(agc)
```

<a id="sym-2009776"></a>

## webrtc::MonoAgc::min_mic_level

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 229 · function

```
int webrtc::MonoAgc::min_mic_level() const
```

AST · строки 229–229

```
229 Возвращает min_mic_level_
```

<a id="sym-2009777"></a>

## webrtc::MonoAgc::SetLevel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 234 · prototype

```
void webrtc::MonoAgc::SetLevel(int new_level)
```

Комментарий исходника

```
Sets a new input volume, after first checking that it hasn't been updated
by the user, in which case no action is taken.
```

<a id="sym-2009778"></a>

## webrtc::MonoAgc::SetMaxLevel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 239 · prototype

```
void webrtc::MonoAgc::SetMaxLevel(int level)
```

Комментарий исходника

```
Set the maximum input volume the AGC is allowed to apply. Also updates the
maximum compression gain to compensate. The volume must be at least
`kClippedLevelMin`.
```

<a id="sym-2009779"></a>

## webrtc::MonoAgc::CheckVolumeAndReset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 241 · prototype

```
int webrtc::MonoAgc::CheckVolumeAndReset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009780"></a>

## webrtc::MonoAgc::UpdateGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 242 · prototype

```
void webrtc::MonoAgc::UpdateGain(int rms_error_db)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009781"></a>

## webrtc::MonoAgc::UpdateCompressor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/agc_manager_direct.h, строка 243 · prototype

```
void webrtc::MonoAgc::UpdateCompressor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009782"></a>

## webrtc::GainControl::set_stream_analog_level

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/gain_control.h, строка 26 · prototype

```
int webrtc::GainControl::set_stream_analog_level(int level)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009783"></a>

## webrtc::GainControl::stream_analog_level

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/gain_control.h, строка 31 · prototype

```
int webrtc::GainControl::stream_analog_level() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009784"></a>

## webrtc::GainControl::set_mode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/gain_control.h, строка 61 · prototype

```
int webrtc::GainControl::set_mode(Mode mode)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009785"></a>

## webrtc::GainControl::mode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/gain_control.h, строка 62 · prototype

```
Mode webrtc::GainControl::mode() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009786"></a>

## webrtc::GainControl::set_target_level_dbfs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/gain_control.h, строка 71 · prototype

```
int webrtc::GainControl::set_target_level_dbfs(int level)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009787"></a>

## webrtc::GainControl::target_level_dbfs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/gain_control.h, строка 72 · prototype

```
int webrtc::GainControl::target_level_dbfs() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009788"></a>

## webrtc::GainControl::set_compression_gain_db

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/gain_control.h, строка 77 · prototype

```
int webrtc::GainControl::set_compression_gain_db(int gain)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009789"></a>

## webrtc::GainControl::compression_gain_db

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/gain_control.h, строка 78 · prototype

```
int webrtc::GainControl::compression_gain_db() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009790"></a>

## webrtc::GainControl::enable_limiter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/gain_control.h, строка 83 · prototype

```
int webrtc::GainControl::enable_limiter(bool enable)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009791"></a>

## webrtc::GainControl::is_limiter_enabled

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/gain_control.h, строка 84 · prototype

```
bool webrtc::GainControl::is_limiter_enabled() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009792"></a>

## webrtc::GainControl::set_analog_level_limits

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/gain_control.h, строка 88 · prototype

```
int webrtc::GainControl::set_analog_level_limits(int minimum,int maximum)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009793"></a>

## webrtc::GainControl::analog_level_minimum

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/gain_control.h, строка 89 · prototype

```
int webrtc::GainControl::analog_level_minimum() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009794"></a>

## webrtc::GainControl::analog_level_maximum

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/gain_control.h, строка 90 · prototype

```
int webrtc::GainControl::analog_level_maximum() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009795"></a>

## webrtc::GainControl::stream_is_saturated

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/gain_control.h, строка 98 · prototype

```
bool webrtc::GainControl::stream_is_saturated() const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009796"></a>

## webrtc::GainControl::~GainControl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/gain_control.h, строка 101 · function

```
webrtc::GainControl::~GainControl()
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-2009797"></a>

## webrtc::WebRtcAgc_InitDigital

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/legacy/digital_agc.h, строка 42 · prototype

```
int32_t webrtc::WebRtcAgc_InitDigital(DigitalAgc * digitalAgcInst,int16_t agcMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009798"></a>

## webrtc::WebRtcAgc_ComputeDigitalGains

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/legacy/digital_agc.h, строка 44 · prototype

```
int32_t webrtc::WebRtcAgc_ComputeDigitalGains(DigitalAgc * digitalAgcInst,const int16_t * const * inNear,size_t num_bands,uint32_t FS,int16_t lowLevelSignal,int32_t gains[11])
```

Реализация для этой записи пока не установлена.

<a id="sym-2009799"></a>

## webrtc::WebRtcAgc_ApplyDigitalGains

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/legacy/digital_agc.h, строка 51 · prototype

```
int32_t webrtc::WebRtcAgc_ApplyDigitalGains(const int32_t gains[11],size_t num_bands,uint32_t FS,const int16_t * const * in_near,int16_t * const * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009800"></a>

## webrtc::WebRtcAgc_AddFarendToDigital

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/legacy/digital_agc.h, строка 57 · prototype

```
int32_t webrtc::WebRtcAgc_AddFarendToDigital(DigitalAgc * digitalAgcInst,const int16_t * inFar,size_t nrSamples)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009801"></a>

## webrtc::WebRtcAgc_InitVad

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/legacy/digital_agc.h, строка 61 · prototype

```
void webrtc::WebRtcAgc_InitVad(AgcVad * vadInst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009802"></a>

## webrtc::WebRtcAgc_ProcessVad

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/legacy/digital_agc.h, строка 63 · prototype

```
int16_t webrtc::WebRtcAgc_ProcessVad(AgcVad * vadInst,const int16_t * in,size_t nrSamples)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009803"></a>

## webrtc::WebRtcAgc_CalculateGainTable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/legacy/digital_agc.h, строка 67 · prototype

```
int32_t webrtc::WebRtcAgc_CalculateGainTable(int32_t * gainTable,int16_t compressionGaindB,int16_t targetLevelDbfs,uint8_t limiterEnable,int16_t analogTarget)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009804"></a>

## webrtc::WebRtcAgc_GetAddFarendError

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/legacy/gain_control.h, строка 46 · prototype

```
int webrtc::WebRtcAgc_GetAddFarendError(void * state,size_t samples)
```

Комментарий исходника

```
This function analyses the number of samples passed to
farend and produces any error code that could arise.

Input:
     - agcInst           : AGC instance.
     - samples           : Number of samples in input vector.

Return value:
                         :  0 - Normal operation.
                         : -1 - Error.
```

<a id="sym-2009805"></a>

## webrtc::WebRtcAgc_AddFarend

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/legacy/gain_control.h, строка 63 · prototype

```
int webrtc::WebRtcAgc_AddFarend(void * agcInst,const int16_t * inFar,size_t samples)
```

Комментарий исходника

```
This function processes a 10 ms frame of far-end speech to determine
if there is active speech. The length of the input speech vector must be
given in samples (80 when FS=8000, and 160 when FS=16000, FS=32000 or
FS=48000).

Input:
     - agcInst           : AGC instance.
     - inFar             : Far-end input speech vector
     - samples           : Number of samples in input vector

Return value:
                         :  0 - Normal operation.
                         : -1 - Error
```

<a id="sym-2009806"></a>

## webrtc::WebRtcAgc_AddMic

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/legacy/gain_control.h, строка 85 · prototype

```
int webrtc::WebRtcAgc_AddMic(void * agcInst,int16_t * const * inMic,size_t num_bands,size_t samples)
```

Комментарий исходника

```
This function processes a 10 ms frame of microphone speech to determine
if there is active speech. The length of the input speech vector must be
given in samples (80 when FS=8000, and 160 when FS=16000, FS=32000 or
FS=48000). For very low input levels, the input signal is increased in level
by multiplying and overwriting the samples in inMic[].

This function should be called before any further processing of the
near-end microphone signal.

Input:
     - agcInst           : AGC instance.
     - inMic             : Microphone input speech vector for each band
     - num_bands         : Number of bands in input vector
     - samples           : Number of samples in input vector

Return value:
                         :  0 - Normal operation.
                         : -1 - Error
```

<a id="sym-2009807"></a>

## webrtc::WebRtcAgc_VirtualMic

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/legacy/gain_control.h, строка 113 · prototype

```
int webrtc::WebRtcAgc_VirtualMic(void * agcInst,int16_t * const * inMic,size_t num_bands,size_t samples,int32_t micLevelIn,int32_t * micLevelOut)
```

Комментарий исходника

```
This function replaces the analog microphone with a virtual one.
It is a digital gain applied to the input signal and is used in the
agcAdaptiveDigital mode where no microphone level is adjustable. The length
of the input speech vector must be given in samples (80 when FS=8000, and 160
when FS=16000, FS=32000 or FS=48000).

Input:
     - agcInst           : AGC instance.
     - inMic             : Microphone input speech vector for each band
     - num_bands         : Number of bands in input vector
     - samples           : Number of samples in input vector
     - micLevelIn        : Input level of microphone (static)

Output:
     - inMic             : Microphone output after processing (L band)
     - inMic_H           : Microphone output after processing (H band)
     - micLevelOut       : Adjusted microphone level after processing

Return value:
                         :  0 - Normal operation.
                         : -1 - Error
```

<a id="sym-2009808"></a>

## webrtc::WebRtcAgc_Analyze

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/legacy/gain_control.h, строка 153 · prototype

```
int webrtc::WebRtcAgc_Analyze(void * agcInst,const int16_t * const * inNear,size_t num_bands,size_t samples,int32_t inMicLevel,int32_t * outMicLevel,int16_t echo,uint8_t * saturationWarning,int32_t gains[11])
```

Комментарий исходника

```
This function analyses a 10 ms frame and produces the analog and digital
gains required to normalize the signal. The gain adjustments are done only
during active periods of speech. The length of the speech vectors must be
given in samples (80 when FS=8000, and 160 when FS=16000, FS=32000 or
FS=48000). The echo parameter can be used to ensure the AGC will not adjust
upward in the presence of echo.

This function should be called after processing the near-end microphone
signal, in any case after any echo cancellation.

Input:
     - agcInst           : AGC instance
     - inNear            : Near-end input speech vector for each band
     - num_bands         : Number of bands in input/output vector
     - samples           : Number of samples in input/output vector
     - inMicLevel        : Current microphone volume level
     - echo              : Set to 0 if the signal passed to add_mic is
                           almost certainly free of echo; otherwise set
                           to 1. If you have no information regarding echo
                           set to 0.

Output:
     - outMicLevel       : Adjusted microphone volume level
     - saturationWarning : A returned value of 1 indicates a saturation event
                           has occurred and the volume cannot be further
                           reduced. Otherwise will be set to 0.
     - gains             : Vector of gains to apply for digital normalization

Return value:
                         :  0 - Normal operation.
                         : -1 - Error
```

<a id="sym-2009809"></a>

## webrtc::WebRtcAgc_Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/legacy/gain_control.h, строка 180 · prototype

```
int webrtc::WebRtcAgc_Process(const void * agcInst,const int32_t gains[11],const int16_t * const * in_near,size_t num_bands,int16_t * const * out)
```

Комментарий исходника

```
This function processes a 10 ms frame by applying precomputed digital gains.

Input:
     - agcInst           : AGC instance
     - gains             : Vector of gains to apply for digital normalization
     - in_near           : Near-end input speech vector for each band
     - num_bands         : Number of bands in input/output vector

Output:
     - out               : Gain-adjusted near-end speech vector
                         : May be the same vector as the input.

Return value:
                         :  0 - Normal operation.
                         : -1 - Error
```

<a id="sym-2009810"></a>

## webrtc::WebRtcAgc_set_config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/legacy/gain_control.h, строка 200 · prototype

```
int webrtc::WebRtcAgc_set_config(void * agcInst,WebRtcAgcConfig config)
```

Комментарий исходника

```
This function sets the config parameters (targetLevelDbfs,
compressionGaindB and limiterEnable).

Input:
     - agcInst           : AGC instance
     - config            : config struct

Output:

Return value:
                         :  0 - Normal operation.
                         : -1 - Error
```

<a id="sym-2009811"></a>

## webrtc::WebRtcAgc_get_config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/legacy/gain_control.h, строка 216 · prototype

```
int webrtc::WebRtcAgc_get_config(void * agcInst,WebRtcAgcConfig * config)
```

Комментарий исходника

```
This function returns the config parameters (targetLevelDbfs,
compressionGaindB and limiterEnable).

Input:
     - agcInst           : AGC instance

Output:
     - config            : config struct

Return value:
                         :  0 - Normal operation.
                         : -1 - Error
```

<a id="sym-2009812"></a>

## webrtc::WebRtcAgc_Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/legacy/gain_control.h, строка 222 · prototype

```
void * webrtc::WebRtcAgc_Create(void)
```

Комментарий исходника

```
This function creates and returns an AGC instance, which will contain the
state information for one (duplex) channel.
```

<a id="sym-2009813"></a>

## webrtc::WebRtcAgc_Free

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/legacy/gain_control.h, строка 230 · prototype

```
void webrtc::WebRtcAgc_Free(void * agcInst)
```

Комментарий исходника

```
This function frees the AGC instance created at the beginning.

Input:
     - agcInst           : AGC instance.
```

<a id="sym-2009814"></a>

## webrtc::WebRtcAgc_Init

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/legacy/gain_control.h, строка 248 · prototype

```
int webrtc::WebRtcAgc_Init(void * agcInst,int32_t minLevel,int32_t maxLevel,int16_t agcMode,uint32_t fs)
```

Комментарий исходника

```
This function initializes an AGC instance.

Input:
     - agcInst           : AGC instance.
     - minLevel          : Minimum possible mic level
     - maxLevel          : Maximum possible mic level
     - agcMode           : 0 - Unchanged
                         : 1 - Adaptive Analog Automatic Gain Control -3dBOv
                         : 2 - Adaptive Digital Automatic Gain Control -3dBOv
                         : 3 - Fixed Digital Gain 0dB
     - fs                : Sampling frequency

Return value             :  0 - Ok
                           -1 - Error
```

<a id="sym-2009815"></a>

## webrtc::LoudnessHistogram::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/loudness_histogram.h, строка 25 · prototype

```
LoudnessHistogram * webrtc::LoudnessHistogram::Create()
```

Комментарий исходника

```
Create a non-sliding LoudnessHistogram.
```

<a id="sym-2009816"></a>

## webrtc::LoudnessHistogram::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/loudness_histogram.h, строка 29 · prototype

```
LoudnessHistogram * webrtc::LoudnessHistogram::Create(int window_size)
```

Комментарий исходника

```
Create a sliding LoudnessHistogram, i.e. the histogram represents the last
`window_size` samples.
```

<a id="sym-2009817"></a>

## webrtc::LoudnessHistogram::~LoudnessHistogram

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/loudness_histogram.h, строка 30 · prototype

```
webrtc::LoudnessHistogram::~LoudnessHistogram()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009818"></a>

## webrtc::LoudnessHistogram::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/loudness_histogram.h, строка 33 · prototype

```
void webrtc::LoudnessHistogram::Update(double rms,double activity_probability)
```

Комментарий исходника

```
Insert RMS and the corresponding activity probability.
```

<a id="sym-2009819"></a>

## webrtc::LoudnessHistogram::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/loudness_histogram.h, строка 36 · prototype

```
void webrtc::LoudnessHistogram::Reset()
```

Комментарий исходника

```
Reset the histogram, forget the past.
```

<a id="sym-2009820"></a>

## webrtc::LoudnessHistogram::CurrentRms

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/loudness_histogram.h, строка 40 · prototype

```
double webrtc::LoudnessHistogram::CurrentRms() const
```

Комментарий исходника

```
Current loudness, which is actually the mean of histogram in loudness
domain.
```

<a id="sym-2009821"></a>

## webrtc::LoudnessHistogram::AudioContent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/loudness_histogram.h, строка 43 · prototype

```
double webrtc::LoudnessHistogram::AudioContent() const
```

Комментарий исходника

```
Sum of the histogram content.
```

<a id="sym-2009822"></a>

## webrtc::LoudnessHistogram::num_updates

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/loudness_histogram.h, строка 46 · function

```
int webrtc::LoudnessHistogram::num_updates() const
```

AST · строки 46–46

```
46 Возвращает num_updates_
```

<a id="sym-2009823"></a>

## webrtc::LoudnessHistogram::LoudnessHistogram

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/loudness_histogram.h, строка 49 · prototype

```
webrtc::LoudnessHistogram::LoudnessHistogram()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009824"></a>

## webrtc::LoudnessHistogram::LoudnessHistogram

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/loudness_histogram.h, строка 50 · prototype

```
webrtc::LoudnessHistogram::LoudnessHistogram(int window)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009825"></a>

## webrtc::LoudnessHistogram::GetBinIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/loudness_histogram.h, строка 53 · prototype

```
int webrtc::LoudnessHistogram::GetBinIndex(double rms)
```

Комментарий исходника

```
Find the histogram bin associated with the given `rms`.
```

<a id="sym-2009826"></a>

## webrtc::LoudnessHistogram::RemoveOldestEntryAndUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/loudness_histogram.h, строка 55 · prototype

```
void webrtc::LoudnessHistogram::RemoveOldestEntryAndUpdate()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009827"></a>

## webrtc::LoudnessHistogram::InsertNewestEntryAndUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/loudness_histogram.h, строка 56 · prototype

```
void webrtc::LoudnessHistogram::InsertNewestEntryAndUpdate(int activity_prob_q10,int hist_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009828"></a>

## webrtc::LoudnessHistogram::UpdateHist

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/loudness_histogram.h, строка 57 · prototype

```
void webrtc::LoudnessHistogram::UpdateHist(int activity_prob_q10,int hist_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009829"></a>

## webrtc::LoudnessHistogram::RemoveTransient

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/loudness_histogram.h, строка 58 · prototype

```
void webrtc::LoudnessHistogram::RemoveTransient()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009830"></a>

## webrtc::MockAgc::~MockAgc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/mock_agc.h, строка 22 · function

```
webrtc::MockAgc::~MockAgc()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-2009831"></a>

## webrtc::Loudness2Db

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/utility.h, строка 17 · prototype

```
double webrtc::Loudness2Db(double loudness)
```

Комментарий исходника

```
TODO(turajs): Add description of function.
```

<a id="sym-2009832"></a>

## webrtc::Linear2Loudness

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/utility.h, строка 19 · prototype

```
double webrtc::Linear2Loudness(double rms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009833"></a>

## webrtc::Db2Loudness

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/utility.h, строка 21 · prototype

```
double webrtc::Db2Loudness(double db)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009834"></a>

## webrtc::Dbfs2Loudness

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc/utility.h, строка 23 · prototype

```
double webrtc::Dbfs2Loudness(double dbfs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009835"></a>

## webrtc::AdaptiveDigitalGainApplier::AdaptiveDigitalGainApplier

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/adaptive_digital_gain_applier.h, строка 39 · prototype

```
webrtc::AdaptiveDigitalGainApplier::AdaptiveDigitalGainApplier(ApmDataDumper * apm_data_dumper,const AudioProcessing::Config::GainController2::AdaptiveDigital & config,int sample_rate_hz,int num_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009836"></a>

## webrtc::AdaptiveDigitalGainApplier::AdaptiveDigitalGainApplier

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/adaptive_digital_gain_applier.h, строка 44 · prototype

```
webrtc::AdaptiveDigitalGainApplier::AdaptiveDigitalGainApplier(const AdaptiveDigitalGainApplier &)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009837"></a>

## webrtc::AdaptiveDigitalGainApplier::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/adaptive_digital_gain_applier.h, строка 45 · prototype

```
AdaptiveDigitalGainApplier & webrtc::AdaptiveDigitalGainApplier::operator =(const AdaptiveDigitalGainApplier &)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009838"></a>

## webrtc::AdaptiveDigitalGainApplier::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/adaptive_digital_gain_applier.h, строка 48 · prototype

```
void webrtc::AdaptiveDigitalGainApplier::Initialize(int sample_rate_hz,int num_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009839"></a>

## webrtc::AdaptiveDigitalGainApplier::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/adaptive_digital_gain_applier.h, строка 52 · prototype

```
void webrtc::AdaptiveDigitalGainApplier::Process(const FrameInfo & info,AudioFrameView<float> frame)
```

Комментарий исходника

```
Analyzes `info`, updates the digital gain and applies it to a 10 ms
`frame`. Supports any sample rate supported by APM.
```

<a id="sym-2009840"></a>

## webrtc::AdaptiveDigitalGainController::AdaptiveDigitalGainController

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/adaptive_digital_gain_controller.h, строка 31 · prototype

```
webrtc::AdaptiveDigitalGainController::AdaptiveDigitalGainController(ApmDataDumper * apm_data_dumper,const AudioProcessing::Config::GainController2::AdaptiveDigital & config,int sample_rate_hz,int num_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009841"></a>

## webrtc::AdaptiveDigitalGainController::AdaptiveDigitalGainController

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/adaptive_digital_gain_controller.h, строка 36 · prototype

```
webrtc::AdaptiveDigitalGainController::AdaptiveDigitalGainController(const AdaptiveDigitalGainController &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009842"></a>

## webrtc::AdaptiveDigitalGainController::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/adaptive_digital_gain_controller.h, строка 37 · prototype

```
AdaptiveDigitalGainController & webrtc::AdaptiveDigitalGainController::operator =(const AdaptiveDigitalGainController &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009843"></a>

## webrtc::AdaptiveDigitalGainController::~AdaptiveDigitalGainController

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/adaptive_digital_gain_controller.h, строка 39 · prototype

```
webrtc::AdaptiveDigitalGainController::~AdaptiveDigitalGainController()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009844"></a>

## webrtc::AdaptiveDigitalGainController::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/adaptive_digital_gain_controller.h, строка 42 · prototype

```
void webrtc::AdaptiveDigitalGainController::Initialize(int sample_rate_hz,int num_channels)
```

Комментарий исходника

```
Detects and handles changes of sample rate and or number of channels.
```

<a id="sym-2009845"></a>

## webrtc::AdaptiveDigitalGainController::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/adaptive_digital_gain_controller.h, строка 47 · prototype

```
void webrtc::AdaptiveDigitalGainController::Process(AudioFrameView<float> frame,float speech_probability,float limiter_envelope)
```

Комментарий исходника

```
Analyzes `frame`, adapts the current digital gain and applies it to
`frame`.
TODO(bugs.webrtc.org/7494): Remove `limiter_envelope`.
```

<a id="sym-2009846"></a>

## webrtc::AdaptiveDigitalGainController::HandleInputGainChange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/adaptive_digital_gain_controller.h, строка 52 · prototype

```
void webrtc::AdaptiveDigitalGainController::HandleInputGainChange()
```

Комментарий исходника

```
Handles a gain change applied to the input signal (e.g., analog gain).
```

<a id="sym-2009847"></a>

## webrtc::AdaptiveDigitalGainController::GetSpeechLevelDbfsIfConfident

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/adaptive_digital_gain_controller.h, строка 56 · prototype

```
absl::optional<float> webrtc::AdaptiveDigitalGainController::GetSpeechLevelDbfsIfConfident() const
```

Комментарий исходника

```
Returns the most recent speech level (dBFs) if the estimator is confident.
Otherwise returns absl::nullopt.
```

<a id="sym-2009848"></a>

## webrtc::test::LinSpace

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/agc2_testing_common.h, строка 36 · prototype

```
std::vector<double> webrtc::test::LinSpace(double l,double r,int num_points)
```

Комментарий исходника

```
Returns evenly spaced `num_points` numbers over a specified interval [l, r].
```

<a id="sym-2009849"></a>

## webrtc::test::WhiteNoiseGenerator::WhiteNoiseGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/agc2_testing_common.h, строка 41 · prototype

```
webrtc::test::WhiteNoiseGenerator::WhiteNoiseGenerator(int min_amplitude,int max_amplitude)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009850"></a>

## webrtc::test::WhiteNoiseGenerator::operator ()

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/agc2_testing_common.h, строка 42 · prototype

```
float webrtc::test::WhiteNoiseGenerator::operator ()()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009851"></a>

## webrtc::test::SineGenerator::SineGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/agc2_testing_common.h, строка 53 · prototype

```
webrtc::test::SineGenerator::SineGenerator(float amplitude,float frequency_hz,int sample_rate_hz)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009852"></a>

## webrtc::test::SineGenerator::operator ()

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/agc2_testing_common.h, строка 54 · prototype

```
float webrtc::test::SineGenerator::operator ()()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009853"></a>

## webrtc::test::PulseGenerator::PulseGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/agc2_testing_common.h, строка 66 · prototype

```
webrtc::test::PulseGenerator::PulseGenerator(float pulse_amplitude,float no_pulse_amplitude,float frequency_hz,int sample_rate_hz)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009854"></a>

## webrtc::test::PulseGenerator::operator ()

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/agc2_testing_common.h, строка 70 · prototype

```
float webrtc::test::PulseGenerator::operator ()()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009855"></a>

## webrtc::BiQuadFilter::BiQuadFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/biquad_filter.h, строка 31 · prototype

```
webrtc::BiQuadFilter::BiQuadFilter(const Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009856"></a>

## webrtc::BiQuadFilter::BiQuadFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/biquad_filter.h, строка 32 · prototype

```
webrtc::BiQuadFilter::BiQuadFilter(const BiQuadFilter &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009857"></a>

## webrtc::BiQuadFilter::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/biquad_filter.h, строка 33 · prototype

```
BiQuadFilter & webrtc::BiQuadFilter::operator =(const BiQuadFilter &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009858"></a>

## webrtc::BiQuadFilter::~BiQuadFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/biquad_filter.h, строка 34 · prototype

```
webrtc::BiQuadFilter::~BiQuadFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009859"></a>

## webrtc::BiQuadFilter::SetConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/biquad_filter.h, строка 37 · prototype

```
void webrtc::BiQuadFilter::SetConfig(const Config & config)
```

Комментарий исходника

```
Sets the filter configuration and resets the internal state.
```

<a id="sym-2009860"></a>

## webrtc::BiQuadFilter::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/biquad_filter.h, строка 40 · prototype

```
void webrtc::BiQuadFilter::Reset()
```

Комментарий исходника

```
Zeroes the filter state.
```

<a id="sym-2009861"></a>

## webrtc::BiQuadFilter::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/biquad_filter.h, строка 44 · prototype

```
void webrtc::BiQuadFilter::Process(rtc::ArrayView<const float> x,rtc::ArrayView<float> y)
```

Комментарий исходника

```
Filters `x` and writes the output in `y`, which must have the same length
of `x`. In-place processing is supported.
```

<a id="sym-2009862"></a>

## webrtc::ClippingPredictor::~ClippingPredictor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/clipping_predictor.h, строка 29 · prototype

```
webrtc::ClippingPredictor::~ClippingPredictor()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2009863"></a>

## webrtc::ClippingPredictor::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/clipping_predictor.h, строка 31 · prototype

```
void webrtc::ClippingPredictor::Reset()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009864"></a>

## webrtc::ClippingPredictor::Analyze

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/clipping_predictor.h, строка 34 · prototype

```
void webrtc::ClippingPredictor::Analyze(const AudioFrameView<const float> & frame)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009865"></a>

## webrtc::ClippingPredictor::EstimateClippedLevelStep

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/clipping_predictor.h, строка 43 · prototype

```
absl::optional<int> webrtc::ClippingPredictor::EstimateClippedLevelStep(int channel,int level,int default_step,int min_mic_level,int max_mic_level) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009866"></a>

## webrtc::CreateClippingPredictor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/clipping_predictor.h, строка 55 · prototype

```
std::unique_ptr<ClippingPredictor> webrtc::CreateClippingPredictor(int num_channels,const AudioProcessing::Config::GainController1::AnalogGainController::ClippingPredictor & config)
```

Комментарий исходника

```
Creates a ClippingPredictor based on the provided `config`. When enabled,
the following must hold for `config`:
`window_length < reference_window_length + reference_window_delay`.
Returns `nullptr` if `config.enabled` is false.
```

<a id="sym-2009867"></a>

## webrtc::ClippingPredictorLevelBuffer::Level::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/clipping_predictor_level_buffer.h, строка 28 · prototype

```
bool webrtc::ClippingPredictorLevelBuffer::Level::operator ==(const Level & level) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009868"></a>

## webrtc::ClippingPredictorLevelBuffer::ClippingPredictorLevelBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/clipping_predictor_level_buffer.h, строка 37 · prototype

```
webrtc::ClippingPredictorLevelBuffer::ClippingPredictorLevelBuffer(int capacity)
```

Комментарий исходника

```
Ctor. Sets the buffer capacity to max(1, `capacity`) and logs a warning
message if the capacity is greater than `kMaxCapacity`.
```

<a id="sym-2009869"></a>

## webrtc::ClippingPredictorLevelBuffer::~ClippingPredictorLevelBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/clipping_predictor_level_buffer.h, строка 38 · function

```
webrtc::ClippingPredictorLevelBuffer::~ClippingPredictorLevelBuffer()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-2009870"></a>

## webrtc::ClippingPredictorLevelBuffer::ClippingPredictorLevelBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/clipping_predictor_level_buffer.h, строка 39 · prototype

```
webrtc::ClippingPredictorLevelBuffer::ClippingPredictorLevelBuffer(const ClippingPredictorLevelBuffer &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009871"></a>

## webrtc::ClippingPredictorLevelBuffer::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/clipping_predictor_level_buffer.h, строка 40 · prototype

```
ClippingPredictorLevelBuffer & webrtc::ClippingPredictorLevelBuffer::operator =(const ClippingPredictorLevelBuffer &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009872"></a>

## webrtc::ClippingPredictorLevelBuffer::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/clipping_predictor_level_buffer.h, строка 43 · prototype

```
void webrtc::ClippingPredictorLevelBuffer::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009873"></a>

## webrtc::ClippingPredictorLevelBuffer::Size

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/clipping_predictor_level_buffer.h, строка 46 · function

```
int webrtc::ClippingPredictorLevelBuffer::Size() const
```

AST · строки 46–46

```
46 Возвращает size_
```

<a id="sym-2009874"></a>

## webrtc::ClippingPredictorLevelBuffer::Capacity

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/clipping_predictor_level_buffer.h, строка 49 · function

```
int webrtc::ClippingPredictorLevelBuffer::Capacity() const
```

Возвращает результат data_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает data_.size()
```

<a id="sym-2009875"></a>

## webrtc::ClippingPredictorLevelBuffer::Push

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/clipping_predictor_level_buffer.h, строка 54 · prototype

```
void webrtc::ClippingPredictorLevelBuffer::Push(Level level)
```

Комментарий исходника

```
Adds a `level` item into the circular buffer `data_`. Stores at most
`Capacity()` items. If more items are pushed, the new item replaces the
least recently pushed item.
```

<a id="sym-2009876"></a>

## webrtc::ClippingPredictorLevelBuffer::ComputePartialMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/clipping_predictor_level_buffer.h, строка 61 · prototype

```
absl::optional<Level> webrtc::ClippingPredictorLevelBuffer::ComputePartialMetrics(int delay,int num_items) const
```

Комментарий исходника

```
If at least `num_items` + `delay` items have been pushed, returns the
average and maximum value for the `num_items` most recently pushed items
from `delay` to `delay` - `num_items` (a delay equal to zero corresponds
to the most recently pushed item). The value of `delay` is limited to
[0, N] and `num_items` to [1, M] where N + M is the capacity of the buffer.
```

<a id="sym-2009877"></a>

## webrtc::test::ComputeInterpolatedGainCurveApproximationParams

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/compute_interpolated_gain_curve.h, строка 44 · prototype

```
InterpolatedParameters webrtc::test::ComputeInterpolatedGainCurveApproximationParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009878"></a>

## webrtc::AvailableCpuFeatures::AvailableCpuFeatures

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/cpu_features.h, строка 21 · function

```
webrtc::AvailableCpuFeatures::AvailableCpuFeatures(bool sse2,bool avx2,bool neon)
```

AST · строки 21–22

```
22 Инициализирует — : sse2(sse2), avx2(avx2), neon(neon)
22 Пустое тело функции.
```

<a id="sym-2009879"></a>

## webrtc::AvailableCpuFeatures::ToString

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/cpu_features.h, строка 28 · prototype

```
std::string webrtc::AvailableCpuFeatures::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009880"></a>

## webrtc::GetAvailableCpuFeatures

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/cpu_features.h, строка 32 · prototype

```
AvailableCpuFeatures webrtc::GetAvailableCpuFeatures()
```

Комментарий исходника

```
Detects what CPU features are available.
```

<a id="sym-2009881"></a>

## webrtc::NoAvailableCpuFeatures

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/cpu_features.h, строка 35 · prototype

```
AvailableCpuFeatures webrtc::NoAvailableCpuFeatures()
```

Комментарий исходника

```
Returns the CPU feature flags all set to false.
```

<a id="sym-2009882"></a>

## webrtc::FixedDigitalLevelEstimator::FixedDigitalLevelEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/fixed_digital_level_estimator.h, строка 33 · prototype

```
webrtc::FixedDigitalLevelEstimator::FixedDigitalLevelEstimator(int sample_rate_hz,ApmDataDumper * apm_data_dumper)
```

Комментарий исходника

```
Sample rates are allowed if the number of samples in a frame
(sample_rate_hz * kFrameDurationMs / 1000) is divisible by
kSubFramesInSample. For kFrameDurationMs=10 and
kSubFramesInSample=20, this means that sample_rate_hz has to be
divisible by 2000.
```

<a id="sym-2009883"></a>

## webrtc::FixedDigitalLevelEstimator::FixedDigitalLevelEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/fixed_digital_level_estimator.h, строка 36 · prototype

```
webrtc::FixedDigitalLevelEstimator::FixedDigitalLevelEstimator(const FixedDigitalLevelEstimator &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009884"></a>

## webrtc::FixedDigitalLevelEstimator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/fixed_digital_level_estimator.h, строка 37 · prototype

```
FixedDigitalLevelEstimator & webrtc::FixedDigitalLevelEstimator::operator =(const FixedDigitalLevelEstimator &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009885"></a>

## webrtc::FixedDigitalLevelEstimator::ComputeLevel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/fixed_digital_level_estimator.h, строка 44 · prototype

```
std::array<float,kSubFramesInFrame> webrtc::FixedDigitalLevelEstimator::ComputeLevel(const AudioFrameView<const float> & float_frame)
```

Комментарий исходника

```
The input is assumed to be in FloatS16 format. Scaled input will
produce similarly scaled output. A frame of with kFrameDurationMs
ms of audio produces a level estimates in the same scale. The
level estimate contains kSubFramesInFrame values.
```

<a id="sym-2009886"></a>

## webrtc::FixedDigitalLevelEstimator::SetSampleRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/fixed_digital_level_estimator.h, строка 49 · prototype

```
void webrtc::FixedDigitalLevelEstimator::SetSampleRate(int sample_rate_hz)
```

Комментарий исходника

```
Rate may be changed at any time (but not concurrently) from the
value passed to the constructor. The class is not thread safe.
```

<a id="sym-2009887"></a>

## webrtc::FixedDigitalLevelEstimator::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/fixed_digital_level_estimator.h, строка 52 · prototype

```
void webrtc::FixedDigitalLevelEstimator::Reset()
```

Комментарий исходника

```
Resets the level estimator internal state.
```

<a id="sym-2009888"></a>

## webrtc::FixedDigitalLevelEstimator::LastAudioLevel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/fixed_digital_level_estimator.h, строка 54 · function

```
float webrtc::FixedDigitalLevelEstimator::LastAudioLevel() const
```

AST · строки 54–54

```
54 Возвращает filter_state_level_
```

<a id="sym-2009889"></a>

## webrtc::FixedDigitalLevelEstimator::CheckParameterCombination

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/fixed_digital_level_estimator.h, строка 57 · prototype

```
void webrtc::FixedDigitalLevelEstimator::CheckParameterCombination()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009890"></a>

## webrtc::GainApplier::GainApplier

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/gain_applier.h, строка 21 · prototype

```
webrtc::GainApplier::GainApplier(bool hard_clip_samples,float initial_gain_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009891"></a>

## webrtc::GainApplier::ApplyGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/gain_applier.h, строка 23 · prototype

```
void webrtc::GainApplier::ApplyGain(AudioFrameView<float> signal)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009892"></a>

## webrtc::GainApplier::SetGainFactor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/gain_applier.h, строка 24 · prototype

```
void webrtc::GainApplier::SetGainFactor(float gain_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009893"></a>

## webrtc::GainApplier::GetGainFactor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/gain_applier.h, строка 25 · function

```
float webrtc::GainApplier::GetGainFactor() const
```

AST · строки 25–25

```
25 Возвращает current_gain_factor_
```

<a id="sym-2009894"></a>

## webrtc::GainApplier::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/gain_applier.h, строка 28 · prototype

```
void webrtc::GainApplier::Initialize(int samples_per_channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009895"></a>

## webrtc::InputVolumeController::InputVolumeController

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 71 · prototype

```
webrtc::InputVolumeController::InputVolumeController(int num_capture_channels,const Config & config)
```

Комментарий исходника

```
Ctor. `num_capture_channels` specifies the number of channels for the audio
passed to `AnalyzePreProcess()` and `Process()`. Clamps
`config.startup_min_level` in the [12, 255] range.
```

<a id="sym-2009896"></a>

## webrtc::InputVolumeController::~InputVolumeController

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 73 · prototype

```
webrtc::InputVolumeController::~InputVolumeController()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009897"></a>

## webrtc::InputVolumeController::InputVolumeController

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 74 · prototype

```
webrtc::InputVolumeController::InputVolumeController(const InputVolumeController &)
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009898"></a>

## webrtc::InputVolumeController::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 75 · prototype

```
InputVolumeController & webrtc::InputVolumeController::operator =(const InputVolumeController &)
```

Явное объявление · строки 75–75

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009899"></a>

## webrtc::InputVolumeController::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 78 · prototype

```
void webrtc::InputVolumeController::Initialize()
```

Комментарий исходника

```
TODO(webrtc:7494): Integrate initialization into ctor and remove.
```

<a id="sym-2009900"></a>

## webrtc::InputVolumeController::set_stream_analog_level

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 81 · prototype

```
void webrtc::InputVolumeController::set_stream_analog_level(int level)
```

Комментарий исходника

```
Sets the applied input volume.
```

<a id="sym-2009901"></a>

## webrtc::InputVolumeController::AnalyzePreProcess

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 89 · prototype

```
void webrtc::InputVolumeController::AnalyzePreProcess(const AudioBuffer & audio_buffer)
```

Комментарий исходника

```
TODO(bugs.webrtc.org/7494): Add argument for the applied input volume and
remove `set_stream_analog_level()`.
Analyzes `audio` before `Process()` is called so that the analysis can be
performed before digital processing operations take place (e.g., echo
cancellation). The analysis consists of input clipping detection and
prediction (if enabled). Must be called after `set_stream_analog_level()`.
```

<a id="sym-2009902"></a>

## webrtc::InputVolumeController::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 95 · prototype

```
void webrtc::InputVolumeController::Process(absl::optional<float> speech_probability,absl::optional<float> speech_level_dbfs)
```

Комментарий исходника

```
Adjusts the recommended input volume upwards/downwards based on
`speech_level_dbfs`. Must be called after `AnalyzePreProcess()`. The value
of `speech_probability` is expected to be in the range [0.0f, 1.0f] and
`speech_level_dbfs` in the the range [-90.f, 30.0f].
```

<a id="sym-2009903"></a>

## webrtc::InputVolumeController::recommended_analog_level

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 104 · function

```
int webrtc::InputVolumeController::recommended_analog_level() const
```

AST · строки 104–104

```
104 Возвращает recommended_input_volume_
```

<a id="sym-2009904"></a>

## webrtc::InputVolumeController::HandleCaptureOutputUsedChange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 109 · prototype

```
void webrtc::InputVolumeController::HandleCaptureOutputUsedChange(bool capture_output_used)
```

Комментарий исходника

```
Stores whether the capture output will be used or not. Call when the
capture stream output has been flagged to be used/not-used. If unused, the
controller disregards all incoming audio.
```

<a id="sym-2009905"></a>

## webrtc::InputVolumeController::clipping_predictor_enabled

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 113 · function

```
bool webrtc::InputVolumeController::clipping_predictor_enabled() const
```

AST · строки 113–113

```
113 Возвращает !!clipping_predictor_
```

<a id="sym-2009906"></a>

## webrtc::InputVolumeController::use_clipping_predictor_step

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 117 · function

```
bool webrtc::InputVolumeController::use_clipping_predictor_step() const
```

AST · строки 117–119

```
118 Возвращает use_clipping_predictor_step_
```

<a id="sym-2009907"></a>

## webrtc::InputVolumeController::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 124 · prototype

```
webrtc::InputVolumeController::FRIEND_TEST_ALL_PREFIXES(InputVolumeControllerTest,AgcMinMicLevelExperimentDefault)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009908"></a>

## webrtc::InputVolumeController::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 126 · prototype

```
webrtc::InputVolumeController::FRIEND_TEST_ALL_PREFIXES(InputVolumeControllerTest,AgcMinMicLevelExperimentDisabled)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009909"></a>

## webrtc::InputVolumeController::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 128 · prototype

```
webrtc::InputVolumeController::FRIEND_TEST_ALL_PREFIXES(InputVolumeControllerTest,AgcMinMicLevelExperimentOutOfRangeAbove)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009910"></a>

## webrtc::InputVolumeController::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 130 · prototype

```
webrtc::InputVolumeController::FRIEND_TEST_ALL_PREFIXES(InputVolumeControllerTest,AgcMinMicLevelExperimentOutOfRangeBelow)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009911"></a>

## webrtc::InputVolumeController::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 132 · prototype

```
webrtc::InputVolumeController::FRIEND_TEST_ALL_PREFIXES(InputVolumeControllerTest,AgcMinMicLevelExperimentEnabled50)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009912"></a>

## webrtc::InputVolumeController::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 134 · prototype

```
webrtc::InputVolumeController::FRIEND_TEST_ALL_PREFIXES(InputVolumeControllerParametrizedTest,ClippingParametersVerified)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009913"></a>

## webrtc::InputVolumeController::AggregateChannelLevels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 137 · prototype

```
void webrtc::InputVolumeController::AggregateChannelLevels()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009914"></a>

## webrtc::MonoInputVolumeController::MonoInputVolumeController

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 184 · prototype

```
webrtc::MonoInputVolumeController::MonoInputVolumeController(int clipped_level_min,int min_mic_level)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009915"></a>

## webrtc::MonoInputVolumeController::~MonoInputVolumeController

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 185 · prototype

```
webrtc::MonoInputVolumeController::~MonoInputVolumeController()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009916"></a>

## webrtc::MonoInputVolumeController::MonoInputVolumeController

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 186 · prototype

```
webrtc::MonoInputVolumeController::MonoInputVolumeController(const MonoInputVolumeController &)
```

Явное объявление · строки 186–186

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009917"></a>

## webrtc::MonoInputVolumeController::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 187 · prototype

```
MonoInputVolumeController & webrtc::MonoInputVolumeController::operator =(const MonoInputVolumeController &)
```

Явное объявление · строки 187–187

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009918"></a>

## webrtc::MonoInputVolumeController::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 190 · prototype

```
void webrtc::MonoInputVolumeController::Initialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009919"></a>

## webrtc::MonoInputVolumeController::HandleCaptureOutputUsedChange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 191 · prototype

```
void webrtc::MonoInputVolumeController::HandleCaptureOutputUsedChange(bool capture_output_used)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009920"></a>

## webrtc::MonoInputVolumeController::set_stream_analog_level

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 194 · function

```
void webrtc::MonoInputVolumeController::set_stream_analog_level(int level)
```

Выполняет присваивание recommended_input_volume_ из level. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 194–194

```
194 Записывает в recommended_input_volume_ значение level
```

<a id="sym-2009921"></a>

## webrtc::MonoInputVolumeController::HandleClipping

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 199 · prototype

```
void webrtc::MonoInputVolumeController::HandleClipping(int clipped_level_step)
```

Комментарий исходника

```
Lowers the recommended input volume in response to clipping based on the
suggested reduction `clipped_level_step`. Must be called after
`set_stream_analog_level()`.
```

<a id="sym-2009922"></a>

## webrtc::MonoInputVolumeController::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 204 · prototype

```
void webrtc::MonoInputVolumeController::Process(absl::optional<int> rms_error_dbfs)
```

Комментарий исходника

```
Adjusts the recommended input volume upwards/downwards depending on whether
`rms_error_dbfs` is positive or negative. Must be called after
`HandleClipping()`.
```

<a id="sym-2009923"></a>

## webrtc::MonoInputVolumeController::recommended_analog_level

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 207 · function

```
int webrtc::MonoInputVolumeController::recommended_analog_level() const
```

AST · строки 207–207

```
207 Возвращает recommended_input_volume_
```

<a id="sym-2009924"></a>

## webrtc::MonoInputVolumeController::ActivateLogging

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 209 · function

```
void webrtc::MonoInputVolumeController::ActivateLogging()
```

Выполняет присваивание log_to_histograms_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 209–209

```
209 Записывает в log_to_histograms_ значение true
```

<a id="sym-2009925"></a>

## webrtc::MonoInputVolumeController::clipped_level_min

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 211 · function

```
int webrtc::MonoInputVolumeController::clipped_level_min() const
```

AST · строки 211–211

```
211 Возвращает clipped_level_min_
```

<a id="sym-2009926"></a>

## webrtc::MonoInputVolumeController::min_mic_level

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 214 · function

```
int webrtc::MonoInputVolumeController::min_mic_level() const
```

AST · строки 214–214

```
214 Возвращает min_mic_level_
```

<a id="sym-2009927"></a>

## webrtc::MonoInputVolumeController::SetLevel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 219 · prototype

```
void webrtc::MonoInputVolumeController::SetLevel(int new_level)
```

Комментарий исходника

```
Sets a new input volume, after first checking that it hasn't been updated
by the user, in which case no action is taken.
```

<a id="sym-2009928"></a>

## webrtc::MonoInputVolumeController::SetMaxLevel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 223 · prototype

```
void webrtc::MonoInputVolumeController::SetMaxLevel(int level)
```

Комментарий исходника

```
Sets the maximum input volume that the input volume controller is allowed
to apply. The volume must be at least `kClippedLevelMin`.
```

<a id="sym-2009929"></a>

## webrtc::MonoInputVolumeController::CheckVolumeAndReset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 225 · prototype

```
int webrtc::MonoInputVolumeController::CheckVolumeAndReset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009930"></a>

## webrtc::MonoInputVolumeController::UpdateInputVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_controller.h, строка 230 · prototype

```
void webrtc::MonoInputVolumeController::UpdateInputVolume(int rms_error_dbfs)
```

Комментарий исходника

```
Updates the recommended input volume. If the volume slider needs to be
moved, we check first if the user has adjusted it, in which case we take no
action and cache the updated level.
```

<a id="sym-2009931"></a>

## webrtc::InputVolumeStatsReporter::InputVolumeStatsReporter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_stats_reporter.h, строка 30 · prototype

```
webrtc::InputVolumeStatsReporter::InputVolumeStatsReporter(InputVolumeType input_volume_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009932"></a>

## webrtc::InputVolumeStatsReporter::InputVolumeStatsReporter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_stats_reporter.h, строка 31 · prototype

```
webrtc::InputVolumeStatsReporter::InputVolumeStatsReporter(const InputVolumeStatsReporter &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009933"></a>

## webrtc::InputVolumeStatsReporter::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_stats_reporter.h, строка 32 · prototype

```
InputVolumeStatsReporter webrtc::InputVolumeStatsReporter::operator =(const InputVolumeStatsReporter &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009934"></a>

## webrtc::InputVolumeStatsReporter::~InputVolumeStatsReporter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_stats_reporter.h, строка 33 · prototype

```
webrtc::InputVolumeStatsReporter::~InputVolumeStatsReporter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009935"></a>

## webrtc::InputVolumeStatsReporter::UpdateStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_stats_reporter.h, строка 37 · prototype

```
void webrtc::InputVolumeStatsReporter::UpdateStatistics(int input_volume)
```

Комментарий исходника

```
Updates the stats based on `input_volume`. Periodically logs the stats into
a histogram.
```

<a id="sym-2009936"></a>

## webrtc::InputVolumeStatsReporter::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_stats_reporter.h, строка 40 · prototype

```
webrtc::InputVolumeStatsReporter::FRIEND_TEST_ALL_PREFIXES(InputVolumeStatsReporterTest,CheckVolumeUpdateStatsForEmptyStats)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009937"></a>

## webrtc::InputVolumeStatsReporter::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_stats_reporter.h, строка 42 · prototype

```
webrtc::InputVolumeStatsReporter::FRIEND_TEST_ALL_PREFIXES(InputVolumeStatsReporterTest,CheckVolumeUpdateStatsAfterNoVolumeChange)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009938"></a>

## webrtc::InputVolumeStatsReporter::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_stats_reporter.h, строка 44 · prototype

```
webrtc::InputVolumeStatsReporter::FRIEND_TEST_ALL_PREFIXES(InputVolumeStatsReporterTest,CheckVolumeUpdateStatsAfterVolumeIncrease)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009939"></a>

## webrtc::InputVolumeStatsReporter::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_stats_reporter.h, строка 46 · prototype

```
webrtc::InputVolumeStatsReporter::FRIEND_TEST_ALL_PREFIXES(InputVolumeStatsReporterTest,CheckVolumeUpdateStatsAfterVolumeDecrease)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009940"></a>

## webrtc::InputVolumeStatsReporter::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_stats_reporter.h, строка 48 · prototype

```
webrtc::InputVolumeStatsReporter::FRIEND_TEST_ALL_PREFIXES(InputVolumeStatsReporterTest,CheckVolumeUpdateStatsAfterReset)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009941"></a>

## webrtc::InputVolumeStatsReporter::volume_update_stats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_stats_reporter.h, строка 61 · function

```
VolumeUpdateStats webrtc::InputVolumeStatsReporter::volume_update_stats() const
```

AST · строки 61–61

```
61 Возвращает volume_update_stats_
```

<a id="sym-2009942"></a>

## webrtc::InputVolumeStatsReporter::LogVolumeUpdateStats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_stats_reporter.h, строка 64 · prototype

```
void webrtc::InputVolumeStatsReporter::LogVolumeUpdateStats() const
```

Комментарий исходника

```
Computes aggregate stat and logs them into a histogram.
```

<a id="sym-2009943"></a>

## webrtc::InputVolumeStatsReporter::Histograms::AllPointersSet

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/input_volume_stats_reporter.h, строка 74 · function

```
bool webrtc::InputVolumeStatsReporter::Histograms::AllPointersSet() const
```

AST · строки 74–77

```
75 Возвращает !!decrease_rate && !!decrease_average && !!increase_rate && !!increase_average && !!update_rate && !!update_average
```

<a id="sym-2009944"></a>

## webrtc::InterpolatedGainCurve::InterpolatedGainCurve

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/interpolated_gain_curve.h, строка 62 · prototype

```
webrtc::InterpolatedGainCurve::InterpolatedGainCurve(ApmDataDumper * apm_data_dumper,absl::string_view histogram_name_prefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009945"></a>

## webrtc::InterpolatedGainCurve::~InterpolatedGainCurve

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/interpolated_gain_curve.h, строка 64 · prototype

```
webrtc::InterpolatedGainCurve::~InterpolatedGainCurve()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009946"></a>

## webrtc::InterpolatedGainCurve::InterpolatedGainCurve

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/interpolated_gain_curve.h, строка 66 · prototype

```
webrtc::InterpolatedGainCurve::InterpolatedGainCurve(const InterpolatedGainCurve &)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009947"></a>

## webrtc::InterpolatedGainCurve::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/interpolated_gain_curve.h, строка 67 · prototype

```
InterpolatedGainCurve & webrtc::InterpolatedGainCurve::operator =(const InterpolatedGainCurve &)
```

Явное объявление · строки 67–67

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009948"></a>

## webrtc::InterpolatedGainCurve::get_stats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/interpolated_gain_curve.h, строка 69 · function

```
Stats webrtc::InterpolatedGainCurve::get_stats() const
```

AST · строки 69–69

```
69 Возвращает stats_
```

<a id="sym-2009949"></a>

## webrtc::InterpolatedGainCurve::LookUpGainToApply

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/interpolated_gain_curve.h, строка 75 · prototype

```
float webrtc::InterpolatedGainCurve::LookUpGainToApply(float input_level) const
```

Комментарий исходника

```
Given a non-negative input level (linear scale), a scalar factor to apply
to a sub-frame is returned.
Levels above kLimiterMaxInputLevelDbFs will be reduced to 0 dBFS
after applying this gain
```

<a id="sym-2009950"></a>

## webrtc::InterpolatedGainCurve::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/interpolated_gain_curve.h, строка 80 · prototype

```
webrtc::InterpolatedGainCurve::FRIEND_TEST_ALL_PREFIXES(GainController2InterpolatedGainCurve,CheckApproximationParams)
```

[Одноимённые определения макроса](macros.md#macro-561)

Комментарий исходника

```
For comparing 'approximation_params_*_' with ones computed by
ComputeInterpolatedGainCurve.
```

<a id="sym-2009951"></a>

## webrtc::InterpolatedGainCurve::RegionLogger::RegionLogger

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/interpolated_gain_curve.h, строка 89 · prototype

```
webrtc::InterpolatedGainCurve::RegionLogger::RegionLogger(absl::string_view identity_histogram_name,absl::string_view knee_histogram_name,absl::string_view limiter_histogram_name,absl::string_view saturation_histogram_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009952"></a>

## webrtc::InterpolatedGainCurve::RegionLogger::~RegionLogger

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/interpolated_gain_curve.h, строка 94 · prototype

```
webrtc::InterpolatedGainCurve::RegionLogger::~RegionLogger()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009953"></a>

## webrtc::InterpolatedGainCurve::RegionLogger::LogRegionStats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/interpolated_gain_curve.h, строка 96 · prototype

```
void webrtc::InterpolatedGainCurve::RegionLogger::LogRegionStats(const InterpolatedGainCurve::Stats & stats) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009954"></a>

## webrtc::InterpolatedGainCurve::UpdateStats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/interpolated_gain_curve.h, строка 99 · prototype

```
void webrtc::InterpolatedGainCurve::UpdateStats(float input_level) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009955"></a>

## webrtc::Limiter::Limiter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/limiter.h, строка 26 · prototype

```
webrtc::Limiter::Limiter(int sample_rate_hz,ApmDataDumper * apm_data_dumper,absl::string_view histogram_name_prefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009956"></a>

## webrtc::Limiter::Limiter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/limiter.h, строка 29 · prototype

```
webrtc::Limiter::Limiter(const Limiter & limiter)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009957"></a>

## webrtc::Limiter::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/limiter.h, строка 30 · prototype

```
Limiter & webrtc::Limiter::operator =(const Limiter & limiter)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009958"></a>

## webrtc::Limiter::~Limiter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/limiter.h, строка 31 · prototype

```
webrtc::Limiter::~Limiter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009959"></a>

## webrtc::Limiter::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/limiter.h, строка 34 · prototype

```
void webrtc::Limiter::Process(AudioFrameView<float> signal)
```

Комментарий исходника

```
Applies limiter and hard-clipping to `signal`.
```

<a id="sym-2009960"></a>

## webrtc::Limiter::GetGainCurveStats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/limiter.h, строка 35 · prototype

```
InterpolatedGainCurve::Stats webrtc::Limiter::GetGainCurveStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009961"></a>

## webrtc::Limiter::SetSampleRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/limiter.h, строка 42 · prototype

```
void webrtc::Limiter::SetSampleRate(int sample_rate_hz)
```

Комментарий исходника

```
Supported rates must be
* supported by FixedDigitalLevelEstimator
* below kMaximalNumberOfSamplesPerChannel*1000/kFrameDurationMs
so that samples_per_channel fit in the
per_sample_scaling_factors_ array.
```

<a id="sym-2009962"></a>

## webrtc::Limiter::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/limiter.h, строка 45 · prototype

```
void webrtc::Limiter::Reset()
```

Комментарий исходника

```
Resets the internal state.
```

<a id="sym-2009963"></a>

## webrtc::Limiter::LastAudioLevel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/limiter.h, строка 47 · prototype

```
float webrtc::Limiter::LastAudioLevel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009964"></a>

## webrtc::LimiterDbGainCurve::LimiterDbGainCurve

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/limiter_db_gain_curve.h, строка 29 · prototype

```
webrtc::LimiterDbGainCurve::LimiterDbGainCurve()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009965"></a>

## webrtc::LimiterDbGainCurve::max_input_level_db

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/limiter_db_gain_curve.h, строка 31 · function

```
double webrtc::LimiterDbGainCurve::max_input_level_db() const
```

AST · строки 31–31

```
31 Возвращает max_input_level_db_
```

<a id="sym-2009966"></a>

## webrtc::LimiterDbGainCurve::max_input_level_linear

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/limiter_db_gain_curve.h, строка 32 · function

```
double webrtc::LimiterDbGainCurve::max_input_level_linear() const
```

AST · строки 32–32

```
32 Возвращает max_input_level_linear_
```

<a id="sym-2009967"></a>

## webrtc::LimiterDbGainCurve::knee_start_linear

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/limiter_db_gain_curve.h, строка 33 · function

```
double webrtc::LimiterDbGainCurve::knee_start_linear() const
```

AST · строки 33–33

```
33 Возвращает knee_start_linear_
```

<a id="sym-2009968"></a>

## webrtc::LimiterDbGainCurve::limiter_start_linear

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/limiter_db_gain_curve.h, строка 34 · function

```
double webrtc::LimiterDbGainCurve::limiter_start_linear() const
```

AST · строки 34–34

```
34 Возвращает limiter_start_linear_
```

<a id="sym-2009969"></a>

## webrtc::LimiterDbGainCurve::GetOutputLevelDbfs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/limiter_db_gain_curve.h, строка 37 · prototype

```
double webrtc::LimiterDbGainCurve::GetOutputLevelDbfs(double input_level_dbfs) const
```

Комментарий исходника

```
These methods can be marked 'constexpr' in C++ 14.
```

<a id="sym-2009970"></a>

## webrtc::LimiterDbGainCurve::GetGainLinear

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/limiter_db_gain_curve.h, строка 38 · prototype

```
double webrtc::LimiterDbGainCurve::GetGainLinear(double input_level_linear) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009971"></a>

## webrtc::LimiterDbGainCurve::GetGainFirstDerivativeLinear

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/limiter_db_gain_curve.h, строка 39 · prototype

```
double webrtc::LimiterDbGainCurve::GetGainFirstDerivativeLinear(double x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009972"></a>

## webrtc::LimiterDbGainCurve::GetGainIntegralLinear

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/limiter_db_gain_curve.h, строка 40 · prototype

```
double webrtc::LimiterDbGainCurve::GetGainIntegralLinear(double x0,double x1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009973"></a>

## webrtc::LimiterDbGainCurve::GetKneeRegionOutputLevelDbfs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/limiter_db_gain_curve.h, строка 43 · prototype

```
double webrtc::LimiterDbGainCurve::GetKneeRegionOutputLevelDbfs(double input_level_dbfs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009974"></a>

## webrtc::LimiterDbGainCurve::GetCompressorRegionOutputLevelDbfs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/limiter_db_gain_curve.h, строка 44 · prototype

```
double webrtc::LimiterDbGainCurve::GetCompressorRegionOutputLevelDbfs(double input_level_dbfs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2009975"></a>

## webrtc::NoiseLevelEstimator::~NoiseLevelEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/noise_level_estimator.h, строка 24 · prototype

```
webrtc::NoiseLevelEstimator::~NoiseLevelEstimator()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2009976"></a>

## webrtc::NoiseLevelEstimator::Analyze

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/noise_level_estimator.h, строка 27 · prototype

```
float webrtc::NoiseLevelEstimator::Analyze(const AudioFrameView<const float> & frame)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2009977"></a>

## webrtc::CreateNoiseFloorEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/noise_level_estimator.h, строка 31 · prototype

```
std::unique_ptr<NoiseLevelEstimator> webrtc::CreateNoiseFloorEstimator(ApmDataDumper * data_dumper)
```

Комментарий исходника

```
Creates a noise level estimator based on noise floor detection.
```

<a id="sym-2009978"></a>

## webrtc::rnn_vad::AutoCorrelationCalculator::AutoCorrelationCalculator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/auto_correlation.h, строка 27 · prototype

```
webrtc::rnn_vad::AutoCorrelationCalculator::AutoCorrelationCalculator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009979"></a>

## webrtc::rnn_vad::AutoCorrelationCalculator::AutoCorrelationCalculator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/auto_correlation.h, строка 28 · prototype

```
webrtc::rnn_vad::AutoCorrelationCalculator::AutoCorrelationCalculator(const AutoCorrelationCalculator &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009980"></a>

## webrtc::rnn_vad::AutoCorrelationCalculator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/auto_correlation.h, строка 29 · prototype

```
AutoCorrelationCalculator & webrtc::rnn_vad::AutoCorrelationCalculator::operator =(const AutoCorrelationCalculator &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009981"></a>

## webrtc::rnn_vad::AutoCorrelationCalculator::~AutoCorrelationCalculator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/auto_correlation.h, строка 31 · prototype

```
webrtc::rnn_vad::AutoCorrelationCalculator::~AutoCorrelationCalculator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009982"></a>

## webrtc::rnn_vad::AutoCorrelationCalculator::ComputeOnPitchBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/auto_correlation.h, строка 35 · prototype

```
void webrtc::rnn_vad::AutoCorrelationCalculator::ComputeOnPitchBuffer(rtc::ArrayView<const float,kBufSize12kHz> pitch_buf,rtc::ArrayView<float,kNumLags12kHz> auto_corr)
```

Комментарий исходника

```
Computes the auto-correlation coefficients for a target pitch interval.
`auto_corr` indexes are inverted lags.
```

<a id="sym-2009983"></a>

## webrtc::rnn_vad::FeaturesExtractor::FeaturesExtractor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/features_extraction.h, строка 29 · prototype

```
webrtc::rnn_vad::FeaturesExtractor::FeaturesExtractor(const AvailableCpuFeatures & cpu_features)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009984"></a>

## webrtc::rnn_vad::FeaturesExtractor::FeaturesExtractor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/features_extraction.h, строка 30 · prototype

```
webrtc::rnn_vad::FeaturesExtractor::FeaturesExtractor(const FeaturesExtractor &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009985"></a>

## webrtc::rnn_vad::FeaturesExtractor::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/features_extraction.h, строка 31 · prototype

```
FeaturesExtractor & webrtc::rnn_vad::FeaturesExtractor::operator =(const FeaturesExtractor &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009986"></a>

## webrtc::rnn_vad::FeaturesExtractor::~FeaturesExtractor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/features_extraction.h, строка 32 · prototype

```
webrtc::rnn_vad::FeaturesExtractor::~FeaturesExtractor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009987"></a>

## webrtc::rnn_vad::FeaturesExtractor::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/features_extraction.h, строка 33 · prototype

```
void webrtc::rnn_vad::FeaturesExtractor::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009988"></a>

## webrtc::rnn_vad::FeaturesExtractor::CheckSilenceComputeFeatures

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/features_extraction.h, строка 38 · prototype

```
bool webrtc::rnn_vad::FeaturesExtractor::CheckSilenceComputeFeatures(rtc::ArrayView<const float,kFrameSize10ms24kHz> samples,rtc::ArrayView<float,kFeatureVectorSize> feature_vector)
```

Комментарий исходника

```
Analyzes the samples, computes the feature vector and returns true if
silence is detected (false if not). When silence is detected,
`feature_vector` is partially written and therefore must not be used to
feed the VAD RNN.
```

<a id="sym-2009989"></a>

## webrtc::rnn_vad::ComputeAndPostProcessLpcCoefficients

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/lp_residual.h, строка 26 · prototype

```
void webrtc::rnn_vad::ComputeAndPostProcessLpcCoefficients(rtc::ArrayView<const float> x,rtc::ArrayView<float,kNumLpcCoefficients> lpc_coeffs)
```

Комментарий исходника

```
Given a frame `x`, computes a post-processed version of LPC coefficients
tailored for pitch estimation.
```

<a id="sym-2009990"></a>

## webrtc::rnn_vad::ComputeLpResidual

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/lp_residual.h, строка 33 · prototype

```
void webrtc::rnn_vad::ComputeLpResidual(rtc::ArrayView<const float,kNumLpcCoefficients> lpc_coeffs,rtc::ArrayView<const float> x,rtc::ArrayView<float> y)
```

Комментарий исходника

```
Computes the LP residual for the input frame `x` and the LPC coefficients
`lpc_coeffs`. `y` and `x` can point to the same array for in-place
computation.
```

<a id="sym-2009991"></a>

## webrtc::rnn_vad::PitchEstimator::PitchEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/pitch_search.h, строка 30 · prototype

```
webrtc::rnn_vad::PitchEstimator::PitchEstimator(const AvailableCpuFeatures & cpu_features)
```

Реализация для этой записи пока не установлена.

<a id="sym-2009992"></a>

## webrtc::rnn_vad::PitchEstimator::PitchEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/pitch_search.h, строка 31 · prototype

```
webrtc::rnn_vad::PitchEstimator::PitchEstimator(const PitchEstimator &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2009993"></a>

## webrtc::rnn_vad::PitchEstimator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/pitch_search.h, строка 32 · prototype

```
PitchEstimator & webrtc::rnn_vad::PitchEstimator::operator =(const PitchEstimator &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2009994"></a>

## webrtc::rnn_vad::PitchEstimator::~PitchEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/pitch_search.h, строка 33 · prototype

```
webrtc::rnn_vad::PitchEstimator::~PitchEstimator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2009995"></a>

## webrtc::rnn_vad::PitchEstimator::Estimate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/pitch_search.h, строка 35 · prototype

```
int webrtc::rnn_vad::PitchEstimator::Estimate(rtc::ArrayView<const float,kBufSize24kHz> pitch_buffer)
```

Комментарий исходника

```
Returns the estimated pitch period at 48 kHz.
```

<a id="sym-2009996"></a>

## webrtc::rnn_vad::PitchEstimator::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/pitch_search.h, строка 38 · prototype

```
webrtc::rnn_vad::PitchEstimator::FRIEND_TEST_ALL_PREFIXES(RnnVadTest,PitchSearchWithinTolerance)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2009997"></a>

## webrtc::rnn_vad::PitchEstimator::GetLastPitchStrengthForTesting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/pitch_search.h, строка 39 · function

```
float webrtc::rnn_vad::PitchEstimator::GetLastPitchStrengthForTesting() const
```

AST · строки 39–41

```
40 Возвращает last_pitch_48kHz_.strength
```

<a id="sym-2009998"></a>

## webrtc::rnn_vad::Decimate2x

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/pitch_search_internal.h, строка 27 · prototype

```
void webrtc::rnn_vad::Decimate2x(rtc::ArrayView<const float,kBufSize24kHz> src,rtc::ArrayView<float,kBufSize12kHz> dst)
```

Комментарий исходника

```
Performs 2x decimation without any anti-aliasing filter.
```

<a id="sym-2009999"></a>

## webrtc::rnn_vad::ComputeSlidingFrameSquareEnergies24kHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/pitch_search_internal.h, строка 67 · prototype

```
void webrtc::rnn_vad::ComputeSlidingFrameSquareEnergies24kHz(rtc::ArrayView<const float,kBufSize24kHz> pitch_buffer,rtc::ArrayView<float,kRefineNumLags24kHz> y_energy,AvailableCpuFeatures cpu_features)
```

Комментарий исходника

```
Computes the sum of squared samples for every sliding frame `y` in the pitch
buffer. The indexes of `y_energy` are inverted lags.
```

<a id="sym-2010000"></a>

## webrtc::rnn_vad::ComputePitchPeriod12kHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/pitch_search_internal.h, строка 81 · prototype

```
CandidatePitchPeriods webrtc::rnn_vad::ComputePitchPeriod12kHz(rtc::ArrayView<const float,kBufSize12kHz> pitch_buffer,rtc::ArrayView<const float,kNumLags12kHz> auto_correlation,AvailableCpuFeatures cpu_features)
```

Комментарий исходника

```
Computes the candidate pitch periods at 12 kHz given a view on the 12 kHz
pitch buffer and the auto-correlation values (having inverted lags as
indexes).
```

