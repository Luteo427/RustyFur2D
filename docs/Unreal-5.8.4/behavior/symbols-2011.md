# Записи 2010001–2011000

[По модулям](README.md) · [Предыдущий том](symbols-2010.md) · [Следующий том](symbols-2012.md)

<a id="sym-2010001"></a>

## webrtc::rnn_vad::ComputePitchPeriod48kHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/pitch_search_internal.h, строка 89 · prototype

```
int webrtc::rnn_vad::ComputePitchPeriod48kHz(rtc::ArrayView<const float,kBufSize24kHz> pitch_buffer,rtc::ArrayView<const float,kRefineNumLags24kHz> y_energy,CandidatePitchPeriods pitch_candidates_24kHz,AvailableCpuFeatures cpu_features)
```

Комментарий исходника

```
Computes the pitch period at 48 kHz given a view on the 24 kHz pitch buffer,
the energies for the sliding frames `y` at 24 kHz and the pitch period
candidates at 24 kHz (encoded as inverted lag).
```

<a id="sym-2010002"></a>

## webrtc::rnn_vad::ComputeExtendedPitchPeriod48kHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/pitch_search_internal.h, строка 104 · prototype

```
PitchInfo webrtc::rnn_vad::ComputeExtendedPitchPeriod48kHz(rtc::ArrayView<const float,kBufSize24kHz> pitch_buffer,rtc::ArrayView<const float,kRefineNumLags24kHz> y_energy,int initial_pitch_period_48kHz,PitchInfo last_pitch_48kHz,AvailableCpuFeatures cpu_features)
```

Комментарий исходника

```
Computes the pitch period at 48 kHz searching in an extended pitch range
given a view on the 24 kHz pitch buffer, the energies for the sliding frames
`y` at 24 kHz, the initial 48 kHz estimation (computed by
`ComputePitchPeriod48kHz()`) and the last estimated pitch.
```

<a id="sym-2010003"></a>

## webrtc::rnn_vad::RingBuffer::RingBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/ring_buffer.h, строка 32 · function

```
webrtc::rnn_vad::RingBuffer::RingBuffer()
```

AST · строки 32–32

```
32 Инициализирует — : tail_(0)
32 Пустое тело функции.
```

<a id="sym-2010004"></a>

## webrtc::rnn_vad::RingBuffer::RingBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/ring_buffer.h, строка 33 · prototype

```
webrtc::rnn_vad::RingBuffer::RingBuffer(const RingBuffer &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010005"></a>

## webrtc::rnn_vad::RingBuffer::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/ring_buffer.h, строка 34 · prototype

```
RingBuffer & webrtc::rnn_vad::RingBuffer::operator =(const RingBuffer &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010006"></a>

## webrtc::rnn_vad::RingBuffer::~RingBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/ring_buffer.h, строка 35 · prototype

```
webrtc::rnn_vad::RingBuffer::~RingBuffer()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2010007"></a>

## webrtc::rnn_vad::RingBuffer::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/ring_buffer.h, строка 37 · function

```
void webrtc::rnn_vad::RingBuffer::Reset()
```

Передаёт управление buffer_.fill с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 37–37

```
37 Вызывает buffer_.fill(0)
```

<a id="sym-2010008"></a>

## webrtc::rnn_vad::RingBuffer::Push

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/ring_buffer.h, строка 39 · function

```
void webrtc::rnn_vad::RingBuffer::Push(rtc::ArrayView<const T,S> new_values)
```

AST · строки 39–44

```
40 Вызывает std::memcpy(buffer_.data() + S * tail_, new_values.data(), S * sizeof(T))
41 Обновляет tail_ операцией += с 1
42 Если (tail_ == N)
43   Записывает в tail_ значение 0
```

<a id="sym-2010009"></a>

## webrtc::rnn_vad::RingBuffer::GetArrayView

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/ring_buffer.h, строка 48 · function

```
rtc::ArrayView<const T,S> webrtc::rnn_vad::RingBuffer::GetArrayView(int delay) const
```

AST · строки 48–55

```
49 Вызывает RTC_DCHECK_LE(0, delay)
50 Вызывает RTC_DCHECK_LT(delay, N)
51 Объявляет — int offset = tail_ - 1 - delay;
52 Если (offset < 0)
53   Обновляет offset операцией += с N
54 Возвращает {buffer_.data() + S * offset, S}
```

<a id="sym-2010010"></a>

## webrtc::rnn_vad::RnnVad::RnnVad

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/rnn.h, строка 33 · prototype

```
webrtc::rnn_vad::RnnVad::RnnVad(const AvailableCpuFeatures & cpu_features)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010011"></a>

## webrtc::rnn_vad::RnnVad::RnnVad

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/rnn.h, строка 34 · prototype

```
webrtc::rnn_vad::RnnVad::RnnVad(const RnnVad &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010012"></a>

## webrtc::rnn_vad::RnnVad::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/rnn.h, строка 35 · prototype

```
RnnVad & webrtc::rnn_vad::RnnVad::operator =(const RnnVad &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010013"></a>

## webrtc::rnn_vad::RnnVad::~RnnVad

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/rnn.h, строка 36 · prototype

```
webrtc::rnn_vad::RnnVad::~RnnVad()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010014"></a>

## webrtc::rnn_vad::RnnVad::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/rnn.h, строка 37 · prototype

```
void webrtc::rnn_vad::RnnVad::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010015"></a>

## webrtc::rnn_vad::RnnVad::ComputeVadProbability

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/rnn.h, строка 40 · prototype

```
float webrtc::rnn_vad::RnnVad::ComputeVadProbability(rtc::ArrayView<const float,kFeatureVectorSize> feature_vector,bool is_silence)
```

Комментарий исходника

```
Observes `feature_vector` and `is_silence`, updates the RNN and returns the
current voice probability.
```

<a id="sym-2010016"></a>

## webrtc::rnn_vad::FullyConnectedLayer::FullyConnectedLayer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/rnn_fc.h, строка 37 · prototype

```
webrtc::rnn_vad::FullyConnectedLayer::FullyConnectedLayer(int input_size,int output_size,rtc::ArrayView<const int8_t> bias,rtc::ArrayView<const int8_t> weights,ActivationFunction activation_function,const AvailableCpuFeatures & cpu_features,absl::string_view layer_name)
```

Комментарий исходника

```
Ctor. `output_size` cannot be greater than `kFullyConnectedLayerMaxUnits`.
```

<a id="sym-2010017"></a>

## webrtc::rnn_vad::FullyConnectedLayer::FullyConnectedLayer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/rnn_fc.h, строка 44 · prototype

```
webrtc::rnn_vad::FullyConnectedLayer::FullyConnectedLayer(const FullyConnectedLayer &)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010018"></a>

## webrtc::rnn_vad::FullyConnectedLayer::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/rnn_fc.h, строка 45 · prototype

```
FullyConnectedLayer & webrtc::rnn_vad::FullyConnectedLayer::operator =(const FullyConnectedLayer &)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010019"></a>

## webrtc::rnn_vad::FullyConnectedLayer::~FullyConnectedLayer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/rnn_fc.h, строка 46 · prototype

```
webrtc::rnn_vad::FullyConnectedLayer::~FullyConnectedLayer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010020"></a>

## webrtc::rnn_vad::FullyConnectedLayer::input_size

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/rnn_fc.h, строка 49 · function

```
int webrtc::rnn_vad::FullyConnectedLayer::input_size() const
```

AST · строки 49–49

```
49 Возвращает input_size_
```

<a id="sym-2010021"></a>

## webrtc::rnn_vad::FullyConnectedLayer::data

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/rnn_fc.h, строка 51 · function

```
const float * webrtc::rnn_vad::FullyConnectedLayer::data() const
```

Возвращает результат output_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает output_.data()
```

<a id="sym-2010022"></a>

## webrtc::rnn_vad::FullyConnectedLayer::size

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/rnn_fc.h, строка 53 · function

```
int webrtc::rnn_vad::FullyConnectedLayer::size() const
```

AST · строки 53–53

```
53 Возвращает output_size_
```

<a id="sym-2010023"></a>

## webrtc::rnn_vad::FullyConnectedLayer::ComputeOutput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/rnn_fc.h, строка 56 · prototype

```
void webrtc::rnn_vad::FullyConnectedLayer::ComputeOutput(rtc::ArrayView<const float> input)
```

Комментарий исходника

```
Computes the fully-connected layer output.
```

<a id="sym-2010024"></a>

## webrtc::rnn_vad::GatedRecurrentLayer::GatedRecurrentLayer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/rnn_gru.h, строка 33 · prototype

```
webrtc::rnn_vad::GatedRecurrentLayer::GatedRecurrentLayer(int input_size,int output_size,rtc::ArrayView<const int8_t> bias,rtc::ArrayView<const int8_t> weights,rtc::ArrayView<const int8_t> recurrent_weights,const AvailableCpuFeatures & cpu_features,absl::string_view layer_name)
```

Комментарий исходника

```
Ctor. `output_size` cannot be greater than `kGruLayerMaxUnits`.
```

<a id="sym-2010025"></a>

## webrtc::rnn_vad::GatedRecurrentLayer::GatedRecurrentLayer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/rnn_gru.h, строка 40 · prototype

```
webrtc::rnn_vad::GatedRecurrentLayer::GatedRecurrentLayer(const GatedRecurrentLayer &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010026"></a>

## webrtc::rnn_vad::GatedRecurrentLayer::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/rnn_gru.h, строка 41 · prototype

```
GatedRecurrentLayer & webrtc::rnn_vad::GatedRecurrentLayer::operator =(const GatedRecurrentLayer &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010027"></a>

## webrtc::rnn_vad::GatedRecurrentLayer::~GatedRecurrentLayer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/rnn_gru.h, строка 42 · prototype

```
webrtc::rnn_vad::GatedRecurrentLayer::~GatedRecurrentLayer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010028"></a>

## webrtc::rnn_vad::GatedRecurrentLayer::input_size

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/rnn_gru.h, строка 45 · function

```
int webrtc::rnn_vad::GatedRecurrentLayer::input_size() const
```

AST · строки 45–45

```
45 Возвращает input_size_
```

<a id="sym-2010029"></a>

## webrtc::rnn_vad::GatedRecurrentLayer::data

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/rnn_gru.h, строка 47 · function

```
const float * webrtc::rnn_vad::GatedRecurrentLayer::data() const
```

Возвращает результат state_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает state_.data()
```

<a id="sym-2010030"></a>

## webrtc::rnn_vad::GatedRecurrentLayer::size

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/rnn_gru.h, строка 49 · function

```
int webrtc::rnn_vad::GatedRecurrentLayer::size() const
```

AST · строки 49–49

```
49 Возвращает output_size_
```

<a id="sym-2010031"></a>

## webrtc::rnn_vad::GatedRecurrentLayer::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/rnn_gru.h, строка 52 · prototype

```
void webrtc::rnn_vad::GatedRecurrentLayer::Reset()
```

Комментарий исходника

```
Resets the GRU state.
```

<a id="sym-2010032"></a>

## webrtc::rnn_vad::GatedRecurrentLayer::ComputeOutput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/rnn_gru.h, строка 54 · prototype

```
void webrtc::rnn_vad::GatedRecurrentLayer::ComputeOutput(rtc::ArrayView<const float> input)
```

Комментарий исходника

```
Computes the recurrent layer output and updates the status.
```

<a id="sym-2010033"></a>

## webrtc::rnn_vad::SequenceBuffer::SequenceBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/sequence_buffer.h, строка 41 · function

```
webrtc::rnn_vad::SequenceBuffer::SequenceBuffer()
```

AST · строки 41–44

```
41 Инициализирует — : buffer_(S)
42 Вызывает RTC_DCHECK_EQ(S, buffer_.size())
43 Вызывает Reset()
```

<a id="sym-2010034"></a>

## webrtc::rnn_vad::SequenceBuffer::SequenceBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/sequence_buffer.h, строка 45 · prototype

```
webrtc::rnn_vad::SequenceBuffer::SequenceBuffer(const SequenceBuffer &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010035"></a>

## webrtc::rnn_vad::SequenceBuffer::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/sequence_buffer.h, строка 46 · prototype

```
SequenceBuffer & webrtc::rnn_vad::SequenceBuffer::operator =(const SequenceBuffer &)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010036"></a>

## webrtc::rnn_vad::SequenceBuffer::~SequenceBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/sequence_buffer.h, строка 47 · prototype

```
webrtc::rnn_vad::SequenceBuffer::~SequenceBuffer()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2010037"></a>

## webrtc::rnn_vad::SequenceBuffer::size

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/sequence_buffer.h, строка 48 · function

```
int webrtc::rnn_vad::SequenceBuffer::size() const
```

AST · строки 48–48

```
48 Возвращает S
```

<a id="sym-2010038"></a>

## webrtc::rnn_vad::SequenceBuffer::chunks_size

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/sequence_buffer.h, строка 49 · function

```
int webrtc::rnn_vad::SequenceBuffer::chunks_size() const
```

AST · строки 49–49

```
49 Возвращает N
```

<a id="sym-2010039"></a>

## webrtc::rnn_vad::SequenceBuffer::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/sequence_buffer.h, строка 51 · function

```
void webrtc::rnn_vad::SequenceBuffer::Reset()
```

AST · строки 51–51

```
51 Вызывает std::fill(buffer_.begin(), buffer_.end(), 0)
```

<a id="sym-2010040"></a>

## webrtc::rnn_vad::SequenceBuffer::GetBufferView

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/sequence_buffer.h, строка 53 · function

```
rtc::ArrayView<const T,S> webrtc::rnn_vad::SequenceBuffer::GetBufferView() const
```

AST · строки 53–55

```
54 Возвращает {buffer_.data(), S}
```

<a id="sym-2010041"></a>

## webrtc::rnn_vad::SequenceBuffer::GetMostRecentValuesView

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/sequence_buffer.h, строка 57 · function

```
rtc::ArrayView<const T,M> webrtc::rnn_vad::SequenceBuffer::GetMostRecentValuesView() const
```

AST · строки 57–62

```
58 Операция — static_assert(M <= S, "The number of most recent values cannot be larger than the " "sequence buffer size.");
61 Возвращает {buffer_.data() + S - M, M}
```

<a id="sym-2010042"></a>

## webrtc::rnn_vad::SequenceBuffer::Push

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/sequence_buffer.h, строка 64 · function

```
void webrtc::rnn_vad::SequenceBuffer::Push(rtc::ArrayView<const T,N> new_values)
```

AST · строки 64–70

```
66 Если (S > N)
67   Вызывает std::memmove(buffer_.data(), buffer_.data() + N, (S - N) * sizeof(T))
69 Вызывает std::memcpy(buffer_.data() + S - N, new_values.data(), N * sizeof(T))
```

<a id="sym-2010043"></a>

## webrtc::rnn_vad::SpectralFeaturesExtractor::SpectralFeaturesExtractor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/spectral_features.h, строка 32 · prototype

```
webrtc::rnn_vad::SpectralFeaturesExtractor::SpectralFeaturesExtractor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010044"></a>

## webrtc::rnn_vad::SpectralFeaturesExtractor::SpectralFeaturesExtractor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/spectral_features.h, строка 33 · prototype

```
webrtc::rnn_vad::SpectralFeaturesExtractor::SpectralFeaturesExtractor(const SpectralFeaturesExtractor &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010045"></a>

## webrtc::rnn_vad::SpectralFeaturesExtractor::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/spectral_features.h, строка 34 · prototype

```
SpectralFeaturesExtractor & webrtc::rnn_vad::SpectralFeaturesExtractor::operator =(const SpectralFeaturesExtractor &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010046"></a>

## webrtc::rnn_vad::SpectralFeaturesExtractor::~SpectralFeaturesExtractor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/spectral_features.h, строка 36 · prototype

```
webrtc::rnn_vad::SpectralFeaturesExtractor::~SpectralFeaturesExtractor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010047"></a>

## webrtc::rnn_vad::SpectralFeaturesExtractor::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/spectral_features.h, строка 38 · prototype

```
void webrtc::rnn_vad::SpectralFeaturesExtractor::Reset()
```

Комментарий исходника

```
Resets the internal state of the feature extractor.
```

<a id="sym-2010048"></a>

## webrtc::rnn_vad::SpectralFeaturesExtractor::CheckSilenceComputeFeatures

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/spectral_features.h, строка 42 · prototype

```
bool webrtc::rnn_vad::SpectralFeaturesExtractor::CheckSilenceComputeFeatures(rtc::ArrayView<const float,kFrameSize20ms24kHz> reference_frame,rtc::ArrayView<const float,kFrameSize20ms24kHz> lagged_frame,rtc::ArrayView<float,kNumBands-kNumLowerBands> higher_bands_cepstrum,rtc::ArrayView<float,kNumLowerBands> average,rtc::ArrayView<float,kNumLowerBands> first_derivative,rtc::ArrayView<float,kNumLowerBands> second_derivative,rtc::ArrayView<float,kNumLowerBands> bands_cross_corr,float * variability)
```

Комментарий исходника

```
Analyzes a pair of reference and lagged frames from the pitch buffer,
detects silence and computes features. If silence is detected, the output
is neither computed nor written.
```

<a id="sym-2010049"></a>

## webrtc::rnn_vad::SpectralFeaturesExtractor::ComputeAvgAndDerivatives

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/spectral_features.h, строка 53 · prototype

```
void webrtc::rnn_vad::SpectralFeaturesExtractor::ComputeAvgAndDerivatives(rtc::ArrayView<float,kNumLowerBands> average,rtc::ArrayView<float,kNumLowerBands> first_derivative,rtc::ArrayView<float,kNumLowerBands> second_derivative) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010050"></a>

## webrtc::rnn_vad::SpectralFeaturesExtractor::ComputeNormalizedCepstralCorrelation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/spectral_features.h, строка 57 · prototype

```
void webrtc::rnn_vad::SpectralFeaturesExtractor::ComputeNormalizedCepstralCorrelation(rtc::ArrayView<float,kNumLowerBands> bands_cross_corr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010051"></a>

## webrtc::rnn_vad::SpectralFeaturesExtractor::ComputeVariability

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/spectral_features.h, строка 59 · prototype

```
float webrtc::rnn_vad::SpectralFeaturesExtractor::ComputeVariability() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010052"></a>

## webrtc::rnn_vad::GetOpusScaleNumBins24kHz20ms

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/spectral_features_internal.h, строка 36 · function

```
std::array<int,kOpusBands24kHz-1> webrtc::rnn_vad::GetOpusScaleNumBins24kHz20ms()
```

AST · строки 36–38

```
37 Возвращает {4, 4, 4, 4, 4, 4, 4, 4, 8, 8, 8, 8, 16, 16, 16, 24, 24, 32, 48}
```

<a id="sym-2010053"></a>

## webrtc::rnn_vad::SpectralCorrelator::SpectralCorrelator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/spectral_features_internal.h, строка 47 · prototype

```
webrtc::rnn_vad::SpectralCorrelator::SpectralCorrelator()
```

Комментарий исходника

```
Ctor.
```

<a id="sym-2010054"></a>

## webrtc::rnn_vad::SpectralCorrelator::SpectralCorrelator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/spectral_features_internal.h, строка 48 · prototype

```
webrtc::rnn_vad::SpectralCorrelator::SpectralCorrelator(const SpectralCorrelator &)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010055"></a>

## webrtc::rnn_vad::SpectralCorrelator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/spectral_features_internal.h, строка 49 · prototype

```
SpectralCorrelator & webrtc::rnn_vad::SpectralCorrelator::operator =(const SpectralCorrelator &)
```

Явное объявление · строки 49–49

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010056"></a>

## webrtc::rnn_vad::SpectralCorrelator::~SpectralCorrelator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/spectral_features_internal.h, строка 50 · prototype

```
webrtc::rnn_vad::SpectralCorrelator::~SpectralCorrelator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010057"></a>

## webrtc::rnn_vad::SpectralCorrelator::ComputeAutoCorrelation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/spectral_features_internal.h, строка 57 · prototype

```
void webrtc::rnn_vad::SpectralCorrelator::ComputeAutoCorrelation(rtc::ArrayView<const float> x,rtc::ArrayView<float,kOpusBands24kHz> auto_corr) const
```

Комментарий исходника

```
Computes the band-wise spectral auto-correlations.
`x` must:
- have size equal to `kFrameSize20ms24kHz`;
- be encoded as vectors of interleaved real-complex FFT coefficients
where x[1] = y[1] = 0 (the Nyquist frequency coefficient is omitted).
```

<a id="sym-2010058"></a>

## webrtc::rnn_vad::SpectralCorrelator::ComputeCrossCorrelation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/spectral_features_internal.h, строка 66 · prototype

```
void webrtc::rnn_vad::SpectralCorrelator::ComputeCrossCorrelation(rtc::ArrayView<const float> x,rtc::ArrayView<const float> y,rtc::ArrayView<float,kOpusBands24kHz> cross_corr) const
```

Комментарий исходника

```
Computes the band-wise spectral cross-correlations.
`x` and `y` must:
- have size equal to `kFrameSize20ms24kHz`;
- be encoded as vectors of interleaved real-complex FFT coefficients where
x[1] = y[1] = 0 (the Nyquist frequency coefficient is omitted).
```

<a id="sym-2010059"></a>

## webrtc::rnn_vad::ComputeSmoothedLogMagnitudeSpectrum

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/spectral_features_internal.h, строка 79 · prototype

```
void webrtc::rnn_vad::ComputeSmoothedLogMagnitudeSpectrum(rtc::ArrayView<const float> bands_energy,rtc::ArrayView<float,kNumBands> log_bands_energy)
```

Комментарий исходника

```
TODO(bugs.webrtc.org/10480): Move to anonymous namespace in
spectral_features.cc. Given a vector of Opus-bands energy coefficients,
computes the log magnitude spectrum applying smoothing both over time and
over frequency. Declared here for unit testing.
```

<a id="sym-2010060"></a>

## webrtc::rnn_vad::ComputeDctTable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/spectral_features_internal.h, строка 86 · prototype

```
std::array<float,kNumBands * kNumBands> webrtc::rnn_vad::ComputeDctTable()
```

Комментарий исходника

```
TODO(bugs.webrtc.org/10480): Move to anonymous namespace in
spectral_features.cc. Creates a DCT table for arrays having size equal to
`kNumBands`. Declared here for unit testing.
```

<a id="sym-2010061"></a>

## webrtc::rnn_vad::ComputeDct

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/spectral_features_internal.h, строка 93 · prototype

```
void webrtc::rnn_vad::ComputeDct(rtc::ArrayView<const float> in,rtc::ArrayView<const float,kNumBands * kNumBands> dct_table,rtc::ArrayView<float> out)
```

Комментарий исходника

```
TODO(bugs.webrtc.org/10480): Move to anonymous namespace in
spectral_features.cc. Computes DCT for `in` given a pre-computed DCT table.
In-place computation is not allowed and `out` can be smaller than `in` in
order to only compute the first DCT coefficients. Declared here for unit
testing.
```

<a id="sym-2010062"></a>

## webrtc::rnn_vad::SymmetricMatrixBuffer::SymmetricMatrixBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/symmetric_matrix_buffer.h, строка 38 · prototype

```
webrtc::rnn_vad::SymmetricMatrixBuffer::SymmetricMatrixBuffer()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2010063"></a>

## webrtc::rnn_vad::SymmetricMatrixBuffer::SymmetricMatrixBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/symmetric_matrix_buffer.h, строка 39 · prototype

```
webrtc::rnn_vad::SymmetricMatrixBuffer::SymmetricMatrixBuffer(const SymmetricMatrixBuffer &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010064"></a>

## webrtc::rnn_vad::SymmetricMatrixBuffer::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/symmetric_matrix_buffer.h, строка 40 · prototype

```
SymmetricMatrixBuffer & webrtc::rnn_vad::SymmetricMatrixBuffer::operator =(const SymmetricMatrixBuffer &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010065"></a>

## webrtc::rnn_vad::SymmetricMatrixBuffer::~SymmetricMatrixBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/symmetric_matrix_buffer.h, строка 41 · prototype

```
webrtc::rnn_vad::SymmetricMatrixBuffer::~SymmetricMatrixBuffer()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2010066"></a>

## webrtc::rnn_vad::SymmetricMatrixBuffer::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/symmetric_matrix_buffer.h, строка 43 · function

```
void webrtc::rnn_vad::SymmetricMatrixBuffer::Reset()
```

AST · строки 43–47

```
44 Операция — static_assert(std::is_arithmetic<T>::value, "Integral or floating point required.");
46 Вызывает buf_.fill(0)
```

<a id="sym-2010067"></a>

## webrtc::rnn_vad::SymmetricMatrixBuffer::Push

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/symmetric_matrix_buffer.h, строка 54 · function

```
void webrtc::rnn_vad::SymmetricMatrixBuffer::Push(rtc::ArrayView<T,S-1> values)
```

AST · строки 54–65

```
57 Вызывает std::memmove(buf_.data(), buf_.data() + S, (buf_.size() - S) * sizeof(T))
59 Цикл — for (int i = 0; rtc::SafeLt(i, values.size()); ++i)
60   Объявляет — const int index = (S - 1 - i) * (S - 1) - 1;
61   Вызывает RTC_DCHECK_GE(index, 0)
62   Вызывает RTC_DCHECK_LT(index, buf_.size())
63   Записывает в buf_[index] значение values[i]
```

<a id="sym-2010068"></a>

## webrtc::rnn_vad::SymmetricMatrixBuffer::GetValue

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/symmetric_matrix_buffer.h, строка 69 · function

```
T webrtc::rnn_vad::SymmetricMatrixBuffer::GetValue(int delay1,int delay2) const
```

AST · строки 69–83

```
70 Объявляет — int row = S - 1 - delay1;
71 Объявляет — int col = S - 1 - delay2;
72 Операция — RTC_DCHECK_NE(row, col) << "The diagonal cannot be accessed."
73 Если (row > col)
74   Вызывает std::swap(row, col)
75 Вызывает RTC_DCHECK_LE(0, row)
76 Операция — RTC_DCHECK_LT(row, S - 1) << "Not enforcing row < col and row != col."
77 Операция — RTC_DCHECK_LE(1, col) << "Not enforcing row < col and row != col."
78 Вызывает RTC_DCHECK_LT(col, S)
79 Объявляет — const int index = row * (S - 1) + (col - 1);
80 Вызывает RTC_DCHECK_LE(0, index)
81 Вызывает RTC_DCHECK_LT(index, buf_.size())
82 Возвращает buf_[index]
```

<a id="sym-2010069"></a>

## webrtc::rnn_vad::ExpectEqualFloatArray

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/test_utils.h, строка 32 · prototype

```
void webrtc::rnn_vad::ExpectEqualFloatArray(rtc::ArrayView<const float> expected,rtc::ArrayView<const float> computed)
```

Комментарий исходника

```
Fails for every pair from two equally sized rtc::ArrayView<float> views such
that the values in the pair do not match.
```

<a id="sym-2010070"></a>

## webrtc::rnn_vad::ExpectNearAbsolute

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/test_utils.h, строка 37 · prototype

```
void webrtc::rnn_vad::ExpectNearAbsolute(rtc::ArrayView<const float> expected,rtc::ArrayView<const float> computed,float tolerance)
```

Комментарий исходника

```
Fails for every pair from two equally sized rtc::ArrayView<float> views such
that their absolute error is above a given threshold.
```

<a id="sym-2010071"></a>

## webrtc::rnn_vad::FileReader::~FileReader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/test_utils.h, строка 44 · prototype

```
webrtc::rnn_vad::FileReader::~FileReader()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2010072"></a>

## webrtc::rnn_vad::FileReader::size

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/test_utils.h, строка 46 · prototype

```
int webrtc::rnn_vad::FileReader::size() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010073"></a>

## webrtc::rnn_vad::FileReader::ReadChunk

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/test_utils.h, строка 52 · prototype

```
bool webrtc::rnn_vad::FileReader::ReadChunk(rtc::ArrayView<float> dst)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010074"></a>

## webrtc::rnn_vad::FileReader::ReadValue

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/test_utils.h, строка 57 · prototype

```
bool webrtc::rnn_vad::FileReader::ReadValue(float & dst)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010075"></a>

## webrtc::rnn_vad::FileReader::SeekForward

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/test_utils.h, строка 59 · prototype

```
void webrtc::rnn_vad::FileReader::SeekForward(int hop)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010076"></a>

## webrtc::rnn_vad::FileReader::SeekBeginning

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/test_utils.h, строка 61 · prototype

```
void webrtc::rnn_vad::FileReader::SeekBeginning()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010077"></a>

## webrtc::rnn_vad::CreatePcmSamplesReader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/test_utils.h, строка 73 · prototype

```
std::unique_ptr<FileReader> webrtc::rnn_vad::CreatePcmSamplesReader()
```

Комментарий исходника

```
Creates a reader for the PCM S16 samples file.
```

<a id="sym-2010078"></a>

## webrtc::rnn_vad::CreatePitchBuffer24kHzReader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/test_utils.h, строка 76 · prototype

```
ChunksFileReader webrtc::rnn_vad::CreatePitchBuffer24kHzReader()
```

Комментарий исходника

```
Creates a reader for the 24 kHz pitch buffer test data.
```

<a id="sym-2010079"></a>

## webrtc::rnn_vad::CreateLpResidualAndPitchInfoReader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/test_utils.h, строка 79 · prototype

```
ChunksFileReader webrtc::rnn_vad::CreateLpResidualAndPitchInfoReader()
```

Комментарий исходника

```
Creates a reader for the LP residual and pitch information test data.
```

<a id="sym-2010080"></a>

## webrtc::rnn_vad::CreateGruInputReader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/test_utils.h, строка 82 · prototype

```
std::unique_ptr<FileReader> webrtc::rnn_vad::CreateGruInputReader()
```

Комментарий исходника

```
Creates a reader for the sequence of GRU input vectors.
```

<a id="sym-2010081"></a>

## webrtc::rnn_vad::CreateVadProbsReader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/test_utils.h, строка 85 · prototype

```
std::unique_ptr<FileReader> webrtc::rnn_vad::CreateVadProbsReader()
```

Комментарий исходника

```
Creates a reader for the VAD probabilities test data.
```

<a id="sym-2010082"></a>

## webrtc::rnn_vad::PitchTestData::PitchTestData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/test_utils.h, строка 91 · prototype

```
webrtc::rnn_vad::PitchTestData::PitchTestData()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010083"></a>

## webrtc::rnn_vad::PitchTestData::~PitchTestData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/test_utils.h, строка 92 · prototype

```
webrtc::rnn_vad::PitchTestData::~PitchTestData()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010084"></a>

## webrtc::rnn_vad::PitchTestData::PitchBuffer24kHzView

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/test_utils.h, строка 93 · function

```
rtc::ArrayView<const float,kBufSize24kHz> webrtc::rnn_vad::PitchTestData::PitchBuffer24kHzView() const
```

AST · строки 93–95

```
94 Возвращает pitch_buffer_24k_
```

<a id="sym-2010085"></a>

## webrtc::rnn_vad::PitchTestData::SquareEnergies24kHzView

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/test_utils.h, строка 96 · function

```
rtc::ArrayView<const float,kRefineNumLags24kHz> webrtc::rnn_vad::PitchTestData::SquareEnergies24kHzView() const
```

AST · строки 96–99

```
98 Возвращает square_energies_24k_
```

<a id="sym-2010086"></a>

## webrtc::rnn_vad::PitchTestData::AutoCorrelation12kHzView

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/test_utils.h, строка 100 · function

```
rtc::ArrayView<const float,kNumLags12kHz> webrtc::rnn_vad::PitchTestData::AutoCorrelation12kHzView() const
```

AST · строки 100–102

```
101 Возвращает auto_correlation_12k_
```

<a id="sym-2010087"></a>

## webrtc::rnn_vad::FileWriter::FileWriter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/test_utils.h, строка 113 · function

```
webrtc::rnn_vad::FileWriter::FileWriter(absl::string_view file_path)
```

AST · строки 113–114

```
114 Инициализирует — : os_(std::string(file_path), std::ios::binary)
114 Пустое тело функции.
```

<a id="sym-2010088"></a>

## webrtc::rnn_vad::FileWriter::FileWriter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/test_utils.h, строка 115 · prototype

```
webrtc::rnn_vad::FileWriter::FileWriter(const FileWriter &)
```

Явное объявление · строки 115–115

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010089"></a>

## webrtc::rnn_vad::FileWriter::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/test_utils.h, строка 116 · prototype

```
FileWriter & webrtc::rnn_vad::FileWriter::operator =(const FileWriter &)
```

Явное объявление · строки 116–116

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010090"></a>

## webrtc::rnn_vad::FileWriter::~FileWriter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/test_utils.h, строка 117 · prototype

```
webrtc::rnn_vad::FileWriter::~FileWriter()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2010091"></a>

## webrtc::rnn_vad::FileWriter::WriteChunk

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/test_utils.h, строка 118 · function

```
void webrtc::rnn_vad::FileWriter::WriteChunk(rtc::ArrayView<const float> value)
```

AST · строки 118–121

```
119 Объявляет — const std::streamsize bytes_to_write = value.size() * sizeof(float);
120 Вызывает os_.write(reinterpret_cast<const char*>(value.data()), bytes_to_write)
```

<a id="sym-2010092"></a>

## webrtc::rnn_vad::VectorMath::VectorMath

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/vector_math.h, строка 39 · function

```
webrtc::rnn_vad::VectorMath::VectorMath(AvailableCpuFeatures cpu_features)
```

AST · строки 39–40

```
40 Инициализирует — : cpu_features_(cpu_features)
40 Пустое тело функции.
```

<a id="sym-2010093"></a>

## webrtc::rnn_vad::VectorMath::DotProduct

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/vector_math.h, строка 43 · function

```
float webrtc::rnn_vad::VectorMath::DotProduct(rtc::ArrayView<const float> x,rtc::ArrayView<const float> y) const
```

AST · строки 43–102

```
45 Вызывает RTC_DCHECK_EQ(x.size(), y.size())
46 Ветка препроцессора — #if defined(WEBRTC_ARCH_X86_FAMILY)
47   Если (cpu_features_.avx2)
48     Возвращает DotProductAvx2(x, y)
49   Иначе
49     Если (cpu_features_.sse2)
50       Объявляет — __m128 accumulator = _mm_setzero_ps();
51       Объявляет — constexpr int kBlockSizeLog2 = 2;
52       Объявляет — constexpr int kBlockSize = 1 << kBlockSizeLog2;
53       Объявляет — const int incomplete_block_index = (x.size() >> kBlockSizeLog2) << kBlockSizeLog2;
55       Цикл — for (int i = 0; i < incomplete_block_index; i += kBlockSize)
56         Вызывает RTC_DCHECK_LE(i + kBlockSize, x.size())
57         Объявляет — const __m128 x_i = _mm_loadu_ps(&x[i]);
58         Объявляет — const __m128 y_i = _mm_loadu_ps(&y[i]);
60         Объявляет — const __m128 z_j = _mm_mul_ps(x_i, y_i);
61         Записывает в accumulator значение _mm_add_ps(accumulator, z_j)
64       Объявляет — __m128 high = _mm_movehl_ps(accumulator, accumulator);
65       Записывает в accumulator значение _mm_add_ps(accumulator, high)
66       Записывает в high значение _mm_shuffle_ps(accumulator, accumulator, 1)
67       Записывает в accumulator значение _mm_add_ps(accumulator, high)
68       Объявляет — float dot_product = _mm_cvtss_f32(accumulator);
70       Цикл — for (int i = incomplete_block_index; i < rtc::dchecked_cast<int>(x.size()); ++i)
72         Обновляет dot_product операцией += с x[i] * y[i]
74       Возвращает dot_product
76   Ветка препроцессора — #elif defined(WEBRTC_HAS_NEON) && defined(WEBRTC_ARCH_ARM64)
77     Если (cpu_features_.neon)
78       Объявляет — float32x4_t accumulator = vdupq_n_f32(0.f);
79       Объявляет — constexpr int kBlockSizeLog2 = 2;
80       Объявляет — constexpr int kBlockSize = 1 << kBlockSizeLog2;
81       Объявляет — const int incomplete_block_index = (x.size() >> kBlockSizeLog2) << kBlockSizeLog2;
83       Цикл — for (int i = 0; i < incomplete_block_index; i += kBlockSize)
84         Вызывает RTC_DCHECK_LE(i + kBlockSize, x.size())
85         Объявляет — const float32x4_t x_i = vld1q_f32(&x[i]);
86         Объявляет — const float32x4_t y_i = vld1q_f32(&y[i]);
87         Записывает в accumulator значение vfmaq_f32(accumulator, x_i, y_i)
90       Объявляет — const float32x2_t tmp = vpadd_f32(vget_low_f32(accumulator), vget_high_f32(accumulator));
92       Объявляет — float dot_product = vget_lane_f32(vpadd_f32(tmp, vrev64_f32(tmp)), 0);
94       Цикл — for (int i = incomplete_block_index; i < rtc::dchecked_cast<int>(x.size()); ++i)
96         Обновляет dot_product операцией += с x[i] * y[i]
98       Возвращает dot_product
101 Возвращает std::inner_product(x.begin(), x.end(), y.begin(), 0.f)
```

<a id="sym-2010094"></a>

## webrtc::rnn_vad::VectorMath::DotProductAvx2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/rnn_vad/vector_math.h, строка 105 · prototype

```
float webrtc::rnn_vad::VectorMath::DotProductAvx2(rtc::ArrayView<const float> x,rtc::ArrayView<const float> y) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 48](symbols-2011.md#sym-2010093)

<a id="sym-2010095"></a>

## webrtc::SaturationProtector::~SaturationProtector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/saturation_protector.h, строка 23 · prototype

```
webrtc::SaturationProtector::~SaturationProtector()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2010096"></a>

## webrtc::SaturationProtector::HeadroomDb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/saturation_protector.h, строка 26 · prototype

```
float webrtc::SaturationProtector::HeadroomDb()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010097"></a>

## webrtc::SaturationProtector::Analyze

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/saturation_protector.h, строка 30 · prototype

```
void webrtc::SaturationProtector::Analyze(float speech_probability,float peak_dbfs,float speech_level_dbfs)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010098"></a>

## webrtc::SaturationProtector::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/saturation_protector.h, строка 35 · prototype

```
void webrtc::SaturationProtector::Reset()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010099"></a>

## webrtc::CreateSaturationProtector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/saturation_protector.h, строка 39 · prototype

```
std::unique_ptr<SaturationProtector> webrtc::CreateSaturationProtector(float initial_headroom_db,int adjacent_speech_frames_threshold,ApmDataDumper * apm_data_dumper)
```

Комментарий исходника

```
Creates a saturation protector that starts at `initial_headroom_db`.
```

<a id="sym-2010100"></a>

## webrtc::SaturationProtectorBuffer::SaturationProtectorBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/saturation_protector_buffer.h, строка 25 · prototype

```
webrtc::SaturationProtectorBuffer::SaturationProtectorBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010101"></a>

## webrtc::SaturationProtectorBuffer::~SaturationProtectorBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/saturation_protector_buffer.h, строка 26 · prototype

```
webrtc::SaturationProtectorBuffer::~SaturationProtectorBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010102"></a>

## webrtc::SaturationProtectorBuffer::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/saturation_protector_buffer.h, строка 28 · prototype

```
bool webrtc::SaturationProtectorBuffer::operator ==(const SaturationProtectorBuffer & b) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010103"></a>

## webrtc::SaturationProtectorBuffer::operator !=

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/saturation_protector_buffer.h, строка 29 · function

```
bool webrtc::SaturationProtectorBuffer::operator !=(const SaturationProtectorBuffer & b) const
```

AST · строки 29–31

```
30 Возвращает !(*this == b)
```

<a id="sym-2010104"></a>

## webrtc::SaturationProtectorBuffer::Capacity

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/saturation_protector_buffer.h, строка 34 · prototype

```
int webrtc::SaturationProtectorBuffer::Capacity() const
```

Комментарий исходника

```
Maximum number of values that the buffer can contain.
```

<a id="sym-2010105"></a>

## webrtc::SaturationProtectorBuffer::Size

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/saturation_protector_buffer.h, строка 37 · prototype

```
int webrtc::SaturationProtectorBuffer::Size() const
```

Комментарий исходника

```
Number of values in the buffer.
```

<a id="sym-2010106"></a>

## webrtc::SaturationProtectorBuffer::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/saturation_protector_buffer.h, строка 39 · prototype

```
void webrtc::SaturationProtectorBuffer::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010107"></a>

## webrtc::SaturationProtectorBuffer::PushBack

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/saturation_protector_buffer.h, строка 42 · prototype

```
void webrtc::SaturationProtectorBuffer::PushBack(float v)
```

Комментарий исходника

```
Pushes back `v`. If the buffer is full, the oldest value is replaced.
```

<a id="sym-2010108"></a>

## webrtc::SaturationProtectorBuffer::Front

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/saturation_protector_buffer.h, строка 46 · prototype

```
absl::optional<float> webrtc::SaturationProtectorBuffer::Front() const
```

Комментарий исходника

```
Returns the oldest item in the buffer. Returns an empty value if the
buffer is empty.
```

<a id="sym-2010109"></a>

## webrtc::SaturationProtectorBuffer::FrontIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/saturation_protector_buffer.h, строка 49 · prototype

```
int webrtc::SaturationProtectorBuffer::FrontIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010110"></a>

## webrtc::SpeechLevelEstimator::SpeechLevelEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/speech_level_estimator.h, строка 29 · prototype

```
webrtc::SpeechLevelEstimator::SpeechLevelEstimator(ApmDataDumper * apm_data_dumper,const AudioProcessing::Config::GainController2::AdaptiveDigital & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010111"></a>

## webrtc::SpeechLevelEstimator::SpeechLevelEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/speech_level_estimator.h, строка 32 · prototype

```
webrtc::SpeechLevelEstimator::SpeechLevelEstimator(const SpeechLevelEstimator &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010112"></a>

## webrtc::SpeechLevelEstimator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/speech_level_estimator.h, строка 33 · prototype

```
SpeechLevelEstimator & webrtc::SpeechLevelEstimator::operator =(const SpeechLevelEstimator &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010113"></a>

## webrtc::SpeechLevelEstimator::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/speech_level_estimator.h, строка 36 · prototype

```
void webrtc::SpeechLevelEstimator::Update(float rms_dbfs,float peak_dbfs,float speech_probability)
```

Комментарий исходника

```
Updates the level estimation.
```

<a id="sym-2010114"></a>

## webrtc::SpeechLevelEstimator::level_dbfs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/speech_level_estimator.h, строка 38 · function

```
float webrtc::SpeechLevelEstimator::level_dbfs() const
```

AST · строки 38–38

```
38 Возвращает level_dbfs_
```

<a id="sym-2010115"></a>

## webrtc::SpeechLevelEstimator::IsConfident

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/speech_level_estimator.h, строка 40 · prototype

```
bool webrtc::SpeechLevelEstimator::IsConfident() const
```

Комментарий исходника

```
Returns true if the estimator is confident on its current estimate.
```

<a id="sym-2010116"></a>

## webrtc::SpeechLevelEstimator::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/speech_level_estimator.h, строка 42 · prototype

```
void webrtc::SpeechLevelEstimator::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010117"></a>

## webrtc::SpeechLevelEstimator::LevelEstimatorState::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/speech_level_estimator.h, строка 47 · prototype

```
bool webrtc::SpeechLevelEstimator::LevelEstimatorState::operator ==(const LevelEstimatorState & s) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010118"></a>

## webrtc::SpeechLevelEstimator::LevelEstimatorState::operator !=

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/speech_level_estimator.h, строка 48 · function

```
bool webrtc::SpeechLevelEstimator::LevelEstimatorState::operator !=(const LevelEstimatorState & s) const
```

AST · строки 48–50

```
49 Возвращает !(*this == s)
```

<a id="sym-2010119"></a>

## webrtc::SpeechLevelEstimator::LevelEstimatorState::Ratio::GetRatio

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/speech_level_estimator.h, строка 56 · prototype

```
float webrtc::SpeechLevelEstimator::LevelEstimatorState::Ratio::GetRatio() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010120"></a>

## webrtc::SpeechLevelEstimator::ResetLevelEstimatorState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/speech_level_estimator.h, строка 61 · prototype

```
void webrtc::SpeechLevelEstimator::ResetLevelEstimatorState(LevelEstimatorState & state) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010121"></a>

## webrtc::SpeechLevelEstimator::DumpDebugData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/speech_level_estimator.h, строка 63 · prototype

```
void webrtc::SpeechLevelEstimator::DumpDebugData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010122"></a>

## webrtc::SpeechProbabilityBuffer::SpeechProbabilityBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/speech_probability_buffer.h, строка 26 · prototype

```
webrtc::SpeechProbabilityBuffer::SpeechProbabilityBuffer(float low_probability_threshold)
```

Комментарий исходника

```
Ctor. The value of `low_probability_threshold` is required to be on the
range [0.0f, 1.0f].
```

<a id="sym-2010123"></a>

## webrtc::SpeechProbabilityBuffer::~SpeechProbabilityBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/speech_probability_buffer.h, строка 27 · function

```
webrtc::SpeechProbabilityBuffer::~SpeechProbabilityBuffer()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-2010124"></a>

## webrtc::SpeechProbabilityBuffer::SpeechProbabilityBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/speech_probability_buffer.h, строка 28 · prototype

```
webrtc::SpeechProbabilityBuffer::SpeechProbabilityBuffer(const SpeechProbabilityBuffer &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010125"></a>

## webrtc::SpeechProbabilityBuffer::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/speech_probability_buffer.h, строка 29 · prototype

```
SpeechProbabilityBuffer & webrtc::SpeechProbabilityBuffer::operator =(const SpeechProbabilityBuffer &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010126"></a>

## webrtc::SpeechProbabilityBuffer::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/speech_probability_buffer.h, строка 34 · prototype

```
void webrtc::SpeechProbabilityBuffer::Update(float probability)
```

Комментарий исходника

```
Adds `probability` in the buffer and computes an updatds sum of the buffer
probabilities. Value of `probability` is required to be on the range
[0.0f, 1.0f].
```

<a id="sym-2010127"></a>

## webrtc::SpeechProbabilityBuffer::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/speech_probability_buffer.h, строка 37 · prototype

```
void webrtc::SpeechProbabilityBuffer::Reset()
```

Комментарий исходника

```
Resets the histogram, forgets the past.
```

<a id="sym-2010128"></a>

## webrtc::SpeechProbabilityBuffer::IsActiveSegment

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/speech_probability_buffer.h, строка 41 · prototype

```
bool webrtc::SpeechProbabilityBuffer::IsActiveSegment() const
```

Комментарий исходника

```
Returns true if the segment is active (a long enough segment with an
average speech probability above `low_probability_threshold`).
```

<a id="sym-2010129"></a>

## webrtc::SpeechProbabilityBuffer::RemoveTransient

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/speech_probability_buffer.h, строка 44 · prototype

```
void webrtc::SpeechProbabilityBuffer::RemoveTransient()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010130"></a>

## webrtc::SpeechProbabilityBuffer::GetSumProbabilities

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/speech_probability_buffer.h, строка 47 · function

```
float webrtc::SpeechProbabilityBuffer::GetSumProbabilities() const
```

AST · строки 47–47

```
47 Возвращает sum_probabilities_
```

<a id="sym-2010131"></a>

## webrtc::SpeechProbabilityBuffer::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/speech_probability_buffer.h, строка 49 · prototype

```
webrtc::SpeechProbabilityBuffer::FRIEND_TEST_ALL_PREFIXES(SpeechProbabilityBufferTest,CheckSumAfterInitialization)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2010132"></a>

## webrtc::SpeechProbabilityBuffer::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/speech_probability_buffer.h, строка 51 · prototype

```
webrtc::SpeechProbabilityBuffer::FRIEND_TEST_ALL_PREFIXES(SpeechProbabilityBufferTest,CheckSumAfterUpdate)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2010133"></a>

## webrtc::SpeechProbabilityBuffer::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/speech_probability_buffer.h, строка 52 · prototype

```
webrtc::SpeechProbabilityBuffer::FRIEND_TEST_ALL_PREFIXES(SpeechProbabilityBufferTest,CheckSumAfterReset)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2010134"></a>

## webrtc::SpeechProbabilityBuffer::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/speech_probability_buffer.h, строка 53 · prototype

```
webrtc::SpeechProbabilityBuffer::FRIEND_TEST_ALL_PREFIXES(SpeechProbabilityBufferTest,CheckSumAfterTransientNotRemoved)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2010135"></a>

## webrtc::SpeechProbabilityBuffer::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/speech_probability_buffer.h, строка 55 · prototype

```
webrtc::SpeechProbabilityBuffer::FRIEND_TEST_ALL_PREFIXES(SpeechProbabilityBufferTest,CheckSumAfterTransientRemoved)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2010136"></a>

## webrtc::VoiceActivityDetectorWrapper::MonoVad::~MonoVad

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/vad_wrapper.h, строка 33 · prototype

```
webrtc::VoiceActivityDetectorWrapper::MonoVad::~MonoVad()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2010137"></a>

## webrtc::VoiceActivityDetectorWrapper::MonoVad::SampleRateHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/vad_wrapper.h, строка 36 · prototype

```
int webrtc::VoiceActivityDetectorWrapper::MonoVad::SampleRateHz() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010138"></a>

## webrtc::VoiceActivityDetectorWrapper::MonoVad::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/vad_wrapper.h, строка 38 · prototype

```
void webrtc::VoiceActivityDetectorWrapper::MonoVad::Reset()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010139"></a>

## webrtc::VoiceActivityDetectorWrapper::MonoVad::Analyze

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/vad_wrapper.h, строка 40 · prototype

```
float webrtc::VoiceActivityDetectorWrapper::MonoVad::Analyze(rtc::ArrayView<const float> frame)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010140"></a>

## webrtc::VoiceActivityDetectorWrapper::VoiceActivityDetectorWrapper

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/vad_wrapper.h, строка 46 · prototype

```
webrtc::VoiceActivityDetectorWrapper::VoiceActivityDetectorWrapper(int vad_reset_period_ms,const AvailableCpuFeatures & cpu_features,int sample_rate_hz)
```

Комментарий исходника

```
Ctor. `vad_reset_period_ms` indicates the period in milliseconds to call
`MonoVad::Reset()`; it must be equal to or greater than the duration of two
frames. Uses `cpu_features` to instantiate the default VAD.
```

<a id="sym-2010141"></a>

## webrtc::VoiceActivityDetectorWrapper::VoiceActivityDetectorWrapper

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/vad_wrapper.h, строка 50 · prototype

```
webrtc::VoiceActivityDetectorWrapper::VoiceActivityDetectorWrapper(int vad_reset_period_ms,std::unique_ptr<MonoVad> vad,int sample_rate_hz)
```

Комментарий исходника

```
Ctor. Uses a custom `vad`.
```

<a id="sym-2010142"></a>

## webrtc::VoiceActivityDetectorWrapper::VoiceActivityDetectorWrapper

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/vad_wrapper.h, строка 54 · prototype

```
webrtc::VoiceActivityDetectorWrapper::VoiceActivityDetectorWrapper(const VoiceActivityDetectorWrapper &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010143"></a>

## webrtc::VoiceActivityDetectorWrapper::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/vad_wrapper.h, строка 55 · prototype

```
VoiceActivityDetectorWrapper & webrtc::VoiceActivityDetectorWrapper::operator =(const VoiceActivityDetectorWrapper &)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010144"></a>

## webrtc::VoiceActivityDetectorWrapper::~VoiceActivityDetectorWrapper

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/vad_wrapper.h, строка 57 · prototype

```
webrtc::VoiceActivityDetectorWrapper::~VoiceActivityDetectorWrapper()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010145"></a>

## webrtc::VoiceActivityDetectorWrapper::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/vad_wrapper.h, строка 60 · prototype

```
void webrtc::VoiceActivityDetectorWrapper::Initialize(int sample_rate_hz)
```

Комментарий исходника

```
Initializes the VAD wrapper.
```

<a id="sym-2010146"></a>

## webrtc::VoiceActivityDetectorWrapper::Analyze

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/vad_wrapper.h, строка 65 · prototype

```
float webrtc::VoiceActivityDetectorWrapper::Analyze(AudioFrameView<const float> frame)
```

Комментарий исходника

```
Analyzes the first channel of `frame` and returns the speech probability.
`frame` must be a 10 ms frame with the sample rate specified in the last
`Initialize()` call.
```

<a id="sym-2010147"></a>

## webrtc::VectorFloatFrame::VectorFloatFrame

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/vector_float_frame.h, строка 24 · prototype

```
webrtc::VectorFloatFrame::VectorFloatFrame(int num_channels,int samples_per_channel,float start_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010148"></a>

## webrtc::VectorFloatFrame::float_frame_view

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/vector_float_frame.h, строка 27 · function

```
const AudioFrameView<float> & webrtc::VectorFloatFrame::float_frame_view()
```

Границы Ctags · строки 27–27

```
27 Возвращает float_frame_view_
```

<a id="sym-2010149"></a>

## webrtc::VectorFloatFrame::float_frame_view

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/vector_float_frame.h, строка 28 · function

```
AudioFrameView<const float> webrtc::VectorFloatFrame::float_frame_view() const
```

AST · строки 28–30

```
29 Возвращает float_frame_view_
```

<a id="sym-2010150"></a>

## webrtc::VectorFloatFrame::~VectorFloatFrame

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/agc2/vector_float_frame.h, строка 32 · prototype

```
webrtc::VectorFloatFrame::~VectorFloatFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010151"></a>

## webrtc::AudioBuffer::AudioBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 36 · prototype

```
webrtc::AudioBuffer::AudioBuffer(size_t input_rate,size_t input_num_channels,size_t buffer_rate,size_t buffer_num_channels,size_t output_rate,size_t output_num_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010152"></a>

## webrtc::AudioBuffer::~AudioBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 43 · prototype

```
webrtc::AudioBuffer::~AudioBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010153"></a>

## webrtc::AudioBuffer::AudioBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 45 · prototype

```
webrtc::AudioBuffer::AudioBuffer(const AudioBuffer &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010154"></a>

## webrtc::AudioBuffer::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 46 · prototype

```
AudioBuffer & webrtc::AudioBuffer::operator =(const AudioBuffer &)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010155"></a>

## webrtc::AudioBuffer::set_downmixing_to_specific_channel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 49 · prototype

```
void webrtc::AudioBuffer::set_downmixing_to_specific_channel(size_t channel)
```

Комментарий исходника

```
Specify that downmixing should be done by selecting a single channel.
```

<a id="sym-2010156"></a>

## webrtc::AudioBuffer::set_downmixing_by_averaging

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 52 · prototype

```
void webrtc::AudioBuffer::set_downmixing_by_averaging()
```

Комментарий исходника

```
Specify that downmixing should be done by averaging all channels,.
```

<a id="sym-2010157"></a>

## webrtc::AudioBuffer::set_num_channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 57 · prototype

```
void webrtc::AudioBuffer::set_num_channels(size_t num_channels)
```

Комментарий исходника

```
Set the number of channels in the buffer. The specified number of channels
cannot be larger than the specified buffer_num_channels. The number is also
reset at each call to CopyFrom or InterleaveFrom.
```

<a id="sym-2010158"></a>

## webrtc::AudioBuffer::num_channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 59 · function

```
size_t webrtc::AudioBuffer::num_channels() const
```

AST · строки 59–59

```
59 Возвращает num_channels_
```

<a id="sym-2010159"></a>

## webrtc::AudioBuffer::num_frames

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 60 · function

```
size_t webrtc::AudioBuffer::num_frames() const
```

AST · строки 60–60

```
60 Возвращает buffer_num_frames_
```

<a id="sym-2010160"></a>

## webrtc::AudioBuffer::num_frames_per_band

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 61 · function

```
size_t webrtc::AudioBuffer::num_frames_per_band() const
```

AST · строки 61–61

```
61 Возвращает num_split_frames_
```

<a id="sym-2010161"></a>

## webrtc::AudioBuffer::num_bands

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 62 · function

```
size_t webrtc::AudioBuffer::num_bands() const
```

AST · строки 62–62

```
62 Возвращает num_bands_
```

<a id="sym-2010162"></a>

## webrtc::AudioBuffer::channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 70 · function

```
float * const * webrtc::AudioBuffer::channels()
```

Возвращает результат data_->channels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает data_->channels()
```

<a id="sym-2010163"></a>

## webrtc::AudioBuffer::channels_const

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 71 · function

```
const float * const * webrtc::AudioBuffer::channels_const() const
```

Возвращает результат data_->channels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает data_->channels()
```

<a id="sym-2010164"></a>

## webrtc::AudioBuffer::split_bands_const

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 80 · function

```
const float * const * webrtc::AudioBuffer::split_bands_const(size_t channel) const
```

AST · строки 80–83

```
81 Возвращает split_data_.get() ? split_data_->bands(channel) : data_->bands(channel)
```

<a id="sym-2010165"></a>

## webrtc::AudioBuffer::split_bands

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 84 · function

```
float * const * webrtc::AudioBuffer::split_bands(size_t channel)
```

AST · строки 84–87

```
85 Возвращает split_data_.get() ? split_data_->bands(channel) : data_->bands(channel)
```

<a id="sym-2010166"></a>

## webrtc::AudioBuffer::split_channels_const

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 96 · function

```
const float * const * webrtc::AudioBuffer::split_channels_const(Band band) const
```

AST · строки 96–102

```
97 Если (split_data_.get())
98   Возвращает split_data_->channels(band)
99 Иначе
100   Возвращает band == kBand0To8kHz ? data_->channels() : nullptr
```

<a id="sym-2010167"></a>

## webrtc::AudioBuffer::CopyFrom

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 105 · prototype

```
void webrtc::AudioBuffer::CopyFrom(const int16_t * const interleaved_data,const StreamConfig & stream_config)
```

Комментарий исходника

```
Copies data into the buffer.
```

<a id="sym-2010168"></a>

## webrtc::AudioBuffer::CopyFrom

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 107 · prototype

```
void webrtc::AudioBuffer::CopyFrom(const float * const * stacked_data,const StreamConfig & stream_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010169"></a>

## webrtc::AudioBuffer::CopyTo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 111 · prototype

```
void webrtc::AudioBuffer::CopyTo(const StreamConfig & stream_config,int16_t * const interleaved_data)
```

Комментарий исходника

```
Copies data from the buffer.
```

<a id="sym-2010170"></a>

## webrtc::AudioBuffer::CopyTo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 113 · prototype

```
void webrtc::AudioBuffer::CopyTo(const StreamConfig & stream_config,float * const * stacked_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010171"></a>

## webrtc::AudioBuffer::CopyTo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 114 · prototype

```
void webrtc::AudioBuffer::CopyTo(AudioBuffer * buffer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010172"></a>

## webrtc::AudioBuffer::SplitIntoFrequencyBands

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 117 · prototype

```
void webrtc::AudioBuffer::SplitIntoFrequencyBands()
```

Комментарий исходника

```
Splits the buffer data into frequency bands.
```

<a id="sym-2010173"></a>

## webrtc::AudioBuffer::MergeFrequencyBands

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 120 · prototype

```
void webrtc::AudioBuffer::MergeFrequencyBands()
```

Комментарий исходника

```
Recombines the frequency bands into a full-band signal.
```

<a id="sym-2010174"></a>

## webrtc::AudioBuffer::ExportSplitChannelData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 123 · prototype

```
void webrtc::AudioBuffer::ExportSplitChannelData(size_t channel,int16_t * const * split_band_data) const
```

Комментарий исходника

```
Copies the split bands data into the integer two-dimensional array.
```

<a id="sym-2010175"></a>

## webrtc::AudioBuffer::ImportSplitChannelData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 128 · prototype

```
void webrtc::AudioBuffer::ImportSplitChannelData(size_t channel,const int16_t * const * split_band_data)
```

Комментарий исходника

```
Copies the data in the integer two-dimensional array into the split_bands
data.
```

<a id="sym-2010176"></a>

## webrtc::AudioBuffer::channels_f

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 135 · function

```
float * const * webrtc::AudioBuffer::channels_f()
```

Возвращает результат channels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает channels()
```

<a id="sym-2010177"></a>

## webrtc::AudioBuffer::channels_const_f

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 136 · function

```
const float * const * webrtc::AudioBuffer::channels_const_f() const
```

Возвращает результат channels_const без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает channels_const()
```

<a id="sym-2010178"></a>

## webrtc::AudioBuffer::split_bands_const_f

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 137 · function

```
const float * const * webrtc::AudioBuffer::split_bands_const_f(size_t channel) const
```

Возвращает результат split_bands_const с аргументами channel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–139

```
138 Возвращает split_bands_const(channel)
```

<a id="sym-2010179"></a>

## webrtc::AudioBuffer::split_bands_f

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 140 · function

```
float * const * webrtc::AudioBuffer::split_bands_f(size_t channel)
```

Возвращает результат split_bands с аргументами channel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает split_bands(channel)
```

<a id="sym-2010180"></a>

## webrtc::AudioBuffer::split_channels_const_f

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 141 · function

```
const float * const * webrtc::AudioBuffer::split_channels_const_f(Band band) const
```

Возвращает результат split_channels_const с аргументами band. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–143

```
142 Возвращает split_channels_const(band)
```

<a id="sym-2010181"></a>

## webrtc::AudioBuffer::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 146 · prototype

```
webrtc::AudioBuffer::FRIEND_TEST_ALL_PREFIXES(AudioBufferTest,SetNumChannelsSetsChannelBuffersNumChannels)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2010182"></a>

## webrtc::AudioBuffer::RestoreNumChannels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_buffer.h, строка 148 · prototype

```
void webrtc::AudioBuffer::RestoreNumChannels()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010183"></a>

## webrtc::RuntimeSettingQueueSize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 56 · function

```
int webrtc::RuntimeSettingQueueSize()
```

AST · строки 56–58

```
57 Возвращает 100
```

<a id="sym-2010184"></a>

## webrtc::AudioProcessingImpl::AudioProcessingImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 64 · prototype

```
webrtc::AudioProcessingImpl::AudioProcessingImpl()
```

Комментарий исходника

```
Methods forcing APM to run in a single-threaded manner.
Acquires both the render and capture locks.
```

<a id="sym-2010185"></a>

## webrtc::AudioProcessingImpl::AudioProcessingImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 65 · prototype

```
webrtc::AudioProcessingImpl::AudioProcessingImpl(const AudioProcessing::Config & config,std::unique_ptr<CustomProcessing> capture_post_processor,std::unique_ptr<CustomProcessing> render_pre_processor,std::unique_ptr<EchoControlFactory> echo_control_factory,rtc::scoped_refptr<EchoDetector> echo_detector,std::unique_ptr<CustomAudioAnalyzer> capture_analyzer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010186"></a>

## webrtc::AudioProcessingImpl::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 72 · prototype

```
int webrtc::AudioProcessingImpl::Initialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010187"></a>

## webrtc::AudioProcessingImpl::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 73 · prototype

```
int webrtc::AudioProcessingImpl::Initialize(const ProcessingConfig & processing_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010188"></a>

## webrtc::AudioProcessingImpl::ApplyConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 74 · prototype

```
void webrtc::AudioProcessingImpl::ApplyConfig(const AudioProcessing::Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010189"></a>

## webrtc::AudioProcessingImpl::CreateAndAttachAecDump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 75 · prototype

```
bool webrtc::AudioProcessingImpl::CreateAndAttachAecDump(absl::string_view file_name,int64_t max_log_size_bytes,rtc::TaskQueue * worker_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010190"></a>

## webrtc::AudioProcessingImpl::CreateAndAttachAecDump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 78 · prototype

```
bool webrtc::AudioProcessingImpl::CreateAndAttachAecDump(FILE * handle,int64_t max_log_size_bytes,rtc::TaskQueue * worker_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010191"></a>

## webrtc::AudioProcessingImpl::AttachAecDump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 82 · prototype

```
void webrtc::AudioProcessingImpl::AttachAecDump(std::unique_ptr<AecDump> aec_dump)
```

Комментарий исходника

```
TODO(webrtc:5298) Deprecated variant.
```

<a id="sym-2010192"></a>

## webrtc::AudioProcessingImpl::DetachAecDump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 83 · prototype

```
void webrtc::AudioProcessingImpl::DetachAecDump()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010193"></a>

## webrtc::AudioProcessingImpl::SetRuntimeSetting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 84 · prototype

```
void webrtc::AudioProcessingImpl::SetRuntimeSetting(RuntimeSetting setting)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010194"></a>

## webrtc::AudioProcessingImpl::PostRuntimeSetting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 85 · prototype

```
bool webrtc::AudioProcessingImpl::PostRuntimeSetting(RuntimeSetting setting)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010195"></a>

## webrtc::AudioProcessingImpl::ProcessStream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 89 · prototype

```
int webrtc::AudioProcessingImpl::ProcessStream(const int16_t * const src,const StreamConfig & input_config,const StreamConfig & output_config,int16_t * const dest)
```

Комментарий исходника

```
Capture-side exclusive methods possibly running APM in a
multi-threaded manner. Acquire the capture lock.
```

<a id="sym-2010196"></a>

## webrtc::AudioProcessingImpl::ProcessStream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 93 · prototype

```
int webrtc::AudioProcessingImpl::ProcessStream(const float * const * src,const StreamConfig & input_config,const StreamConfig & output_config,float * const * dest)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010197"></a>

## webrtc::AudioProcessingImpl::GetLinearAecOutput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 97 · prototype

```
bool webrtc::AudioProcessingImpl::GetLinearAecOutput(rtc::ArrayView<std::array<float,160>> linear_output) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010198"></a>

## webrtc::AudioProcessingImpl::set_output_will_be_muted

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 99 · prototype

```
void webrtc::AudioProcessingImpl::set_output_will_be_muted(bool muted)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010199"></a>

## webrtc::AudioProcessingImpl::HandleCaptureOutputUsedSetting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 100 · prototype

```
void webrtc::AudioProcessingImpl::HandleCaptureOutputUsedSetting(bool capture_output_used)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010200"></a>

## webrtc::AudioProcessingImpl::set_stream_delay_ms

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 102 · prototype

```
int webrtc::AudioProcessingImpl::set_stream_delay_ms(int delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010201"></a>

## webrtc::AudioProcessingImpl::set_stream_key_pressed

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 103 · prototype

```
void webrtc::AudioProcessingImpl::set_stream_key_pressed(bool key_pressed)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010202"></a>

## webrtc::AudioProcessingImpl::set_stream_analog_level

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 104 · prototype

```
void webrtc::AudioProcessingImpl::set_stream_analog_level(int level)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010203"></a>

## webrtc::AudioProcessingImpl::recommended_stream_analog_level

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 105 · prototype

```
int webrtc::AudioProcessingImpl::recommended_stream_analog_level() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010204"></a>

## webrtc::AudioProcessingImpl::ProcessReverseStream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 110 · prototype

```
int webrtc::AudioProcessingImpl::ProcessReverseStream(const int16_t * const src,const StreamConfig & input_config,const StreamConfig & output_config,int16_t * const dest)
```

Комментарий исходника

```
Render-side exclusive methods possibly running APM in a
multi-threaded manner. Acquire the render lock.
```

<a id="sym-2010205"></a>

## webrtc::AudioProcessingImpl::AnalyzeReverseStream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 114 · prototype

```
int webrtc::AudioProcessingImpl::AnalyzeReverseStream(const float * const * data,const StreamConfig & reverse_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010206"></a>

## webrtc::AudioProcessingImpl::ProcessReverseStream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 116 · prototype

```
int webrtc::AudioProcessingImpl::ProcessReverseStream(const float * const * src,const StreamConfig & input_config,const StreamConfig & output_config,float * const * dest)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010207"></a>

## webrtc::AudioProcessingImpl::proc_sample_rate_hz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 124 · prototype

```
int webrtc::AudioProcessingImpl::proc_sample_rate_hz() const
```

Комментарий исходника

```
Methods only accessed from APM submodules or
from AudioProcessing tests in a single-threaded manner.
Hence there is no need for locks in these.
```

<a id="sym-2010208"></a>

## webrtc::AudioProcessingImpl::proc_split_sample_rate_hz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 125 · prototype

```
int webrtc::AudioProcessingImpl::proc_split_sample_rate_hz() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010209"></a>

## webrtc::AudioProcessingImpl::num_input_channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 126 · prototype

```
size_t webrtc::AudioProcessingImpl::num_input_channels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010210"></a>

## webrtc::AudioProcessingImpl::num_proc_channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 127 · prototype

```
size_t webrtc::AudioProcessingImpl::num_proc_channels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010211"></a>

## webrtc::AudioProcessingImpl::num_output_channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 128 · prototype

```
size_t webrtc::AudioProcessingImpl::num_output_channels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010212"></a>

## webrtc::AudioProcessingImpl::num_reverse_channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 129 · prototype

```
size_t webrtc::AudioProcessingImpl::num_reverse_channels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010213"></a>

## webrtc::AudioProcessingImpl::stream_delay_ms

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 130 · prototype

```
int webrtc::AudioProcessingImpl::stream_delay_ms() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010214"></a>

## webrtc::AudioProcessingImpl::GetStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 132 · function

```
AudioProcessingStats webrtc::AudioProcessingImpl::GetStatistics(bool has_remote_tracks)
```

Возвращает результат GetStatistics без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–134

```
133 Возвращает GetStatistics()
```

<a id="sym-2010215"></a>

## webrtc::AudioProcessingImpl::GetStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 135 · function

```
AudioProcessingStats webrtc::AudioProcessingImpl::GetStatistics()
```

Возвращает результат stats_reporter_.GetStatistics без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–137

```
136 Возвращает stats_reporter_.GetStatistics()
```

<a id="sym-2010216"></a>

## webrtc::AudioProcessingImpl::GetConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 139 · prototype

```
AudioProcessing::Config webrtc::AudioProcessingImpl::GetConfig() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010217"></a>

## webrtc::AudioProcessingImpl::InitializeLocked

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 143 · prototype

```
void webrtc::AudioProcessingImpl::InitializeLocked()
```

Комментарий исходника

```
Overridden in a mock.
```

<a id="sym-2010218"></a>

## webrtc::AudioProcessingImpl::AssertLockedForTest

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 145 · function

```
void webrtc::AudioProcessingImpl::AssertLockedForTest()
```

Границы Ctags · строки 145–149

```
147 Вызывает mutex_render_.AssertHeld()
148 Вызывает mutex_capture_.AssertHeld()
```

<a id="sym-2010219"></a>

## webrtc::AudioProcessingImpl::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 154 · prototype

```
webrtc::AudioProcessingImpl::FRIEND_TEST_ALL_PREFIXES(ApmConfiguration,DefaultBehavior)
```

[Одноимённые определения макроса](macros.md#macro-561)

Комментарий исходника

```
TODO(peah): These friend classes should be removed as soon as the new
parameter setting scheme allows.
```

<a id="sym-2010220"></a>

## webrtc::AudioProcessingImpl::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 155 · prototype

```
webrtc::AudioProcessingImpl::FRIEND_TEST_ALL_PREFIXES(ApmConfiguration,ValidConfigBehavior)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2010221"></a>

## webrtc::AudioProcessingImpl::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 156 · prototype

```
webrtc::AudioProcessingImpl::FRIEND_TEST_ALL_PREFIXES(ApmConfiguration,InValidConfigBehavior)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2010222"></a>

## webrtc::AudioProcessingImpl::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 157 · prototype

```
webrtc::AudioProcessingImpl::FRIEND_TEST_ALL_PREFIXES(ApmWithSubmodulesExcludedTest,ToggleTransientSuppressor)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2010223"></a>

## webrtc::AudioProcessingImpl::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 159 · prototype

```
webrtc::AudioProcessingImpl::FRIEND_TEST_ALL_PREFIXES(ApmWithSubmodulesExcludedTest,ReinitializeTransientSuppressor)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2010224"></a>

## webrtc::AudioProcessingImpl::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 161 · prototype

```
webrtc::AudioProcessingImpl::FRIEND_TEST_ALL_PREFIXES(ApmWithSubmodulesExcludedTest,BitexactWithDisabledModules)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2010225"></a>

## webrtc::AudioProcessingImpl::set_stream_analog_level_locked

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 164 · prototype

```
void webrtc::AudioProcessingImpl::set_stream_analog_level_locked(int level)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010226"></a>

## webrtc::AudioProcessingImpl::UpdateRecommendedInputVolumeLocked

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 166 · prototype

```
void webrtc::AudioProcessingImpl::UpdateRecommendedInputVolumeLocked()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010227"></a>

## webrtc::AudioProcessingImpl::OverrideSubmoduleCreationForTesting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 169 · prototype

```
void webrtc::AudioProcessingImpl::OverrideSubmoduleCreationForTesting(const ApmSubmoduleCreationOverrides & overrides)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010228"></a>

## webrtc::AudioProcessingImpl::RuntimeSettingEnqueuer::RuntimeSettingEnqueuer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 176 · prototype

```
webrtc::AudioProcessingImpl::RuntimeSettingEnqueuer::RuntimeSettingEnqueuer(SwapQueue<RuntimeSetting> * runtime_settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010229"></a>

## webrtc::AudioProcessingImpl::RuntimeSettingEnqueuer::~RuntimeSettingEnqueuer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 178 · prototype

```
webrtc::AudioProcessingImpl::RuntimeSettingEnqueuer::~RuntimeSettingEnqueuer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010230"></a>

## webrtc::AudioProcessingImpl::RuntimeSettingEnqueuer::Enqueue

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 181 · prototype

```
bool webrtc::AudioProcessingImpl::RuntimeSettingEnqueuer::Enqueue(RuntimeSetting setting)
```

Комментарий исходника

```
Enqueue setting and return whether the setting was successfully enqueued.
```

<a id="sym-2010231"></a>

## webrtc::AudioProcessingImpl::SubmoduleStates::SubmoduleStates

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 206 · prototype

```
webrtc::AudioProcessingImpl::SubmoduleStates::SubmoduleStates(bool capture_post_processor_enabled,bool render_pre_processor_enabled,bool capture_analyzer_enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010232"></a>

## webrtc::AudioProcessingImpl::SubmoduleStates::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 210 · prototype

```
bool webrtc::AudioProcessingImpl::SubmoduleStates::Update(bool high_pass_filter_enabled,bool mobile_echo_controller_enabled,bool noise_suppressor_enabled,bool adaptive_gain_controller_enabled,bool gain_controller2_enabled,bool voice_activity_detector_enabled,bool gain_adjustment_enabled,bool echo_controller_enabled,bool transient_suppressor_enabled)
```

Комментарий исходника

```
Updates the submodule state and returns true if it has changed.
```

<a id="sym-2010233"></a>

## webrtc::AudioProcessingImpl::SubmoduleStates::CaptureMultiBandSubModulesActive

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 219 · prototype

```
bool webrtc::AudioProcessingImpl::SubmoduleStates::CaptureMultiBandSubModulesActive() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010234"></a>

## webrtc::AudioProcessingImpl::SubmoduleStates::CaptureMultiBandProcessingPresent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 220 · prototype

```
bool webrtc::AudioProcessingImpl::SubmoduleStates::CaptureMultiBandProcessingPresent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010235"></a>

## webrtc::AudioProcessingImpl::SubmoduleStates::CaptureMultiBandProcessingActive

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 221 · prototype

```
bool webrtc::AudioProcessingImpl::SubmoduleStates::CaptureMultiBandProcessingActive(bool ec_processing_active) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010236"></a>

## webrtc::AudioProcessingImpl::SubmoduleStates::CaptureFullBandProcessingActive

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 222 · prototype

```
bool webrtc::AudioProcessingImpl::SubmoduleStates::CaptureFullBandProcessingActive() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010237"></a>

## webrtc::AudioProcessingImpl::SubmoduleStates::CaptureAnalyzerActive

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 223 · prototype

```
bool webrtc::AudioProcessingImpl::SubmoduleStates::CaptureAnalyzerActive() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010238"></a>

## webrtc::AudioProcessingImpl::SubmoduleStates::RenderMultiBandSubModulesActive

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 224 · prototype

```
bool webrtc::AudioProcessingImpl::SubmoduleStates::RenderMultiBandSubModulesActive() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010239"></a>

## webrtc::AudioProcessingImpl::SubmoduleStates::RenderFullBandProcessingActive

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 225 · prototype

```
bool webrtc::AudioProcessingImpl::SubmoduleStates::RenderFullBandProcessingActive() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010240"></a>

## webrtc::AudioProcessingImpl::SubmoduleStates::RenderMultiBandProcessingActive

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 226 · prototype

```
bool webrtc::AudioProcessingImpl::SubmoduleStates::RenderMultiBandProcessingActive() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010241"></a>

## webrtc::AudioProcessingImpl::SubmoduleStates::HighPassFilteringRequired

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 227 · prototype

```
bool webrtc::AudioProcessingImpl::SubmoduleStates::HighPassFilteringRequired() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010242"></a>

## webrtc::AudioProcessingImpl::MaybeInitializeRender

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 251 · prototype

```
int webrtc::AudioProcessingImpl::MaybeInitializeRender(const ProcessingConfig & processing_config)
```

Комментарий исходника

```
Methods for modifying the formats struct that is used by both
the render and capture threads. The check for whether modifications are
needed is done while holding a single lock only, thereby avoiding that the
capture thread blocks the render thread.
Called by render: Holds the render lock when reading the format struct and
acquires both locks if reinitialization is required.
```

<a id="sym-2010243"></a>

## webrtc::AudioProcessingImpl::MaybeInitializeCapture

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 255 · prototype

```
int webrtc::AudioProcessingImpl::MaybeInitializeCapture(const StreamConfig & input_config,const StreamConfig & output_config)
```

Комментарий исходника

```
Called by capture: Holds the capture lock when reading the format struct
and acquires both locks if reinitialization is needed.
```

<a id="sym-2010244"></a>

## webrtc::AudioProcessingImpl::UpdateActiveSubmoduleStates

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 260 · prototype

```
bool webrtc::AudioProcessingImpl::UpdateActiveSubmoduleStates()
```

Комментарий исходника

```
Method for updating the state keeping track of the active submodules.
Returns a bool indicating whether the state has changed.
```

<a id="sym-2010245"></a>

## webrtc::AudioProcessingImpl::InitializeLocked

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 265 · prototype

```
int webrtc::AudioProcessingImpl::InitializeLocked(const ProcessingConfig & config)
```

Комментарий исходника

```
Methods requiring APM running in a single-threaded manner, requiring both
the render and capture lock to be acquired.
```

<a id="sym-2010246"></a>

## webrtc::AudioProcessingImpl::InitializeResidualEchoDetector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 267 · prototype

```
void webrtc::AudioProcessingImpl::InitializeResidualEchoDetector()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010247"></a>

## webrtc::AudioProcessingImpl::InitializeEchoController

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 269 · prototype

```
void webrtc::AudioProcessingImpl::InitializeEchoController()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010248"></a>

## webrtc::AudioProcessingImpl::InitializeHighPassFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 274 · prototype

```
void webrtc::AudioProcessingImpl::InitializeHighPassFilter(bool forced_reset)
```

Комментарий исходника

```
Initializations of capture-only sub-modules, requiring the capture lock
already acquired.
```

<a id="sym-2010249"></a>

## webrtc::AudioProcessingImpl::InitializeGainController1

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 276 · prototype

```
void webrtc::AudioProcessingImpl::InitializeGainController1()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010250"></a>

## webrtc::AudioProcessingImpl::InitializeTransientSuppressor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 277 · prototype

```
void webrtc::AudioProcessingImpl::InitializeTransientSuppressor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010251"></a>

## webrtc::AudioProcessingImpl::InitializeGainController2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 281 · prototype

```
void webrtc::AudioProcessingImpl::InitializeGainController2(bool config_has_changed)
```

Комментарий исходника

```
Initializes the `GainController2` sub-module. If the sub-module is enabled
and `config_has_changed` is true, recreates the sub-module.
```

<a id="sym-2010252"></a>

## webrtc::AudioProcessingImpl::InitializeVoiceActivityDetector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 286 · prototype

```
void webrtc::AudioProcessingImpl::InitializeVoiceActivityDetector(bool config_has_changed)
```

Комментарий исходника

```
Initializes the `VoiceActivityDetectorWrapper` sub-module. If the
sub-module is enabled and `config_has_changed` is true, recreates the
sub-module.
```

<a id="sym-2010253"></a>

## webrtc::AudioProcessingImpl::InitializeNoiseSuppressor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 288 · prototype

```
void webrtc::AudioProcessingImpl::InitializeNoiseSuppressor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010254"></a>

## webrtc::AudioProcessingImpl::InitializeCaptureLevelsAdjuster

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 289 · prototype

```
void webrtc::AudioProcessingImpl::InitializeCaptureLevelsAdjuster()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010255"></a>

## webrtc::AudioProcessingImpl::InitializePostProcessor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 291 · prototype

```
void webrtc::AudioProcessingImpl::InitializePostProcessor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010256"></a>

## webrtc::AudioProcessingImpl::InitializeAnalyzer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 292 · prototype

```
void webrtc::AudioProcessingImpl::InitializeAnalyzer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010257"></a>

## webrtc::AudioProcessingImpl::InitializePreProcessor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 296 · prototype

```
void webrtc::AudioProcessingImpl::InitializePreProcessor()
```

Комментарий исходника

```
Initializations of render-only submodules, requiring the render lock
already acquired.
```

<a id="sym-2010258"></a>

## webrtc::AudioProcessingImpl::proc_fullband_sample_rate_hz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 299 · prototype

```
int webrtc::AudioProcessingImpl::proc_fullband_sample_rate_hz() const
```

Комментарий исходника

```
Sample rate used for the fullband processing.
```

<a id="sym-2010259"></a>

## webrtc::AudioProcessingImpl::HandleCaptureRuntimeSettings

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 303 · prototype

```
void webrtc::AudioProcessingImpl::HandleCaptureRuntimeSettings()
```

Комментарий исходника

```
Empties and handles the respective RuntimeSetting queues.
```

<a id="sym-2010260"></a>

## webrtc::AudioProcessingImpl::HandleRenderRuntimeSettings

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 305 · prototype

```
void webrtc::AudioProcessingImpl::HandleRenderRuntimeSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010261"></a>

## webrtc::AudioProcessingImpl::EmptyQueuedRenderAudio

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 308 · prototype

```
void webrtc::AudioProcessingImpl::EmptyQueuedRenderAudio()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010262"></a>

## webrtc::AudioProcessingImpl::EmptyQueuedRenderAudioLocked

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 309 · prototype

```
void webrtc::AudioProcessingImpl::EmptyQueuedRenderAudioLocked()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010263"></a>

## webrtc::AudioProcessingImpl::AllocateRenderQueue

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 311 · prototype

```
void webrtc::AudioProcessingImpl::AllocateRenderQueue()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010264"></a>

## webrtc::AudioProcessingImpl::QueueBandedRenderAudio

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 313 · prototype

```
void webrtc::AudioProcessingImpl::QueueBandedRenderAudio(AudioBuffer * audio)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010265"></a>

## webrtc::AudioProcessingImpl::QueueNonbandedRenderAudio

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 315 · prototype

```
void webrtc::AudioProcessingImpl::QueueNonbandedRenderAudio(AudioBuffer * audio)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010266"></a>

## webrtc::AudioProcessingImpl::ProcessCaptureStreamLocked

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 320 · prototype

```
int webrtc::AudioProcessingImpl::ProcessCaptureStreamLocked()
```

Комментарий исходника

```
Capture-side exclusive methods possibly running APM in a multi-threaded
manner that are called with the render lock already acquired.
```

<a id="sym-2010267"></a>

## webrtc::AudioProcessingImpl::AnalyzeReverseStreamLocked

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 325 · prototype

```
int webrtc::AudioProcessingImpl::AnalyzeReverseStreamLocked(const float * const * src,const StreamConfig & input_config,const StreamConfig & output_config)
```

Комментарий исходника

```
Render-side exclusive methods possibly running APM in a multi-threaded
manner that are called with the render lock already acquired.
TODO(ekm): Remove once all clients updated to new interface.
```

<a id="sym-2010268"></a>

## webrtc::AudioProcessingImpl::ProcessRenderStreamLocked

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 329 · prototype

```
int webrtc::AudioProcessingImpl::ProcessRenderStreamLocked()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010269"></a>

## webrtc::AudioProcessingImpl::WriteAecDumpConfigMessage

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 336 · prototype

```
void webrtc::AudioProcessingImpl::WriteAecDumpConfigMessage(bool forced)
```

Комментарий исходника

```
Collects configuration settings from public and private
submodules to be saved as an audioproc::Config message on the
AecDump if it is attached.  If not `forced`, only writes the current
config if it is different from the last saved one; if `forced`,
writes the config regardless of the last saved.
```

<a id="sym-2010270"></a>

## webrtc::AudioProcessingImpl::RecordUnprocessedCaptureStream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 340 · prototype

```
void webrtc::AudioProcessingImpl::RecordUnprocessedCaptureStream(const float * const * capture_stream)
```

Комментарий исходника

```
Notifies attached AecDump of current configuration and capture data.
```

<a id="sym-2010271"></a>

## webrtc::AudioProcessingImpl::RecordUnprocessedCaptureStream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 343 · prototype

```
void webrtc::AudioProcessingImpl::RecordUnprocessedCaptureStream(const int16_t * const data,const StreamConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010272"></a>

## webrtc::AudioProcessingImpl::RecordProcessedCaptureStream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 350 · prototype

```
void webrtc::AudioProcessingImpl::RecordProcessedCaptureStream(const float * const * processed_capture_stream)
```

Комментарий исходника

```
Notifies attached AecDump of current configuration and
processed capture data and issues a capture stream recording
request.
```

<a id="sym-2010273"></a>

## webrtc::AudioProcessingImpl::RecordProcessedCaptureStream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 354 · prototype

```
void webrtc::AudioProcessingImpl::RecordProcessedCaptureStream(const int16_t * const data,const StreamConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010274"></a>

## webrtc::AudioProcessingImpl::RecordAudioProcessingState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 359 · prototype

```
void webrtc::AudioProcessingImpl::RecordAudioProcessingState()
```

Комментарий исходника

```
Notifies attached AecDump about current state (delay, drift, etc).
```

<a id="sym-2010275"></a>

## webrtc::AudioProcessingImpl::HandleOverrunInCaptureRuntimeSettingsQueue

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 365 · prototype

```
void webrtc::AudioProcessingImpl::HandleOverrunInCaptureRuntimeSettingsQueue()
```

Комментарий исходника

```
Ensures that overruns in the capture runtime settings queue is properly
handled by the code, providing safe-fallbacks to mitigate the implications
of any settings being missed.
```

<a id="sym-2010276"></a>

## webrtc::AudioProcessingImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 374 · prototype

```
InternalAPMConfig apm_config_for_aec_dump_ webrtc::AudioProcessingImpl::RTC_GUARDED_BY(mutex_capture_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Hold the last config written with AecDump for avoiding writing
the same config twice.
```

<a id="sym-2010277"></a>

## webrtc::AudioProcessingImpl::RTC_ACQUIRED_BEFORE

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 377 · prototype

```
Mutex mutex_render_ webrtc::AudioProcessingImpl::RTC_ACQUIRED_BEFORE(mutex_capture_)
```

[Одноимённые определения макроса](macros.md#macro-1748)

Комментарий исходника

```
Critical sections.
```

<a id="sym-2010278"></a>

## webrtc::AudioProcessingImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 385 · prototype

```
ApmSubmoduleCreationOverrides submodule_creation_overrides_ webrtc::AudioProcessingImpl::RTC_GUARDED_BY(mutex_capture_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2010279"></a>

## webrtc::AudioProcessingImpl::Submodules::Submodules

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 392 · function

```
webrtc::AudioProcessingImpl::Submodules::Submodules(std::unique_ptr<CustomProcessing> capture_post_processor,std::unique_ptr<CustomProcessing> render_pre_processor,rtc::scoped_refptr<EchoDetector> echo_detector,std::unique_ptr<CustomAudioAnalyzer> capture_analyzer)
```

AST · строки 392–399

```
396 Инициализирует — : echo_detector(std::move(echo_detector)), capture_post_processor(std::move(capture_post_processor)), render_pre_processor(std::move(render_pre_processor)), capture_analyzer(std::move(capture_analyzer))
399 Пустое тело функции.
```

<a id="sym-2010280"></a>

## webrtc::AudioProcessingImpl::ApmFormatState::ApmFormatState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 423 · function

```
webrtc::AudioProcessingImpl::ApmFormatState::ApmFormatState()
```

AST · строки 423–429

```
424 Инициализирует — : // Format of processing streams at input/output call sites. api_format({{{kSampleRate16kHz, 1}, {kSampleRate16kHz, 1}, {kSampleRate16kHz, 1}, {kSampleRate16kHz, 1}}}), render_processing_format(kSampleRate16kHz, 1)
429 Пустое тело функции.
```

<a id="sym-2010281"></a>

## webrtc::AudioProcessingImpl::ApmConstants::ApmConstants

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 436 · function

```
webrtc::AudioProcessingImpl::ApmConstants::ApmConstants(bool multi_channel_render_support,bool multi_channel_capture_support,bool enforce_split_band_hpf,bool minimize_processing_for_unused_output,bool transient_suppressor_forced_off)
```

AST · строки 436–446

```
441 Инициализирует — : multi_channel_render_support(multi_channel_render_support), multi_channel_capture_support(multi_channel_capture_support), enforce_split_band_hpf(enforce_split_band_hpf), minimize_processing_for_unused_output( minimize_processing_for_unused_output), transient_suppressor_forced_off(transient_suppressor_forced_off)
446 Пустое тело функции.
```

<a id="sym-2010282"></a>

## webrtc::AudioProcessingImpl::ApmCaptureState::ApmCaptureState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 455 · prototype

```
webrtc::AudioProcessingImpl::ApmCaptureState::ApmCaptureState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010283"></a>

## webrtc::AudioProcessingImpl::ApmCaptureState::~ApmCaptureState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 456 · prototype

```
webrtc::AudioProcessingImpl::ApmCaptureState::~ApmCaptureState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010284"></a>

## webrtc::AudioProcessingImpl::ApmCaptureNonLockedState::ApmCaptureNonLockedState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 485 · function

```
webrtc::AudioProcessingImpl::ApmCaptureNonLockedState::ApmCaptureNonLockedState()
```

AST · строки 485–488

```
486 Инициализирует — : capture_processing_format(kSampleRate16kHz), split_rate(kSampleRate16kHz), stream_delay_ms(0)
488 Пустое тело функции.
```

<a id="sym-2010285"></a>

## webrtc::AudioProcessingImpl::ApmRenderState::ApmRenderState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 499 · prototype

```
webrtc::AudioProcessingImpl::ApmRenderState::ApmRenderState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010286"></a>

## webrtc::AudioProcessingImpl::ApmRenderState::~ApmRenderState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 500 · prototype

```
webrtc::AudioProcessingImpl::ApmRenderState::~ApmRenderState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010287"></a>

## webrtc::AudioProcessingImpl::ApmStatsReporter::ApmStatsReporter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 509 · prototype

```
webrtc::AudioProcessingImpl::ApmStatsReporter::ApmStatsReporter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010288"></a>

## webrtc::AudioProcessingImpl::ApmStatsReporter::~ApmStatsReporter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 510 · prototype

```
webrtc::AudioProcessingImpl::ApmStatsReporter::~ApmStatsReporter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010289"></a>

## webrtc::AudioProcessingImpl::ApmStatsReporter::GetStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 513 · prototype

```
AudioProcessingStats webrtc::AudioProcessingImpl::ApmStatsReporter::GetStatistics()
```

Комментарий исходника

```
Returns the most recently reported statistics.
```

<a id="sym-2010290"></a>

## webrtc::AudioProcessingImpl::ApmStatsReporter::UpdateStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 516 · prototype

```
void webrtc::AudioProcessingImpl::ApmStatsReporter::UpdateStatistics(const AudioProcessingStats & new_stats)
```

Комментарий исходника

```
Update the cached statistics.
```

<a id="sym-2010291"></a>

## webrtc::AudioProcessingImpl::ApmStatsReporter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 520 · prototype

```
AudioProcessingStats cached_stats_ webrtc::AudioProcessingImpl::ApmStatsReporter::RTC_GUARDED_BY(mutex_stats_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2010292"></a>

## webrtc::AudioProcessingImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 524 · prototype

```
std::vector<int16_t> aecm_render_queue_buffer_ webrtc::AudioProcessingImpl::RTC_GUARDED_BY(mutex_render_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2010293"></a>

## webrtc::AudioProcessingImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 526 · prototype

```
std::vector<int16_t> aecm_capture_queue_buffer_ webrtc::AudioProcessingImpl::RTC_GUARDED_BY(mutex_capture_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2010294"></a>

## webrtc::AudioProcessingImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 528 · prototype

```
size_t agc_render_queue_element_max_size_ webrtc::AudioProcessingImpl::RTC_GUARDED_BY(mutex_render_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2010295"></a>

## webrtc::AudioProcessingImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 530 · prototype

```
std::vector<int16_t> agc_render_queue_buffer_ webrtc::AudioProcessingImpl::RTC_GUARDED_BY(mutex_render_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2010296"></a>

## webrtc::AudioProcessingImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 531 · prototype

```
std::vector<int16_t> agc_capture_queue_buffer_ webrtc::AudioProcessingImpl::RTC_GUARDED_BY(mutex_capture_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2010297"></a>

## webrtc::AudioProcessingImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 533 · prototype

```
size_t red_render_queue_element_max_size_ webrtc::AudioProcessingImpl::RTC_GUARDED_BY(mutex_render_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2010298"></a>

## webrtc::AudioProcessingImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 535 · prototype

```
std::vector<float> red_render_queue_buffer_ webrtc::AudioProcessingImpl::RTC_GUARDED_BY(mutex_render_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2010299"></a>

## webrtc::AudioProcessingImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 536 · prototype

```
std::vector<float> red_capture_queue_buffer_ webrtc::AudioProcessingImpl::RTC_GUARDED_BY(mutex_capture_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2010300"></a>

## webrtc::AudioProcessingImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 538 · prototype

```
RmsLevel capture_input_rms_ webrtc::AudioProcessingImpl::RTC_GUARDED_BY(mutex_capture_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2010301"></a>

## webrtc::AudioProcessingImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 539 · prototype

```
RmsLevel capture_output_rms_ webrtc::AudioProcessingImpl::RTC_GUARDED_BY(mutex_capture_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2010302"></a>

## webrtc::AudioProcessingImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 540 · prototype

```
int capture_rms_interval_counter_ webrtc::AudioProcessingImpl::RTC_GUARDED_BY(mutex_capture_)
```

Явное объявление · строки 540–540

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010303"></a>

## webrtc::AudioProcessingImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 543 · prototype

```
InputVolumeStatsReporter applied_input_volume_stats_reporter_ webrtc::AudioProcessingImpl::RTC_GUARDED_BY(mutex_capture_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2010304"></a>

## webrtc::AudioProcessingImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/audio_processing_impl.h, строка 545 · prototype

```
InputVolumeStatsReporter recommended_input_volume_stats_reporter_ webrtc::AudioProcessingImpl::RTC_GUARDED_BY(mutex_capture_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2010305"></a>

## webrtc::AudioSamplesScaler::AudioSamplesScaler

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/capture_levels_adjuster/audio_samples_scaler.h, строка 28 · prototype

```
webrtc::AudioSamplesScaler::AudioSamplesScaler(float initial_gain)
```

Комментарий исходника

```
C-tor. The supplied `initial_gain` is used immediately at the first call to
Process(), i.e., in contrast to the gain supplied by SetGain(...) there is
no gradual change to the `initial_gain`.
```

<a id="sym-2010306"></a>

## webrtc::AudioSamplesScaler::AudioSamplesScaler

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/capture_levels_adjuster/audio_samples_scaler.h, строка 29 · prototype

```
webrtc::AudioSamplesScaler::AudioSamplesScaler(const AudioSamplesScaler &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010307"></a>

## webrtc::AudioSamplesScaler::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/capture_levels_adjuster/audio_samples_scaler.h, строка 30 · prototype

```
AudioSamplesScaler & webrtc::AudioSamplesScaler::operator =(const AudioSamplesScaler &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010308"></a>

## webrtc::AudioSamplesScaler::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/capture_levels_adjuster/audio_samples_scaler.h, строка 33 · prototype

```
void webrtc::AudioSamplesScaler::Process(AudioBuffer & audio_buffer)
```

Комментарий исходника

```
Applies the specified gain to the audio in `audio_buffer`.
```

<a id="sym-2010309"></a>

## webrtc::AudioSamplesScaler::SetGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/capture_levels_adjuster/audio_samples_scaler.h, строка 36 · function

```
void webrtc::AudioSamplesScaler::SetGain(float gain)
```

Выполняет присваивание target_gain_ из gain. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в target_gain_ значение gain
```

<a id="sym-2010310"></a>

## webrtc::CaptureLevelsAdjuster::CaptureLevelsAdjuster

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/capture_levels_adjuster/capture_levels_adjuster.h, строка 39 · prototype

```
webrtc::CaptureLevelsAdjuster::CaptureLevelsAdjuster(bool emulated_analog_mic_gain_enabled,int emulated_analog_mic_gain_level,float pre_gain,float post_gain)
```

Комментарий исходника

```
C-tor. The values for the level and the gains must fulfill
0 <= emulated_analog_mic_gain_level <= 255.
0.f <= pre_gain.
0.f <= post_gain.
```

<a id="sym-2010311"></a>

## webrtc::CaptureLevelsAdjuster::CaptureLevelsAdjuster

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/capture_levels_adjuster/capture_levels_adjuster.h, строка 43 · prototype

```
webrtc::CaptureLevelsAdjuster::CaptureLevelsAdjuster(const CaptureLevelsAdjuster &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010312"></a>

## webrtc::CaptureLevelsAdjuster::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/capture_levels_adjuster/capture_levels_adjuster.h, строка 44 · prototype

```
CaptureLevelsAdjuster & webrtc::CaptureLevelsAdjuster::operator =(const CaptureLevelsAdjuster &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010313"></a>

## webrtc::CaptureLevelsAdjuster::ApplyPreLevelAdjustment

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/capture_levels_adjuster/capture_levels_adjuster.h, строка 48 · prototype

```
void webrtc::CaptureLevelsAdjuster::ApplyPreLevelAdjustment(AudioBuffer & audio_buffer)
```

Комментарий исходника

```
Adjusts the level of the signal. This should be called before any of the
other processing is performed.
```

<a id="sym-2010314"></a>

## webrtc::CaptureLevelsAdjuster::ApplyPostLevelAdjustment

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/capture_levels_adjuster/capture_levels_adjuster.h, строка 52 · prototype

```
void webrtc::CaptureLevelsAdjuster::ApplyPostLevelAdjustment(AudioBuffer & audio_buffer)
```

Комментарий исходника

```
Adjusts the level of the signal. This should be called after all of the
other processing have been performed.
```

<a id="sym-2010315"></a>

## webrtc::CaptureLevelsAdjuster::SetPreGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/capture_levels_adjuster/capture_levels_adjuster.h, строка 56 · prototype

```
void webrtc::CaptureLevelsAdjuster::SetPreGain(float pre_gain)
```

Комментарий исходника

```
Sets the gain to apply to each sample before any of the other processing is
performed.
```

<a id="sym-2010316"></a>

## webrtc::CaptureLevelsAdjuster::GetPreAdjustmentGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/capture_levels_adjuster/capture_levels_adjuster.h, строка 61 · function

```
float webrtc::CaptureLevelsAdjuster::GetPreAdjustmentGain() const
```

AST · строки 61–61

```
61 Возвращает pre_adjustment_gain_
```

<a id="sym-2010317"></a>

## webrtc::CaptureLevelsAdjuster::SetPostGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/capture_levels_adjuster/capture_levels_adjuster.h, строка 65 · prototype

```
void webrtc::CaptureLevelsAdjuster::SetPostGain(float post_gain)
```

Комментарий исходника

```
Sets the gain to apply to each sample after all of the other processing
have been performed.
```

<a id="sym-2010318"></a>

## webrtc::CaptureLevelsAdjuster::SetAnalogMicGainLevel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/capture_levels_adjuster/capture_levels_adjuster.h, строка 69 · prototype

```
void webrtc::CaptureLevelsAdjuster::SetAnalogMicGainLevel(int level)
```

Комментарий исходника

```
Sets the analog gain level to use for the emulated analog gain.
`level` must be in the range [0...255].
```

<a id="sym-2010319"></a>

## webrtc::CaptureLevelsAdjuster::GetAnalogMicGainLevel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/capture_levels_adjuster/capture_levels_adjuster.h, строка 72 · function

```
int webrtc::CaptureLevelsAdjuster::GetAnalogMicGainLevel() const
```

AST · строки 72–72

```
72 Возвращает emulated_analog_mic_gain_level_
```

<a id="sym-2010320"></a>

## webrtc::CaptureLevelsAdjuster::UpdatePreAdjustmentGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/capture_levels_adjuster/capture_levels_adjuster.h, строка 77 · prototype

```
void webrtc::CaptureLevelsAdjuster::UpdatePreAdjustmentGain()
```

Комментарий исходника

```
Updates the value of `pre_adjustment_gain_` based on the supplied values
for `pre_gain` and `emulated_analog_mic_gain_level_`.
```

<a id="sym-2010321"></a>

## webrtc::EchoControlMobileImpl::EchoControlMobileImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_control_mobile_impl.h, строка 30 · prototype

```
webrtc::EchoControlMobileImpl::EchoControlMobileImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010322"></a>

## webrtc::EchoControlMobileImpl::~EchoControlMobileImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_control_mobile_impl.h, строка 32 · prototype

```
webrtc::EchoControlMobileImpl::~EchoControlMobileImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010323"></a>

## webrtc::EchoControlMobileImpl::set_routing_mode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_control_mobile_impl.h, строка 47 · prototype

```
int webrtc::EchoControlMobileImpl::set_routing_mode(RoutingMode mode)
```

Комментарий исходника

```
Sets echo control appropriate for the audio routing `mode` on the device.
It can and should be updated during a call if the audio routing changes.
```

<a id="sym-2010324"></a>

## webrtc::EchoControlMobileImpl::routing_mode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_control_mobile_impl.h, строка 48 · prototype

```
RoutingMode webrtc::EchoControlMobileImpl::routing_mode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010325"></a>

## webrtc::EchoControlMobileImpl::enable_comfort_noise

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_control_mobile_impl.h, строка 52 · prototype

```
int webrtc::EchoControlMobileImpl::enable_comfort_noise(bool enable)
```

Комментарий исходника

```
Comfort noise replaces suppressed background noise to maintain a
consistent signal level.
```

<a id="sym-2010326"></a>

## webrtc::EchoControlMobileImpl::is_comfort_noise_enabled

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_control_mobile_impl.h, строка 53 · prototype

```
bool webrtc::EchoControlMobileImpl::is_comfort_noise_enabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010327"></a>

## webrtc::EchoControlMobileImpl::ProcessRenderAudio

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_control_mobile_impl.h, строка 55 · prototype

```
void webrtc::EchoControlMobileImpl::ProcessRenderAudio(rtc::ArrayView<const int16_t> packed_render_audio)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010328"></a>

## webrtc::EchoControlMobileImpl::ProcessCaptureAudio

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_control_mobile_impl.h, строка 56 · prototype

```
int webrtc::EchoControlMobileImpl::ProcessCaptureAudio(AudioBuffer * audio,int stream_delay_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010329"></a>

## webrtc::EchoControlMobileImpl::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_control_mobile_impl.h, строка 58 · prototype

```
void webrtc::EchoControlMobileImpl::Initialize(int sample_rate_hz,size_t num_reverse_channels,size_t num_output_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010330"></a>

## webrtc::EchoControlMobileImpl::PackRenderAudioBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_control_mobile_impl.h, строка 62 · prototype

```
void webrtc::EchoControlMobileImpl::PackRenderAudioBuffer(const AudioBuffer * audio,size_t num_output_channels,size_t num_channels,std::vector<int16_t> * packed_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010331"></a>

## webrtc::EchoControlMobileImpl::NumCancellersRequired

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_control_mobile_impl.h, строка 67 · prototype

```
size_t webrtc::EchoControlMobileImpl::NumCancellersRequired(size_t num_output_channels,size_t num_reverse_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010332"></a>

## webrtc::EchoControlMobileImpl::Configure

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_control_mobile_impl.h, строка 74 · prototype

```
int webrtc::EchoControlMobileImpl::Configure()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010333"></a>

## webrtc::CircularBuffer::CircularBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_detector/circular_buffer.h, строка 25 · prototype

```
webrtc::CircularBuffer::CircularBuffer(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010334"></a>

## webrtc::CircularBuffer::~CircularBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_detector/circular_buffer.h, строка 26 · prototype

```
webrtc::CircularBuffer::~CircularBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010335"></a>

## webrtc::CircularBuffer::Push

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_detector/circular_buffer.h, строка 28 · prototype

```
void webrtc::CircularBuffer::Push(float value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010336"></a>

## webrtc::CircularBuffer::Pop

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_detector/circular_buffer.h, строка 29 · prototype

```
absl::optional<float> webrtc::CircularBuffer::Pop()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010337"></a>

## webrtc::CircularBuffer::Size

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_detector/circular_buffer.h, строка 30 · function

```
size_t webrtc::CircularBuffer::Size() const
```

AST · строки 30–30

```
30 Возвращает nr_elements_in_buffer_
```

<a id="sym-2010338"></a>

## webrtc::CircularBuffer::Clear

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_detector/circular_buffer.h, строка 32 · prototype

```
void webrtc::CircularBuffer::Clear()
```

Комментарий исходника

```
This function fills the buffer with zeros, but does not change its size.
```

<a id="sym-2010339"></a>

## webrtc::MeanVarianceEstimator::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_detector/mean_variance_estimator.h, строка 19 · prototype

```
void webrtc::MeanVarianceEstimator::Update(float value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010340"></a>

## webrtc::MeanVarianceEstimator::std_deviation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_detector/mean_variance_estimator.h, строка 20 · prototype

```
float webrtc::MeanVarianceEstimator::std_deviation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010341"></a>

## webrtc::MeanVarianceEstimator::mean

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_detector/mean_variance_estimator.h, строка 21 · prototype

```
float webrtc::MeanVarianceEstimator::mean() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010342"></a>

## webrtc::MeanVarianceEstimator::Clear

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_detector/mean_variance_estimator.h, строка 22 · prototype

```
void webrtc::MeanVarianceEstimator::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010343"></a>

## webrtc::MovingMax::MovingMax

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_detector/moving_max.h, строка 20 · prototype

```
webrtc::MovingMax::MovingMax(size_t window_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010344"></a>

## webrtc::MovingMax::~MovingMax

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_detector/moving_max.h, строка 21 · prototype

```
webrtc::MovingMax::~MovingMax()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010345"></a>

## webrtc::MovingMax::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_detector/moving_max.h, строка 23 · prototype

```
void webrtc::MovingMax::Update(float value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010346"></a>

## webrtc::MovingMax::max

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_detector/moving_max.h, строка 24 · prototype

```
float webrtc::MovingMax::max() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010347"></a>

## webrtc::MovingMax::Clear

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_detector/moving_max.h, строка 26 · prototype

```
void webrtc::MovingMax::Clear()
```

Комментарий исходника

```
Reset all of the state in this class.
```

<a id="sym-2010348"></a>

## webrtc::NormalizedCovarianceEstimator::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_detector/normalized_covariance_estimator.h, строка 20 · prototype

```
void webrtc::NormalizedCovarianceEstimator::Update(float x,float x_mean,float x_var,float y,float y_mean,float y_var)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010349"></a>

## webrtc::NormalizedCovarianceEstimator::normalized_cross_correlation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_detector/normalized_covariance_estimator.h, строка 28 · function

```
float webrtc::NormalizedCovarianceEstimator::normalized_cross_correlation() const
```

AST · строки 28–30

```
29 Возвращает normalized_cross_correlation_
```

<a id="sym-2010350"></a>

## webrtc::NormalizedCovarianceEstimator::covariance

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_detector/normalized_covariance_estimator.h, строка 31 · function

```
float webrtc::NormalizedCovarianceEstimator::covariance() const
```

AST · строки 31–31

```
31 Возвращает covariance_
```

<a id="sym-2010351"></a>

## webrtc::NormalizedCovarianceEstimator::Clear

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/echo_detector/normalized_covariance_estimator.h, строка 33 · prototype

```
void webrtc::NormalizedCovarianceEstimator::Clear()
```

Комментарий исходника

```
This function resets the estimated values to zero.
```

<a id="sym-2010352"></a>

## webrtc::GainControlImpl::GainControlImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_control_impl.h, строка 31 · prototype

```
webrtc::GainControlImpl::GainControlImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010353"></a>

## webrtc::GainControlImpl::GainControlImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_control_impl.h, строка 32 · prototype

```
webrtc::GainControlImpl::GainControlImpl(const GainControlImpl &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010354"></a>

## webrtc::GainControlImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_control_impl.h, строка 33 · prototype

```
GainControlImpl & webrtc::GainControlImpl::operator =(const GainControlImpl &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010355"></a>

## webrtc::GainControlImpl::ProcessRenderAudio

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_control_impl.h, строка 37 · prototype

```
void webrtc::GainControlImpl::ProcessRenderAudio(rtc::ArrayView<const int16_t> packed_render_audio)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010356"></a>

## webrtc::GainControlImpl::AnalyzeCaptureAudio

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_control_impl.h, строка 38 · prototype

```
int webrtc::GainControlImpl::AnalyzeCaptureAudio(const AudioBuffer & audio)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010357"></a>

## webrtc::GainControlImpl::ProcessCaptureAudio

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_control_impl.h, строка 39 · prototype

```
int webrtc::GainControlImpl::ProcessCaptureAudio(AudioBuffer * audio,bool stream_has_echo)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010358"></a>

## webrtc::GainControlImpl::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_control_impl.h, строка 41 · prototype

```
void webrtc::GainControlImpl::Initialize(size_t num_proc_channels,int sample_rate_hz)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010359"></a>

## webrtc::GainControlImpl::PackRenderAudioBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_control_impl.h, строка 43 · prototype

```
void webrtc::GainControlImpl::PackRenderAudioBuffer(const AudioBuffer & audio,std::vector<int16_t> * packed_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010360"></a>

## webrtc::GainControlImpl::stream_analog_level

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_control_impl.h, строка 47 · prototype

```
int webrtc::GainControlImpl::stream_analog_level() const
```

Комментарий исходника

```
GainControl implementation.
```

<a id="sym-2010361"></a>

## webrtc::GainControlImpl::is_limiter_enabled

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_control_impl.h, строка 48 · function

```
bool webrtc::GainControlImpl::is_limiter_enabled() const
```

AST · строки 48–48

```
48 Возвращает limiter_enabled_
```

<a id="sym-2010362"></a>

## webrtc::GainControlImpl::mode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_control_impl.h, строка 49 · function

```
Mode webrtc::GainControlImpl::mode() const
```

AST · строки 49–49

```
49 Возвращает mode_
```

<a id="sym-2010363"></a>

## webrtc::GainControlImpl::set_mode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_control_impl.h, строка 50 · prototype

```
int webrtc::GainControlImpl::set_mode(Mode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010364"></a>

## webrtc::GainControlImpl::compression_gain_db

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_control_impl.h, строка 51 · function

```
int webrtc::GainControlImpl::compression_gain_db() const
```

AST · строки 51–51

```
51 Возвращает compression_gain_db_
```

<a id="sym-2010365"></a>

## webrtc::GainControlImpl::set_analog_level_limits

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_control_impl.h, строка 52 · prototype

```
int webrtc::GainControlImpl::set_analog_level_limits(int minimum,int maximum)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010366"></a>

## webrtc::GainControlImpl::set_compression_gain_db

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_control_impl.h, строка 53 · prototype

```
int webrtc::GainControlImpl::set_compression_gain_db(int gain)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010367"></a>

## webrtc::GainControlImpl::set_target_level_dbfs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_control_impl.h, строка 54 · prototype

```
int webrtc::GainControlImpl::set_target_level_dbfs(int level)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010368"></a>

## webrtc::GainControlImpl::enable_limiter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_control_impl.h, строка 55 · prototype

```
int webrtc::GainControlImpl::enable_limiter(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010369"></a>

## webrtc::GainControlImpl::set_stream_analog_level

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_control_impl.h, строка 56 · prototype

```
int webrtc::GainControlImpl::set_stream_analog_level(int level)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010370"></a>

## webrtc::GainControlImpl::target_level_dbfs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_control_impl.h, строка 62 · function

```
int webrtc::GainControlImpl::target_level_dbfs() const
```

AST · строки 62–62

```
62 Возвращает target_level_dbfs_
```

<a id="sym-2010371"></a>

## webrtc::GainControlImpl::analog_level_minimum

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_control_impl.h, строка 63 · function

```
int webrtc::GainControlImpl::analog_level_minimum() const
```

AST · строки 63–63

```
63 Возвращает minimum_capture_level_
```

<a id="sym-2010372"></a>

## webrtc::GainControlImpl::analog_level_maximum

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_control_impl.h, строка 64 · function

```
int webrtc::GainControlImpl::analog_level_maximum() const
```

AST · строки 64–64

```
64 Возвращает maximum_capture_level_
```

<a id="sym-2010373"></a>

## webrtc::GainControlImpl::stream_is_saturated

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_control_impl.h, строка 65 · function

```
bool webrtc::GainControlImpl::stream_is_saturated() const
```

AST · строки 65–65

```
65 Возвращает stream_is_saturated_
```

<a id="sym-2010374"></a>

## webrtc::GainControlImpl::Configure

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_control_impl.h, строка 67 · prototype

```
int webrtc::GainControlImpl::Configure()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010375"></a>

## webrtc::GainController2::GainController2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_controller2.h, строка 37 · prototype

```
webrtc::GainController2::GainController2(const AudioProcessing::Config::GainController2 & config,int sample_rate_hz,int num_channels,bool use_internal_vad)
```

Комментарий исходника

```
Ctor. If `use_internal_vad` is true, an internal voice activity
detector is used for digital adaptive gain.
```

<a id="sym-2010376"></a>

## webrtc::GainController2::GainController2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_controller2.h, строка 41 · prototype

```
webrtc::GainController2::GainController2(const GainController2 &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010377"></a>

## webrtc::GainController2::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_controller2.h, строка 42 · prototype

```
GainController2 & webrtc::GainController2::operator =(const GainController2 &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010378"></a>

## webrtc::GainController2::~GainController2

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_controller2.h, строка 43 · prototype

```
webrtc::GainController2::~GainController2()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010379"></a>

## webrtc::GainController2::SetFixedGainDb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_controller2.h, строка 46 · prototype

```
void webrtc::GainController2::SetFixedGainDb(float gain_db)
```

Комментарий исходника

```
Sets the fixed digital gain.
```

<a id="sym-2010380"></a>

## webrtc::GainController2::SetCaptureOutputUsed

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_controller2.h, строка 50 · prototype

```
void webrtc::GainController2::SetCaptureOutputUsed(bool capture_output_used)
```

Комментарий исходника

```
Updates the input volume controller about whether the capture output is
used or not.
```

<a id="sym-2010381"></a>

## webrtc::GainController2::Analyze

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_controller2.h, строка 57 · prototype

```
void webrtc::GainController2::Analyze(int applied_input_volume,const AudioBuffer & audio_buffer)
```

Комментарий исходника

```
Analyzes `audio_buffer` before `Process()` is called so that the analysis
can be performed before digital processing operations take place (e.g.,
echo cancellation). The analysis consists of input clipping detection and
prediction (if enabled). The value of `applied_input_volume` is limited to
[0, 255].
```

<a id="sym-2010382"></a>

## webrtc::GainController2::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_controller2.h, строка 65 · prototype

```
void webrtc::GainController2::Process(absl::optional<float> speech_probability,bool input_volume_changed,AudioBuffer * audio)
```

Комментарий исходника

```
Applies fixed and adaptive digital gains to `audio` and runs a limiter.
If the internal VAD is used, `speech_probability` is ignored. Otherwise
`speech_probability` is used for digital adaptive gain if it's available
(limited to values [0.0, 1.0]). Handles input volume changes; if the caller
cannot determine whether an input volume change occurred, set
`input_volume_changed` to false.
```

<a id="sym-2010383"></a>

## webrtc::GainController2::Validate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_controller2.h, строка 69 · prototype

```
bool webrtc::GainController2::Validate(const AudioProcessing::Config::GainController2 & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010384"></a>

## webrtc::GainController2::GetCpuFeatures

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_controller2.h, строка 71 · function

```
AvailableCpuFeatures webrtc::GainController2::GetCpuFeatures() const
```

AST · строки 71–71

```
71 Возвращает cpu_features_
```

<a id="sym-2010385"></a>

## webrtc::GainController2::GetRecommendedInputVolume

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/gain_controller2.h, строка 75 · prototype

```
absl::optional<int> webrtc::GainController2::GetRecommendedInputVolume() const
```

Комментарий исходника

```
Returns the recommended input volume if input volume controller is enabled
and if a volume recommendation is available.
```

<a id="sym-2010386"></a>

## webrtc::HighPassFilter::HighPassFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/high_pass_filter.h, строка 26 · prototype

```
webrtc::HighPassFilter::HighPassFilter(int sample_rate_hz,size_t num_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010387"></a>

## webrtc::HighPassFilter::~HighPassFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/high_pass_filter.h, строка 27 · prototype

```
webrtc::HighPassFilter::~HighPassFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010388"></a>

## webrtc::HighPassFilter::HighPassFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/high_pass_filter.h, строка 28 · prototype

```
webrtc::HighPassFilter::HighPassFilter(const HighPassFilter &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010389"></a>

## webrtc::HighPassFilter::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/high_pass_filter.h, строка 29 · prototype

```
HighPassFilter & webrtc::HighPassFilter::operator =(const HighPassFilter &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010390"></a>

## webrtc::HighPassFilter::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/high_pass_filter.h, строка 31 · prototype

```
void webrtc::HighPassFilter::Process(AudioBuffer * audio,bool use_split_band_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010391"></a>

## webrtc::HighPassFilter::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/high_pass_filter.h, строка 32 · prototype

```
void webrtc::HighPassFilter::Process(std::vector<std::vector<float>> * audio)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010392"></a>

## webrtc::HighPassFilter::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/high_pass_filter.h, строка 33 · prototype

```
void webrtc::HighPassFilter::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010393"></a>

## webrtc::HighPassFilter::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/high_pass_filter.h, строка 34 · prototype

```
void webrtc::HighPassFilter::Reset(size_t num_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010394"></a>

## webrtc::HighPassFilter::sample_rate_hz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/high_pass_filter.h, строка 36 · function

```
int webrtc::HighPassFilter::sample_rate_hz() const
```

AST · строки 36–36

```
36 Возвращает sample_rate_hz_
```

<a id="sym-2010395"></a>

## webrtc::HighPassFilter::num_channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/high_pass_filter.h, строка 37 · function

```
size_t webrtc::HighPassFilter::num_channels() const
```

Возвращает результат filters_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает filters_.size()
```

<a id="sym-2010396"></a>

## webrtc::InternalAPMConfig::InternalAPMConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/aec_dump.h, строка 28 · prototype

```
webrtc::InternalAPMConfig::InternalAPMConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010397"></a>

## webrtc::InternalAPMConfig::InternalAPMConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/aec_dump.h, строка 29 · prototype

```
webrtc::InternalAPMConfig::InternalAPMConfig(const InternalAPMConfig &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010398"></a>

## webrtc::InternalAPMConfig::InternalAPMConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/aec_dump.h, строка 30 · prototype

```
webrtc::InternalAPMConfig::InternalAPMConfig(InternalAPMConfig &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010399"></a>

## webrtc::InternalAPMConfig::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/aec_dump.h, строка 32 · prototype

```
InternalAPMConfig & webrtc::InternalAPMConfig::operator =(const InternalAPMConfig &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010400"></a>

## webrtc::InternalAPMConfig::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/aec_dump.h, строка 33 · prototype

```
InternalAPMConfig & webrtc::InternalAPMConfig::operator =(InternalAPMConfig &&)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010401"></a>

## webrtc::InternalAPMConfig::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/aec_dump.h, строка 35 · prototype

```
bool webrtc::InternalAPMConfig::operator ==(const InternalAPMConfig & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010402"></a>

## webrtc::AecDump::~AecDump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/aec_dump.h, строка 75 · prototype

```
webrtc::AecDump::~AecDump()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2010403"></a>

## webrtc::AecDump::WriteInitMessage

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/aec_dump.h, строка 78 · prototype

```
void webrtc::AecDump::WriteInitMessage(const ProcessingConfig & api_format,int64_t time_now_ms)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010404"></a>

## webrtc::AecDump::WriteInitMessage

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/aec_dump.h, строка 81 · function

```
ABSL_DEPRECATED ("")void webrtc::AecDump::WriteInitMessage(const ProcessingConfig & api_format)
```

Передаёт управление WriteInitMessage с аргументами api_format, 0. Сам вызов записан как отдельная инструкция.

AST · строки 81–83

```
82 Вызывает WriteInitMessage(api_format, 0)
```

<a id="sym-2010405"></a>

## webrtc::AecDump::AddCaptureStreamInput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/aec_dump.h, строка 88 · prototype

```
void webrtc::AecDump::AddCaptureStreamInput(const AudioFrameView<const float> & src)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010406"></a>

## webrtc::AecDump::AddCaptureStreamOutput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/aec_dump.h, строка 90 · prototype

```
void webrtc::AecDump::AddCaptureStreamOutput(const AudioFrameView<const float> & src)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010407"></a>

## webrtc::AecDump::AddCaptureStreamInput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/aec_dump.h, строка 92 · prototype

```
void webrtc::AecDump::AddCaptureStreamInput(const int16_t * const data,int num_channels,int samples_per_channel)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010408"></a>

## webrtc::AecDump::AddCaptureStreamOutput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/aec_dump.h, строка 95 · prototype

```
void webrtc::AecDump::AddCaptureStreamOutput(const int16_t * const data,int num_channels,int samples_per_channel)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010409"></a>

## webrtc::AecDump::AddAudioProcessingState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/aec_dump.h, строка 98 · prototype

```
void webrtc::AecDump::AddAudioProcessingState(const AudioProcessingState & state)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010410"></a>

## webrtc::AecDump::WriteCaptureStreamMessage

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/aec_dump.h, строка 99 · prototype

```
void webrtc::AecDump::WriteCaptureStreamMessage()
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010411"></a>

## webrtc::AecDump::WriteRenderStreamMessage

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/aec_dump.h, строка 102 · prototype

```
void webrtc::AecDump::WriteRenderStreamMessage(const int16_t * const data,int num_channels,int samples_per_channel)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010412"></a>

## webrtc::AecDump::WriteRenderStreamMessage

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/aec_dump.h, строка 105 · prototype

```
void webrtc::AecDump::WriteRenderStreamMessage(const AudioFrameView<const float> & src)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010413"></a>

## webrtc::AecDump::WriteRuntimeSetting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/aec_dump.h, строка 108 · prototype

```
void webrtc::AecDump::WriteRuntimeSetting(const AudioProcessing::RuntimeSetting & runtime_setting)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010414"></a>

## webrtc::AecDump::WriteConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/aec_dump.h, строка 112 · prototype

```
void webrtc::AecDump::WriteConfig(const InternalAPMConfig & config)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010415"></a>

## webrtc::ProcessAudioFrame

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_frame_proxies.h, строка 27 · prototype

```
int webrtc::ProcessAudioFrame(AudioProcessing * ap,AudioFrame * frame)
```

Комментарий исходника

```
Processes a 10 ms `frame` of the primary audio stream using the provided
AudioProcessing object. On the client-side, this is the near-end (or
captured) audio. The `sample_rate_hz_`, `num_channels_`, and
`samples_per_channel_` members of `frame` must be valid. If changed from the
previous call to this function, it will trigger an initialization of the
provided AudioProcessing object.
The function returns any error codes passed from the AudioProcessing
ProcessStream method.
```

<a id="sym-2010416"></a>

## webrtc::ProcessReverseAudioFrame

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_frame_proxies.h, строка 37 · prototype

```
int webrtc::ProcessReverseAudioFrame(AudioProcessing * ap,AudioFrame * frame)
```

Комментарий исходника

```
Processes a 10 ms `frame` of the reverse direction audio stream using the
provided AudioProcessing object. The frame may be modified. On the
client-side, this is the far-end (or to be rendered) audio. The
`sample_rate_hz_`, `num_channels_`, and `samples_per_channel_` members of
`frame` must be valid. If changed from the previous call to this function, it
will trigger an initialization of the provided AudioProcessing object.
The function returns any error codes passed from the AudioProcessing
ProcessReverseStream method.
```

<a id="sym-2010417"></a>

## webrtc::AudioFrameView::AudioFrameView

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_frame_view.h, строка 25 · function

```
webrtc::AudioFrameView::AudioFrameView(T * const * audio_samples,int num_channels,int channel_size)
```

AST · строки 25–31

```
26 Инициализирует — : audio_samples_(audio_samples), num_channels_(num_channels), channel_size_(channel_size)
29 Вызывает RTC_DCHECK_GE(num_channels_, 0)
30 Вызывает RTC_DCHECK_GE(channel_size_, 0)
```

<a id="sym-2010418"></a>

## webrtc::AudioFrameView::AudioFrameView

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_frame_view.h, строка 36 · function

```
webrtc::AudioFrameView::AudioFrameView(AudioFrameView<U> other)
```

AST · строки 36–39

```
37 Инициализирует — : audio_samples_(other.data()), num_channels_(other.num_channels()), channel_size_(other.samples_per_channel())
39 Пустое тело функции.
```

<a id="sym-2010419"></a>

## webrtc::AudioFrameView::AudioFrameView

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_frame_view.h, строка 41 · prototype

```
webrtc::AudioFrameView::AudioFrameView()
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010420"></a>

## webrtc::AudioFrameView::num_channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_frame_view.h, строка 43 · function

```
int webrtc::AudioFrameView::num_channels() const
```

AST · строки 43–43

```
43 Возвращает num_channels_
```

<a id="sym-2010421"></a>

## webrtc::AudioFrameView::samples_per_channel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_frame_view.h, строка 45 · function

```
int webrtc::AudioFrameView::samples_per_channel() const
```

AST · строки 45–45

```
45 Возвращает channel_size_
```

<a id="sym-2010422"></a>

## webrtc::AudioFrameView::channel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_frame_view.h, строка 47 · function

```
rtc::ArrayView<T> webrtc::AudioFrameView::channel(int idx)
```

AST · строки 47–51

```
48 Вызывает RTC_DCHECK_LE(0, idx)
49 Вызывает RTC_DCHECK_LE(idx, num_channels_)
50 Возвращает rtc::ArrayView<T>(audio_samples_[idx], channel_size_)
```

<a id="sym-2010423"></a>

## webrtc::AudioFrameView::channel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_frame_view.h, строка 53 · function

```
rtc::ArrayView<const T> webrtc::AudioFrameView::channel(int idx) const
```

AST · строки 53–57

```
54 Вызывает RTC_DCHECK_LE(0, idx)
55 Вызывает RTC_DCHECK_LE(idx, num_channels_)
56 Возвращает rtc::ArrayView<const T>(audio_samples_[idx], channel_size_)
```

<a id="sym-2010424"></a>

## webrtc::AudioFrameView::data

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_frame_view.h, строка 59 · function

```
T * const * webrtc::AudioFrameView::data()
```

AST · строки 59–59

```
59 Возвращает audio_samples_
```

<a id="sym-2010425"></a>

## webrtc::AudioProcessing::Config::CaptureLevelAdjustment::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 173 · prototype

```
bool webrtc::AudioProcessing::Config::CaptureLevelAdjustment::operator ==(const CaptureLevelAdjustment & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010426"></a>

## webrtc::AudioProcessing::Config::CaptureLevelAdjustment::operator !=

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 174 · function

```
bool webrtc::AudioProcessing::Config::CaptureLevelAdjustment::operator !=(const CaptureLevelAdjustment & rhs) const
```

AST · строки 174–176

```
175 Возвращает !(*this == rhs)
```

<a id="sym-2010427"></a>

## webrtc::AudioProcessing::Config::CaptureLevelAdjustment::AnalogMicGainEmulation::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 183 · prototype

```
bool webrtc::AudioProcessing::Config::CaptureLevelAdjustment::AnalogMicGainEmulation::operator ==(const AnalogMicGainEmulation & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010428"></a>

## webrtc::AudioProcessing::Config::CaptureLevelAdjustment::AnalogMicGainEmulation::operator !=

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 184 · function

```
bool webrtc::AudioProcessing::Config::CaptureLevelAdjustment::AnalogMicGainEmulation::operator !=(const AnalogMicGainEmulation & rhs) const
```

AST · строки 184–186

```
185 Возвращает !(*this == rhs)
```

<a id="sym-2010429"></a>

## webrtc::AudioProcessing::Config::GainController1::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 228 · prototype

```
bool webrtc::AudioProcessing::Config::GainController1::operator ==(const GainController1 & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010430"></a>

## webrtc::AudioProcessing::Config::GainController1::operator !=

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 229 · function

```
bool webrtc::AudioProcessing::Config::GainController1::operator !=(const GainController1 & rhs) const
```

AST · строки 229–231

```
230 Возвращает !(*this == rhs)
```

<a id="sym-2010431"></a>

## webrtc::AudioProcessing::Config::GainController2::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 331 · prototype

```
bool webrtc::AudioProcessing::Config::GainController2::operator ==(const GainController2 & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010432"></a>

## webrtc::AudioProcessing::Config::GainController2::operator !=

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 332 · function

```
bool webrtc::AudioProcessing::Config::GainController2::operator !=(const GainController2 & rhs) const
```

AST · строки 332–334

```
333 Возвращает !(*this == rhs)
```

<a id="sym-2010433"></a>

## webrtc::AudioProcessing::Config::GainController2::AdaptiveDigital::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 341 · prototype

```
bool webrtc::AudioProcessing::Config::GainController2::AdaptiveDigital::operator ==(const AdaptiveDigital & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010434"></a>

## webrtc::AudioProcessing::Config::GainController2::AdaptiveDigital::operator !=

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 342 · function

```
bool webrtc::AudioProcessing::Config::GainController2::AdaptiveDigital::operator !=(const AdaptiveDigital & rhs) const
```

AST · строки 342–344

```
343 Возвращает !(*this == rhs)
```

<a id="sym-2010435"></a>

## webrtc::AudioProcessing::Config::GainController2::InputVolumeController::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 363 · prototype

```
bool webrtc::AudioProcessing::Config::GainController2::InputVolumeController::operator ==(const InputVolumeController & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010436"></a>

## webrtc::AudioProcessing::Config::GainController2::InputVolumeController::operator !=

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 364 · function

```
bool webrtc::AudioProcessing::Config::GainController2::InputVolumeController::operator !=(const InputVolumeController & rhs) const
```

AST · строки 364–366

```
365 Возвращает !(*this == rhs)
```

<a id="sym-2010437"></a>

## webrtc::AudioProcessing::Config::ToString

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 371 · prototype

```
std::string webrtc::AudioProcessing::Config::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010438"></a>

## webrtc::AudioProcessing::RuntimeSetting::RuntimeSetting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 396 · function

```
webrtc::AudioProcessing::RuntimeSetting::RuntimeSetting()
```

AST · строки 396–396

```
396 Инициализирует — : type_(Type::kNotSpecified), value_(0.0f)
396 Пустое тело функции.
```

<a id="sym-2010439"></a>

## webrtc::AudioProcessing::RuntimeSetting::~RuntimeSetting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 397 · prototype

```
webrtc::AudioProcessing::RuntimeSetting::~RuntimeSetting()
```

Явное объявление · строки 397–397

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2010440"></a>

## webrtc::AudioProcessing::RuntimeSetting::CreateCapturePreGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 399 · function

```
RuntimeSetting webrtc::AudioProcessing::RuntimeSetting::CreateCapturePreGain(float gain)
```

AST · строки 399–401

```
400 Возвращает {Type::kCapturePreGain, gain}
```

<a id="sym-2010441"></a>

## webrtc::AudioProcessing::RuntimeSetting::CreateCapturePostGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 403 · function

```
RuntimeSetting webrtc::AudioProcessing::RuntimeSetting::CreateCapturePostGain(float gain)
```

AST · строки 403–405

```
404 Возвращает {Type::kCapturePostGain, gain}
```

<a id="sym-2010442"></a>

## webrtc::AudioProcessing::RuntimeSetting::CreateCompressionGainDb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 409 · function

```
RuntimeSetting webrtc::AudioProcessing::RuntimeSetting::CreateCompressionGainDb(int gain_db)
```

AST · строки 409–413

```
410 Вызывает RTC_DCHECK_GE(gain_db, 0)
411 Вызывает RTC_DCHECK_LE(gain_db, 90)
412 Возвращает {Type::kCaptureCompressionGain, static_cast<float>(gain_db)}
```

<a id="sym-2010443"></a>

## webrtc::AudioProcessing::RuntimeSetting::CreateCaptureFixedPostGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 417 · function

```
RuntimeSetting webrtc::AudioProcessing::RuntimeSetting::CreateCaptureFixedPostGain(float gain_db)
```

AST · строки 417–421

```
418 Вызывает RTC_DCHECK_GE(gain_db, 0.0f)
419 Вызывает RTC_DCHECK_LE(gain_db, 90.0f)
420 Возвращает {Type::kCaptureFixedPostGain, gain_db}
```

<a id="sym-2010444"></a>

## webrtc::AudioProcessing::RuntimeSetting::CreatePlayoutAudioDeviceChange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 425 · function

```
RuntimeSetting webrtc::AudioProcessing::RuntimeSetting::CreatePlayoutAudioDeviceChange(PlayoutAudioDeviceInfo audio_device)
```

AST · строки 425–428

```
427 Возвращает {Type::kPlayoutAudioDeviceChange, audio_device}
```

<a id="sym-2010445"></a>

## webrtc::AudioProcessing::RuntimeSetting::CreatePlayoutVolumeChange

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 432 · function

```
RuntimeSetting webrtc::AudioProcessing::RuntimeSetting::CreatePlayoutVolumeChange(int volume)
```

AST · строки 432–434

```
433 Возвращает {Type::kPlayoutVolumeChange, volume}
```

<a id="sym-2010446"></a>

## webrtc::AudioProcessing::RuntimeSetting::CreateCustomRenderSetting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 436 · function

```
RuntimeSetting webrtc::AudioProcessing::RuntimeSetting::CreateCustomRenderSetting(float payload)
```

AST · строки 436–438

```
437 Возвращает {Type::kCustomRenderProcessingRuntimeSetting, payload}
```

<a id="sym-2010447"></a>

## webrtc::AudioProcessing::RuntimeSetting::CreateCaptureOutputUsedSetting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 440 · function

```
RuntimeSetting webrtc::AudioProcessing::RuntimeSetting::CreateCaptureOutputUsedSetting(bool capture_output_used)
```

AST · строки 440–443

```
442 Возвращает {Type::kCaptureOutputUsed, capture_output_used}
```

<a id="sym-2010448"></a>

## webrtc::AudioProcessing::RuntimeSetting::type

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 445 · function

```
Type webrtc::AudioProcessing::RuntimeSetting::type() const
```

AST · строки 445–445

```
445 Возвращает type_
```

<a id="sym-2010449"></a>

## webrtc::AudioProcessing::RuntimeSetting::GetFloat

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 448 · function

```
void webrtc::AudioProcessing::RuntimeSetting::GetFloat(float * value) const
```

AST · строки 448–451

```
449 Вызывает RTC_DCHECK(value)
450 Записывает в *value значение value_.float_value
```

<a id="sym-2010450"></a>

## webrtc::AudioProcessing::RuntimeSetting::GetInt

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 452 · function

```
void webrtc::AudioProcessing::RuntimeSetting::GetInt(int * value) const
```

AST · строки 452–455

```
453 Вызывает RTC_DCHECK(value)
454 Записывает в *value значение value_.int_value
```

<a id="sym-2010451"></a>

## webrtc::AudioProcessing::RuntimeSetting::GetBool

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 456 · function

```
void webrtc::AudioProcessing::RuntimeSetting::GetBool(bool * value) const
```

AST · строки 456–459

```
457 Вызывает RTC_DCHECK(value)
458 Записывает в *value значение value_.bool_value
```

<a id="sym-2010452"></a>

## webrtc::AudioProcessing::RuntimeSetting::GetPlayoutAudioDeviceInfo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 460 · function

```
void webrtc::AudioProcessing::RuntimeSetting::GetPlayoutAudioDeviceInfo(PlayoutAudioDeviceInfo * value) const
```

AST · строки 460–463

```
461 Вызывает RTC_DCHECK(value)
462 Записывает в *value значение value_.playout_audio_device_info
```

<a id="sym-2010453"></a>

## webrtc::AudioProcessing::RuntimeSetting::RuntimeSetting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 466 · function

```
webrtc::AudioProcessing::RuntimeSetting::RuntimeSetting(Type id,float value)
```

AST · строки 466–466

```
466 Инициализирует — : type_(id), value_(value)
466 Пустое тело функции.
```

<a id="sym-2010454"></a>

## webrtc::AudioProcessing::RuntimeSetting::RuntimeSetting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 467 · function

```
webrtc::AudioProcessing::RuntimeSetting::RuntimeSetting(Type id,int value)
```

AST · строки 467–467

```
467 Инициализирует — : type_(id), value_(value)
467 Пустое тело функции.
```

<a id="sym-2010455"></a>

## webrtc::AudioProcessing::RuntimeSetting::RuntimeSetting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 468 · function

```
webrtc::AudioProcessing::RuntimeSetting::RuntimeSetting(Type id,PlayoutAudioDeviceInfo value)
```

AST · строки 468–469

```
469 Инициализирует — : type_(id), value_(value)
469 Пустое тело функции.
```

<a id="sym-2010456"></a>

## webrtc::AudioProcessing::RuntimeSetting::U::U

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 472 · function

```
webrtc::AudioProcessing::RuntimeSetting::U::U()
```

AST · строки 472–472

```
472 Пустое тело функции.
```

<a id="sym-2010457"></a>

## webrtc::AudioProcessing::RuntimeSetting::U::U

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 473 · function

```
webrtc::AudioProcessing::RuntimeSetting::U::U(int value)
```

AST · строки 473–473

```
473 Инициализирует — : int_value(value)
473 Пустое тело функции.
```

<a id="sym-2010458"></a>

## webrtc::AudioProcessing::RuntimeSetting::U::U

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 474 · function

```
webrtc::AudioProcessing::RuntimeSetting::U::U(float value)
```

AST · строки 474–474

```
474 Инициализирует — : float_value(value)
474 Пустое тело функции.
```

<a id="sym-2010459"></a>

## webrtc::AudioProcessing::RuntimeSetting::U::U

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 475 · function

```
webrtc::AudioProcessing::RuntimeSetting::U::U(PlayoutAudioDeviceInfo value)
```

AST · строки 475–475

```
475 Инициализирует — : playout_audio_device_info(value)
475 Пустое тело функции.
```

<a id="sym-2010460"></a>

## webrtc::AudioProcessing::~AudioProcessing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 483 · function

```
webrtc::AudioProcessing::~AudioProcessing()
```

AST · строки 483–483

```
483 Пустое тело функции.
```

<a id="sym-2010461"></a>

## webrtc::AudioProcessing::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 495 · prototype

```
int webrtc::AudioProcessing::Initialize()
```

Явное объявление · строки 495–495

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010462"></a>

## webrtc::AudioProcessing::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 506 · prototype

```
int webrtc::AudioProcessing::Initialize(const ProcessingConfig & processing_config)
```

Явное объявление · строки 506–506

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010463"></a>

## webrtc::AudioProcessing::ApplyConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 510 · prototype

```
void webrtc::AudioProcessing::ApplyConfig(const Config & config)
```

Явное объявление · строки 510–510

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010464"></a>

## webrtc::AudioProcessing::proc_sample_rate_hz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 514 · prototype

```
int webrtc::AudioProcessing::proc_sample_rate_hz() const
```

Явное объявление · строки 514–514

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010465"></a>

## webrtc::AudioProcessing::proc_split_sample_rate_hz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 515 · prototype

```
int webrtc::AudioProcessing::proc_split_sample_rate_hz() const
```

Явное объявление · строки 515–515

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010466"></a>

## webrtc::AudioProcessing::num_input_channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 516 · prototype

```
size_t webrtc::AudioProcessing::num_input_channels() const
```

Явное объявление · строки 516–516

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010467"></a>

## webrtc::AudioProcessing::num_proc_channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 517 · prototype

```
size_t webrtc::AudioProcessing::num_proc_channels() const
```

Явное объявление · строки 517–517

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010468"></a>

## webrtc::AudioProcessing::num_output_channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 518 · prototype

```
size_t webrtc::AudioProcessing::num_output_channels() const
```

Явное объявление · строки 518–518

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010469"></a>

## webrtc::AudioProcessing::num_reverse_channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 519 · prototype

```
size_t webrtc::AudioProcessing::num_reverse_channels() const
```

Явное объявление · строки 519–519

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010470"></a>

## webrtc::AudioProcessing::set_output_will_be_muted

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 526 · prototype

```
void webrtc::AudioProcessing::set_output_will_be_muted(bool muted)
```

Явное объявление · строки 526–526

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010471"></a>

## webrtc::AudioProcessing::SetRuntimeSetting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 529 · prototype

```
void webrtc::AudioProcessing::SetRuntimeSetting(RuntimeSetting setting)
```

Явное объявление · строки 529–529

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010472"></a>

## webrtc::AudioProcessing::PostRuntimeSetting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 533 · prototype

```
bool webrtc::AudioProcessing::PostRuntimeSetting(RuntimeSetting setting)
```

Явное объявление · строки 533–533

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010473"></a>

## webrtc::AudioProcessing::ProcessStream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 538 · prototype

```
int webrtc::AudioProcessing::ProcessStream(const int16_t * const src,const StreamConfig & input_config,const StreamConfig & output_config,int16_t * const dest)
```

Явное объявление · строки 538–538

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010474"></a>

## webrtc::AudioProcessing::ProcessStream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 550 · prototype

```
int webrtc::AudioProcessing::ProcessStream(const float * const * src,const StreamConfig & input_config,const StreamConfig & output_config,float * const * dest)
```

Явное объявление · строки 550–550

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010475"></a>

## webrtc::AudioProcessing::ProcessReverseStream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 558 · prototype

```
int webrtc::AudioProcessing::ProcessReverseStream(const int16_t * const src,const StreamConfig & input_config,const StreamConfig & output_config,int16_t * const dest)
```

Явное объявление · строки 558–558

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010476"></a>

## webrtc::AudioProcessing::ProcessReverseStream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 565 · prototype

```
int webrtc::AudioProcessing::ProcessReverseStream(const float * const * src,const StreamConfig & input_config,const StreamConfig & output_config,float * const * dest)
```

Явное объявление · строки 565–565

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010477"></a>

## webrtc::AudioProcessing::AnalyzeReverseStream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 573 · prototype

```
int webrtc::AudioProcessing::AnalyzeReverseStream(const float * const * data,const StreamConfig & reverse_config)
```

Явное объявление · строки 573–573

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010478"></a>

## webrtc::AudioProcessing::GetLinearAecOutput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 580 · prototype

```
bool webrtc::AudioProcessing::GetLinearAecOutput(rtc::ArrayView<std::array<float,160>> linear_output) const
```

Явное объявление · строки 580–580

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010479"></a>

## webrtc::AudioProcessing::set_stream_analog_level

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 586 · prototype

```
void webrtc::AudioProcessing::set_stream_analog_level(int level)
```

Явное объявление · строки 586–586

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010480"></a>

## webrtc::AudioProcessing::recommended_stream_analog_level

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 592 · prototype

```
int webrtc::AudioProcessing::recommended_stream_analog_level() const
```

Явное объявление · строки 592–592

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010481"></a>

## webrtc::AudioProcessing::set_stream_delay_ms

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 607 · prototype

```
int webrtc::AudioProcessing::set_stream_delay_ms(int delay)
```

Явное объявление · строки 607–607

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010482"></a>

## webrtc::AudioProcessing::stream_delay_ms

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 608 · prototype

```
int webrtc::AudioProcessing::stream_delay_ms() const
```

Явное объявление · строки 608–608

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010483"></a>

## webrtc::AudioProcessing::set_stream_key_pressed

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 612 · prototype

```
void webrtc::AudioProcessing::set_stream_key_pressed(bool key_pressed)
```

Явное объявление · строки 612–612

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010484"></a>

## webrtc::AudioProcessing::CreateAndAttachAecDump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 623 · prototype

```
bool webrtc::AudioProcessing::CreateAndAttachAecDump(absl::string_view file_name,int64_t max_log_size_bytes,rtc::TaskQueue * worker_queue)
```

Явное объявление · строки 623–623

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010485"></a>

## webrtc::AudioProcessing::CreateAndAttachAecDump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 626 · prototype

```
bool webrtc::AudioProcessing::CreateAndAttachAecDump(FILE * handle,int64_t max_log_size_bytes,rtc::TaskQueue * worker_queue)
```

Явное объявление · строки 626–626

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010486"></a>

## webrtc::AudioProcessing::AttachAecDump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 638 · prototype

```
void webrtc::AudioProcessing::AttachAecDump(std::unique_ptr<AecDump> aec_dump)
```

Явное объявление · строки 638–638

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010487"></a>

## webrtc::AudioProcessing::DetachAecDump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 643 · prototype

```
void webrtc::AudioProcessing::DetachAecDump()
```

Явное объявление · строки 643–643

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010488"></a>

## webrtc::AudioProcessing::GetStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 646 · prototype

```
AudioProcessingStats webrtc::AudioProcessing::GetStatistics()
```

Явное объявление · строки 646–646

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010489"></a>

## webrtc::AudioProcessing::GetStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 652 · prototype

```
AudioProcessingStats webrtc::AudioProcessing::GetStatistics(bool has_remote_tracks)
```

Явное объявление · строки 652–652

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010490"></a>

## webrtc::AudioProcessing::GetConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 655 · prototype

```
AudioProcessing::Config webrtc::AudioProcessing::GetConfig() const
```

Явное объявление · строки 655–655

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010491"></a>

## webrtc::AudioProcessing::GetFrameSize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 719 · function

```
int webrtc::AudioProcessing::GetFrameSize(int sample_rate_hz)
```

AST · строки 719–719

```
719 Возвращает sample_rate_hz / 100
```

<a id="sym-2010492"></a>

## webrtc::AudioProcessingBuilder::AudioProcessingBuilder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 724 · prototype

```
webrtc::AudioProcessingBuilder::AudioProcessingBuilder()
```

Вхождение вызова · строки 724–724

```
724 В теле другой функции вызывается AudioProcessingBuilder(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2010493"></a>

## webrtc::AudioProcessingBuilder::AudioProcessingBuilder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 725 · prototype

```
webrtc::AudioProcessingBuilder::AudioProcessingBuilder(const AudioProcessingBuilder &)
```

Явное объявление · строки 725–725

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010494"></a>

## webrtc::AudioProcessingBuilder::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 726 · prototype

```
AudioProcessingBuilder & webrtc::AudioProcessingBuilder::operator =(const AudioProcessingBuilder &)
```

Явное объявление · строки 726–726

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010495"></a>

## webrtc::AudioProcessingBuilder::~AudioProcessingBuilder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 727 · prototype

```
webrtc::AudioProcessingBuilder::~AudioProcessingBuilder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010496"></a>

## webrtc::AudioProcessingBuilder::SetConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 730 · function

```
AudioProcessingBuilder & webrtc::AudioProcessingBuilder::SetConfig(const AudioProcessing::Config & config)
```

Границы Ctags · строки 730–733

```
731 Записывает в config_ значение config
732 Возвращает *this
```

<a id="sym-2010497"></a>

## webrtc::AudioProcessingBuilder::SetEchoControlFactory

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 736 · function

```
AudioProcessingBuilder & webrtc::AudioProcessingBuilder::SetEchoControlFactory(std::unique_ptr<EchoControlFactory> echo_control_factory)
```

Границы Ctags · строки 736–740

```
738 Записывает в echo_control_factory_ значение std::move(echo_control_factory)
739 Возвращает *this
```

<a id="sym-2010498"></a>

## webrtc::AudioProcessingBuilder::SetCapturePostProcessing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 743 · function

```
AudioProcessingBuilder & webrtc::AudioProcessingBuilder::SetCapturePostProcessing(std::unique_ptr<CustomProcessing> capture_post_processing)
```

Границы Ctags · строки 743–747

```
745 Записывает в capture_post_processing_ значение std::move(capture_post_processing)
746 Возвращает *this
```

<a id="sym-2010499"></a>

## webrtc::AudioProcessingBuilder::SetRenderPreProcessing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 750 · function

```
AudioProcessingBuilder & webrtc::AudioProcessingBuilder::SetRenderPreProcessing(std::unique_ptr<CustomProcessing> render_pre_processing)
```

Границы Ctags · строки 750–754

```
752 Записывает в render_pre_processing_ значение std::move(render_pre_processing)
753 Возвращает *this
```

<a id="sym-2010500"></a>

## webrtc::AudioProcessingBuilder::SetEchoDetector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 757 · function

```
AudioProcessingBuilder & webrtc::AudioProcessingBuilder::SetEchoDetector(rtc::scoped_refptr<EchoDetector> echo_detector)
```

Границы Ctags · строки 757–761

```
759 Записывает в echo_detector_ значение std::move(echo_detector)
760 Возвращает *this
```

<a id="sym-2010501"></a>

## webrtc::AudioProcessingBuilder::SetCaptureAnalyzer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 764 · function

```
AudioProcessingBuilder & webrtc::AudioProcessingBuilder::SetCaptureAnalyzer(std::unique_ptr<CustomAudioAnalyzer> capture_analyzer)
```

Границы Ctags · строки 764–768

```
766 Записывает в capture_analyzer_ значение std::move(capture_analyzer)
767 Возвращает *this
```

<a id="sym-2010502"></a>

## webrtc::AudioProcessingBuilder::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 774 · prototype

```
rtc::scoped_refptr<AudioProcessing> webrtc::AudioProcessingBuilder::Create()
```

Комментарий исходника

```
Creates an APM instance with the specified config or the default one if
unspecified. Injects the specified components transferring the ownership
to the newly created APM instance - i.e., except for the config, the
builder is reset to its initial state.
```

<a id="sym-2010503"></a>

## webrtc::StreamConfig::StreamConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 789 · function

```
webrtc::StreamConfig::StreamConfig(int sample_rate_hz=0,size_t num_channels=0)
```

AST · строки 789–792

```
790 Инициализирует — : sample_rate_hz_(sample_rate_hz), num_channels_(num_channels), num_frames_(calculate_frames(sample_rate_hz))
792 Пустое тело функции.
```

<a id="sym-2010504"></a>

## webrtc::StreamConfig::set_sample_rate_hz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 794 · function

```
void webrtc::StreamConfig::set_sample_rate_hz(int value)
```

AST · строки 794–797

```
795 Записывает в sample_rate_hz_ значение value
796 Записывает в num_frames_ значение calculate_frames(value)
```

<a id="sym-2010505"></a>

## webrtc::StreamConfig::set_num_channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 798 · function

```
void webrtc::StreamConfig::set_num_channels(size_t value)
```

Выполняет присваивание num_channels_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 798–798

```
798 Записывает в num_channels_ значение value
```

<a id="sym-2010506"></a>

## webrtc::StreamConfig::sample_rate_hz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 800 · function

```
int webrtc::StreamConfig::sample_rate_hz() const
```

AST · строки 800–800

```
800 Возвращает sample_rate_hz_
```

<a id="sym-2010507"></a>

## webrtc::StreamConfig::num_channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 803 · function

```
size_t webrtc::StreamConfig::num_channels() const
```

AST · строки 803–803

```
803 Возвращает num_channels_
```

<a id="sym-2010508"></a>

## webrtc::StreamConfig::num_frames

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 805 · function

```
size_t webrtc::StreamConfig::num_frames() const
```

AST · строки 805–805

```
805 Возвращает num_frames_
```

<a id="sym-2010509"></a>

## webrtc::StreamConfig::num_samples

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 806 · function

```
size_t webrtc::StreamConfig::num_samples() const
```

AST · строки 806–806

```
806 Возвращает num_channels_ * num_frames_
```

<a id="sym-2010510"></a>

## webrtc::StreamConfig::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 808 · function

```
bool webrtc::StreamConfig::operator ==(const StreamConfig & other) const
```

AST · строки 808–811

```
809 Возвращает sample_rate_hz_ == other.sample_rate_hz_ && num_channels_ == other.num_channels_
```

<a id="sym-2010511"></a>

## webrtc::StreamConfig::operator !=

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 813 · function

```
bool webrtc::StreamConfig::operator !=(const StreamConfig & other) const
```

AST · строки 813–813

```
813 Возвращает !(*this == other)
```

<a id="sym-2010512"></a>

## webrtc::StreamConfig::calculate_frames

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 816 · function

```
size_t webrtc::StreamConfig::calculate_frames(int sample_rate_hz)
```

AST · строки 816–818

```
817 Возвращает static_cast<size_t>(AudioProcessing::GetFrameSize(sample_rate_hz))
```

<a id="sym-2010513"></a>

## webrtc::ProcessingConfig::input_stream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 835 · function

```
const StreamConfig & webrtc::ProcessingConfig::input_stream() const
```

Возвращает результат индексирования streams значением StreamName::kInputStream. Проверка допустимости индекса внутри оператора [] зависит от типа streams.

Границы Ctags · строки 835–837

```
836 Возвращает streams[StreamName::kInputStream]
```

<a id="sym-2010514"></a>

## webrtc::ProcessingConfig::output_stream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 838 · function

```
const StreamConfig & webrtc::ProcessingConfig::output_stream() const
```

Возвращает результат индексирования streams значением StreamName::kOutputStream. Проверка допустимости индекса внутри оператора [] зависит от типа streams.

Границы Ctags · строки 838–840

```
839 Возвращает streams[StreamName::kOutputStream]
```

<a id="sym-2010515"></a>

## webrtc::ProcessingConfig::reverse_input_stream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 841 · function

```
const StreamConfig & webrtc::ProcessingConfig::reverse_input_stream() const
```

Возвращает результат индексирования streams значением StreamName::kReverseInputStream. Проверка допустимости индекса внутри оператора [] зависит от типа streams.

Границы Ctags · строки 841–843

```
842 Возвращает streams[StreamName::kReverseInputStream]
```

<a id="sym-2010516"></a>

## webrtc::ProcessingConfig::reverse_output_stream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 844 · function

```
const StreamConfig & webrtc::ProcessingConfig::reverse_output_stream() const
```

Возвращает результат индексирования streams значением StreamName::kReverseOutputStream. Проверка допустимости индекса внутри оператора [] зависит от типа streams.

Границы Ctags · строки 844–846

```
845 Возвращает streams[StreamName::kReverseOutputStream]
```

<a id="sym-2010517"></a>

## webrtc::ProcessingConfig::input_stream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 848 · function

```
StreamConfig & webrtc::ProcessingConfig::input_stream()
```

Возвращает результат индексирования streams значением StreamName::kInputStream. Проверка допустимости индекса внутри оператора [] зависит от типа streams.

Границы Ctags · строки 848–848

```
848 Возвращает streams[StreamName::kInputStream]
```

<a id="sym-2010518"></a>

## webrtc::ProcessingConfig::output_stream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 849 · function

```
StreamConfig & webrtc::ProcessingConfig::output_stream()
```

Возвращает результат индексирования streams значением StreamName::kOutputStream. Проверка допустимости индекса внутри оператора [] зависит от типа streams.

Границы Ctags · строки 849–849

```
849 Возвращает streams[StreamName::kOutputStream]
```

<a id="sym-2010519"></a>

## webrtc::ProcessingConfig::reverse_input_stream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 850 · function

```
StreamConfig & webrtc::ProcessingConfig::reverse_input_stream()
```

Возвращает результат индексирования streams значением StreamName::kReverseInputStream. Проверка допустимости индекса внутри оператора [] зависит от типа streams.

Границы Ctags · строки 850–852

```
851 Возвращает streams[StreamName::kReverseInputStream]
```

<a id="sym-2010520"></a>

## webrtc::ProcessingConfig::reverse_output_stream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 853 · function

```
StreamConfig & webrtc::ProcessingConfig::reverse_output_stream()
```

Возвращает результат индексирования streams значением StreamName::kReverseOutputStream. Проверка допустимости индекса внутри оператора [] зависит от типа streams.

Границы Ctags · строки 853–855

```
854 Возвращает streams[StreamName::kReverseOutputStream]
```

<a id="sym-2010521"></a>

## webrtc::ProcessingConfig::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 857 · function

```
bool webrtc::ProcessingConfig::operator ==(const ProcessingConfig & other) const
```

AST · строки 857–864

```
858 Цикл — for (int i = 0; i < StreamName::kNumStreamNames; ++i)
859   Если (this->streams[i] != other.streams[i])
860     Возвращает false
863 Возвращает true
```

<a id="sym-2010522"></a>

## webrtc::ProcessingConfig::operator !=

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 866 · function

```
bool webrtc::ProcessingConfig::operator !=(const ProcessingConfig & other) const
```

AST · строки 866–868

```
867 Возвращает !(*this == other)
```

<a id="sym-2010523"></a>

## webrtc::CustomAudioAnalyzer::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 877 · prototype

```
void webrtc::CustomAudioAnalyzer::Initialize(int sample_rate_hz,int num_channels)
```

Явное объявление · строки 877–877

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010524"></a>

## webrtc::CustomAudioAnalyzer::Analyze

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 879 · prototype

```
void webrtc::CustomAudioAnalyzer::Analyze(const AudioBuffer * audio)
```

Явное объявление · строки 879–879

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010525"></a>

## webrtc::CustomAudioAnalyzer::ToString

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 881 · prototype

```
std::string webrtc::CustomAudioAnalyzer::ToString() const
```

Явное объявление · строки 881–881

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010526"></a>

## webrtc::CustomAudioAnalyzer::~CustomAudioAnalyzer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 883 · function

```
webrtc::CustomAudioAnalyzer::~CustomAudioAnalyzer()
```

AST · строки 883–883

```
883 Пустое тело функции.
```

<a id="sym-2010527"></a>

## webrtc::CustomProcessing::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 890 · prototype

```
void webrtc::CustomProcessing::Initialize(int sample_rate_hz,int num_channels)
```

Явное объявление · строки 890–890

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010528"></a>

## webrtc::CustomProcessing::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 892 · prototype

```
void webrtc::CustomProcessing::Process(AudioBuffer * audio)
```

Явное объявление · строки 892–892

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010529"></a>

## webrtc::CustomProcessing::ToString

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 894 · prototype

```
std::string webrtc::CustomProcessing::ToString() const
```

Явное объявление · строки 894–894

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010530"></a>

## webrtc::CustomProcessing::SetRuntimeSetting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 897 · prototype

```
void webrtc::CustomProcessing::SetRuntimeSetting(AudioProcessing::RuntimeSetting setting)
```

Комментарий исходника

```
Handles RuntimeSettings. TODO(webrtc:9262): make pure virtual
after updating dependencies.
```

<a id="sym-2010531"></a>

## webrtc::CustomProcessing::~CustomProcessing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 899 · function

```
webrtc::CustomProcessing::~CustomProcessing()
```

AST · строки 899–899

```
899 Пустое тело функции.
```

<a id="sym-2010532"></a>

## webrtc::EchoDetector::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 906 · prototype

```
void webrtc::EchoDetector::Initialize(int capture_sample_rate_hz,int num_capture_channels,int render_sample_rate_hz,int num_render_channels)
```

Явное объявление · строки 906–906

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010533"></a>

## webrtc::EchoDetector::AnalyzeRenderAudio

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 912 · prototype

```
void webrtc::EchoDetector::AnalyzeRenderAudio(rtc::ArrayView<const float> render_audio)
```

Явное объявление · строки 912–912

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010534"></a>

## webrtc::EchoDetector::AnalyzeCaptureAudio

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 915 · prototype

```
void webrtc::EchoDetector::AnalyzeCaptureAudio(rtc::ArrayView<const float> capture_audio)
```

Явное объявление · строки 915–915

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010535"></a>

## webrtc::EchoDetector::GetMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing.h, строка 924 · prototype

```
Metrics webrtc::EchoDetector::GetMetrics() const
```

Явное объявление · строки 924–924

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010536"></a>

## webrtc::AudioProcessingStats::AudioProcessingStats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing_statistics.h, строка 23 · prototype

```
webrtc::AudioProcessingStats::AudioProcessingStats()
```

Вхождение вызова · строки 23–23

```
23 В теле другой функции вызывается AudioProcessingStats(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2010537"></a>

## webrtc::AudioProcessingStats::AudioProcessingStats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing_statistics.h, строка 24 · prototype

```
webrtc::AudioProcessingStats::AudioProcessingStats(const AudioProcessingStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010538"></a>

## webrtc::AudioProcessingStats::~AudioProcessingStats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/audio_processing_statistics.h, строка 25 · prototype

```
webrtc::AudioProcessingStats::~AudioProcessingStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010539"></a>

## webrtc::test::MockCustomProcessing::~MockCustomProcessing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/mock_audio_processing.h, строка 27 · function

```
webrtc::test::MockCustomProcessing::~MockCustomProcessing()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-2010540"></a>

## webrtc::test::MockCustomAudioAnalyzer::~MockCustomAudioAnalyzer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/mock_audio_processing.h, строка 42 · function

```
webrtc::test::MockCustomAudioAnalyzer::~MockCustomAudioAnalyzer()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-2010541"></a>

## webrtc::test::MockEchoControl::~MockEchoControl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/mock_audio_processing.h, строка 53 · function

```
webrtc::test::MockEchoControl::~MockEchoControl()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-2010542"></a>

## webrtc::test::MockEchoDetector::~MockEchoDetector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/mock_audio_processing.h, строка 73 · function

```
webrtc::test::MockEchoDetector::~MockEchoDetector()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-2010543"></a>

## webrtc::test::MockAudioProcessing::MockAudioProcessing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/mock_audio_processing.h, строка 94 · function

```
webrtc::test::MockAudioProcessing::MockAudioProcessing()
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-2010544"></a>

## webrtc::test::MockAudioProcessing::~MockAudioProcessing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/include/mock_audio_processing.h, строка 96 · function

```
webrtc::test::MockAudioProcessing::~MockAudioProcessing()
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-2010545"></a>

## webrtc::RawFileCloseFunctor::operator ()

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 44 · function

```
void webrtc::RawFileCloseFunctor::operator ()(FILE * f) const
```

Передаёт управление fclose с аргументами f. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает fclose(f)
```

<a id="sym-2010546"></a>

## webrtc::ApmDataDumper::ApmDataDumper

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 54 · prototype

```
webrtc::ApmDataDumper::ApmDataDumper(int instance_index)
```

Комментарий исходника

```
Constructor that takes an instance index that may
be used to distinguish data dumped from different
instances of the code.
```

<a id="sym-2010547"></a>

## webrtc::ApmDataDumper::ApmDataDumper

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 56 · prototype

```
webrtc::ApmDataDumper::ApmDataDumper()
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010548"></a>

## webrtc::ApmDataDumper::ApmDataDumper

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 57 · prototype

```
webrtc::ApmDataDumper::ApmDataDumper(const ApmDataDumper &)
```

Явное объявление · строки 57–57

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010549"></a>

## webrtc::ApmDataDumper::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 58 · prototype

```
ApmDataDumper & webrtc::ApmDataDumper::operator =(const ApmDataDumper &)
```

Явное объявление · строки 58–58

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010550"></a>

## webrtc::ApmDataDumper::~ApmDataDumper

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 60 · prototype

```
webrtc::ApmDataDumper::~ApmDataDumper()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010551"></a>

## webrtc::ApmDataDumper::SetActivated

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 63 · function

```
void webrtc::ApmDataDumper::SetActivated(bool activated)
```

AST · строки 63–67

```
64 Ветка препроцессора — #if WEBRTC_APM_DEBUG_DUMP == 1
65   Записывает в recording_activated_ значение activated
```

<a id="sym-2010552"></a>

## webrtc::ApmDataDumper::IsAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 70 · function

```
bool webrtc::ApmDataDumper::IsAvailable()
```

AST · строки 70–76

```
71 Ветка препроцессора — #if WEBRTC_APM_DEBUG_DUMP == 1
72   Возвращает true
73   Ветка препроцессора — #else
74     Возвращает false
```

<a id="sym-2010553"></a>

## webrtc::ApmDataDumper::SetDumpSetToUse

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 84 · function

```
void webrtc::ApmDataDumper::SetDumpSetToUse(int dump_set_to_use)
```

AST · строки 84–88

```
85 Ветка препроцессора — #if WEBRTC_APM_DEBUG_DUMP == 1
86   Записывает в dump_set_to_use_ значение dump_set_to_use
```

<a id="sym-2010554"></a>

## webrtc::ApmDataDumper::SetOutputDirectory

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 91 · function

```
void webrtc::ApmDataDumper::SetOutputDirectory(absl::string_view output_dir)
```

AST · строки 91–96

```
92 Ветка препроцессора — #if WEBRTC_APM_DEBUG_DUMP == 1
93   Вызывает RTC_CHECK_LT(output_dir.size(), kOutputDirMaxLength)
94   Вызывает rtc::strcpyn(output_dir_, output_dir.size(), output_dir)
```

<a id="sym-2010555"></a>

## webrtc::ApmDataDumper::InitiateNewSetOfRecordings

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 100 · function

```
void webrtc::ApmDataDumper::InitiateNewSetOfRecordings()
```

AST · строки 100–104

```
101 Ветка препроцессора — #if WEBRTC_APM_DEBUG_DUMP == 1
102   Операция — ++recording_set_index_
```

<a id="sym-2010556"></a>

## webrtc::ApmDataDumper::DumpRaw

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 108 · function

```
void webrtc::ApmDataDumper::DumpRaw(absl::string_view name,double v,int dump_set=kDefaultDumpSet)
```

AST · строки 108–120

```
111 Ветка препроцессора — #if WEBRTC_APM_DEBUG_DUMP == 1
112   Если (dump_set_to_use_ && *dump_set_to_use_ != dump_set)
113     Завершает вызов без значения
115   Если (recording_activated_)
116     Объявляет — FILE* file = GetRawFile(name);
117     Вызывает fwrite(&v, sizeof(v), 1, file)
```

<a id="sym-2010557"></a>

## webrtc::ApmDataDumper::DumpRaw

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 122 · function

```
void webrtc::ApmDataDumper::DumpRaw(absl::string_view name,size_t v_length,const double * v,int dump_set=kDefaultDumpSet)
```

AST · строки 122–135

```
126 Ветка препроцессора — #if WEBRTC_APM_DEBUG_DUMP == 1
127   Если (dump_set_to_use_ && *dump_set_to_use_ != dump_set)
128     Завершает вызов без значения
130   Если (recording_activated_)
131     Объявляет — FILE* file = GetRawFile(name);
132     Вызывает fwrite(v, sizeof(v[0]), v_length, file)
```

<a id="sym-2010558"></a>

## webrtc::ApmDataDumper::DumpRaw

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 137 · function

```
void webrtc::ApmDataDumper::DumpRaw(absl::string_view name,rtc::ArrayView<const double> v,int dump_set=kDefaultDumpSet)
```

AST · строки 137–148

```
140 Ветка препроцессора — #if WEBRTC_APM_DEBUG_DUMP == 1
141   Если (dump_set_to_use_ && *dump_set_to_use_ != dump_set)
142     Завершает вызов без значения
144   Если (recording_activated_)
145     Вызывает DumpRaw(name, v.size(), v.data())
```

<a id="sym-2010559"></a>

## webrtc::ApmDataDumper::DumpRaw

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 150 · function

```
void webrtc::ApmDataDumper::DumpRaw(absl::string_view name,float v,int dump_set=kDefaultDumpSet)
```

AST · строки 150–162

```
153 Ветка препроцессора — #if WEBRTC_APM_DEBUG_DUMP == 1
154   Если (dump_set_to_use_ && *dump_set_to_use_ != dump_set)
155     Завершает вызов без значения
157   Если (recording_activated_)
158     Объявляет — FILE* file = GetRawFile(name);
159     Вызывает fwrite(&v, sizeof(v), 1, file)
```

<a id="sym-2010560"></a>

## webrtc::ApmDataDumper::DumpRaw

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 164 · function

```
void webrtc::ApmDataDumper::DumpRaw(absl::string_view name,size_t v_length,const float * v,int dump_set=kDefaultDumpSet)
```

AST · строки 164–177

```
168 Ветка препроцессора — #if WEBRTC_APM_DEBUG_DUMP == 1
169   Если (dump_set_to_use_ && *dump_set_to_use_ != dump_set)
170     Завершает вызов без значения
172   Если (recording_activated_)
173     Объявляет — FILE* file = GetRawFile(name);
174     Вызывает fwrite(v, sizeof(v[0]), v_length, file)
```

<a id="sym-2010561"></a>

## webrtc::ApmDataDumper::DumpRaw

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 179 · function

```
void webrtc::ApmDataDumper::DumpRaw(absl::string_view name,rtc::ArrayView<const float> v,int dump_set=kDefaultDumpSet)
```

AST · строки 179–190

```
182 Ветка препроцессора — #if WEBRTC_APM_DEBUG_DUMP == 1
183   Если (dump_set_to_use_ && *dump_set_to_use_ != dump_set)
184     Завершает вызов без значения
186   Если (recording_activated_)
187     Вызывает DumpRaw(name, v.size(), v.data())
```

<a id="sym-2010562"></a>

## webrtc::ApmDataDumper::DumpRaw

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 192 · function

```
void webrtc::ApmDataDumper::DumpRaw(absl::string_view name,bool v,int dump_set=kDefaultDumpSet)
```

AST · строки 192–201

```
193 Ветка препроцессора — #if WEBRTC_APM_DEBUG_DUMP == 1
194   Если (dump_set_to_use_ && *dump_set_to_use_ != dump_set)
195     Завершает вызов без значения
197   Если (recording_activated_)
198     Вызывает DumpRaw(name, static_cast<int16_t>(v))
```

<a id="sym-2010563"></a>

## webrtc::ApmDataDumper::DumpRaw

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 203 · function

```
void webrtc::ApmDataDumper::DumpRaw(absl::string_view name,size_t v_length,const bool * v,int dump_set=kDefaultDumpSet)
```

AST · строки 203–219

```
207 Ветка препроцессора — #if WEBRTC_APM_DEBUG_DUMP == 1
208   Если (dump_set_to_use_ && *dump_set_to_use_ != dump_set)
209     Завершает вызов без значения
211   Если (recording_activated_)
212     Объявляет — FILE* file = GetRawFile(name);
213     Цикл — for (size_t k = 0; k < v_length; ++k)
214       Объявляет — int16_t value = static_cast<int16_t>(v[k]);
215       Вызывает fwrite(&value, sizeof(value), 1, file)
```

<a id="sym-2010564"></a>

## webrtc::ApmDataDumper::DumpRaw

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 221 · function

```
void webrtc::ApmDataDumper::DumpRaw(absl::string_view name,rtc::ArrayView<const bool> v,int dump_set=kDefaultDumpSet)
```

AST · строки 221–232

```
224 Ветка препроцессора — #if WEBRTC_APM_DEBUG_DUMP == 1
225   Если (dump_set_to_use_ && *dump_set_to_use_ != dump_set)
226     Завершает вызов без значения
228   Если (recording_activated_)
229     Вызывает DumpRaw(name, v.size(), v.data())
```

<a id="sym-2010565"></a>

## webrtc::ApmDataDumper::DumpRaw

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 234 · function

```
void webrtc::ApmDataDumper::DumpRaw(absl::string_view name,int16_t v,int dump_set=kDefaultDumpSet)
```

AST · строки 234–246

```
237 Ветка препроцессора — #if WEBRTC_APM_DEBUG_DUMP == 1
238   Если (dump_set_to_use_ && *dump_set_to_use_ != dump_set)
239     Завершает вызов без значения
241   Если (recording_activated_)
242     Объявляет — FILE* file = GetRawFile(name);
243     Вызывает fwrite(&v, sizeof(v), 1, file)
```

<a id="sym-2010566"></a>

## webrtc::ApmDataDumper::DumpRaw

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 248 · function

```
void webrtc::ApmDataDumper::DumpRaw(absl::string_view name,size_t v_length,const int16_t * v,int dump_set=kDefaultDumpSet)
```

AST · строки 248–261

```
252 Ветка препроцессора — #if WEBRTC_APM_DEBUG_DUMP == 1
253   Если (dump_set_to_use_ && *dump_set_to_use_ != dump_set)
254     Завершает вызов без значения
256   Если (recording_activated_)
257     Объявляет — FILE* file = GetRawFile(name);
258     Вызывает fwrite(v, sizeof(v[0]), v_length, file)
```

<a id="sym-2010567"></a>

## webrtc::ApmDataDumper::DumpRaw

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 263 · function

```
void webrtc::ApmDataDumper::DumpRaw(absl::string_view name,rtc::ArrayView<const int16_t> v,int dump_set=kDefaultDumpSet)
```

AST · строки 263–274

```
266 Ветка препроцессора — #if WEBRTC_APM_DEBUG_DUMP == 1
267   Если (dump_set_to_use_ && *dump_set_to_use_ != dump_set)
268     Завершает вызов без значения
270   Если (recording_activated_)
271     Вызывает DumpRaw(name, v.size(), v.data())
```

<a id="sym-2010568"></a>

## webrtc::ApmDataDumper::DumpRaw

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 276 · function

```
void webrtc::ApmDataDumper::DumpRaw(absl::string_view name,int32_t v,int dump_set=kDefaultDumpSet)
```

AST · строки 276–288

```
279 Ветка препроцессора — #if WEBRTC_APM_DEBUG_DUMP == 1
280   Если (dump_set_to_use_ && *dump_set_to_use_ != dump_set)
281     Завершает вызов без значения
283   Если (recording_activated_)
284     Объявляет — FILE* file = GetRawFile(name);
285     Вызывает fwrite(&v, sizeof(v), 1, file)
```

<a id="sym-2010569"></a>

## webrtc::ApmDataDumper::DumpRaw

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 290 · function

```
void webrtc::ApmDataDumper::DumpRaw(absl::string_view name,size_t v_length,const int32_t * v,int dump_set=kDefaultDumpSet)
```

AST · строки 290–303

```
294 Ветка препроцессора — #if WEBRTC_APM_DEBUG_DUMP == 1
295   Если (dump_set_to_use_ && *dump_set_to_use_ != dump_set)
296     Завершает вызов без значения
298   Если (recording_activated_)
299     Объявляет — FILE* file = GetRawFile(name);
300     Вызывает fwrite(v, sizeof(v[0]), v_length, file)
```

<a id="sym-2010570"></a>

## webrtc::ApmDataDumper::DumpRaw

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 305 · function

```
void webrtc::ApmDataDumper::DumpRaw(absl::string_view name,size_t v,int dump_set=kDefaultDumpSet)
```

AST · строки 305–317

```
308 Ветка препроцессора — #if WEBRTC_APM_DEBUG_DUMP == 1
309   Если (dump_set_to_use_ && *dump_set_to_use_ != dump_set)
310     Завершает вызов без значения
312   Если (recording_activated_)
313     Объявляет — FILE* file = GetRawFile(name);
314     Вызывает fwrite(&v, sizeof(v), 1, file)
```

<a id="sym-2010571"></a>

## webrtc::ApmDataDumper::DumpRaw

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 319 · function

```
void webrtc::ApmDataDumper::DumpRaw(absl::string_view name,size_t v_length,const size_t * v,int dump_set=kDefaultDumpSet)
```

AST · строки 319–332

```
323 Ветка препроцессора — #if WEBRTC_APM_DEBUG_DUMP == 1
324   Если (dump_set_to_use_ && *dump_set_to_use_ != dump_set)
325     Завершает вызов без значения
327   Если (recording_activated_)
328     Объявляет — FILE* file = GetRawFile(name);
329     Вызывает fwrite(v, sizeof(v[0]), v_length, file)
```

<a id="sym-2010572"></a>

## webrtc::ApmDataDumper::DumpRaw

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 334 · function

```
void webrtc::ApmDataDumper::DumpRaw(absl::string_view name,rtc::ArrayView<const int32_t> v,int dump_set=kDefaultDumpSet)
```

AST · строки 334–345

```
337 Ветка препроцессора — #if WEBRTC_APM_DEBUG_DUMP == 1
338   Если (dump_set_to_use_ && *dump_set_to_use_ != dump_set)
339     Завершает вызов без значения
341   Если (recording_activated_)
342     Вызывает DumpRaw(name, v.size(), v.data())
```

<a id="sym-2010573"></a>

## webrtc::ApmDataDumper::DumpRaw

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 347 · function

```
void webrtc::ApmDataDumper::DumpRaw(absl::string_view name,rtc::ArrayView<const size_t> v,int dump_set=kDefaultDumpSet)
```

AST · строки 347–356

```
350 Ветка препроцессора — #if WEBRTC_APM_DEBUG_DUMP == 1
351   Если (dump_set_to_use_ && *dump_set_to_use_ != dump_set)
352     Завершает вызов без значения
354   Вызывает DumpRaw(name, v.size(), v.data())
```

<a id="sym-2010574"></a>

## webrtc::ApmDataDumper::DumpWav

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 358 · function

```
void webrtc::ApmDataDumper::DumpWav(absl::string_view name,size_t v_length,const float * v,int sample_rate_hz,int num_channels,int dump_set=kDefaultDumpSet)
```

AST · строки 358–374

```
364 Ветка препроцессора — #if WEBRTC_APM_DEBUG_DUMP == 1
365   Если (dump_set_to_use_ && *dump_set_to_use_ != dump_set)
366     Завершает вызов без значения
368   Если (recording_activated_)
369     Объявляет — WavWriter* file = GetWavFile(name, sample_rate_hz, num_channels, WavFile::SampleFormat::kFloat);
371     Вызывает file->WriteSamples(v, v_length)
```

<a id="sym-2010575"></a>

## webrtc::ApmDataDumper::DumpWav

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 376 · function

```
void webrtc::ApmDataDumper::DumpWav(absl::string_view name,rtc::ArrayView<const float> v,int sample_rate_hz,int num_channels,int dump_set=kDefaultDumpSet)
```

AST · строки 376–389

```
381 Ветка препроцессора — #if WEBRTC_APM_DEBUG_DUMP == 1
382   Если (dump_set_to_use_ && *dump_set_to_use_ != dump_set)
383     Завершает вызов без значения
385   Если (recording_activated_)
386     Вызывает DumpWav(name, v.size(), v.data(), sample_rate_hz, num_channels)
```

<a id="sym-2010576"></a>

## webrtc::ApmDataDumper::GetRawFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 403 · prototype

```
FILE * webrtc::ApmDataDumper::GetRawFile(absl::string_view name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010577"></a>

## webrtc::ApmDataDumper::GetWavFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/logging/apm_data_dumper.h, строка 404 · prototype

```
WavWriter * webrtc::ApmDataDumper::GetWavFile(absl::string_view name,int sample_rate_hz,int num_channels,WavFile::SampleFormat format)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010578"></a>

## webrtc::SqrtFastApproximation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/fast_math.h, строка 19 · prototype

```
float webrtc::SqrtFastApproximation(float f)
```

Комментарий исходника

```
Sqrt approximation.
```

<a id="sym-2010579"></a>

## webrtc::LogApproximation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/fast_math.h, строка 22 · prototype

```
float webrtc::LogApproximation(float x)
```

Комментарий исходника

```
Log base conversion log(x) = log2(x)/log2(e).
```

<a id="sym-2010580"></a>

## webrtc::LogApproximation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/fast_math.h, строка 23 · prototype

```
void webrtc::LogApproximation(rtc::ArrayView<const float> x,rtc::ArrayView<float> y)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010581"></a>

## webrtc::Pow2Approximation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/fast_math.h, строка 26 · prototype

```
float webrtc::Pow2Approximation(float p)
```

Комментарий исходника

```
2^x approximation.
```

<a id="sym-2010582"></a>

## webrtc::PowApproximation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/fast_math.h, строка 29 · prototype

```
float webrtc::PowApproximation(float x,float p)
```

Комментарий исходника

```
x^p approximation.
```

<a id="sym-2010583"></a>

## webrtc::ExpApproximation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/fast_math.h, строка 32 · prototype

```
float webrtc::ExpApproximation(float x)
```

Комментарий исходника

```
e^x approximation.
```

<a id="sym-2010584"></a>

## webrtc::ExpApproximation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/fast_math.h, строка 33 · prototype

```
void webrtc::ExpApproximation(rtc::ArrayView<const float> x,rtc::ArrayView<float> y)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010585"></a>

## webrtc::ExpApproximationSignFlip

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/fast_math.h, строка 34 · prototype

```
void webrtc::ExpApproximationSignFlip(rtc::ArrayView<const float> x,rtc::ArrayView<float> y)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010586"></a>

## webrtc::Histograms::Histograms

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/histograms.h, строка 27 · prototype

```
webrtc::Histograms::Histograms()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010587"></a>

## webrtc::Histograms::Histograms

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/histograms.h, строка 28 · prototype

```
webrtc::Histograms::Histograms(const Histograms &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010588"></a>

## webrtc::Histograms::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/histograms.h, строка 29 · prototype

```
Histograms & webrtc::Histograms::operator =(const Histograms &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010589"></a>

## webrtc::Histograms::Clear

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/histograms.h, строка 32 · prototype

```
void webrtc::Histograms::Clear()
```

Комментарий исходника

```
Clears the histograms.
```

<a id="sym-2010590"></a>

## webrtc::Histograms::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/histograms.h, строка 36 · prototype

```
void webrtc::Histograms::Update(const SignalModel & features_)
```

Комментарий исходника

```
Extracts thresholds for feature parameters and updates the corresponding
histogram.
```

<a id="sym-2010591"></a>

## webrtc::Histograms::get_lrt

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/histograms.h, строка 39 · function

```
rtc::ArrayView<const int,kHistogramSize> webrtc::Histograms::get_lrt() const
```

AST · строки 39–39

```
39 Возвращает lrt_
```

<a id="sym-2010592"></a>

## webrtc::Histograms::get_spectral_flatness

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/histograms.h, строка 40 · function

```
rtc::ArrayView<const int,kHistogramSize> webrtc::Histograms::get_spectral_flatness() const
```

AST · строки 40–42

```
41 Возвращает spectral_flatness_
```

<a id="sym-2010593"></a>

## webrtc::Histograms::get_spectral_diff

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/histograms.h, строка 43 · function

```
rtc::ArrayView<const int,kHistogramSize> webrtc::Histograms::get_spectral_diff() const
```

AST · строки 43–45

```
44 Возвращает spectral_diff_
```

<a id="sym-2010594"></a>

## webrtc::NoiseEstimator::NoiseEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/noise_estimator.h, строка 27 · prototype

```
webrtc::NoiseEstimator::NoiseEstimator(const SuppressionParams & suppression_params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010595"></a>

## webrtc::NoiseEstimator::PrepareAnalysis

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/noise_estimator.h, строка 30 · prototype

```
void webrtc::NoiseEstimator::PrepareAnalysis()
```

Комментарий исходника

```
Prepare the estimator for analysis of a new frame.
```

<a id="sym-2010596"></a>

## webrtc::NoiseEstimator::PreUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/noise_estimator.h, строка 33 · prototype

```
void webrtc::NoiseEstimator::PreUpdate(int32_t num_analyzed_frames,rtc::ArrayView<const float,kFftSizeBy2Plus1> signal_spectrum,float signal_spectral_sum)
```

Комментарий исходника

```
Performs the first step of the estimator update.
```

<a id="sym-2010597"></a>

## webrtc::NoiseEstimator::PostUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/noise_estimator.h, строка 38 · prototype

```
void webrtc::NoiseEstimator::PostUpdate(rtc::ArrayView<const float> speech_probability,rtc::ArrayView<const float,kFftSizeBy2Plus1> signal_spectrum)
```

Комментарий исходника

```
Performs the second step of the estimator update.
```

<a id="sym-2010598"></a>

## webrtc::NoiseEstimator::get_noise_spectrum

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/noise_estimator.h, строка 43 · function

```
rtc::ArrayView<const float,kFftSizeBy2Plus1> webrtc::NoiseEstimator::get_noise_spectrum() const
```

AST · строки 43–45

```
44 Возвращает noise_spectrum_
```

<a id="sym-2010599"></a>

## webrtc::NoiseEstimator::get_prev_noise_spectrum

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/noise_estimator.h, строка 48 · function

```
rtc::ArrayView<const float,kFftSizeBy2Plus1> webrtc::NoiseEstimator::get_prev_noise_spectrum() const
```

AST · строки 48–51

```
50 Возвращает prev_noise_spectrum_
```

<a id="sym-2010600"></a>

## webrtc::NoiseEstimator::get_parametric_noise_spectrum

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/noise_estimator.h, строка 54 · function

```
rtc::ArrayView<const float,kFftSizeBy2Plus1> webrtc::NoiseEstimator::get_parametric_noise_spectrum() const
```

AST · строки 54–57

```
56 Возвращает parametric_noise_spectrum_
```

<a id="sym-2010601"></a>

## webrtc::NoiseEstimator::get_conservative_noise_spectrum

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/noise_estimator.h, строка 59 · function

```
rtc::ArrayView<const float,kFftSizeBy2Plus1> webrtc::NoiseEstimator::get_conservative_noise_spectrum() const
```

AST · строки 59–61

```
60 Возвращает conservative_noise_spectrum_
```

<a id="sym-2010602"></a>

## webrtc::NoiseSuppressor::NoiseSuppressor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/noise_suppressor.h, строка 31 · prototype

```
webrtc::NoiseSuppressor::NoiseSuppressor(const NsConfig & config,size_t sample_rate_hz,size_t num_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010603"></a>

## webrtc::NoiseSuppressor::NoiseSuppressor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/noise_suppressor.h, строка 34 · prototype

```
webrtc::NoiseSuppressor::NoiseSuppressor(const NoiseSuppressor &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010604"></a>

## webrtc::NoiseSuppressor::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/noise_suppressor.h, строка 35 · prototype

```
NoiseSuppressor & webrtc::NoiseSuppressor::operator =(const NoiseSuppressor &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010605"></a>

## webrtc::NoiseSuppressor::Analyze

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/noise_suppressor.h, строка 39 · prototype

```
void webrtc::NoiseSuppressor::Analyze(const AudioBuffer & audio)
```

Комментарий исходника

```
Analyses the signal (typically applied before the AEC to avoid analyzing
any comfort noise signal).
```

<a id="sym-2010606"></a>

## webrtc::NoiseSuppressor::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/noise_suppressor.h, строка 42 · prototype

```
void webrtc::NoiseSuppressor::Process(AudioBuffer * audio)
```

Комментарий исходника

```
Applies noise suppression.
```

<a id="sym-2010607"></a>

## webrtc::NoiseSuppressor::SetCaptureOutputUsage

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/noise_suppressor.h, строка 48 · function

```
void webrtc::NoiseSuppressor::SetCaptureOutputUsage(bool capture_output_used)
```

Выполняет присваивание capture_output_used_ из capture_output_used. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–50

```
49 Записывает в capture_output_used_ значение capture_output_used
```

<a id="sym-2010608"></a>

## webrtc::NoiseSuppressor::ChannelState::ChannelState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/noise_suppressor.h, строка 61 · prototype

```
webrtc::NoiseSuppressor::ChannelState::ChannelState(const SuppressionParams & suppression_params,size_t num_bands)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010609"></a>

## webrtc::NoiseSuppressor::AggregateWienerFilters

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/noise_suppressor.h, строка 86 · prototype

```
void webrtc::NoiseSuppressor::AggregateWienerFilters(rtc::ArrayView<float,kFftSizeBy2Plus1> filter) const
```

Комментарий исходника

```
Aggregates the Wiener filters into a single filter to use.
```

<a id="sym-2010610"></a>

## webrtc::NrFft::NrFft

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/ns_fft.h, строка 24 · prototype

```
webrtc::NrFft::NrFft()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010611"></a>

## webrtc::NrFft::NrFft

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/ns_fft.h, строка 25 · prototype

```
webrtc::NrFft::NrFft(const NrFft &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010612"></a>

## webrtc::NrFft::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/ns_fft.h, строка 26 · prototype

```
NrFft & webrtc::NrFft::operator =(const NrFft &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010613"></a>

## webrtc::NrFft::Fft

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/ns_fft.h, строка 29 · prototype

```
void webrtc::NrFft::Fft(rtc::ArrayView<float,kFftSize> time_data,rtc::ArrayView<float,kFftSize> real,rtc::ArrayView<float,kFftSize> imag)
```

Комментарий исходника

```
Transforms the signal from time to frequency domain.
```

<a id="sym-2010614"></a>

## webrtc::NrFft::Ifft

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/ns_fft.h, строка 34 · prototype

```
void webrtc::NrFft::Ifft(rtc::ArrayView<const float> real,rtc::ArrayView<const float> imag,rtc::ArrayView<float> time_data)
```

Комментарий исходника

```
Transforms the signal from frequency to time domain.
```

<a id="sym-2010615"></a>

## webrtc::PriorSignalModel::PriorSignalModel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/prior_signal_model.h, строка 18 · prototype

```
webrtc::PriorSignalModel::PriorSignalModel(float lrt_initial_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010616"></a>

## webrtc::PriorSignalModel::PriorSignalModel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/prior_signal_model.h, строка 19 · prototype

```
webrtc::PriorSignalModel::PriorSignalModel(const PriorSignalModel &)
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010617"></a>

## webrtc::PriorSignalModel::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/prior_signal_model.h, строка 20 · prototype

```
PriorSignalModel & webrtc::PriorSignalModel::operator =(const PriorSignalModel &)
```

Явное объявление · строки 20–20

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010618"></a>

## webrtc::PriorSignalModelEstimator::PriorSignalModelEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/prior_signal_model_estimator.h, строка 22 · prototype

```
webrtc::PriorSignalModelEstimator::PriorSignalModelEstimator(float lrt_initial_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010619"></a>

## webrtc::PriorSignalModelEstimator::PriorSignalModelEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/prior_signal_model_estimator.h, строка 23 · prototype

```
webrtc::PriorSignalModelEstimator::PriorSignalModelEstimator(const PriorSignalModelEstimator &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010620"></a>

## webrtc::PriorSignalModelEstimator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/prior_signal_model_estimator.h, строка 24 · prototype

```
PriorSignalModelEstimator & webrtc::PriorSignalModelEstimator::operator =(const PriorSignalModelEstimator &)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010621"></a>

## webrtc::PriorSignalModelEstimator::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/prior_signal_model_estimator.h, строка 28 · prototype

```
void webrtc::PriorSignalModelEstimator::Update(const Histograms & h)
```

Комментарий исходника

```
Updates the model estimate.
```

<a id="sym-2010622"></a>

## webrtc::PriorSignalModelEstimator::get_prior_model

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/prior_signal_model_estimator.h, строка 31 · function

```
const PriorSignalModel & webrtc::PriorSignalModelEstimator::get_prior_model() const
```

Границы Ctags · строки 31–31

```
31 Возвращает prior_model_
```

<a id="sym-2010623"></a>

## webrtc::QuantileNoiseEstimator::QuantileNoiseEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/quantile_noise_estimator.h, строка 27 · prototype

```
webrtc::QuantileNoiseEstimator::QuantileNoiseEstimator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010624"></a>

## webrtc::QuantileNoiseEstimator::QuantileNoiseEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/quantile_noise_estimator.h, строка 28 · prototype

```
webrtc::QuantileNoiseEstimator::QuantileNoiseEstimator(const QuantileNoiseEstimator &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010625"></a>

## webrtc::QuantileNoiseEstimator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/quantile_noise_estimator.h, строка 29 · prototype

```
QuantileNoiseEstimator & webrtc::QuantileNoiseEstimator::operator =(const QuantileNoiseEstimator &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010626"></a>

## webrtc::QuantileNoiseEstimator::Estimate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/quantile_noise_estimator.h, строка 32 · prototype

```
void webrtc::QuantileNoiseEstimator::Estimate(rtc::ArrayView<const float,kFftSizeBy2Plus1> signal_spectrum,rtc::ArrayView<float,kFftSizeBy2Plus1> noise_spectrum)
```

Комментарий исходника

```
Estimate noise.
```

<a id="sym-2010627"></a>

## webrtc::SignalModel::SignalModel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/signal_model.h, строка 21 · prototype

```
webrtc::SignalModel::SignalModel()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010628"></a>

## webrtc::SignalModel::SignalModel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/signal_model.h, строка 22 · prototype

```
webrtc::SignalModel::SignalModel(const SignalModel &)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010629"></a>

## webrtc::SignalModel::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/signal_model.h, строка 23 · prototype

```
SignalModel & webrtc::SignalModel::operator =(const SignalModel &)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010630"></a>

## webrtc::SignalModelEstimator::SignalModelEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/signal_model_estimator.h, строка 27 · prototype

```
webrtc::SignalModelEstimator::SignalModelEstimator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010631"></a>

## webrtc::SignalModelEstimator::SignalModelEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/signal_model_estimator.h, строка 28 · prototype

```
webrtc::SignalModelEstimator::SignalModelEstimator(const SignalModelEstimator &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010632"></a>

## webrtc::SignalModelEstimator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/signal_model_estimator.h, строка 29 · prototype

```
SignalModelEstimator & webrtc::SignalModelEstimator::operator =(const SignalModelEstimator &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010633"></a>

## webrtc::SignalModelEstimator::AdjustNormalization

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/signal_model_estimator.h, строка 32 · prototype

```
void webrtc::SignalModelEstimator::AdjustNormalization(int32_t num_analyzed_frames,float signal_energy)
```

Комментарий исходника

```
Compute signal normalization during the initial startup phase.
```

<a id="sym-2010634"></a>

## webrtc::SignalModelEstimator::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/signal_model_estimator.h, строка 34 · prototype

```
void webrtc::SignalModelEstimator::Update(rtc::ArrayView<const float,kFftSizeBy2Plus1> prior_snr,rtc::ArrayView<const float,kFftSizeBy2Plus1> post_snr,rtc::ArrayView<const float,kFftSizeBy2Plus1> conservative_noise_spectrum,rtc::ArrayView<const float,kFftSizeBy2Plus1> signal_spectrum,float signal_spectral_sum,float signal_energy)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010635"></a>

## webrtc::SignalModelEstimator::get_prior_model

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/signal_model_estimator.h, строка 42 · function

```
const PriorSignalModel & webrtc::SignalModelEstimator::get_prior_model() const
```

Возвращает результат prior_model_estimator_.get_prior_model без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 42–44

```
43 Возвращает prior_model_estimator_.get_prior_model()
```

<a id="sym-2010636"></a>

## webrtc::SignalModelEstimator::get_model

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/signal_model_estimator.h, строка 45 · function

```
const SignalModel & webrtc::SignalModelEstimator::get_model()
```

Границы Ctags · строки 45–45

```
45 Возвращает features_
```

<a id="sym-2010637"></a>

## webrtc::SpeechProbabilityEstimator::SpeechProbabilityEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/speech_probability_estimator.h, строка 25 · prototype

```
webrtc::SpeechProbabilityEstimator::SpeechProbabilityEstimator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010638"></a>

## webrtc::SpeechProbabilityEstimator::SpeechProbabilityEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/speech_probability_estimator.h, строка 26 · prototype

```
webrtc::SpeechProbabilityEstimator::SpeechProbabilityEstimator(const SpeechProbabilityEstimator &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010639"></a>

## webrtc::SpeechProbabilityEstimator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/speech_probability_estimator.h, строка 27 · prototype

```
SpeechProbabilityEstimator & webrtc::SpeechProbabilityEstimator::operator =(const SpeechProbabilityEstimator &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010640"></a>

## webrtc::SpeechProbabilityEstimator::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/speech_probability_estimator.h, строка 31 · prototype

```
void webrtc::SpeechProbabilityEstimator::Update(int32_t num_analyzed_frames,rtc::ArrayView<const float,kFftSizeBy2Plus1> prior_snr,rtc::ArrayView<const float,kFftSizeBy2Plus1> post_snr,rtc::ArrayView<const float,kFftSizeBy2Plus1> conservative_noise_spectrum,rtc::ArrayView<const float,kFftSizeBy2Plus1> signal_spectrum,float signal_spectral_sum,float signal_energy)
```

Комментарий исходника

```
Compute speech probability.
```

<a id="sym-2010641"></a>

## webrtc::SpeechProbabilityEstimator::get_prior_probability

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/speech_probability_estimator.h, строка 40 · function

```
float webrtc::SpeechProbabilityEstimator::get_prior_probability() const
```

AST · строки 40–40

```
40 Возвращает prior_speech_prob_
```

<a id="sym-2010642"></a>

## webrtc::SpeechProbabilityEstimator::get_probability

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/speech_probability_estimator.h, строка 41 · function

```
rtc::ArrayView<const float> webrtc::SpeechProbabilityEstimator::get_probability()
```

AST · строки 41–41

```
41 Возвращает speech_probability_
```

<a id="sym-2010643"></a>

## webrtc::SuppressionParams::SuppressionParams

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/suppression_params.h, строка 19 · prototype

```
webrtc::SuppressionParams::SuppressionParams(NsConfig::SuppressionLevel suppression_level)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010644"></a>

## webrtc::SuppressionParams::SuppressionParams

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/suppression_params.h, строка 20 · prototype

```
webrtc::SuppressionParams::SuppressionParams(const SuppressionParams &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010645"></a>

## webrtc::SuppressionParams::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/suppression_params.h, строка 21 · prototype

```
SuppressionParams & webrtc::SuppressionParams::operator =(const SuppressionParams &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010646"></a>

## webrtc::WienerFilter::WienerFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/wiener_filter.h, строка 25 · prototype

```
webrtc::WienerFilter::WienerFilter(const SuppressionParams & suppression_params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010647"></a>

## webrtc::WienerFilter::WienerFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/wiener_filter.h, строка 26 · prototype

```
webrtc::WienerFilter::WienerFilter(const WienerFilter &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010648"></a>

## webrtc::WienerFilter::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/wiener_filter.h, строка 27 · prototype

```
WienerFilter & webrtc::WienerFilter::operator =(const WienerFilter &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010649"></a>

## webrtc::WienerFilter::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/wiener_filter.h, строка 30 · prototype

```
void webrtc::WienerFilter::Update(int32_t num_analyzed_frames,rtc::ArrayView<const float,kFftSizeBy2Plus1> noise_spectrum,rtc::ArrayView<const float,kFftSizeBy2Plus1> prev_noise_spectrum,rtc::ArrayView<const float,kFftSizeBy2Plus1> parametric_noise_spectrum,rtc::ArrayView<const float,kFftSizeBy2Plus1> signal_spectrum)
```

Комментарий исходника

```
Updates the filter estimate.
```

<a id="sym-2010650"></a>

## webrtc::WienerFilter::ComputeOverallScalingFactor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/wiener_filter.h, строка 38 · prototype

```
float webrtc::WienerFilter::ComputeOverallScalingFactor(int32_t num_analyzed_frames,float prior_speech_probability,float energy_before_filtering,float energy_after_filtering) const
```

Комментарий исходника

```
Compute an overall gain scaling factor.
```

<a id="sym-2010651"></a>

## webrtc::WienerFilter::get_filter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/ns/wiener_filter.h, строка 44 · function

```
rtc::ArrayView<const float,kFftSizeBy2Plus1> webrtc::WienerFilter::get_filter() const
```

AST · строки 44–46

```
45 Возвращает filter_
```

<a id="sym-2010652"></a>

## webrtc::CreateTransientSuppressor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/optionally_built_submodule_creators.h, строка 33 · prototype

```
std::unique_ptr<TransientSuppressor> webrtc::CreateTransientSuppressor(const ApmSubmoduleCreationOverrides & overrides,TransientSuppressor::VadMode vad_mode,int sample_rate_hz,int detection_rate_hz,int num_channels)
```

Комментарий исходника

```
Creates a transient suppressor.
Will instead return nullptr if one of the following is true:
* WEBRTC_EXCLUDE_TRANSIENT_SUPPRESSOR is defined
* The corresponding override in `overrides` is enabled.
```

<a id="sym-2010653"></a>

## webrtc::RenderQueueItemVerifier::RenderQueueItemVerifier

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/render_queue_item_verifier.h, строка 23 · function

```
webrtc::RenderQueueItemVerifier::RenderQueueItemVerifier(size_t minimum_capacity)
```

AST · строки 23–24

```
24 Инициализирует — : minimum_capacity_(minimum_capacity)
24 Пустое тело функции.
```

<a id="sym-2010654"></a>

## webrtc::RenderQueueItemVerifier::operator ()

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/render_queue_item_verifier.h, строка 26 · function

```
bool webrtc::RenderQueueItemVerifier::operator ()(const std::vector<T> & v) const
```

AST · строки 26–28

```
27 Возвращает v.capacity() >= minimum_capacity_
```

<a id="sym-2010655"></a>

## webrtc::ResidualEchoDetector::ResidualEchoDetector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/residual_echo_detector.h, строка 31 · prototype

```
webrtc::ResidualEchoDetector::ResidualEchoDetector()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010656"></a>

## webrtc::ResidualEchoDetector::AnalyzeRenderAudio

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/residual_echo_detector.h, строка 35 · prototype

```
void webrtc::ResidualEchoDetector::AnalyzeRenderAudio(rtc::ArrayView<const float> render_audio)
```

Комментарий исходника

```
This function should be called while holding the render lock.
```

<a id="sym-2010657"></a>

## webrtc::ResidualEchoDetector::AnalyzeCaptureAudio

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/residual_echo_detector.h, строка 38 · prototype

```
void webrtc::ResidualEchoDetector::AnalyzeCaptureAudio(rtc::ArrayView<const float> capture_audio)
```

Комментарий исходника

```
This function should be called while holding the capture lock.
```

<a id="sym-2010658"></a>

## webrtc::ResidualEchoDetector::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/residual_echo_detector.h, строка 41 · prototype

```
void webrtc::ResidualEchoDetector::Initialize(int capture_sample_rate_hz,int num_capture_channels,int render_sample_rate_hz,int num_render_channels)
```

Комментарий исходника

```
This function should be called while holding the capture lock.
```

<a id="sym-2010659"></a>

## webrtc::ResidualEchoDetector::SetReliabilityForTest

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/residual_echo_detector.h, строка 47 · function

```
void webrtc::ResidualEchoDetector::SetReliabilityForTest(float value)
```

Выполняет присваивание reliability_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–47

```
47 Записывает в reliability_ значение value
```

<a id="sym-2010660"></a>

## webrtc::ResidualEchoDetector::GetMetrics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/residual_echo_detector.h, строка 50 · prototype

```
EchoDetector::Metrics webrtc::ResidualEchoDetector::GetMetrics() const
```

Комментарий исходника

```
This function should be called while holding the capture lock.
```

<a id="sym-2010661"></a>

## webrtc::RmsLevel::RmsLevel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/rms_level.h, строка 39 · prototype

```
webrtc::RmsLevel::RmsLevel()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010662"></a>

## webrtc::RmsLevel::~RmsLevel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/rms_level.h, строка 40 · prototype

```
webrtc::RmsLevel::~RmsLevel()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010663"></a>

## webrtc::RmsLevel::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/rms_level.h, строка 44 · prototype

```
void webrtc::RmsLevel::Reset()
```

Комментарий исходника

```
Can be called to reset internal states, but is not required during normal
operation.
```

<a id="sym-2010664"></a>

## webrtc::RmsLevel::Analyze

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/rms_level.h, строка 47 · prototype

```
void webrtc::RmsLevel::Analyze(rtc::ArrayView<const int16_t> data)
```

Комментарий исходника

```
Pass each chunk of audio to Analyze() to accumulate the level.
```

<a id="sym-2010665"></a>

## webrtc::RmsLevel::Analyze

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/rms_level.h, строка 48 · prototype

```
void webrtc::RmsLevel::Analyze(rtc::ArrayView<const float> data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010666"></a>

## webrtc::RmsLevel::AnalyzeMuted

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/rms_level.h, строка 52 · prototype

```
void webrtc::RmsLevel::AnalyzeMuted(size_t length)
```

Комментарий исходника

```
If all samples with the given `length` have a magnitude of zero, this is
a shortcut to avoid some computation.
```

<a id="sym-2010667"></a>

## webrtc::RmsLevel::Average

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/rms_level.h, строка 58 · prototype

```
int webrtc::RmsLevel::Average()
```

Комментарий исходника

```
Computes the RMS level over all data passed to Analyze() since the last
call to Average(). The returned value is positive but should be interpreted
as negative as per the RFC. It is constrained to [0, 127]. Resets the
internal state to start a new measurement period.
```

<a id="sym-2010668"></a>

## webrtc::RmsLevel::AverageAndPeak

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/rms_level.h, строка 62 · prototype

```
Levels webrtc::RmsLevel::AverageAndPeak()
```

Комментарий исходника

```
Like Average() above, but also returns the RMS peak value. Resets the
internal state to start a new measurement period.
```

<a id="sym-2010669"></a>

## webrtc::RmsLevel::CheckBlockSize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/rms_level.h, строка 67 · prototype

```
void webrtc::RmsLevel::CheckBlockSize(size_t block_size)
```

Комментарий исходника

```
Compares `block_size` with `block_size_`. If they are different, calls
Reset() and stores the new size.
```

<a id="sym-2010670"></a>

## webrtc::TwoBandsStates::TwoBandsStates

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/splitting_filter.h, строка 24 · function

```
webrtc::TwoBandsStates::TwoBandsStates()
```

AST · строки 24–29

```
25 Вызывает memset(analysis_state1, 0, sizeof(analysis_state1))
26 Вызывает memset(analysis_state2, 0, sizeof(analysis_state2))
27 Вызывает memset(synthesis_state1, 0, sizeof(synthesis_state1))
28 Вызывает memset(synthesis_state2, 0, sizeof(synthesis_state2))
```

<a id="sym-2010671"></a>

## webrtc::SplittingFilter::SplittingFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/splitting_filter.h, строка 47 · prototype

```
webrtc::SplittingFilter::SplittingFilter(size_t num_channels,size_t num_bands,size_t num_frames)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010672"></a>

## webrtc::SplittingFilter::~SplittingFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/splitting_filter.h, строка 48 · prototype

```
webrtc::SplittingFilter::~SplittingFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010673"></a>

## webrtc::SplittingFilter::Analysis

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/splitting_filter.h, строка 50 · prototype

```
void webrtc::SplittingFilter::Analysis(const ChannelBuffer<float> * data,ChannelBuffer<float> * bands)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010674"></a>

## webrtc::SplittingFilter::Synthesis

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/splitting_filter.h, строка 51 · prototype

```
void webrtc::SplittingFilter::Synthesis(const ChannelBuffer<float> * bands,ChannelBuffer<float> * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010675"></a>

## webrtc::SplittingFilter::TwoBandsAnalysis

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/splitting_filter.h, строка 55 · prototype

```
void webrtc::SplittingFilter::TwoBandsAnalysis(const ChannelBuffer<float> * data,ChannelBuffer<float> * bands)
```

Комментарий исходника

```
Two-band analysis and synthesis work for 640 samples or less.
```

<a id="sym-2010676"></a>

## webrtc::SplittingFilter::TwoBandsSynthesis

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/splitting_filter.h, строка 57 · prototype

```
void webrtc::SplittingFilter::TwoBandsSynthesis(const ChannelBuffer<float> * bands,ChannelBuffer<float> * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010677"></a>

## webrtc::SplittingFilter::ThreeBandsAnalysis

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/splitting_filter.h, строка 59 · prototype

```
void webrtc::SplittingFilter::ThreeBandsAnalysis(const ChannelBuffer<float> * data,ChannelBuffer<float> * bands)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010678"></a>

## webrtc::SplittingFilter::ThreeBandsSynthesis

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/splitting_filter.h, строка 61 · prototype

```
void webrtc::SplittingFilter::ThreeBandsSynthesis(const ChannelBuffer<float> * bands,ChannelBuffer<float> * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010679"></a>

## webrtc::SplittingFilter::InitBuffers

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/splitting_filter.h, строка 63 · prototype

```
void webrtc::SplittingFilter::InitBuffers()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010680"></a>

## webrtc::test::AecDumpBasedSimulator::AecDumpBasedSimulator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/aec_dump_based_simulator.h, строка 34 · prototype

```
webrtc::test::AecDumpBasedSimulator::AecDumpBasedSimulator(const SimulationSettings & settings,rtc::scoped_refptr<AudioProcessing> audio_processing,std::unique_ptr<AudioProcessingBuilder> ap_builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010681"></a>

## webrtc::test::AecDumpBasedSimulator::AecDumpBasedSimulator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/aec_dump_based_simulator.h, строка 38 · prototype

```
webrtc::test::AecDumpBasedSimulator::AecDumpBasedSimulator()
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010682"></a>

## webrtc::test::AecDumpBasedSimulator::AecDumpBasedSimulator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/aec_dump_based_simulator.h, строка 39 · prototype

```
webrtc::test::AecDumpBasedSimulator::AecDumpBasedSimulator(const AecDumpBasedSimulator &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010683"></a>

## webrtc::test::AecDumpBasedSimulator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/aec_dump_based_simulator.h, строка 40 · prototype

```
AecDumpBasedSimulator & webrtc::test::AecDumpBasedSimulator::operator =(const AecDumpBasedSimulator &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010684"></a>

## webrtc::test::AecDumpBasedSimulator::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/aec_dump_based_simulator.h, строка 45 · prototype

```
void webrtc::test::AecDumpBasedSimulator::Process()
```

Комментарий исходника

```
Processes the messages in the aecdump file.
```

<a id="sym-2010685"></a>

## webrtc::test::AecDumpBasedSimulator::Analyze

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/aec_dump_based_simulator.h, строка 48 · prototype

```
void webrtc::test::AecDumpBasedSimulator::Analyze()
```

Комментарий исходника

```
Analyzes the data in the aecdump file and reports the resulting statistics.
```

<a id="sym-2010686"></a>

## webrtc::test::AecDumpBasedSimulator::HandleEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/aec_dump_based_simulator.h, строка 51 · prototype

```
void webrtc::test::AecDumpBasedSimulator::HandleEvent(const webrtc::audioproc::Event & event_msg,int & num_forward_chunks_processed,int & init_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010687"></a>

## webrtc::test::AecDumpBasedSimulator::HandleMessage

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/aec_dump_based_simulator.h, строка 54 · prototype

```
void webrtc::test::AecDumpBasedSimulator::HandleMessage(const webrtc::audioproc::Init & msg,int init_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010688"></a>

## webrtc::test::AecDumpBasedSimulator::HandleMessage

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/aec_dump_based_simulator.h, строка 55 · prototype

```
void webrtc::test::AecDumpBasedSimulator::HandleMessage(const webrtc::audioproc::Stream & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010689"></a>

## webrtc::test::AecDumpBasedSimulator::HandleMessage

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/aec_dump_based_simulator.h, строка 56 · prototype

```
void webrtc::test::AecDumpBasedSimulator::HandleMessage(const webrtc::audioproc::ReverseStream & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010690"></a>

## webrtc::test::AecDumpBasedSimulator::HandleMessage

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/aec_dump_based_simulator.h, строка 57 · prototype

```
void webrtc::test::AecDumpBasedSimulator::HandleMessage(const webrtc::audioproc::Config & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010691"></a>

## webrtc::test::AecDumpBasedSimulator::HandleMessage

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/aec_dump_based_simulator.h, строка 58 · prototype

```
void webrtc::test::AecDumpBasedSimulator::HandleMessage(const webrtc::audioproc::RuntimeSetting & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010692"></a>

## webrtc::test::AecDumpBasedSimulator::PrepareProcessStreamCall

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/aec_dump_based_simulator.h, строка 59 · prototype

```
void webrtc::test::AecDumpBasedSimulator::PrepareProcessStreamCall(const webrtc::audioproc::Stream & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010693"></a>

## webrtc::test::AecDumpBasedSimulator::PrepareReverseProcessStreamCall

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/aec_dump_based_simulator.h, строка 60 · prototype

```
void webrtc::test::AecDumpBasedSimulator::PrepareReverseProcessStreamCall(const webrtc::audioproc::ReverseStream & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010694"></a>

## webrtc::test::AecDumpBasedSimulator::VerifyProcessStreamBitExactness

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/aec_dump_based_simulator.h, строка 62 · prototype

```
void webrtc::test::AecDumpBasedSimulator::VerifyProcessStreamBitExactness(const webrtc::audioproc::Stream & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010695"></a>

## webrtc::test::AecDumpBasedSimulator::MaybeOpenCallOrderFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/aec_dump_based_simulator.h, строка 63 · prototype

```
void webrtc::test::AecDumpBasedSimulator::MaybeOpenCallOrderFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010696"></a>

## webrtc::test::ApiCallStatistics::Add

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/api_call_statistics.h, строка 27 · prototype

```
void webrtc::test::ApiCallStatistics::Add(int64_t duration_nanos,CallType call_type)
```

Комментарий исходника

```
Adds a new datapoint.
```

<a id="sym-2010697"></a>

## webrtc::test::ApiCallStatistics::PrintReport

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/api_call_statistics.h, строка 30 · prototype

```
void webrtc::test::ApiCallStatistics::PrintReport() const
```

Комментарий исходника

```
Prints out a report of the statistics.
```

<a id="sym-2010698"></a>

## webrtc::test::ApiCallStatistics::WriteReportToFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/api_call_statistics.h, строка 33 · prototype

```
void webrtc::test::ApiCallStatistics::WriteReportToFile(absl::string_view filename) const
```

Комментарий исходника

```
Writes the call information to a file.
```

<a id="sym-2010699"></a>

## webrtc::test::ApiCallStatistics::CallData::CallData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/api_call_statistics.h, строка 37 · prototype

```
webrtc::test::ApiCallStatistics::CallData::CallData(int64_t duration_nanos,CallType call_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010700"></a>

## webrtc::test::CopyVectorToAudioBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_buffer_tools.h, строка 24 · prototype

```
void webrtc::test::CopyVectorToAudioBuffer(const StreamConfig & stream_config,rtc::ArrayView<const float> source,AudioBuffer * destination)
```

Комментарий исходника

```
Copies a vector into an audiobuffer.
```

<a id="sym-2010701"></a>

## webrtc::test::ExtractVectorFromAudioBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_buffer_tools.h, строка 29 · prototype

```
void webrtc::test::ExtractVectorFromAudioBuffer(const StreamConfig & stream_config,AudioBuffer * source,std::vector<float> * destination)
```

Комментарий исходника

```
Extracts a vector from an audiobuffer.
```

<a id="sym-2010702"></a>

## webrtc::test::FillBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_buffer_tools.h, строка 34 · prototype

```
void webrtc::test::FillBuffer(float value,AudioBuffer & audio_buffer)
```

Комментарий исходника

```
Sets all values in `audio_buffer` to `value`.
```

<a id="sym-2010703"></a>

## webrtc::test::FillBufferChannel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_buffer_tools.h, строка 37 · prototype

```
void webrtc::test::FillBufferChannel(float value,int channel,AudioBuffer & audio_buffer)
```

Комментарий исходника

```
Sets all values channel `channel` for `audio_buffer` to `value`.
```

<a id="sym-2010704"></a>

## webrtc::AudioProcessingBuilderForTesting::AudioProcessingBuilderForTesting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_builder_for_testing.h, строка 26 · prototype

```
webrtc::AudioProcessingBuilderForTesting::AudioProcessingBuilderForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010705"></a>

## webrtc::AudioProcessingBuilderForTesting::AudioProcessingBuilderForTesting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_builder_for_testing.h, строка 27 · prototype

```
webrtc::AudioProcessingBuilderForTesting::AudioProcessingBuilderForTesting(const AudioProcessingBuilderForTesting &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010706"></a>

## webrtc::AudioProcessingBuilderForTesting::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_builder_for_testing.h, строка 29 · prototype

```
AudioProcessingBuilderForTesting & webrtc::AudioProcessingBuilderForTesting::operator =(const AudioProcessingBuilderForTesting &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010707"></a>

## webrtc::AudioProcessingBuilderForTesting::~AudioProcessingBuilderForTesting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_builder_for_testing.h, строка 31 · prototype

```
webrtc::AudioProcessingBuilderForTesting::~AudioProcessingBuilderForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010708"></a>

## webrtc::AudioProcessingBuilderForTesting::SetConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_builder_for_testing.h, строка 34 · function

```
AudioProcessingBuilderForTesting & webrtc::AudioProcessingBuilderForTesting::SetConfig(const AudioProcessing::Config & config)
```

Границы Ctags · строки 34–38

```
36 Записывает в config_ значение config
37 Возвращает *this
```

<a id="sym-2010709"></a>

## webrtc::AudioProcessingBuilderForTesting::SetEchoControlFactory

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_builder_for_testing.h, строка 41 · function

```
AudioProcessingBuilderForTesting & webrtc::AudioProcessingBuilderForTesting::SetEchoControlFactory(std::unique_ptr<EchoControlFactory> echo_control_factory)
```

Границы Ctags · строки 41–45

```
43 Записывает в echo_control_factory_ значение std::move(echo_control_factory)
44 Возвращает *this
```

<a id="sym-2010710"></a>

## webrtc::AudioProcessingBuilderForTesting::SetCapturePostProcessing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_builder_for_testing.h, строка 48 · function

```
AudioProcessingBuilderForTesting & webrtc::AudioProcessingBuilderForTesting::SetCapturePostProcessing(std::unique_ptr<CustomProcessing> capture_post_processing)
```

Границы Ctags · строки 48–52

```
50 Записывает в capture_post_processing_ значение std::move(capture_post_processing)
51 Возвращает *this
```

<a id="sym-2010711"></a>

## webrtc::AudioProcessingBuilderForTesting::SetRenderPreProcessing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_builder_for_testing.h, строка 55 · function

```
AudioProcessingBuilderForTesting & webrtc::AudioProcessingBuilderForTesting::SetRenderPreProcessing(std::unique_ptr<CustomProcessing> render_pre_processing)
```

Границы Ctags · строки 55–59

```
57 Записывает в render_pre_processing_ значение std::move(render_pre_processing)
58 Возвращает *this
```

<a id="sym-2010712"></a>

## webrtc::AudioProcessingBuilderForTesting::SetEchoDetector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_builder_for_testing.h, строка 62 · function

```
AudioProcessingBuilderForTesting & webrtc::AudioProcessingBuilderForTesting::SetEchoDetector(rtc::scoped_refptr<EchoDetector> echo_detector)
```

Границы Ctags · строки 62–66

```
64 Записывает в echo_detector_ значение std::move(echo_detector)
65 Возвращает *this
```

<a id="sym-2010713"></a>

## webrtc::AudioProcessingBuilderForTesting::SetCaptureAnalyzer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_builder_for_testing.h, строка 69 · function

```
AudioProcessingBuilderForTesting & webrtc::AudioProcessingBuilderForTesting::SetCaptureAnalyzer(std::unique_ptr<CustomAudioAnalyzer> capture_analyzer)
```

Границы Ctags · строки 69–73

```
71 Записывает в capture_analyzer_ значение std::move(capture_analyzer)
72 Возвращает *this
```

<a id="sym-2010714"></a>

## webrtc::AudioProcessingBuilderForTesting::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_builder_for_testing.h, строка 79 · prototype

```
rtc::scoped_refptr<AudioProcessing> webrtc::AudioProcessingBuilderForTesting::Create()
```

Комментарий исходника

```
Creates an APM instance with the specified config or the default one if
unspecified. Injects the specified components transferring the ownership
to the newly created APM instance - i.e., except for the config, the
builder is reset to its initial state.
```

<a id="sym-2010715"></a>

## webrtc::AudioProcessingBuilderForTesting::TransferOwnershipsToBuilder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_builder_for_testing.h, строка 83 · prototype

```
void webrtc::AudioProcessingBuilderForTesting::TransferOwnershipsToBuilder(AudioProcessingBuilder * builder)
```

Комментарий исходника

```
Transfers the ownership to a non-testing builder.
```

<a id="sym-2010716"></a>

## webrtc::test::Int16Frame::SetFormat

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_simulator.h, строка 36 · function

```
void webrtc::test::Int16Frame::SetFormat(int sample_rate_hz,int num_channels)
```

AST · строки 36–43

```
37 Записывает в this->sample_rate_hz значение sample_rate_hz
38 Записывает в samples_per_channel значение rtc::CheckedDivExact(sample_rate_hz, kChunksPerSecond)
40 Записывает в this->num_channels значение num_channels
41 Записывает в config значение StreamConfig(sample_rate_hz, num_channels)
42 Вызывает data.resize(num_channels * samples_per_channel)
```

<a id="sym-2010717"></a>

## webrtc::test::Int16Frame::CopyTo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_simulator.h, строка 45 · function

```
void webrtc::test::Int16Frame::CopyTo(ChannelBuffer<float> * dest)
```

AST · строки 45–54

```
46 Вызывает RTC_DCHECK(dest)
47 Вызывает RTC_CHECK_EQ(num_channels, dest->num_channels())
48 Вызывает RTC_CHECK_EQ(samples_per_channel, dest->num_frames())
50 Объявляет — std::vector<float> tmp(samples_per_channel * num_channels);
51 Вызывает S16ToFloat(data.data(), tmp.size(), tmp.data())
52 Вызывает Deinterleave(tmp.data(), samples_per_channel, num_channels, dest->channels())
```

<a id="sym-2010718"></a>

## webrtc::test::Int16Frame::CopyFrom

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_simulator.h, строка 56 · function

```
void webrtc::test::Int16Frame::CopyFrom(const ChannelBuffer<float> & src)
```

AST · строки 56–67

```
57 Вызывает RTC_CHECK_EQ(src.num_channels(), num_channels)
58 Вызывает RTC_CHECK_EQ(src.num_frames(), samples_per_channel)
59 Вызывает data.resize(num_channels * samples_per_channel)
60 Объявляет — int16_t* dest_data = data.data();
61 Цикл — for (int ch = 0; ch < num_channels; ++ch)
62   Цикл — for (int sample = 0; sample < samples_per_channel; ++sample)
63     Записывает в dest_data[sample * num_channels + ch] значение src.channels()[ch][sample] * 32767
```

<a id="sym-2010719"></a>

## webrtc::test::SimulationSettings::SimulationSettings

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_simulator.h, строка 80 · prototype

```
webrtc::test::SimulationSettings::SimulationSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010720"></a>

## webrtc::test::SimulationSettings::SimulationSettings

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_simulator.h, строка 81 · prototype

```
webrtc::test::SimulationSettings::SimulationSettings(const SimulationSettings &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010721"></a>

## webrtc::test::SimulationSettings::~SimulationSettings

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_simulator.h, строка 82 · prototype

```
webrtc::test::SimulationSettings::~SimulationSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010722"></a>

## webrtc::test::AudioProcessingSimulator::AudioProcessingSimulator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_simulator.h, строка 160 · prototype

```
webrtc::test::AudioProcessingSimulator::AudioProcessingSimulator(const SimulationSettings & settings,rtc::scoped_refptr<AudioProcessing> audio_processing,std::unique_ptr<AudioProcessingBuilder> ap_builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010723"></a>

## webrtc::test::AudioProcessingSimulator::AudioProcessingSimulator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_simulator.h, строка 164 · prototype

```
webrtc::test::AudioProcessingSimulator::AudioProcessingSimulator()
```

Явное объявление · строки 164–164

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010724"></a>

## webrtc::test::AudioProcessingSimulator::AudioProcessingSimulator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_simulator.h, строка 165 · prototype

```
webrtc::test::AudioProcessingSimulator::AudioProcessingSimulator(const AudioProcessingSimulator &)
```

Явное объявление · строки 165–165

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010725"></a>

## webrtc::test::AudioProcessingSimulator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_simulator.h, строка 166 · prototype

```
AudioProcessingSimulator & webrtc::test::AudioProcessingSimulator::operator =(const AudioProcessingSimulator &)
```

Явное объявление · строки 166–166

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010726"></a>

## webrtc::test::AudioProcessingSimulator::~AudioProcessingSimulator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_simulator.h, строка 168 · prototype

```
webrtc::test::AudioProcessingSimulator::~AudioProcessingSimulator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010727"></a>

## webrtc::test::AudioProcessingSimulator::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_simulator.h, строка 171 · prototype

```
void webrtc::test::AudioProcessingSimulator::Process()
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010728"></a>

## webrtc::test::AudioProcessingSimulator::GetApiCallStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_simulator.h, строка 174 · function

```
const ApiCallStatistics & webrtc::test::AudioProcessingSimulator::GetApiCallStatistics() const
```

Границы Ctags · строки 174–176

```
175 Возвращает api_call_statistics_
```

<a id="sym-2010729"></a>

## webrtc::test::AudioProcessingSimulator::Analyze

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_simulator.h, строка 179 · prototype

```
void webrtc::test::AudioProcessingSimulator::Analyze()
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010730"></a>

## webrtc::test::AudioProcessingSimulator::OutputWasBitexact

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_simulator.h, строка 182 · function

```
bool webrtc::test::AudioProcessingSimulator::OutputWasBitexact()
```

AST · строки 182–182

```
182 Возвращает bitexact_output_
```

<a id="sym-2010731"></a>

## webrtc::test::AudioProcessingSimulator::get_num_process_stream_calls

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_simulator.h, строка 184 · function

```
size_t webrtc::test::AudioProcessingSimulator::get_num_process_stream_calls()
```

AST · строки 184–184

```
184 Возвращает num_process_stream_calls_
```

<a id="sym-2010732"></a>

## webrtc::test::AudioProcessingSimulator::get_num_reverse_process_stream_calls

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_simulator.h, строка 185 · function

```
size_t webrtc::test::AudioProcessingSimulator::get_num_reverse_process_stream_calls()
```

AST · строки 185–187

```
186 Возвращает num_reverse_process_stream_calls_
```

<a id="sym-2010733"></a>

## webrtc::test::AudioProcessingSimulator::ProcessStream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_simulator.h, строка 190 · prototype

```
void webrtc::test::AudioProcessingSimulator::ProcessStream(bool fixed_interface)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010734"></a>

## webrtc::test::AudioProcessingSimulator::ProcessReverseStream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_simulator.h, строка 191 · prototype

```
void webrtc::test::AudioProcessingSimulator::ProcessReverseStream(bool fixed_interface)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010735"></a>

## webrtc::test::AudioProcessingSimulator::ConfigureAudioProcessor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_simulator.h, строка 192 · prototype

```
void webrtc::test::AudioProcessingSimulator::ConfigureAudioProcessor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010736"></a>

## webrtc::test::AudioProcessingSimulator::DetachAecDump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_simulator.h, строка 193 · prototype

```
void webrtc::test::AudioProcessingSimulator::DetachAecDump()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010737"></a>

## webrtc::test::AudioProcessingSimulator::SetupBuffersConfigsOutputs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_simulator.h, строка 194 · prototype

```
void webrtc::test::AudioProcessingSimulator::SetupBuffersConfigsOutputs(int input_sample_rate_hz,int output_sample_rate_hz,int reverse_input_sample_rate_hz,int reverse_output_sample_rate_hz,int input_num_channels,int output_num_channels,int reverse_input_num_channels,int reverse_output_num_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010738"></a>

## webrtc::test::AudioProcessingSimulator::SelectivelyToggleDataDumping

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_simulator.h, строка 202 · prototype

```
void webrtc::test::AudioProcessingSimulator::SelectivelyToggleDataDumping(int init_index,int capture_frames_since_init) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010739"></a>

## webrtc::test::AudioProcessingSimulator::SetupOutput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audio_processing_simulator.h, строка 228 · prototype

```
void webrtc::test::AudioProcessingSimulator::SetupOutput()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010740"></a>

## webrtc::test::AudioprocFloatImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audioproc_float_impl.h, строка 32 · prototype

```
int webrtc::test::AudioprocFloatImpl(rtc::scoped_refptr<AudioProcessing> audio_processing,int argc,char * argv[])
```

Комментарий исходника

```
This function implements the audio processing simulation utility. Pass
`input_aecdump` to provide the content of an AEC dump file as a string; if
`input_aecdump` is not passed, a WAV or AEC input dump file must be specified
via the `argv` argument. Pass `processed_capture_samples` to write in it the
samples processed on the capture side; if `processed_capture_samples` is not
passed, the output file can optionally be specified via the `argv` argument.
Any audio_processing object specified in the input is used for the
simulation. Note that when the audio_processing object is specified all
functionality that relies on using the internal builder is deactivated,
since the AudioProcessing object is already created and the builder is not
used in the simulation.
```

<a id="sym-2010741"></a>

## webrtc::test::AudioprocFloatImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/audioproc_float_impl.h, строка 42 · prototype

```
int webrtc::test::AudioprocFloatImpl(std::unique_ptr<AudioProcessingBuilder> ap_builder,int argc,char * argv[],absl::string_view input_aecdump,std::vector<float> * processed_capture_samples)
```

Комментарий исходника

```
This function implements the audio processing simulation utility. Pass
`input_aecdump` to provide the content of an AEC dump file as a string; if
`input_aecdump` is not passed, a WAV or AEC input dump file must be specified
via the `argv` argument. Pass `processed_capture_samples` to write in it the
samples processed on the capture side; if `processed_capture_samples` is not
passed, the output file can optionally be specified via the `argv` argument.
```

<a id="sym-2010742"></a>

## webrtc::test::GetApmRenderTestVectorFileName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/bitexactness_tools.h, строка 26 · prototype

```
std::string webrtc::test::GetApmRenderTestVectorFileName(int sample_rate_hz)
```

Комментарий исходника

```
Returns test vector to use for the render signal in an
APM bitexactness test.
```

<a id="sym-2010743"></a>

## webrtc::test::GetApmCaptureTestVectorFileName

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/bitexactness_tools.h, строка 30 · prototype

```
std::string webrtc::test::GetApmCaptureTestVectorFileName(int sample_rate_hz)
```

Комментарий исходника

```
Returns test vector to use for the capture signal in an
APM bitexactness test.
```

<a id="sym-2010744"></a>

## webrtc::test::ReadFloatSamplesFromStereoFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/bitexactness_tools.h, строка 33 · prototype

```
void webrtc::test::ReadFloatSamplesFromStereoFile(size_t samples_per_channel,size_t num_channels,InputAudioFile * stereo_pcm_file,rtc::ArrayView<float> data)
```

Комментарий исходника

```
Extract float samples of up to two channels from a pcm file.
```

<a id="sym-2010745"></a>

## webrtc::test::VerifyDeinterleavedArray

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/bitexactness_tools.h, строка 40 · prototype

```
::testing::AssertionResult webrtc::test::VerifyDeinterleavedArray(size_t samples_per_channel,size_t num_channels,rtc::ArrayView<const float> reference,rtc::ArrayView<const float> output,float element_error_bound)
```

Комментарий исходника

```
Verifies a frame against a reference and returns the results as an
AssertionResult.
```

<a id="sym-2010746"></a>

## webrtc::test::VerifyArray

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/bitexactness_tools.h, строка 49 · prototype

```
::testing::AssertionResult webrtc::test::VerifyArray(rtc::ArrayView<const float> reference,rtc::ArrayView<const float> output,float element_error_bound)
```

Комментарий исходника

```
Verifies a vector against a reference and returns the results as an
AssertionResult.
```

<a id="sym-2010747"></a>

## webrtc::test::conversational_speech::Config::Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/config.h, строка 23 · function

```
webrtc::test::conversational_speech::Config::Config(absl::string_view audiotracks_path,absl::string_view timing_filepath,absl::string_view output_path)
```

AST · строки 23–28

```
26 Инициализирует — : audiotracks_path_(audiotracks_path), timing_filepath_(timing_filepath), output_path_(output_path)
28 Пустое тело функции.
```

<a id="sym-2010748"></a>

## webrtc::test::conversational_speech::Config::audiotracks_path

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/config.h, строка 30 · prototype

```
const std::string & webrtc::test::conversational_speech::Config::audiotracks_path() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010749"></a>

## webrtc::test::conversational_speech::Config::timing_filepath

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/config.h, строка 31 · prototype

```
const std::string & webrtc::test::conversational_speech::Config::timing_filepath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010750"></a>

## webrtc::test::conversational_speech::Config::output_path

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/config.h, строка 32 · prototype

```
const std::string & webrtc::test::conversational_speech::Config::output_path() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010751"></a>

## webrtc::test::conversational_speech::MockWavReader::MockWavReader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/mock_wavreader.h, строка 27 · prototype

```
webrtc::test::conversational_speech::MockWavReader::MockWavReader(int sample_rate,size_t num_channels,size_t num_samples)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010752"></a>

## webrtc::test::conversational_speech::MockWavReader::~MockWavReader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/mock_wavreader.h, строка 28 · prototype

```
webrtc::test::conversational_speech::MockWavReader::~MockWavReader()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010753"></a>

## webrtc::test::conversational_speech::MockWavReaderFactory::MockWavReaderFactory

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/mock_wavreader_factory.h, строка 35 · prototype

```
webrtc::test::conversational_speech::MockWavReaderFactory::MockWavReaderFactory(const Params & default_params,const std::map<std::string,const Params> & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010754"></a>

## webrtc::test::conversational_speech::MockWavReaderFactory::MockWavReaderFactory

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/mock_wavreader_factory.h, строка 37 · prototype

```
webrtc::test::conversational_speech::MockWavReaderFactory::MockWavReaderFactory(const Params & default_params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010755"></a>

## webrtc::test::conversational_speech::MockWavReaderFactory::~MockWavReaderFactory

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/mock_wavreader_factory.h, строка 38 · prototype

```
webrtc::test::conversational_speech::MockWavReaderFactory::~MockWavReaderFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010756"></a>

## webrtc::test::conversational_speech::MockWavReaderFactory::CreateMock

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/mock_wavreader_factory.h, строка 49 · prototype

```
std::unique_ptr<WavReaderInterface> webrtc::test::conversational_speech::MockWavReaderFactory::CreateMock(absl::string_view filepath)
```

Комментарий исходника

```
Creates a MockWavReader instance using the parameters in
audiotrack_names_params_ if the entry corresponding to filepath exists,
otherwise creates a MockWavReader instance using the default parameters.
```

<a id="sym-2010757"></a>

## webrtc::test::conversational_speech::MultiEndCall::SpeakingTurn::SpeakingTurn

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/multiend_call.h, строка 37 · function

```
webrtc::test::conversational_speech::MultiEndCall::SpeakingTurn::SpeakingTurn(absl::string_view new_speaker_name,absl::string_view new_audiotrack_file_name,size_t new_begin,size_t new_end,int gain)
```

AST · строки 37–46

```
42 Инициализирует — : speaker_name(new_speaker_name), audiotrack_file_name(new_audiotrack_file_name), begin(new_begin), end(new_end), gain(gain)
46 Пустое тело функции.
```

<a id="sym-2010758"></a>

## webrtc::test::conversational_speech::MultiEndCall::MultiEndCall

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/multiend_call.h, строка 54 · prototype

```
webrtc::test::conversational_speech::MultiEndCall::MultiEndCall(rtc::ArrayView<const Turn> timing,absl::string_view audiotracks_path,std::unique_ptr<WavReaderAbstractFactory> wavreader_abstract_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010759"></a>

## webrtc::test::conversational_speech::MultiEndCall::~MultiEndCall

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/multiend_call.h, строка 58 · prototype

```
webrtc::test::conversational_speech::MultiEndCall::~MultiEndCall()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010760"></a>

## webrtc::test::conversational_speech::MultiEndCall::MultiEndCall

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/multiend_call.h, строка 60 · prototype

```
webrtc::test::conversational_speech::MultiEndCall::MultiEndCall(const MultiEndCall &)
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010761"></a>

## webrtc::test::conversational_speech::MultiEndCall::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/multiend_call.h, строка 61 · prototype

```
MultiEndCall & webrtc::test::conversational_speech::MultiEndCall::operator =(const MultiEndCall &)
```

Явное объявление · строки 61–61

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010762"></a>

## webrtc::test::conversational_speech::MultiEndCall::speaker_names

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/multiend_call.h, строка 63 · function

```
const std::set<std::string> & webrtc::test::conversational_speech::MultiEndCall::speaker_names() const
```

Границы Ctags · строки 63–63

```
63 Возвращает speaker_names_
```

<a id="sym-2010763"></a>

## webrtc::test::conversational_speech::MultiEndCall::audiotrack_readers

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/multiend_call.h, строка 65 · function

```
const std::map<std::string,std::unique_ptr<WavReaderInterface>> & webrtc::test::conversational_speech::MultiEndCall::audiotrack_readers() const
```

AST · строки 65–67

```
66 Возвращает audiotrack_readers_
```

<a id="sym-2010764"></a>

## webrtc::test::conversational_speech::MultiEndCall::valid

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/multiend_call.h, строка 68 · function

```
bool webrtc::test::conversational_speech::MultiEndCall::valid() const
```

AST · строки 68–68

```
68 Возвращает valid_
```

<a id="sym-2010765"></a>

## webrtc::test::conversational_speech::MultiEndCall::sample_rate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/multiend_call.h, строка 69 · function

```
int webrtc::test::conversational_speech::MultiEndCall::sample_rate() const
```

AST · строки 69–69

```
69 Возвращает sample_rate_hz_
```

<a id="sym-2010766"></a>

## webrtc::test::conversational_speech::MultiEndCall::total_duration_samples

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/multiend_call.h, строка 70 · function

```
size_t webrtc::test::conversational_speech::MultiEndCall::total_duration_samples() const
```

AST · строки 70–70

```
70 Возвращает total_duration_samples_
```

<a id="sym-2010767"></a>

## webrtc::test::conversational_speech::MultiEndCall::speaking_turns

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/multiend_call.h, строка 71 · function

```
const std::vector<SpeakingTurn> & webrtc::test::conversational_speech::MultiEndCall::speaking_turns() const
```

Границы Ctags · строки 71–73

```
72 Возвращает speaking_turns_
```

<a id="sym-2010768"></a>

## webrtc::test::conversational_speech::MultiEndCall::FindSpeakerNames

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/multiend_call.h, строка 77 · prototype

```
void webrtc::test::conversational_speech::MultiEndCall::FindSpeakerNames()
```

Комментарий исходника

```
Finds unique speaker names.
```

<a id="sym-2010769"></a>

## webrtc::test::conversational_speech::MultiEndCall::CreateAudioTrackReaders

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/multiend_call.h, строка 82 · prototype

```
bool webrtc::test::conversational_speech::MultiEndCall::CreateAudioTrackReaders()
```

Комментарий исходника

```
Creates one WavReader instance for each unique audiotrack. It returns false
if the audio tracks do not have the same sample rate or if they are not
mono.
```

<a id="sym-2010770"></a>

## webrtc::test::conversational_speech::MultiEndCall::CheckTiming

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/multiend_call.h, строка 86 · prototype

```
bool webrtc::test::conversational_speech::MultiEndCall::CheckTiming()
```

Комментарий исходника

```
Validates the speaking turns timing information. Accepts cross-talk, but
only up to 2 speakers. Rejects unordered turns and self cross-talk.
```

<a id="sym-2010771"></a>

## webrtc::test::conversational_speech::SpeakerOutputFilePaths::SpeakerOutputFilePaths

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/simulator.h, строка 27 · function

```
webrtc::test::conversational_speech::SpeakerOutputFilePaths::SpeakerOutputFilePaths(absl::string_view new_near_end,absl::string_view new_far_end)
```

AST · строки 27–29

```
29 Инициализирует — : near_end(new_near_end), far_end(new_far_end)
29 Пустое тело функции.
```

<a id="sym-2010772"></a>

## webrtc::test::conversational_speech::Simulate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/simulator.h, строка 36 · prototype

```
std::unique_ptr<std::map<std::string,SpeakerOutputFilePaths>> webrtc::test::conversational_speech::Simulate(const MultiEndCall & multiend_call,absl::string_view output_path)
```

Комментарий исходника

```
Generates the near-end and far-end audio track pairs for each speaker.
```

<a id="sym-2010773"></a>

## webrtc::test::conversational_speech::Turn::Turn

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/timing.h, строка 25 · function

```
webrtc::test::conversational_speech::Turn::Turn(absl::string_view new_speaker_name,absl::string_view new_audiotrack_file_name,int new_offset,int gain)
```

AST · строки 25–32

```
29 Инициализирует — : speaker_name(new_speaker_name), audiotrack_file_name(new_audiotrack_file_name), offset(new_offset), gain(gain)
32 Пустое тело функции.
```

<a id="sym-2010774"></a>

## webrtc::test::conversational_speech::Turn::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/timing.h, строка 33 · prototype

```
bool webrtc::test::conversational_speech::Turn::operator ==(const Turn & b) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010775"></a>

## webrtc::test::conversational_speech::LoadTiming

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/timing.h, строка 41 · prototype

```
std::vector<Turn> webrtc::test::conversational_speech::LoadTiming(absl::string_view timing_filepath)
```

Комментарий исходника

```
Loads a list of turns from a file.
```

<a id="sym-2010776"></a>

## webrtc::test::conversational_speech::SaveTiming

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/timing.h, строка 44 · prototype

```
void webrtc::test::conversational_speech::SaveTiming(absl::string_view timing_filepath,rtc::ArrayView<const Turn> timing)
```

Комментарий исходника

```
Writes a list of turns into a file.
```

<a id="sym-2010777"></a>

## webrtc::test::conversational_speech::WavReaderAbstractFactory::~WavReaderAbstractFactory

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/wavreader_abstract_factory.h, строка 25 · prototype

```
webrtc::test::conversational_speech::WavReaderAbstractFactory::~WavReaderAbstractFactory()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2010778"></a>

## webrtc::test::conversational_speech::WavReaderAbstractFactory::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/wavreader_abstract_factory.h, строка 26 · prototype

```
std::unique_ptr<WavReaderInterface> webrtc::test::conversational_speech::WavReaderAbstractFactory::Create(absl::string_view filepath) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010779"></a>

## webrtc::test::conversational_speech::WavReaderFactory::WavReaderFactory

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/wavreader_factory.h, строка 26 · prototype

```
webrtc::test::conversational_speech::WavReaderFactory::WavReaderFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010780"></a>

## webrtc::test::conversational_speech::WavReaderFactory::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/wavreader_factory.h, строка 28 · prototype

```
std::unique_ptr<WavReaderInterface> webrtc::test::conversational_speech::WavReaderFactory::Create(absl::string_view filepath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010781"></a>

## webrtc::test::conversational_speech::WavReaderInterface::~WavReaderInterface

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/wavreader_interface.h, строка 24 · prototype

```
webrtc::test::conversational_speech::WavReaderInterface::~WavReaderInterface()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2010782"></a>

## webrtc::test::conversational_speech::WavReaderInterface::ReadFloatSamples

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/wavreader_interface.h, строка 27 · prototype

```
size_t webrtc::test::conversational_speech::WavReaderInterface::ReadFloatSamples(rtc::ArrayView<float> samples)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010783"></a>

## webrtc::test::conversational_speech::WavReaderInterface::ReadInt16Samples

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/wavreader_interface.h, строка 28 · prototype

```
size_t webrtc::test::conversational_speech::WavReaderInterface::ReadInt16Samples(rtc::ArrayView<int16_t> samples)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010784"></a>

## webrtc::test::conversational_speech::WavReaderInterface::SampleRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/wavreader_interface.h, строка 31 · prototype

```
int webrtc::test::conversational_speech::WavReaderInterface::SampleRate() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010785"></a>

## webrtc::test::conversational_speech::WavReaderInterface::NumChannels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/wavreader_interface.h, строка 32 · prototype

```
size_t webrtc::test::conversational_speech::WavReaderInterface::NumChannels() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010786"></a>

## webrtc::test::conversational_speech::WavReaderInterface::NumSamples

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/conversational_speech/wavreader_interface.h, строка 33 · prototype

```
size_t webrtc::test::conversational_speech::WavReaderInterface::NumSamples() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010787"></a>

## webrtc::test::DebugDumpReplayer::DebugDumpReplayer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/debug_dump_replayer.h, строка 30 · prototype

```
webrtc::test::DebugDumpReplayer::DebugDumpReplayer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010788"></a>

## webrtc::test::DebugDumpReplayer::~DebugDumpReplayer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/debug_dump_replayer.h, строка 31 · prototype

```
webrtc::test::DebugDumpReplayer::~DebugDumpReplayer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010789"></a>

## webrtc::test::DebugDumpReplayer::SetDumpFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/debug_dump_replayer.h, строка 34 · prototype

```
bool webrtc::test::DebugDumpReplayer::SetDumpFile(absl::string_view filename)
```

Комментарий исходника

```
Set dump file
```

<a id="sym-2010790"></a>

## webrtc::test::DebugDumpReplayer::GetNextEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/debug_dump_replayer.h, строка 37 · prototype

```
absl::optional<audioproc::Event> webrtc::test::DebugDumpReplayer::GetNextEvent() const
```

Комментарий исходника

```
Return next event.
```

<a id="sym-2010791"></a>

## webrtc::test::DebugDumpReplayer::RunNextEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/debug_dump_replayer.h, строка 40 · prototype

```
bool webrtc::test::DebugDumpReplayer::RunNextEvent()
```

Комментарий исходника

```
Run the next event. Returns true if succeeded.
```

<a id="sym-2010792"></a>

## webrtc::test::DebugDumpReplayer::GetOutput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/debug_dump_replayer.h, строка 42 · prototype

```
const ChannelBuffer<float> * webrtc::test::DebugDumpReplayer::GetOutput() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010793"></a>

## webrtc::test::DebugDumpReplayer::GetOutputConfig

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/debug_dump_replayer.h, строка 43 · prototype

```
StreamConfig webrtc::test::DebugDumpReplayer::GetOutputConfig() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010794"></a>

## webrtc::test::DebugDumpReplayer::OnInitEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/debug_dump_replayer.h, строка 47 · prototype

```
void webrtc::test::DebugDumpReplayer::OnInitEvent(const audioproc::Init & msg)
```

Комментарий исходника

```
Following functions are facilities for replaying debug dumps.
```

<a id="sym-2010795"></a>

## webrtc::test::DebugDumpReplayer::OnStreamEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/debug_dump_replayer.h, строка 48 · prototype

```
void webrtc::test::DebugDumpReplayer::OnStreamEvent(const audioproc::Stream & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010796"></a>

## webrtc::test::DebugDumpReplayer::OnReverseStreamEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/debug_dump_replayer.h, строка 49 · prototype

```
void webrtc::test::DebugDumpReplayer::OnReverseStreamEvent(const audioproc::ReverseStream & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010797"></a>

## webrtc::test::DebugDumpReplayer::OnConfigEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/debug_dump_replayer.h, строка 50 · prototype

```
void webrtc::test::DebugDumpReplayer::OnConfigEvent(const audioproc::Config & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010798"></a>

## webrtc::test::DebugDumpReplayer::OnRuntimeSettingEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/debug_dump_replayer.h, строка 51 · prototype

```
void webrtc::test::DebugDumpReplayer::OnRuntimeSettingEvent(const audioproc::RuntimeSetting & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010799"></a>

## webrtc::test::DebugDumpReplayer::MaybeRecreateApm

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/debug_dump_replayer.h, строка 53 · prototype

```
void webrtc::test::DebugDumpReplayer::MaybeRecreateApm(const audioproc::Config & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010800"></a>

## webrtc::test::DebugDumpReplayer::ConfigureApm

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/debug_dump_replayer.h, строка 54 · prototype

```
void webrtc::test::DebugDumpReplayer::ConfigureApm(const audioproc::Config & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010801"></a>

## webrtc::test::DebugDumpReplayer::LoadNextMessage

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/debug_dump_replayer.h, строка 56 · prototype

```
void webrtc::test::DebugDumpReplayer::LoadNextMessage()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010802"></a>

## webrtc::RandomizeSampleVector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/echo_canceller_test_tools.h, строка 23 · prototype

```
void webrtc::RandomizeSampleVector(Random * random_generator,rtc::ArrayView<float> v)
```

Комментарий исходника

```
Randomizes the elements in a vector with values -32767.f:32767.f.
```

<a id="sym-2010803"></a>

## webrtc::RandomizeSampleVector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/echo_canceller_test_tools.h, строка 26 · prototype

```
void webrtc::RandomizeSampleVector(Random * random_generator,rtc::ArrayView<float> v,float amplitude)
```

Комментарий исходника

```
Randomizes the elements in a vector with values -amplitude:amplitude.
```

<a id="sym-2010804"></a>

## webrtc::DelayBuffer::DelayBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/echo_canceller_test_tools.h, строка 34 · function

```
webrtc::DelayBuffer::DelayBuffer(size_t delay)
```

AST · строки 34–34

```
34 Инициализирует — : buffer_(delay)
34 Пустое тело функции.
```

<a id="sym-2010805"></a>

## webrtc::DelayBuffer::~DelayBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/echo_canceller_test_tools.h, строка 35 · prototype

```
webrtc::DelayBuffer::~DelayBuffer()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2010806"></a>

## webrtc::DelayBuffer::Delay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/echo_canceller_test_tools.h, строка 38 · prototype

```
void webrtc::DelayBuffer::Delay(rtc::ArrayView<const T> x,rtc::ArrayView<T> x_delayed)
```

Комментарий исходника

```
Produces a delayed signal copy of x.
```

<a id="sym-2010807"></a>

## webrtc::test::FakeRecordingDevice::FakeRecordingDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/fake_recording_device.h, строка 47 · prototype

```
webrtc::test::FakeRecordingDevice::FakeRecordingDevice(int initial_mic_level,int device_kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010808"></a>

## webrtc::test::FakeRecordingDevice::~FakeRecordingDevice

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/fake_recording_device.h, строка 48 · prototype

```
webrtc::test::FakeRecordingDevice::~FakeRecordingDevice()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010809"></a>

## webrtc::test::FakeRecordingDevice::MicLevel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/fake_recording_device.h, строка 50 · prototype

```
int webrtc::test::FakeRecordingDevice::MicLevel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010810"></a>

## webrtc::test::FakeRecordingDevice::SetMicLevel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/fake_recording_device.h, строка 51 · prototype

```
void webrtc::test::FakeRecordingDevice::SetMicLevel(int level)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010811"></a>

## webrtc::test::FakeRecordingDevice::SetUndoMicLevel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/fake_recording_device.h, строка 52 · prototype

```
void webrtc::test::FakeRecordingDevice::SetUndoMicLevel(int level)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010812"></a>

## webrtc::test::FakeRecordingDevice::SimulateAnalogGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/fake_recording_device.h, строка 58 · prototype

```
void webrtc::test::FakeRecordingDevice::SimulateAnalogGain(rtc::ArrayView<int16_t> buffer)
```

Комментарий исходника

```
Simulates the analog gain.
If `real_device_level` is a valid level, the unmodified mic signal is
virtually restored. To skip the latter step set `real_device_level` to
an empty value.
```

<a id="sym-2010813"></a>

## webrtc::test::FakeRecordingDevice::SimulateAnalogGain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/fake_recording_device.h, строка 64 · prototype

```
void webrtc::test::FakeRecordingDevice::SimulateAnalogGain(ChannelBuffer<float> * buffer)
```

Комментарий исходника

```
Simulates the analog gain.
If `real_device_level` is a valid level, the unmodified mic signal is
virtually restored. To skip the latter step set `real_device_level` to
an empty value.
```

<a id="sym-2010814"></a>

## webrtc::test::PerformanceTimer::PerformanceTimer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/performance_timer.h, строка 24 · prototype

```
webrtc::test::PerformanceTimer::PerformanceTimer(int num_frames_to_process)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010815"></a>

## webrtc::test::PerformanceTimer::~PerformanceTimer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/performance_timer.h, строка 25 · prototype

```
webrtc::test::PerformanceTimer::~PerformanceTimer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010816"></a>

## webrtc::test::PerformanceTimer::StartTimer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/performance_timer.h, строка 27 · prototype

```
void webrtc::test::PerformanceTimer::StartTimer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010817"></a>

## webrtc::test::PerformanceTimer::StopTimer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/performance_timer.h, строка 28 · prototype

```
void webrtc::test::PerformanceTimer::StopTimer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010818"></a>

## webrtc::test::PerformanceTimer::GetDurationAverage

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/performance_timer.h, строка 30 · prototype

```
double webrtc::test::PerformanceTimer::GetDurationAverage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010819"></a>

## webrtc::test::PerformanceTimer::GetDurationStandardDeviation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/performance_timer.h, строка 31 · prototype

```
double webrtc::test::PerformanceTimer::GetDurationStandardDeviation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010820"></a>

## webrtc::test::PerformanceTimer::GetDurationAverage

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/performance_timer.h, строка 35 · prototype

```
double webrtc::test::PerformanceTimer::GetDurationAverage(size_t number_of_warmup_samples) const
```

Комментарий исходника

```
These methods are the same as those above, but they ignore the first
`number_of_warmup_samples` measurements.
```

<a id="sym-2010821"></a>

## webrtc::test::PerformanceTimer::GetDurationStandardDeviation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/performance_timer.h, строка 36 · prototype

```
double webrtc::test::PerformanceTimer::GetDurationStandardDeviation(size_t number_of_warmup_samples) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010822"></a>

## webrtc::ReadMessageBytesFromFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/protobuf_utils.h, строка 28 · prototype

```
size_t webrtc::ReadMessageBytesFromFile(FILE * file,std::unique_ptr<uint8_t[]> * bytes)
```

Комментарий исходника

```
Allocates new memory in the unique_ptr to fit the raw message and returns the
number of bytes read.
```

<a id="sym-2010823"></a>

## webrtc::ReadMessageFromFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/protobuf_utils.h, строка 31 · prototype

```
bool webrtc::ReadMessageFromFile(FILE * file,MessageLite * msg)
```

Комментарий исходника

```
Returns true on success, false on error or end-of-file.
```

<a id="sym-2010824"></a>

## webrtc::ReadMessageFromString

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/protobuf_utils.h, строка 34 · prototype

```
bool webrtc::ReadMessageFromString(std::stringstream * input,MessageLite * msg)
```

Комментарий исходника

```
Returns true on success, false on error or end of string stream.
```

<a id="sym-2010825"></a>

## webrtc::ReplayRuntimeSetting

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/runtime_setting_util.h, строка 19 · prototype

```
void webrtc::ReplayRuntimeSetting(AudioProcessing * apm,const webrtc::audioproc::RuntimeSetting & setting)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010826"></a>

## webrtc::test::SimulatorBuffers::SimulatorBuffers

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/simulator_buffers.h, строка 25 · prototype

```
webrtc::test::SimulatorBuffers::SimulatorBuffers(int render_input_sample_rate_hz,int capture_input_sample_rate_hz,int render_output_sample_rate_hz,int capture_output_sample_rate_hz,size_t num_render_input_channels,size_t num_capture_input_channels,size_t num_render_output_channels,size_t num_capture_output_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010827"></a>

## webrtc::test::SimulatorBuffers::~SimulatorBuffers

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/simulator_buffers.h, строка 33 · prototype

```
webrtc::test::SimulatorBuffers::~SimulatorBuffers()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010828"></a>

## webrtc::test::SimulatorBuffers::CreateConfigAndBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/simulator_buffers.h, строка 35 · prototype

```
void webrtc::test::SimulatorBuffers::CreateConfigAndBuffer(int sample_rate_hz,size_t num_channels,Random * rand_gen,std::unique_ptr<AudioBuffer> * buffer,StreamConfig * config,std::vector<float * > * buffer_data,std::vector<float> * buffer_data_samples)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010829"></a>

## webrtc::test::SimulatorBuffers::UpdateInputBuffers

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/simulator_buffers.h, строка 43 · prototype

```
void webrtc::test::SimulatorBuffers::UpdateInputBuffers()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010830"></a>

## webrtc::Int16FrameData::Int16FrameData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/test_utils.h, строка 39 · function

```
webrtc::Int16FrameData::Int16FrameData()
```

AST · строки 39–44

```
40 Записывает в sample_rate_hz значение 0
41 Записывает в num_channels значение 0
42 Записывает в samples_per_channel значение 0
43 Вызывает data.fill(0)
```

<a id="sym-2010831"></a>

## webrtc::Int16FrameData::CopyFrom

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/test_utils.h, строка 46 · function

```
void webrtc::Int16FrameData::CopyFrom(const Int16FrameData & src)
```

AST · строки 46–54

```
47 Записывает в samples_per_channel значение src.samples_per_channel
48 Записывает в sample_rate_hz значение src.sample_rate_hz
49 Записывает в num_channels значение src.num_channels
51 Объявляет — const size_t length = samples_per_channel * num_channels;
52 Вызывает RTC_CHECK_LE(length, kMaxDataSizeSamples)
53 Вызывает memcpy(data.data(), src.data.data(), sizeof(int16_t) * length)
```

<a id="sym-2010832"></a>

## webrtc::ChannelBufferWavReader::ChannelBufferWavReader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/test_utils.h, строка 64 · prototype

```
webrtc::ChannelBufferWavReader::ChannelBufferWavReader(std::unique_ptr<WavReader> file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010833"></a>

## webrtc::ChannelBufferWavReader::~ChannelBufferWavReader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/test_utils.h, строка 65 · prototype

```
webrtc::ChannelBufferWavReader::~ChannelBufferWavReader()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010834"></a>

## webrtc::ChannelBufferWavReader::ChannelBufferWavReader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/test_utils.h, строка 67 · prototype

```
webrtc::ChannelBufferWavReader::ChannelBufferWavReader(const ChannelBufferWavReader &)
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010835"></a>

## webrtc::ChannelBufferWavReader::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/test_utils.h, строка 68 · prototype

```
ChannelBufferWavReader & webrtc::ChannelBufferWavReader::operator =(const ChannelBufferWavReader &)
```

Явное объявление · строки 68–68

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010836"></a>

## webrtc::ChannelBufferWavReader::Read

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/test_utils.h, строка 72 · prototype

```
bool webrtc::ChannelBufferWavReader::Read(ChannelBuffer<float> * buffer)
```

Комментарий исходника

```
Reads data from the file according to the `buffer` format. Returns false if
a full buffer can't be read from the file.
```

<a id="sym-2010837"></a>

## webrtc::ChannelBufferWavWriter::ChannelBufferWavWriter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/test_utils.h, строка 82 · prototype

```
webrtc::ChannelBufferWavWriter::ChannelBufferWavWriter(std::unique_ptr<WavWriter> file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010838"></a>

## webrtc::ChannelBufferWavWriter::~ChannelBufferWavWriter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/test_utils.h, строка 83 · prototype

```
webrtc::ChannelBufferWavWriter::~ChannelBufferWavWriter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010839"></a>

## webrtc::ChannelBufferWavWriter::ChannelBufferWavWriter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/test_utils.h, строка 85 · prototype

```
webrtc::ChannelBufferWavWriter::ChannelBufferWavWriter(const ChannelBufferWavWriter &)
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010840"></a>

## webrtc::ChannelBufferWavWriter::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/test_utils.h, строка 86 · prototype

```
ChannelBufferWavWriter & webrtc::ChannelBufferWavWriter::operator =(const ChannelBufferWavWriter &)
```

Явное объявление · строки 86–86

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010841"></a>

## webrtc::ChannelBufferWavWriter::Write

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/test_utils.h, строка 88 · prototype

```
void webrtc::ChannelBufferWavWriter::Write(const ChannelBuffer<float> & buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010842"></a>

## webrtc::ChannelBufferVectorWriter::ChannelBufferVectorWriter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/test_utils.h, строка 100 · prototype

```
webrtc::ChannelBufferVectorWriter::ChannelBufferVectorWriter(std::vector<float> * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010843"></a>

## webrtc::ChannelBufferVectorWriter::ChannelBufferVectorWriter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/test_utils.h, строка 101 · prototype

```
webrtc::ChannelBufferVectorWriter::ChannelBufferVectorWriter(const ChannelBufferVectorWriter &)
```

Явное объявление · строки 101–101

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010844"></a>

## webrtc::ChannelBufferVectorWriter::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/test_utils.h, строка 102 · prototype

```
ChannelBufferVectorWriter & webrtc::ChannelBufferVectorWriter::operator =(const ChannelBufferVectorWriter &)
```

Явное объявление · строки 102–102

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010845"></a>

## webrtc::ChannelBufferVectorWriter::~ChannelBufferVectorWriter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/test_utils.h, строка 104 · prototype

```
webrtc::ChannelBufferVectorWriter::~ChannelBufferVectorWriter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010846"></a>

## webrtc::ChannelBufferVectorWriter::Write

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/test_utils.h, строка 108 · prototype

```
void webrtc::ChannelBufferVectorWriter::Write(const ChannelBuffer<float> & buffer)
```

Комментарий исходника

```
Creates an interleaved copy of `buffer`, converts the samples to float S16
and appends the result to output_.
```

<a id="sym-2010847"></a>

## webrtc::OpenFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/test_utils.h, строка 116 · prototype

```
FILE * webrtc::OpenFile(absl::string_view filename,absl::string_view mode)
```

Комментарий исходника

```
Exits on failure; do not use in unit tests.
```

<a id="sym-2010848"></a>

## webrtc::SetFrameSampleRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/test_utils.h, строка 118 · prototype

```
void webrtc::SetFrameSampleRate(Int16FrameData * frame,int sample_rate_hz)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 125](symbols-2011.md#sym-2010849)

<a id="sym-2010849"></a>

## webrtc::SetContainerFormat

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/test_utils.h, строка 121 · function

```
void webrtc::SetContainerFormat(int sample_rate_hz,size_t num_channels,Int16FrameData * frame,std::unique_ptr<ChannelBuffer<T>> * cb)
```

AST · строки 121–128

```
125 Вызывает SetFrameSampleRate(frame, sample_rate_hz)
126 Записывает в frame->num_channels значение num_channels
127 Вызывает cb->reset(new ChannelBuffer<T>(frame->samples_per_channel, num_channels))
```

<a id="sym-2010850"></a>

## webrtc::ComputeSNR

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/test_utils.h, строка 131 · function

```
float webrtc::ComputeSNR(const T * ref,const T * test,size_t length,float * variance)
```

AST · строки 131–150

```
132 Объявляет — float mse = 0;
133 Объявляет — float mean = 0;
134 Записывает в *variance значение 0
135 Цикл — for (size_t i = 0; i < length; ++i)
136   Объявляет — T error = ref[i] - test[i];
137   Обновляет mse операцией += с error * error
138   Обновляет *variance операцией += с ref[i] * ref[i]
139   Обновляет mean операцией += с ref[i]
141 Обновляет mse операцией /= с length
142 Обновляет *variance операцией /= с length
143 Обновляет mean операцией /= с length
144 Обновляет *variance операцией -= с mean * mean
146 Объявляет — float snr = 100;
147 Если (mse > 0)
148   Записывает в snr значение 10 * log10(*variance / mse)
149 Возвращает snr
```

<a id="sym-2010851"></a>

## webrtc::ParseList

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/test_utils.h, строка 155 · function

```
std::vector<T> webrtc::ParseList(absl::string_view to_parse)
```

AST · строки 155–166

```
156 Объявляет — std::vector<T> values;
158 Объявляет — std::istringstream str( // no-presubmit-check TODO(webrtc:8982) std::string{to_parse});
160 Вызывает std::copy( std::istream_iterator<T>(str), // no-presubmit-check TODO(webrtc:8982) std::istream_iterator<T>(), // no-presubmit-check TODO(webrtc:8982) std::back_inserter(values))
165 Возвращает values
```

<a id="sym-2010852"></a>

## webrtc::test::WavBasedSimulator::WavBasedSimulator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/wav_based_simulator.h, строка 25 · prototype

```
webrtc::test::WavBasedSimulator::WavBasedSimulator(const SimulationSettings & settings,rtc::scoped_refptr<AudioProcessing> audio_processing,std::unique_ptr<AudioProcessingBuilder> ap_builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010853"></a>

## webrtc::test::WavBasedSimulator::WavBasedSimulator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/wav_based_simulator.h, строка 29 · prototype

```
webrtc::test::WavBasedSimulator::WavBasedSimulator()
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010854"></a>

## webrtc::test::WavBasedSimulator::WavBasedSimulator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/wav_based_simulator.h, строка 30 · prototype

```
webrtc::test::WavBasedSimulator::WavBasedSimulator(const WavBasedSimulator &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010855"></a>

## webrtc::test::WavBasedSimulator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/wav_based_simulator.h, строка 31 · prototype

```
WavBasedSimulator & webrtc::test::WavBasedSimulator::operator =(const WavBasedSimulator &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010856"></a>

## webrtc::test::WavBasedSimulator::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/wav_based_simulator.h, строка 36 · prototype

```
void webrtc::test::WavBasedSimulator::Process()
```

Комментарий исходника

```
Processes the WAV input.
```

<a id="sym-2010857"></a>

## webrtc::test::WavBasedSimulator::Analyze

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/wav_based_simulator.h, строка 40 · prototype

```
void webrtc::test::WavBasedSimulator::Analyze()
```

Комментарий исходника

```
Only analyzes the data for the simulation, instead of perform any
processing.
```

<a id="sym-2010858"></a>

## webrtc::test::WavBasedSimulator::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/wav_based_simulator.h, строка 48 · prototype

```
void webrtc::test::WavBasedSimulator::Initialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010859"></a>

## webrtc::test::WavBasedSimulator::HandleProcessStreamCall

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/wav_based_simulator.h, строка 49 · prototype

```
bool webrtc::test::WavBasedSimulator::HandleProcessStreamCall()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010860"></a>

## webrtc::test::WavBasedSimulator::HandleProcessReverseStreamCall

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/wav_based_simulator.h, строка 50 · prototype

```
bool webrtc::test::WavBasedSimulator::HandleProcessReverseStreamCall()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010861"></a>

## webrtc::test::WavBasedSimulator::PrepareProcessStreamCall

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/wav_based_simulator.h, строка 51 · prototype

```
void webrtc::test::WavBasedSimulator::PrepareProcessStreamCall()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010862"></a>

## webrtc::test::WavBasedSimulator::PrepareReverseProcessStreamCall

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/wav_based_simulator.h, строка 52 · prototype

```
void webrtc::test::WavBasedSimulator::PrepareReverseProcessStreamCall()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010863"></a>

## webrtc::test::WavBasedSimulator::GetDefaultEventChain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/wav_based_simulator.h, строка 53 · prototype

```
std::vector<SimulationEventType> webrtc::test::WavBasedSimulator::GetDefaultEventChain()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010864"></a>

## webrtc::test::WavBasedSimulator::GetCustomEventChain

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/test/wav_based_simulator.h, строка 54 · prototype

```
std::vector<SimulationEventType> webrtc::test::WavBasedSimulator::GetCustomEventChain(absl::string_view filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010865"></a>

## webrtc::ThreeBandFilterBank::ThreeBandFilterBank

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/three_band_filter_bank.h, строка 55 · prototype

```
webrtc::ThreeBandFilterBank::ThreeBandFilterBank()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010866"></a>

## webrtc::ThreeBandFilterBank::~ThreeBandFilterBank

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/three_band_filter_bank.h, строка 56 · prototype

```
webrtc::ThreeBandFilterBank::~ThreeBandFilterBank()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010867"></a>

## webrtc::ThreeBandFilterBank::Analysis

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/three_band_filter_bank.h, строка 60 · prototype

```
void webrtc::ThreeBandFilterBank::Analysis(rtc::ArrayView<const float,kFullBandSize> in,rtc::ArrayView<const rtc::ArrayView<float>,kNumBands> out)
```

Комментарий исходника

```
Splits `in` of size kFullBandSize into 3 downsampled frequency bands in
`out`, each of size 160.
```

<a id="sym-2010868"></a>

## webrtc::ThreeBandFilterBank::Synthesis

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/three_band_filter_bank.h, строка 65 · prototype

```
void webrtc::ThreeBandFilterBank::Synthesis(rtc::ArrayView<const rtc::ArrayView<float>,kNumBands> in,rtc::ArrayView<float,kFullBandSize> out)
```

Комментарий исходника

```
Merges the 3 downsampled frequency bands in `in`, each of size 160, into
`out`, which is of size kFullBandSize.
```

<a id="sym-2010869"></a>

## webrtc::GetOutLengthToDyadicDecimate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/dyadic_decimator.h, строка 23 · function

```
size_t webrtc::GetOutLengthToDyadicDecimate(size_t in_length,bool odd_sequence)
```

AST · строки 23–32

```
25 Объявляет — size_t out_length = in_length / 2;
27 Если (in_length % 2 == 1 && !odd_sequence)
28   Операция — ++out_length
31 Возвращает out_length
```

<a id="sym-2010870"></a>

## webrtc::DyadicDecimate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/dyadic_decimator.h, строка 46 · function

```
size_t webrtc::DyadicDecimate(const T * in,size_t in_length,bool odd_sequence,T * out,size_t out_length)
```

AST · строки 46–64

```
51 Объявляет — size_t half_length = GetOutLengthToDyadicDecimate(in_length, odd_sequence);
53 Если (!in || !out || in_length <= 0 || out_length < half_length)
54   Возвращает 0
57 Объявляет — size_t output_samples = 0;
58 Объявляет — size_t index_adjustment = odd_sequence ? 1 : 0;
59 Цикл — for (output_samples = 0; output_samples < half_length; ++output_samples)
60   Записывает в out[output_samples] значение in[output_samples * 2 + index_adjustment]
63 Возвращает output_samples
```

<a id="sym-2010871"></a>

## webrtc::bit_cast

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/file_utils.h, строка 23 · function

```
Dest webrtc::bit_cast(const Source & source)
```

AST · строки 23–31

```
25 Операция — static_assert(sizeof(Dest) == sizeof(Source), "Dest and Source have different sizes");
28 Объявляет — Dest dest;
29 Вызывает memcpy(&dest, &source, sizeof(dest))
30 Возвращает dest
```

<a id="sym-2010872"></a>

## webrtc::ConvertByteArrayToFloat

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/file_utils.h, строка 36 · prototype

```
int webrtc::ConvertByteArrayToFloat(const uint8_t bytes[4],float * out)
```

Комментарий исходника

```
Converts the byte array with binary float representation to float.
Bytes must be in little-endian order.
Returns 0 if correct, -1 on error.
```

<a id="sym-2010873"></a>

## webrtc::ConvertByteArrayToDouble

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/file_utils.h, строка 41 · prototype

```
int webrtc::ConvertByteArrayToDouble(const uint8_t bytes[8],double * out)
```

Комментарий исходника

```
Converts the byte array with binary double representation to double.
Bytes must be in little-endian order.
Returns 0 if correct, -1 on error.
```

<a id="sym-2010874"></a>

## webrtc::ConvertFloatToByteArray

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/file_utils.h, строка 46 · prototype

```
int webrtc::ConvertFloatToByteArray(float value,uint8_t out_bytes[4])
```

Комментарий исходника

```
Converts a float to a byte array with binary float representation.
Bytes will be in little-endian order.
Returns 0 if correct, -1 on error.
```

<a id="sym-2010875"></a>

## webrtc::ConvertDoubleToByteArray

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/file_utils.h, строка 51 · prototype

```
int webrtc::ConvertDoubleToByteArray(double value,uint8_t out_bytes[8])
```

Комментарий исходника

```
Converts a double to a byte array with binary double representation.
Bytes will be in little-endian order.
Returns 0 if correct, -1 on error.
```

<a id="sym-2010876"></a>

## webrtc::ReadInt16BufferFromFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/file_utils.h, строка 56 · prototype

```
size_t webrtc::ReadInt16BufferFromFile(FileWrapper * file,size_t length,int16_t * buffer)
```

Комментарий исходника

```
Reads `length` 16-bit integers from `file` to `buffer`.
`file` must be previously opened.
Returns the number of 16-bit integers read or -1 on error.
```

<a id="sym-2010877"></a>

## webrtc::ReadInt16FromFileToFloatBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/file_utils.h, строка 64 · prototype

```
size_t webrtc::ReadInt16FromFileToFloatBuffer(FileWrapper * file,size_t length,float * buffer)
```

Комментарий исходника

```
Reads `length` 16-bit integers from `file` and stores those values
(converting them) in `buffer`.
`file` must be previously opened.
Returns the number of 16-bit integers read or -1 on error.
```

<a id="sym-2010878"></a>

## webrtc::ReadInt16FromFileToDoubleBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/file_utils.h, строка 72 · prototype

```
size_t webrtc::ReadInt16FromFileToDoubleBuffer(FileWrapper * file,size_t length,double * buffer)
```

Комментарий исходника

```
Reads `length` 16-bit integers from `file` and stores those values
(converting them) in `buffer`.
`file` must be previously opened.
Returns the number of 16-bit integers read or -1 on error.
```

<a id="sym-2010879"></a>

## webrtc::ReadFloatBufferFromFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/file_utils.h, строка 80 · prototype

```
size_t webrtc::ReadFloatBufferFromFile(FileWrapper * file,size_t length,float * buffer)
```

Комментарий исходника

```
Reads `length` floats in binary representation (4 bytes) from `file` to
`buffer`.
`file` must be previously opened.
Returns the number of floats read or -1 on error.
```

<a id="sym-2010880"></a>

## webrtc::ReadDoubleBufferFromFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/file_utils.h, строка 86 · prototype

```
size_t webrtc::ReadDoubleBufferFromFile(FileWrapper * file,size_t length,double * buffer)
```

Комментарий исходника

```
Reads `length` doubles in binary representation (8 bytes) from `file` to
`buffer`.
`file` must be previously opened.
Returns the number of doubles read or -1 on error.
```

<a id="sym-2010881"></a>

## webrtc::WriteInt16BufferToFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/file_utils.h, строка 95 · prototype

```
size_t webrtc::WriteInt16BufferToFile(FileWrapper * file,size_t length,const int16_t * buffer)
```

Комментарий исходника

```
Writes `length` 16-bit integers from `buffer` in binary representation (2
bytes) to `file`. It flushes `file`, so after this call there are no
writings pending.
`file` must be previously opened.
Returns the number of doubles written or -1 on error.
```

<a id="sym-2010882"></a>

## webrtc::WriteFloatBufferToFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/file_utils.h, строка 103 · prototype

```
size_t webrtc::WriteFloatBufferToFile(FileWrapper * file,size_t length,const float * buffer)
```

Комментарий исходника

```
Writes `length` floats from `buffer` in binary representation (4 bytes) to
`file`. It flushes `file`, so after this call there are no writtings pending.
`file` must be previously opened.
Returns the number of doubles written or -1 on error.
```

<a id="sym-2010883"></a>

## webrtc::WriteDoubleBufferToFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/file_utils.h, строка 111 · prototype

```
size_t webrtc::WriteDoubleBufferToFile(FileWrapper * file,size_t length,const double * buffer)
```

Комментарий исходника

```
Writes `length` doubles from `buffer` in binary representation (8 bytes) to
`file`. It flushes `file`, so after this call there are no writings pending.
`file` must be previously opened.
Returns the number of doubles written or -1 on error.
```

<a id="sym-2010884"></a>

## webrtc::MovingMoments::MovingMoments

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/moving_moments.h, строка 31 · prototype

```
webrtc::MovingMoments::MovingMoments(size_t length)
```

Комментарий исходника

```
Creates a Moving Moments object, that uses the last `length` values
(including the new value introduced in every new calculation).
```

<a id="sym-2010885"></a>

## webrtc::MovingMoments::~MovingMoments

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/moving_moments.h, строка 32 · prototype

```
webrtc::MovingMoments::~MovingMoments()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010886"></a>

## webrtc::MovingMoments::CalculateMoments

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/moving_moments.h, строка 36 · prototype

```
void webrtc::MovingMoments::CalculateMoments(const float * in,size_t in_length,float * first,float * second)
```

Комментарий исходника

```
Calculates the new values using `in`. Results will be in the out buffers.
`first` and `second` must be allocated with at least `in_length`.
```

<a id="sym-2010887"></a>

## webrtc::TransientDetector::TransientDetector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/transient_detector.h, строка 36 · prototype

```
webrtc::TransientDetector::TransientDetector(int sample_rate_hz)
```

Комментарий исходника

```
Creates a wavelet based transient detector.
```

<a id="sym-2010888"></a>

## webrtc::TransientDetector::~TransientDetector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/transient_detector.h, строка 38 · prototype

```
webrtc::TransientDetector::~TransientDetector()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010889"></a>

## webrtc::TransientDetector::Detect

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/transient_detector.h, строка 45 · prototype

```
float webrtc::TransientDetector::Detect(const float * data,size_t data_length,const float * reference_data,size_t reference_length)
```

Комментарий исходника

```
Calculates the log-likelihood of the existence of a transient in `data`.
`data_length` has to be equal to `samples_per_chunk_`.
Returns a value between 0 and 1, as a non linear representation of this
likelihood.
Returns a negative value on error.
```

<a id="sym-2010890"></a>

## webrtc::TransientDetector::using_reference

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/transient_detector.h, строка 50 · function

```
bool webrtc::TransientDetector::using_reference()
```

AST · строки 50–50

```
50 Возвращает using_reference_
```

<a id="sym-2010891"></a>

## webrtc::TransientDetector::ReferenceDetectionValue

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/transient_detector.h, строка 53 · prototype

```
float webrtc::TransientDetector::ReferenceDetectionValue(const float * data,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010892"></a>

## webrtc::TransientSuppressor::~TransientSuppressor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/transient_suppressor.h, строка 37 · function

```
webrtc::TransientSuppressor::~TransientSuppressor()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-2010893"></a>

## webrtc::TransientSuppressor::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/transient_suppressor.h, строка 39 · prototype

```
void webrtc::TransientSuppressor::Initialize(int sample_rate_hz,int detector_rate_hz,int num_channels)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010894"></a>

## webrtc::TransientSuppressor::Suppress

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/transient_suppressor.h, строка 62 · prototype

```
float webrtc::TransientSuppressor::Suppress(float * data,size_t data_length,int num_channels,const float * detection_data,size_t detection_length,const float * reference_data,size_t reference_length,float voice_probability,bool key_pressed)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2010895"></a>

## webrtc::TransientSuppressorImpl::TransientSuppressorImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/transient_suppressor_impl.h, строка 31 · prototype

```
webrtc::TransientSuppressorImpl::TransientSuppressorImpl(VadMode vad_mode,int sample_rate_hz,int detector_rate_hz,int num_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010896"></a>

## webrtc::TransientSuppressorImpl::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/transient_suppressor_impl.h, строка 37 · prototype

```
void webrtc::TransientSuppressorImpl::Initialize(int sample_rate_hz,int detector_rate_hz,int num_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010897"></a>

## webrtc::TransientSuppressorImpl::Suppress

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/transient_suppressor_impl.h, строка 41 · prototype

```
float webrtc::TransientSuppressorImpl::Suppress(float * data,size_t data_length,int num_channels,const float * detection_data,size_t detection_length,const float * reference_data,size_t reference_length,float voice_probability,bool key_pressed)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010898"></a>

## webrtc::TransientSuppressorImpl::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/transient_suppressor_impl.h, строка 52 · prototype

```
webrtc::TransientSuppressorImpl::FRIEND_TEST_ALL_PREFIXES(TransientSuppressorVadModeParametrization,TypingDetectionLogicWorksAsExpectedForMono)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2010899"></a>

## webrtc::TransientSuppressorImpl::Suppress

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/transient_suppressor_impl.h, строка 54 · prototype

```
void webrtc::TransientSuppressorImpl::Suppress(float * in_ptr,float * spectral_mean,float * out_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010900"></a>

## webrtc::TransientSuppressorImpl::UpdateKeypress

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/transient_suppressor_impl.h, строка 56 · prototype

```
void webrtc::TransientSuppressorImpl::UpdateKeypress(bool key_pressed)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010901"></a>

## webrtc::TransientSuppressorImpl::UpdateRestoration

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/transient_suppressor_impl.h, строка 57 · prototype

```
void webrtc::TransientSuppressorImpl::UpdateRestoration(float voice_probability)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010902"></a>

## webrtc::TransientSuppressorImpl::UpdateBuffers

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/transient_suppressor_impl.h, строка 59 · prototype

```
void webrtc::TransientSuppressorImpl::UpdateBuffers(float * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010903"></a>

## webrtc::TransientSuppressorImpl::HardRestoration

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/transient_suppressor_impl.h, строка 61 · prototype

```
void webrtc::TransientSuppressorImpl::HardRestoration(float * spectral_mean)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010904"></a>

## webrtc::TransientSuppressorImpl::SoftRestoration

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/transient_suppressor_impl.h, строка 62 · prototype

```
void webrtc::TransientSuppressorImpl::SoftRestoration(float * spectral_mean)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010905"></a>

## webrtc::VoiceProbabilityDelayUnit::VoiceProbabilityDelayUnit

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/voice_probability_delay_unit.h, строка 28 · prototype

```
webrtc::VoiceProbabilityDelayUnit::VoiceProbabilityDelayUnit(int delay_num_samples,int sample_rate_hz)
```

Комментарий исходника

```
Ctor. `delay_num_samples` is the delay in number of samples and it must be
non-negative and less than 20 ms.
```

<a id="sym-2010906"></a>

## webrtc::VoiceProbabilityDelayUnit::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/voice_probability_delay_unit.h, строка 31 · prototype

```
void webrtc::VoiceProbabilityDelayUnit::Initialize(int delay_num_samples,int sample_rate_hz)
```

Комментарий исходника

```
Handles delay and sample rate changes and resets the delay unit.
```

<a id="sym-2010907"></a>

## webrtc::VoiceProbabilityDelayUnit::Delay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/voice_probability_delay_unit.h, строка 34 · prototype

```
float webrtc::VoiceProbabilityDelayUnit::Delay(float voice_probability)
```

Комментарий исходника

```
Observes `voice_probability` and returns a delayed voice probability.
```

<a id="sym-2010908"></a>

## webrtc::WPDNode::WPDNode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/wpd_node.h, строка 25 · prototype

```
webrtc::WPDNode::WPDNode(size_t length,const float * coefficients,size_t coefficients_length)
```

Комментарий исходника

```
Creates a WPDNode. The data vector will contain zeros. The filter will have
the coefficients provided.
```

<a id="sym-2010909"></a>

## webrtc::WPDNode::~WPDNode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/wpd_node.h, строка 26 · prototype

```
webrtc::WPDNode::~WPDNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010910"></a>

## webrtc::WPDNode::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/wpd_node.h, строка 30 · prototype

```
int webrtc::WPDNode::Update(const float * parent_data,size_t parent_data_length)
```

Комментарий исходника

```
Updates the node data. `parent_data` / 2 must be equals to `length_`.
Returns 0 if correct, and -1 otherwise.
```

<a id="sym-2010911"></a>

## webrtc::WPDNode::data

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/wpd_node.h, строка 32 · function

```
const float * webrtc::WPDNode::data() const
```

Возвращает результат data_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает data_.get()
```

<a id="sym-2010912"></a>

## webrtc::WPDNode::set_data

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/wpd_node.h, строка 34 · prototype

```
int webrtc::WPDNode::set_data(const float * new_data,size_t length)
```

Комментарий исходника

```
Returns 0 if correct, and -1 otherwise.
```

<a id="sym-2010913"></a>

## webrtc::WPDNode::length

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/wpd_node.h, строка 35 · function

```
size_t webrtc::WPDNode::length() const
```

AST · строки 35–35

```
35 Возвращает length_
```

<a id="sym-2010914"></a>

## webrtc::WPDTree::WPDTree

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/wpd_tree.h, строка 44 · prototype

```
webrtc::WPDTree::WPDTree(size_t data_length,const float * high_pass_coefficients,const float * low_pass_coefficients,size_t coefficients_length,int levels)
```

Комментарий исходника

```
Creates a WPD tree using the data length and coefficients provided.
```

<a id="sym-2010915"></a>

## webrtc::WPDTree::~WPDTree

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/wpd_tree.h, строка 49 · prototype

```
webrtc::WPDTree::~WPDTree()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010916"></a>

## webrtc::WPDTree::NumberOfNodesAtLevel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/wpd_tree.h, строка 52 · function

```
int webrtc::WPDTree::NumberOfNodesAtLevel(int level)
```

AST · строки 52–52

```
52 Возвращает 1 << level
```

<a id="sym-2010917"></a>

## webrtc::WPDTree::NodeAt

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/wpd_tree.h, строка 66 · prototype

```
WPDNode * webrtc::WPDTree::NodeAt(int level,int index)
```

Комментарий исходника

```
Returns a pointer to the node at the given level and index(of that level).
Level goes from 0 to levels().
Index goes from 0 to the number of NumberOfNodesAtLevel(level) - 1.

You can use the following formulas to get any node within the tree:
Notation: (Level, Index of node in that level).
Root node: (0/0).
Left Child: (Current node level + 1, Current node index * 2).
Right Child: (Current node level + 1, Current node index * 2 + 1).
Parent: (Current node level - 1, Current node index / 2) (Integer division)

If level or index are out of bounds the function will return NULL.
```

<a id="sym-2010918"></a>

## webrtc::WPDTree::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/wpd_tree.h, строка 71 · prototype

```
int webrtc::WPDTree::Update(const float * data,size_t data_length)
```

Комментарий исходника

```
Updates all the nodes of the tree with the new data. `data_length` must be
teh same that was used for the creation of the tree.
Returns 0 if correct, and -1 otherwise.
```

<a id="sym-2010919"></a>

## webrtc::WPDTree::levels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/wpd_tree.h, строка 75 · function

```
int webrtc::WPDTree::levels() const
```

AST · строки 75–75

```
75 Возвращает levels_
```

<a id="sym-2010920"></a>

## webrtc::WPDTree::num_nodes

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/wpd_tree.h, строка 78 · function

```
int webrtc::WPDTree::num_nodes() const
```

AST · строки 78–78

```
78 Возвращает num_nodes_
```

<a id="sym-2010921"></a>

## webrtc::WPDTree::num_leaves

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/transient/wpd_tree.h, строка 81 · function

```
int webrtc::WPDTree::num_leaves() const
```

AST · строки 81–81

```
81 Возвращает 1 << levels_
```

<a id="sym-2010922"></a>

## webrtc::CascadedBiQuadFilter::BiQuadParam::BiQuadParam

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/cascaded_biquad_filter.h, строка 28 · prototype

```
webrtc::CascadedBiQuadFilter::BiQuadParam::BiQuadParam(std::complex<float> zero,std::complex<float> pole,float gain,bool mirror_zero_along_i_axis=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010923"></a>

## webrtc::CascadedBiQuadFilter::BiQuadParam::BiQuadParam

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/cascaded_biquad_filter.h, строка 32 · prototype

```
webrtc::CascadedBiQuadFilter::BiQuadParam::BiQuadParam(const BiQuadParam &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010924"></a>

## webrtc::CascadedBiQuadFilter::BiQuad::BiQuad

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/cascaded_biquad_filter.h, строка 45 · function

```
webrtc::CascadedBiQuadFilter::BiQuad::BiQuad(const BiQuadCoefficients & coefficients)
```

AST · строки 45–46

```
46 Инициализирует — : coefficients(coefficients), x(), y()
46 Пустое тело функции.
```

<a id="sym-2010925"></a>

## webrtc::CascadedBiQuadFilter::BiQuad::BiQuad

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/cascaded_biquad_filter.h, строка 47 · prototype

```
webrtc::CascadedBiQuadFilter::BiQuad::BiQuad(const CascadedBiQuadFilter::BiQuadParam & param)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010926"></a>

## webrtc::CascadedBiQuadFilter::BiQuad::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/cascaded_biquad_filter.h, строка 48 · prototype

```
void webrtc::CascadedBiQuadFilter::BiQuad::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010927"></a>

## webrtc::CascadedBiQuadFilter::CascadedBiQuadFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/cascaded_biquad_filter.h, строка 54 · prototype

```
webrtc::CascadedBiQuadFilter::CascadedBiQuadFilter(const CascadedBiQuadFilter::BiQuadCoefficients & coefficients,size_t num_biquads)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010928"></a>

## webrtc::CascadedBiQuadFilter::CascadedBiQuadFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/cascaded_biquad_filter.h, строка 57 · prototype

```
webrtc::CascadedBiQuadFilter::CascadedBiQuadFilter(const std::vector<CascadedBiQuadFilter::BiQuadParam> & biquad_params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010929"></a>

## webrtc::CascadedBiQuadFilter::~CascadedBiQuadFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/cascaded_biquad_filter.h, строка 59 · prototype

```
webrtc::CascadedBiQuadFilter::~CascadedBiQuadFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010930"></a>

## webrtc::CascadedBiQuadFilter::CascadedBiQuadFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/cascaded_biquad_filter.h, строка 60 · prototype

```
webrtc::CascadedBiQuadFilter::CascadedBiQuadFilter(const CascadedBiQuadFilter &)
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010931"></a>

## webrtc::CascadedBiQuadFilter::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/cascaded_biquad_filter.h, строка 61 · prototype

```
CascadedBiQuadFilter & webrtc::CascadedBiQuadFilter::operator =(const CascadedBiQuadFilter &)
```

Явное объявление · строки 61–61

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010932"></a>

## webrtc::CascadedBiQuadFilter::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/cascaded_biquad_filter.h, строка 64 · prototype

```
void webrtc::CascadedBiQuadFilter::Process(rtc::ArrayView<const float> x,rtc::ArrayView<float> y)
```

Комментарий исходника

```
Applies the biquads on the values in x in order to form the output in y.
```

<a id="sym-2010933"></a>

## webrtc::CascadedBiQuadFilter::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/cascaded_biquad_filter.h, строка 66 · prototype

```
void webrtc::CascadedBiQuadFilter::Process(rtc::ArrayView<float> y)
```

Комментарий исходника

```
Applies the biquads on the values in y in an in-place manner.
```

<a id="sym-2010934"></a>

## webrtc::CascadedBiQuadFilter::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/cascaded_biquad_filter.h, строка 68 · prototype

```
void webrtc::CascadedBiQuadFilter::Reset()
```

Комментарий исходника

```
Resets the filter to its initial state.
```

<a id="sym-2010935"></a>

## webrtc::CascadedBiQuadFilter::ApplyBiQuad

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/cascaded_biquad_filter.h, строка 71 · prototype

```
void webrtc::CascadedBiQuadFilter::ApplyBiQuad(rtc::ArrayView<const float> x,rtc::ArrayView<float> y,CascadedBiQuadFilter::BiQuad * biquad)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010936"></a>

## webrtc::WebRtc_FreeBinaryDelayEstimatorFarend

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator.h, строка 73 · prototype

```
void webrtc::WebRtc_FreeBinaryDelayEstimatorFarend(BinaryDelayEstimatorFarend * self)
```

Комментарий исходника

```
Releases the memory allocated by
WebRtc_CreateBinaryDelayEstimatorFarend(...).
Input:
- self              : Pointer to the binary delay estimation far-end
instance which is the return value of
WebRtc_CreateBinaryDelayEstimatorFarend().
```

<a id="sym-2010937"></a>

## webrtc::WebRtc_CreateBinaryDelayEstimatorFarend

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator.h, строка 88 · prototype

```
BinaryDelayEstimatorFarend * webrtc::WebRtc_CreateBinaryDelayEstimatorFarend(int history_size)
```

Комментарий исходника

```
Allocates the memory needed by the far-end part of the binary delay
estimation. The memory needs to be initialized separately through
WebRtc_InitBinaryDelayEstimatorFarend(...).

Inputs:
- history_size    : Size of the far-end binary spectrum history.

Return value:
- BinaryDelayEstimatorFarend*
: Created `handle`. If the memory can't be allocated
or if any of the input parameters are invalid NULL
is returned.
```

<a id="sym-2010938"></a>

## webrtc::WebRtc_AllocateFarendBufferMemory

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator.h, строка 101 · prototype

```
int webrtc::WebRtc_AllocateFarendBufferMemory(BinaryDelayEstimatorFarend * self,int history_size)
```

Комментарий исходника

```
Re-allocates the buffers.

Inputs:
- self            : Pointer to the binary estimation far-end instance
which is the return value of
WebRtc_CreateBinaryDelayEstimatorFarend().
- history_size    : Size of the far-end binary spectrum history.

Return value:
- history_size    : The history size allocated.
```

<a id="sym-2010939"></a>

## webrtc::WebRtc_InitBinaryDelayEstimatorFarend

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator.h, строка 113 · prototype

```
void webrtc::WebRtc_InitBinaryDelayEstimatorFarend(BinaryDelayEstimatorFarend * self)
```

Комментарий исходника

```
Initializes the delay estimation far-end instance created with
WebRtc_CreateBinaryDelayEstimatorFarend(...).

Input:
- self              : Pointer to the delay estimation far-end instance.

Output:
- self              : Initialized far-end instance.
```

<a id="sym-2010940"></a>

## webrtc::WebRtc_SoftResetBinaryDelayEstimatorFarend

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator.h, строка 121 · prototype

```
void webrtc::WebRtc_SoftResetBinaryDelayEstimatorFarend(BinaryDelayEstimatorFarend * self,int delay_shift)
```

Комментарий исходника

```
Soft resets the delay estimation far-end instance created with
WebRtc_CreateBinaryDelayEstimatorFarend(...).

Input:
- delay_shift   : The amount of blocks to shift history buffers.
```

<a id="sym-2010941"></a>

## webrtc::WebRtc_AddBinaryFarSpectrum

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator.h, строка 137 · prototype

```
void webrtc::WebRtc_AddBinaryFarSpectrum(BinaryDelayEstimatorFarend * self,uint32_t binary_far_spectrum)
```

Комментарий исходника

```
Adds the binary far-end spectrum to the internal far-end history buffer. This
spectrum is used as reference when calculating the delay using
WebRtc_ProcessBinarySpectrum().

Inputs:
- self                  : Pointer to the delay estimation far-end
instance.
- binary_far_spectrum   : Far-end binary spectrum.

Output:
- self                  : Updated far-end instance.
```

<a id="sym-2010942"></a>

## webrtc::WebRtc_FreeBinaryDelayEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator.h, строка 151 · prototype

```
void webrtc::WebRtc_FreeBinaryDelayEstimator(BinaryDelayEstimator * self)
```

Комментарий исходника

```
Releases the memory allocated by WebRtc_CreateBinaryDelayEstimator(...).

Note that BinaryDelayEstimator utilizes BinaryDelayEstimatorFarend, but does
not take ownership of it, hence the BinaryDelayEstimator has to be torn down
before the far-end.

Input:
- self              : Pointer to the binary delay estimation instance
which is the return value of
WebRtc_CreateBinaryDelayEstimator().
```

<a id="sym-2010943"></a>

## webrtc::WebRtc_CreateBinaryDelayEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator.h, строка 158 · prototype

```
BinaryDelayEstimator * webrtc::WebRtc_CreateBinaryDelayEstimator(BinaryDelayEstimatorFarend * farend,int max_lookahead)
```

Комментарий исходника

```
Allocates the memory needed by the binary delay estimation. The memory needs
to be initialized separately through WebRtc_InitBinaryDelayEstimator(...).

See WebRtc_CreateDelayEstimator(..) in delay_estimator_wrapper.c for detailed
description.
```

<a id="sym-2010944"></a>

## webrtc::WebRtc_AllocateHistoryBufferMemory

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator.h, строка 173 · prototype

```
int webrtc::WebRtc_AllocateHistoryBufferMemory(BinaryDelayEstimator * self,int history_size)
```

Комментарий исходника

```
Re-allocates `history_size` dependent buffers. The far-end buffers will be
updated at the same time if needed.

Input:
- self            : Pointer to the binary estimation instance which is
the return value of
WebRtc_CreateBinaryDelayEstimator().
- history_size    : Size of the history buffers.

Return value:
- history_size    : The history size allocated.
```

<a id="sym-2010945"></a>

## webrtc::WebRtc_InitBinaryDelayEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator.h, строка 185 · prototype

```
void webrtc::WebRtc_InitBinaryDelayEstimator(BinaryDelayEstimator * self)
```

Комментарий исходника

```
Initializes the delay estimation instance created with
WebRtc_CreateBinaryDelayEstimator(...).

Input:
- self              : Pointer to the delay estimation instance.

Output:
- self              : Initialized instance.
```

<a id="sym-2010946"></a>

## webrtc::WebRtc_SoftResetBinaryDelayEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator.h, строка 196 · prototype

```
int webrtc::WebRtc_SoftResetBinaryDelayEstimator(BinaryDelayEstimator * self,int delay_shift)
```

Комментарий исходника

```
Soft resets the delay estimation instance created with
WebRtc_CreateBinaryDelayEstimator(...).

Input:
- delay_shift   : The amount of blocks to shift history buffers.

Return value:
- actual_shifts : The actual number of shifts performed.
```

<a id="sym-2010947"></a>

## webrtc::WebRtc_ProcessBinarySpectrum

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator.h, строка 216 · prototype

```
int webrtc::WebRtc_ProcessBinarySpectrum(BinaryDelayEstimator * self,uint32_t binary_near_spectrum)
```

Комментарий исходника

```
Estimates and returns the delay between the binary far-end and binary near-
end spectra. It is assumed the binary far-end spectrum has been added using
WebRtc_AddBinaryFarSpectrum() prior to this call. The value will be offset by
the lookahead (i.e. the lookahead should be subtracted from the returned
value).

Inputs:
- self                  : Pointer to the delay estimation instance.
- binary_near_spectrum  : Near-end binary spectrum of the current block.

Output:
- self                  : Updated instance.

Return value:
- delay                 :  >= 0 - Calculated delay value.
-2    - Insufficient data for estimation.
```

<a id="sym-2010948"></a>

## webrtc::WebRtc_binary_last_delay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator.h, строка 229 · prototype

```
int webrtc::WebRtc_binary_last_delay(BinaryDelayEstimator * self)
```

Комментарий исходника

```
Returns the last calculated delay updated by the function
WebRtc_ProcessBinarySpectrum(...).

Input:
- self                  : Pointer to the delay estimation instance.

Return value:
- delay                 :  >= 0 - Last calculated delay value
-2    - Insufficient data for estimation.
```

<a id="sym-2010949"></a>

## webrtc::WebRtc_binary_last_delay_quality

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator.h, строка 238 · prototype

```
float webrtc::WebRtc_binary_last_delay_quality(BinaryDelayEstimator * self)
```

Комментарий исходника

```
Returns the estimation quality of the last calculated delay updated by the
function WebRtc_ProcessBinarySpectrum(...). The estimation quality is a value
in the interval [0, 1].  The higher the value, the better the quality.

Return value:
- delay_quality         :  >= 0 - Estimation quality of last calculated
delay value.
```

<a id="sym-2010950"></a>

## webrtc::WebRtc_MeanEstimatorFix

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator.h, строка 251 · prototype

```
void webrtc::WebRtc_MeanEstimatorFix(int32_t new_value,int factor,int32_t * mean_value)
```

Комментарий исходника

```
Updates the `mean_value` recursively with a step size of 2^-`factor`. This
function is used internally in the Binary Delay Estimator as well as the
Fixed point wrapper.

Inputs:
- new_value             : The new value the mean should be updated with.
- factor                : The step size, in number of right shifts.

Input/Output:
- mean_value            : Pointer to the mean value.
```

<a id="sym-2010951"></a>

## webrtc::WebRtc_FreeDelayEstimatorFarend

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator_wrapper.h, строка 22 · prototype

```
void webrtc::WebRtc_FreeDelayEstimatorFarend(void * handle)
```

Комментарий исходника

```
Releases the memory allocated by WebRtc_CreateDelayEstimatorFarend(...)
```

<a id="sym-2010952"></a>

## webrtc::WebRtc_CreateDelayEstimatorFarend

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator_wrapper.h, строка 41 · prototype

```
void * webrtc::WebRtc_CreateDelayEstimatorFarend(int spectrum_size,int history_size)
```

Комментарий исходника

```
Allocates the memory needed by the far-end part of the delay estimation. The
memory needs to be initialized separately through
WebRtc_InitDelayEstimatorFarend(...).

Inputs:
- spectrum_size     : Size of the spectrum used both in far-end and
near-end. Used to allocate memory for spectrum
specific buffers.
- history_size      : The far-end history buffer size. A change in buffer
size can be forced with WebRtc_set_history_size().
Note that the maximum delay which can be estimated is
determined together with WebRtc_set_lookahead().

Return value:
- void*             : Created `handle`. If the memory can't be allocated or
if any of the input parameters are invalid NULL is
returned.
```

<a id="sym-2010953"></a>

## webrtc::WebRtc_InitDelayEstimatorFarend

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator_wrapper.h, строка 45 · prototype

```
int webrtc::WebRtc_InitDelayEstimatorFarend(void * handle)
```

Комментарий исходника

```
Initializes the far-end part of the delay estimation instance returned by
WebRtc_CreateDelayEstimatorFarend(...)
```

<a id="sym-2010954"></a>

## webrtc::WebRtc_SoftResetDelayEstimatorFarend

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator_wrapper.h, строка 51 · prototype

```
void webrtc::WebRtc_SoftResetDelayEstimatorFarend(void * handle,int delay_shift)
```

Комментарий исходника

```
Soft resets the far-end part of the delay estimation instance returned by
WebRtc_CreateDelayEstimatorFarend(...).
Input:
- delay_shift   : The amount of blocks to shift history buffers.
```

<a id="sym-2010955"></a>

## webrtc::WebRtc_AddFarSpectrumFix

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator_wrapper.h, строка 66 · prototype

```
int webrtc::WebRtc_AddFarSpectrumFix(void * handle,const uint16_t * far_spectrum,int spectrum_size,int far_q)
```

Комментарий исходника

```
Adds the far-end spectrum to the far-end history buffer. This spectrum is
used as reference when calculating the delay using
WebRtc_ProcessSpectrum().

Inputs:
- far_spectrum    : Far-end spectrum.
- spectrum_size   : The size of the data arrays (same for both far- and
near-end).
- far_q           : The Q-domain of the far-end data.

Output:
- handle          : Updated far-end instance.
```

<a id="sym-2010956"></a>

## webrtc::WebRtc_AddFarSpectrumFloat

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator_wrapper.h, строка 72 · prototype

```
int webrtc::WebRtc_AddFarSpectrumFloat(void * handle,const float * far_spectrum,int spectrum_size)
```

Комментарий исходника

```
See WebRtc_AddFarSpectrumFix() for description.
```

<a id="sym-2010957"></a>

## webrtc::WebRtc_FreeDelayEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator_wrapper.h, строка 77 · prototype

```
void webrtc::WebRtc_FreeDelayEstimator(void * handle)
```

Комментарий исходника

```
Releases the memory allocated by WebRtc_CreateDelayEstimator(...)
```

<a id="sym-2010958"></a>

## webrtc::WebRtc_CreateDelayEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator_wrapper.h, строка 117 · prototype

```
void * webrtc::WebRtc_CreateDelayEstimator(void * farend_handle,int max_lookahead)
```

Комментарий исходника

```
Allocates the memory needed by the delay estimation. The memory needs to be
initialized separately through WebRtc_InitDelayEstimator(...).

Inputs:
- farend_handle : Pointer to the far-end part of the delay estimation
instance created prior to this call using
WebRtc_CreateDelayEstimatorFarend().

Note that WebRtc_CreateDelayEstimator does not take
ownership of `farend_handle`, which has to be torn
down properly after this instance.

- max_lookahead : Maximum amount of non-causal lookahead allowed. The
actual amount of lookahead used can be controlled by
WebRtc_set_lookahead(...). The default `lookahead` is
set to `max_lookahead` at create time. Use
WebRtc_set_lookahead(...) before start if a different
value is desired.

Using lookahead can detect cases in which a near-end
signal occurs before the corresponding far-end signal.
It will delay the estimate for the current block by an
equal amount, and the returned values will be offset
by it.

A value of zero is the typical no-lookahead case.
This also represents the minimum delay which can be
estimated.

Note that the effective range of delay estimates is
[-`lookahead`,... ,`history_size`-`lookahead`)
where `history_size` is set through
WebRtc_set_history_size().

Return value:
- void*         : Created `handle`. If the memory can't be allocated or
if any of the input parameters are invalid NULL is
returned.
```

<a id="sym-2010959"></a>

## webrtc::WebRtc_InitDelayEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator_wrapper.h, строка 121 · prototype

```
int webrtc::WebRtc_InitDelayEstimator(void * handle)
```

Комментарий исходника

```
Initializes the delay estimation instance returned by
WebRtc_CreateDelayEstimator(...)
```

<a id="sym-2010960"></a>

## webrtc::WebRtc_SoftResetDelayEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator_wrapper.h, строка 130 · prototype

```
int webrtc::WebRtc_SoftResetDelayEstimator(void * handle,int delay_shift)
```

Комментарий исходника

```
Soft resets the delay estimation instance returned by
WebRtc_CreateDelayEstimator(...)
Input:
- delay_shift   : The amount of blocks to shift history buffers.

Return value:
- actual_shifts : The actual number of shifts performed.
```

<a id="sym-2010961"></a>

## webrtc::WebRtc_set_history_size

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator_wrapper.h, строка 144 · prototype

```
int webrtc::WebRtc_set_history_size(void * handle,int history_size)
```

Комментарий исходника

```
Sets the effective `history_size` used. Valid values from 2. We simply need
at least two delays to compare to perform an estimate. If `history_size` is
changed, buffers are reallocated filling in with zeros if necessary.
Note that changing the `history_size` affects both buffers in far-end and
near-end. Hence it is important to change all DelayEstimators that use the
same reference far-end, to the same `history_size` value.
Inputs:
- handle            : Pointer to the delay estimation instance.
- history_size      : Effective history size to be used.
Return value:
- new_history_size  : The new history size used. If the memory was not able
to be allocated 0 is returned.
```

<a id="sym-2010962"></a>

## webrtc::WebRtc_history_size

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator_wrapper.h, строка 149 · prototype

```
int webrtc::WebRtc_history_size(const void * handle)
```

Комментарий исходника

```
Returns the history_size currently used.
Input:
- handle        : Pointer to the delay estimation instance.
```

<a id="sym-2010963"></a>

## webrtc::WebRtc_set_lookahead

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator_wrapper.h, строка 163 · prototype

```
int webrtc::WebRtc_set_lookahead(void * handle,int lookahead)
```

Комментарий исходника

```
Sets the amount of `lookahead` to use. Valid values are [0, max_lookahead]
where `max_lookahead` was set at create time through
WebRtc_CreateDelayEstimator(...).

Input:
- handle        : Pointer to the delay estimation instance.
- lookahead     : The amount of lookahead to be used.

Return value:
- new_lookahead : The actual amount of lookahead set, unless `handle` is
a NULL pointer or `lookahead` is invalid, for which an
error is returned.
```

<a id="sym-2010964"></a>

## webrtc::WebRtc_lookahead

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator_wrapper.h, строка 168 · prototype

```
int webrtc::WebRtc_lookahead(void * handle)
```

Комментарий исходника

```
Returns the amount of lookahead we currently use.
Input:
- handle        : Pointer to the delay estimation instance.
```

<a id="sym-2010965"></a>

## webrtc::WebRtc_set_allowed_offset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator_wrapper.h, строка 181 · prototype

```
int webrtc::WebRtc_set_allowed_offset(void * handle,int allowed_offset)
```

Комментарий исходника

```
Sets the `allowed_offset` used in the robust validation scheme.  If the
delay estimator is used in an echo control component, this parameter is
related to the filter length.  In principle `allowed_offset` should be set to
the echo control filter length minus the expected echo duration, i.e., the
delay offset the echo control can handle without quality regression.  The
default value, used if not set manually, is zero.  Note that `allowed_offset`
has to be non-negative.
Inputs:
- handle            : Pointer to the delay estimation instance.
- allowed_offset    : The amount of delay offset, measured in partitions,
the echo control filter can handle.
```

<a id="sym-2010966"></a>

## webrtc::WebRtc_get_allowed_offset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator_wrapper.h, строка 184 · prototype

```
int webrtc::WebRtc_get_allowed_offset(const void * handle)
```

Комментарий исходника

```
Returns the `allowed_offset` in number of partitions.
```

<a id="sym-2010967"></a>

## webrtc::WebRtc_enable_robust_validation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator_wrapper.h, строка 192 · prototype

```
int webrtc::WebRtc_enable_robust_validation(void * handle,int enable)
```

Комментарий исходника

```
Enables/Disables a robust validation functionality in the delay estimation.
This is by default set to disabled at create time.  The state is preserved
over a reset.
Inputs:
- handle        : Pointer to the delay estimation instance.
- enable        : Enable (1) or disable (0) this feature.
```

<a id="sym-2010968"></a>

## webrtc::WebRtc_is_robust_validation_enabled

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator_wrapper.h, строка 195 · prototype

```
int webrtc::WebRtc_is_robust_validation_enabled(const void * handle)
```

Комментарий исходника

```
Returns 1 if robust validation is enabled and 0 if disabled.
```

<a id="sym-2010969"></a>

## webrtc::WebRtc_DelayEstimatorProcessFix

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator_wrapper.h, строка 215 · prototype

```
int webrtc::WebRtc_DelayEstimatorProcessFix(void * handle,const uint16_t * near_spectrum,int spectrum_size,int near_q)
```

Комментарий исходника

```
Estimates and returns the delay between the far-end and near-end blocks. The
value will be offset by the lookahead (i.e. the lookahead should be
subtracted from the returned value).
Inputs:
- handle        : Pointer to the delay estimation instance.
- near_spectrum : Pointer to the near-end spectrum data of the current
block.
- spectrum_size : The size of the data arrays (same for both far- and
near-end).
- near_q        : The Q-domain of the near-end data.

Output:
- handle        : Updated instance.

Return value:
- delay         :  >= 0 - Calculated delay value.
-1    - Error.
-2    - Insufficient data for estimation.
```

<a id="sym-2010970"></a>

## webrtc::WebRtc_DelayEstimatorProcessFloat

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator_wrapper.h, строка 221 · prototype

```
int webrtc::WebRtc_DelayEstimatorProcessFloat(void * handle,const float * near_spectrum,int spectrum_size)
```

Комментарий исходника

```
See WebRtc_DelayEstimatorProcessFix() for description.
```

<a id="sym-2010971"></a>

## webrtc::WebRtc_last_delay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator_wrapper.h, строка 235 · prototype

```
int webrtc::WebRtc_last_delay(void * handle)
```

Комментарий исходника

```
Returns the last calculated delay updated by the function
WebRtc_DelayEstimatorProcess(...).

Input:
- handle        : Pointer to the delay estimation instance.

Return value:
- delay         : >= 0  - Last calculated delay value.
-1    - Error.
-2    - Insufficient data for estimation.
```

<a id="sym-2010972"></a>

## webrtc::WebRtc_last_delay_quality

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/delay_estimator_wrapper.h, строка 244 · prototype

```
float webrtc::WebRtc_last_delay_quality(void * handle)
```

Комментарий исходника

```
Returns the estimation quality/probability of the last calculated delay
updated by the function WebRtc_DelayEstimatorProcess(...). The estimation
quality is a value in the interval [0, 1]. The higher the value, the better
the quality.

Return value:
- delay_quality : >= 0  - Estimation quality of last calculated delay.
```

<a id="sym-2010973"></a>

## webrtc::Pffft::FloatBuffer::FloatBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/pffft_wrapper.h, строка 33 · prototype

```
webrtc::Pffft::FloatBuffer::FloatBuffer(const FloatBuffer &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010974"></a>

## webrtc::Pffft::FloatBuffer::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/pffft_wrapper.h, строка 34 · prototype

```
FloatBuffer & webrtc::Pffft::FloatBuffer::operator =(const FloatBuffer &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010975"></a>

## webrtc::Pffft::FloatBuffer::~FloatBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/pffft_wrapper.h, строка 35 · prototype

```
webrtc::Pffft::FloatBuffer::~FloatBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010976"></a>

## webrtc::Pffft::FloatBuffer::GetConstView

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/pffft_wrapper.h, строка 37 · prototype

```
rtc::ArrayView<const float> webrtc::Pffft::FloatBuffer::GetConstView() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2010977"></a>

## webrtc::Pffft::FloatBuffer::GetView

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/pffft_wrapper.h, строка 38 · prototype

```
rtc::ArrayView<float> webrtc::Pffft::FloatBuffer::GetView()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010978"></a>

## webrtc::Pffft::FloatBuffer::FloatBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/pffft_wrapper.h, строка 42 · prototype

```
webrtc::Pffft::FloatBuffer::FloatBuffer(size_t fft_size,FftType fft_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010979"></a>

## webrtc::Pffft::FloatBuffer::const_data

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/pffft_wrapper.h, строка 43 · function

```
const float * webrtc::Pffft::FloatBuffer::const_data() const
```

AST · строки 43–43

```
43 Возвращает data_
```

<a id="sym-2010980"></a>

## webrtc::Pffft::FloatBuffer::data

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/pffft_wrapper.h, строка 44 · function

```
float * webrtc::Pffft::FloatBuffer::data()
```

AST · строки 44–44

```
44 Возвращает data_
```

<a id="sym-2010981"></a>

## webrtc::Pffft::FloatBuffer::size

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/pffft_wrapper.h, строка 45 · function

```
size_t webrtc::Pffft::FloatBuffer::size() const
```

AST · строки 45–45

```
45 Возвращает size_
```

<a id="sym-2010982"></a>

## webrtc::Pffft::Pffft

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/pffft_wrapper.h, строка 56 · prototype

```
webrtc::Pffft::Pffft(size_t fft_size,FftType fft_type)
```

Комментарий исходника

```
TODO(https://crbug.com/webrtc/9577): Consider adding a factory and making
the ctor private.
static std::unique_ptr<Pffft> Create(size_t fft_size,
FftType fft_type); Ctor. `fft_size` must be a supported size (see
Pffft::IsValidFftSize()). If not supported, the code will crash.
```

<a id="sym-2010983"></a>

## webrtc::Pffft::Pffft

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/pffft_wrapper.h, строка 57 · prototype

```
webrtc::Pffft::Pffft(const Pffft &)
```

Явное объявление · строки 57–57

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2010984"></a>

## webrtc::Pffft::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/pffft_wrapper.h, строка 58 · prototype

```
Pffft & webrtc::Pffft::operator =(const Pffft &)
```

Явное объявление · строки 58–58

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2010985"></a>

## webrtc::Pffft::~Pffft

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/pffft_wrapper.h, строка 59 · prototype

```
webrtc::Pffft::~Pffft()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010986"></a>

## webrtc::Pffft::IsValidFftSize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/pffft_wrapper.h, строка 62 · prototype

```
bool webrtc::Pffft::IsValidFftSize(size_t fft_size,FftType fft_type)
```

Комментарий исходника

```
Returns true if the FFT size is supported.
```

<a id="sym-2010987"></a>

## webrtc::Pffft::IsSimdEnabled

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/pffft_wrapper.h, строка 65 · prototype

```
bool webrtc::Pffft::IsSimdEnabled()
```

Комментарий исходника

```
Returns true if SIMD code optimizations are being used.
```

<a id="sym-2010988"></a>

## webrtc::Pffft::CreateBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/pffft_wrapper.h, строка 68 · prototype

```
std::unique_ptr<FloatBuffer> webrtc::Pffft::CreateBuffer() const
```

Комментарий исходника

```
Creates a buffer of the right size.
```

<a id="sym-2010989"></a>

## webrtc::Pffft::ForwardTransform

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/pffft_wrapper.h, строка 72 · prototype

```
void webrtc::Pffft::ForwardTransform(const FloatBuffer & in,FloatBuffer * out,bool ordered)
```

Комментарий исходника

```
TODO(https://crbug.com/webrtc/9577): Overload with rtc::ArrayView args.
Computes the forward fast Fourier transform.
```

<a id="sym-2010990"></a>

## webrtc::Pffft::BackwardTransform

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/pffft_wrapper.h, строка 74 · prototype

```
void webrtc::Pffft::BackwardTransform(const FloatBuffer & in,FloatBuffer * out,bool ordered)
```

Комментарий исходника

```
Computes the backward fast Fourier transform.
```

<a id="sym-2010991"></a>

## webrtc::Pffft::FrequencyDomainConvolve

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/utility/pffft_wrapper.h, строка 80 · prototype

```
void webrtc::Pffft::FrequencyDomainConvolve(const FloatBuffer & fft_x,const FloatBuffer & fft_y,FloatBuffer * out,float scaling=1.f)
```

Комментарий исходника

```
Multiplies the frequency components of `fft_x` and `fft_y` and accumulates
them into `out`. The arrays must have been obtained with
ForwardTransform(..., /*ordered=*/false) - i.e., `fft_x` and `fft_y` must
not be ordered.
```

<a id="sym-2010992"></a>

## webrtc::EvaluateGmm

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/gmm.h, строка 42 · prototype

```
double webrtc::EvaluateGmm(const double * x,const GmmParameters & gmm_parameters)
```

Комментарий исходника

```
Evaluate the given GMM, according to `gmm_parameters`, at the given point
`x`. If the dimensionality of the given GMM is larger that the maximum
acceptable dimension by the following function -1 is returned.
```

<a id="sym-2010993"></a>

## webrtc::PitchBasedVad::PitchBasedVad

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/pitch_based_vad.h, строка 27 · prototype

```
webrtc::PitchBasedVad::PitchBasedVad()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010994"></a>

## webrtc::PitchBasedVad::~PitchBasedVad

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/pitch_based_vad.h, строка 28 · prototype

```
webrtc::PitchBasedVad::~PitchBasedVad()
```

Реализация для этой записи пока не установлена.

<a id="sym-2010995"></a>

## webrtc::PitchBasedVad::VoicingProbability

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/pitch_based_vad.h, строка 38 · prototype

```
int webrtc::PitchBasedVad::VoicingProbability(const AudioFeatures & features,double * p_combined)
```

Комментарий исходника

```
Compute pitch-based voicing probability, given the features.
features: a structure containing features required for computing voicing
probabilities.

p_combined: an array which contains the combined activity probabilities
computed prior to the call of this function. The method,
then, computes the voicing probabilities and combine them
with the given values. The result are returned in `p`.
```

<a id="sym-2010996"></a>

## webrtc::PitchBasedVad::UpdatePrior

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/pitch_based_vad.h, строка 41 · prototype

```
int webrtc::PitchBasedVad::UpdatePrior(double p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2010997"></a>

## webrtc::GetSubframesPitchParameters

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/pitch_internal.h, строка 18 · prototype

```
void webrtc::GetSubframesPitchParameters(int sampling_rate_hz,double * gains,double * lags,int num_in_frames,int num_out_frames,double * log_old_gain,double * old_lag,double * log_pitch_gain,double * pitch_lag_hz)
```

Комментарий исходника

```
TODO(turajs): Write a description of this function. Also be consistent with
usage of `sampling_rate_hz` vs `kSamplingFreqHz`.
```

<a id="sym-2010998"></a>

## webrtc::PoleZeroFilter::~PoleZeroFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/pole_zero_filter.h, строка 21 · function

```
webrtc::PoleZeroFilter::~PoleZeroFilter()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-2010999"></a>

## webrtc::PoleZeroFilter::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/pole_zero_filter.h, строка 23 · prototype

```
PoleZeroFilter * webrtc::PoleZeroFilter::Create(const float * numerator_coefficients,size_t order_numerator,const float * denominator_coefficients,size_t order_denominator)
```

Реализация для этой записи пока не установлена.

<a id="sym-2011000"></a>

## webrtc::PoleZeroFilter::Filter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_processing/vad/pole_zero_filter.h, строка 28 · prototype

```
int webrtc::PoleZeroFilter::Filter(const int16_t * in,size_t num_input_samples,float * output)
```

Реализация для этой записи пока не установлена.

