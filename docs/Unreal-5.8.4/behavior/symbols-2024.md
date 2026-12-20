# Записи 2023001–2024000

[По модулям](README.md) · [Предыдущий том](symbols-2023.md) · [Следующий том](symbols-2025.md)

<a id="sym-2023001"></a>

## rtc::MovingMaxCounter::Reset

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_max_counter.h, строка 98 · function

```
void rtc::MovingMaxCounter::Reset()
```

Передаёт управление samples_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–100

```
99 Вызывает samples_.clear()
```

<a id="sym-2023002"></a>

## rtc::MovingMaxCounter::RollWindow

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_max_counter.h, строка 103 · function

```
void rtc::MovingMaxCounter::RollWindow(int64_t new_time_ms)
```

AST · строки 103–114

```
104 Ветка препроцессора — #if RTC_DCHECK_IS_ON
105   Вызывает RTC_DCHECK_GE(new_time_ms, last_call_time_ms_)
106   Записывает в last_call_time_ms_ значение new_time_ms
108 Объявляет — const int64_t window_begin_ms = new_time_ms - window_length_ms_;
109 Объявляет — auto it = samples_.begin();
110 Цикл с условием — while (it != samples_.end() && it->first < window_begin_ms)
111   Операция — ++it
113 Вызывает samples_.erase(samples_.begin(), it)
```

<a id="sym-2023003"></a>

## webrtc::MovingPercentileFilter::MovingPercentileFilter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_percentile_filter.h, строка 32 · prototype

```
webrtc::MovingPercentileFilter::MovingPercentileFilter(float percentile,size_t window_size)
```

[Разбор связанной реализации](symbols-2024.md#sym-2023011)

Комментарий исходника

```
Construct filter. `percentile` defines what percentile to track and
`window_size` is how many latest samples are stored for finding the
percentile. `percentile` must be between 0.0 and 1.0 (inclusive) and
`window_size` must be greater than 0.
```

<a id="sym-2023004"></a>

## webrtc::MovingPercentileFilter::MovingPercentileFilter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_percentile_filter.h, строка 34 · prototype

```
webrtc::MovingPercentileFilter::MovingPercentileFilter(const MovingPercentileFilter &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023005"></a>

## webrtc::MovingPercentileFilter::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_percentile_filter.h, строка 35 · prototype

```
MovingPercentileFilter & webrtc::MovingPercentileFilter::operator =(const MovingPercentileFilter &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023006"></a>

## webrtc::MovingPercentileFilter::Insert

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_percentile_filter.h, строка 38 · prototype

```
void webrtc::MovingPercentileFilter::Insert(const T & value)
```

[Разбор связанной реализации](symbols-2024.md#sym-2023012)

Комментарий исходника

```
Insert a new sample.
```

<a id="sym-2023007"></a>

## webrtc::MovingPercentileFilter::Reset

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_percentile_filter.h, строка 41 · prototype

```
void webrtc::MovingPercentileFilter::Reset()
```

[Разбор связанной реализации](symbols-2024.md#sym-2023014)

Комментарий исходника

```
Removes all samples;
```

<a id="sym-2023008"></a>

## webrtc::MovingPercentileFilter::GetFilteredValue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_percentile_filter.h, строка 44 · prototype

```
T webrtc::MovingPercentileFilter::GetFilteredValue() const
```

[Разбор связанной реализации](symbols-2024.md#sym-2023013)

Комментарий исходника

```
Get percentile over the latest window.
```

<a id="sym-2023009"></a>

## webrtc::MovingPercentileFilter::GetNumberOfSamplesStored

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_percentile_filter.h, строка 47 · prototype

```
size_t webrtc::MovingPercentileFilter::GetNumberOfSamplesStored() const
```

[Разбор связанной реализации](symbols-2024.md#sym-2023015)

Комментарий исходника

```
The number of samples that are currently stored.
```

<a id="sym-2023010"></a>

## webrtc::MovingMedianFilter::MovingMedianFilter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_percentile_filter.h, строка 60 · function

```
webrtc::MovingMedianFilter::MovingMedianFilter(size_t window_size)
```

AST · строки 60–61

```
61 Инициализирует — : MovingPercentileFilter<T>(0.5f, window_size)
61 Пустое тело функции.
```

<a id="sym-2023011"></a>

## webrtc::MovingPercentileFilter::MovingPercentileFilter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_percentile_filter.h, строка 65 · function

```
webrtc::MovingPercentileFilter::MovingPercentileFilter(float percentile,size_t window_size)
```

AST · строки 65–71

```
67 Инициализирует — : percentile_filter_(percentile), samples_stored_(0), window_size_(window_size)
70 Вызывает RTC_CHECK_GT(window_size, 0)
```

<a id="sym-2023012"></a>

## webrtc::MovingPercentileFilter::Insert

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_percentile_filter.h, строка 74 · function

```
void webrtc::MovingPercentileFilter::Insert(const T & value)
```

AST · строки 74–83

```
75 Вызывает percentile_filter_.Insert(value)
76 Вызывает samples_.emplace_back(value)
77 Операция — ++samples_stored_
78 Если (samples_stored_ > window_size_)
79   Вызывает percentile_filter_.Erase(samples_.front())
80   Вызывает samples_.pop_front()
81   Операция — --samples_stored_
```

<a id="sym-2023013"></a>

## webrtc::MovingPercentileFilter::GetFilteredValue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_percentile_filter.h, строка 86 · function

```
T webrtc::MovingPercentileFilter::GetFilteredValue() const
```

Возвращает результат percentile_filter_.GetPercentileValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–88

```
87 Возвращает percentile_filter_.GetPercentileValue()
```

<a id="sym-2023014"></a>

## webrtc::MovingPercentileFilter::Reset

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_percentile_filter.h, строка 91 · function

```
void webrtc::MovingPercentileFilter::Reset()
```

AST · строки 91–95

```
92 Вызывает percentile_filter_.Reset()
93 Вызывает samples_.clear()
94 Записывает в samples_stored_ значение 0
```

<a id="sym-2023015"></a>

## webrtc::MovingPercentileFilter::GetNumberOfSamplesStored

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_percentile_filter.h, строка 98 · function

```
size_t webrtc::MovingPercentileFilter::GetNumberOfSamplesStored() const
```

AST · строки 98–100

```
99 Возвращает samples_stored_
```

<a id="sym-2023016"></a>

## webrtc::PercentileFilter::PercentileFilter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/percentile_filter.h, строка 30 · prototype

```
webrtc::PercentileFilter::PercentileFilter(float percentile)
```

[Разбор связанной реализации](symbols-2024.md#sym-2023022)

Комментарий исходника

```
Construct filter. `percentile` should be between 0 and 1.
```

<a id="sym-2023017"></a>

## webrtc::PercentileFilter::Insert

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/percentile_filter.h, строка 34 · prototype

```
void webrtc::PercentileFilter::Insert(const T & value)
```

[Разбор связанной реализации](symbols-2024.md#sym-2023023)

Комментарий исходника

```
Insert one observation. The complexity of this operation is logarithmic in
the size of the container.
```

<a id="sym-2023018"></a>

## webrtc::PercentileFilter::Erase

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/percentile_filter.h, строка 39 · prototype

```
bool webrtc::PercentileFilter::Erase(const T & value)
```

[Разбор связанной реализации](symbols-2024.md#sym-2023024)

Комментарий исходника

```
Remove one observation or return false if `value` doesn't exist in the
container. The complexity of this operation is logarithmic in the size of
the container.
```

<a id="sym-2023019"></a>

## webrtc::PercentileFilter::GetPercentileValue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/percentile_filter.h, строка 42 · prototype

```
T webrtc::PercentileFilter::GetPercentileValue() const
```

[Разбор связанной реализации](symbols-2024.md#sym-2023026)

Комментарий исходника

```
Get the percentile value. The complexity of this operation is constant.
```

<a id="sym-2023020"></a>

## webrtc::PercentileFilter::Reset

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/percentile_filter.h, строка 45 · prototype

```
void webrtc::PercentileFilter::Reset()
```

[Разбор связанной реализации](symbols-2024.md#sym-2023027)

Комментарий исходника

```
Removes all the stored observations.
```

<a id="sym-2023021"></a>

## webrtc::PercentileFilter::UpdatePercentileIterator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/percentile_filter.h, строка 49 · prototype

```
void webrtc::PercentileFilter::UpdatePercentileIterator()
```

[Разбор связанной реализации](symbols-2024.md#sym-2023025)

Комментарий исходника

```
Update iterator and index to point at target percentile value.
```

<a id="sym-2023022"></a>

## webrtc::PercentileFilter::PercentileFilter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/percentile_filter.h, строка 59 · function

```
webrtc::PercentileFilter::PercentileFilter(float percentile)
```

AST · строки 59–65

```
60 Инициализирует — : percentile_(percentile), percentile_it_(set_.begin()), percentile_index_(0)
63 Вызывает RTC_CHECK_GE(percentile, 0.0f)
64 Вызывает RTC_CHECK_LE(percentile, 1.0f)
```

<a id="sym-2023023"></a>

## webrtc::PercentileFilter::Insert

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/percentile_filter.h, строка 68 · function

```
void webrtc::PercentileFilter::Insert(const T & value)
```

AST · строки 68–80

```
70 Вызывает set_.insert(value)
71 Если (set_.size() == 1u)
73   Записывает в percentile_it_ значение set_.begin()
74   Записывает в percentile_index_ значение 0
75 Иначе
75   Если (value < *percentile_it_)
77     Операция — ++percentile_index_
79 Вызывает UpdatePercentileIterator()
```

<a id="sym-2023024"></a>

## webrtc::PercentileFilter::Erase

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/percentile_filter.h, строка 83 · function

```
bool webrtc::PercentileFilter::Erase(const T & value)
```

AST · строки 83–100

```
84 Объявляет — typename std::multiset<T>::const_iterator it = set_.lower_bound(value);
86 Если (it == set_.end() || *it != value)
87   Возвращает false
88 Если (it == percentile_it_)
91   Записывает в percentile_it_ значение set_.erase(it)
92 Иначе
93   Вызывает set_.erase(it)
95   Если (value <= *percentile_it_)
96     Операция — --percentile_index_
98 Вызывает UpdatePercentileIterator()
99 Возвращает true
```

<a id="sym-2023025"></a>

## webrtc::PercentileFilter::UpdatePercentileIterator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/percentile_filter.h, строка 103 · function

```
void webrtc::PercentileFilter::UpdatePercentileIterator()
```

AST · строки 103–109

```
104 Если (set_.empty())
105   Завершает вызов без значения
106 Объявляет — const int64_t index = static_cast<int64_t>(percentile_ * (set_.size() - 1));
107 Вызывает std::advance(percentile_it_, index - percentile_index_)
108 Записывает в percentile_index_ значение index
```

<a id="sym-2023026"></a>

## webrtc::PercentileFilter::GetPercentileValue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/percentile_filter.h, строка 112 · function

```
T webrtc::PercentileFilter::GetPercentileValue() const
```

AST · строки 112–114

```
113 Возвращает set_.empty() ? 0 : *percentile_it_
```

<a id="sym-2023027"></a>

## webrtc::PercentileFilter::Reset

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/percentile_filter.h, строка 117 · function

```
void webrtc::PercentileFilter::Reset()
```

AST · строки 117–121

```
118 Вызывает set_.clear()
119 Записывает в percentile_it_ значение set_.begin()
120 Записывает в percentile_index_ значение 0
```

<a id="sym-2023028"></a>

## webrtc::webrtc_impl::RunningStatistics::AddSample

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/running_statistics.h, строка 51 · function

```
void webrtc::webrtc_impl::RunningStatistics::AddSample(T sample)
```

AST · строки 51–60

```
52 Записывает в max_ значение std::max(max_, sample)
53 Записывает в min_ значение std::min(min_, sample)
54 Операция — ++size_
56 Объявляет — const double delta = sample - mean_;
57 Обновляет mean_ операцией += с delta / size_
58 Объявляет — const double delta2 = sample - mean_;
59 Обновляет cumul_ операцией += с delta * delta2
```

<a id="sym-2023029"></a>

## webrtc::webrtc_impl::RunningStatistics::RemoveSample

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/running_statistics.h, строка 65 · function

```
void webrtc::webrtc_impl::RunningStatistics::RemoveSample(T sample)
```

AST · строки 65–78

```
66 Вызывает RTC_DCHECK_GT(Size(), 0)
68 Если (Size() == 0)
69   Завершает вызов без значения
73 Операция — --size_
74 Объявляет — const double delta = sample - mean_;
75 Обновляет mean_ операцией -= с delta / size_
76 Объявляет — const double delta2 = sample - mean_;
77 Обновляет cumul_ операцией -= с delta * delta2
```

<a id="sym-2023030"></a>

## webrtc::webrtc_impl::RunningStatistics::MergeStatistics

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/running_statistics.h, строка 81 · function

```
void webrtc::webrtc_impl::RunningStatistics::MergeStatistics(const RunningStatistics<T> & other)
```

AST · строки 81–100

```
82 Если (other.size_ == 0)
83   Завершает вызов без значения
85 Записывает в max_ значение std::max(max_, other.max_)
86 Записывает в min_ значение std::min(min_, other.min_)
87 Объявляет — const int64_t new_size = size_ + other.size_;
88 Объявляет — const double new_mean = (mean_ * size_ + other.mean_ * other.size_) / new_size;
93 Объявляет — auto delta = [new_mean](const RunningStatistics<T>& stats) { return stats.size_ * (new_mean * (new_mean - 2 * stats.mean_) + stats.mean_ * stats.mean_); };
97 Записывает в cumul_ значение cumul_ + delta(*this) + other.cumul_ + delta(other)
98 Записывает в mean_ значение new_mean
99 Записывает в size_ значение new_size
```

<a id="sym-2023031"></a>

## webrtc::webrtc_impl::RunningStatistics::MergeStatistics::__anon7b963a4d0102

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/running_statistics.h, строка 93 · function

```
webrtc::webrtc_impl::RunningStatistics::MergeStatistics::__anon7b963a4d0102(const RunningStatistics<T>& stats)
```

Лямбда AST · строки 93–96

```
93 Захват лямбды — [new_mean]
94 Возвращает stats.size_ * (new_mean * (new_mean - 2 * stats.mean_) + stats.mean_ * stats.mean_)
```

<a id="sym-2023032"></a>

## webrtc::webrtc_impl::RunningStatistics::Size

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/running_statistics.h, строка 106 · function

```
int64_t webrtc::webrtc_impl::RunningStatistics::Size() const
```

AST · строки 106–106

```
106 Возвращает size_
```

<a id="sym-2023033"></a>

## webrtc::webrtc_impl::RunningStatistics::GetMin

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/running_statistics.h, строка 110 · function

```
absl::optional<T> webrtc::webrtc_impl::RunningStatistics::GetMin() const
```

AST · строки 110–115

```
111 Если (size_ == 0)
112   Возвращает absl::nullopt
114 Возвращает min_
```

<a id="sym-2023034"></a>

## webrtc::webrtc_impl::RunningStatistics::GetMax

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/running_statistics.h, строка 119 · function

```
absl::optional<T> webrtc::webrtc_impl::RunningStatistics::GetMax() const
```

AST · строки 119–124

```
120 Если (size_ == 0)
121   Возвращает absl::nullopt
123 Возвращает max_
```

<a id="sym-2023035"></a>

## webrtc::webrtc_impl::RunningStatistics::GetMean

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/running_statistics.h, строка 127 · function

```
absl::optional<double> webrtc::webrtc_impl::RunningStatistics::GetMean() const
```

AST · строки 127–132

```
128 Если (size_ == 0)
129   Возвращает absl::nullopt
131 Возвращает mean_
```

<a id="sym-2023036"></a>

## webrtc::webrtc_impl::RunningStatistics::GetVariance

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/running_statistics.h, строка 135 · function

```
absl::optional<double> webrtc::webrtc_impl::RunningStatistics::GetVariance() const
```

AST · строки 135–140

```
136 Если (size_ == 0)
137   Возвращает absl::nullopt
139 Возвращает cumul_ / size_
```

<a id="sym-2023037"></a>

## webrtc::webrtc_impl::RunningStatistics::GetStandardDeviation

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/running_statistics.h, строка 143 · function

```
absl::optional<double> webrtc::webrtc_impl::RunningStatistics::GetStandardDeviation() const
```

AST · строки 143–148

```
144 Если (size_ == 0)
145   Возвращает absl::nullopt
147 Возвращает std::sqrt(*GetVariance())
```

<a id="sym-2023038"></a>

## rtc::safe_cmp_impl::MakeUnsigned

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/safe_compare.h, строка 72 · function

```
std::make_unsigned<T>::type rtc::safe_cmp_impl::MakeUnsigned(T a)
```

AST · строки 72–74

```
73 Возвращает static_cast<typename std::make_unsigned<T>::type>(a)
```

<a id="sym-2023039"></a>

## rtc::safe_cmp_impl::Cmp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/safe_compare.h, строка 82 · function

```
bool rtc::safe_cmp_impl::Cmp(T1 a,T2 b)
```

Возвращает результат Op::Op с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–84

```
83 Возвращает Op::Op(a, b)
```

<a id="sym-2023040"></a>

## rtc::safe_cmp_impl::Cmp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/safe_compare.h, строка 94 · function

```
bool rtc::safe_cmp_impl::Cmp(T1 a,T2 b)
```

AST · строки 94–96

```
95 Возвращает Op::Op(a, static_cast<typename LargerInt<T2, T1>::type>(b))
```

<a id="sym-2023041"></a>

## rtc::safe_cmp_impl::Cmp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/safe_compare.h, строка 106 · function

```
bool rtc::safe_cmp_impl::Cmp(T1 a,T2 b)
```

AST · строки 106–108

```
107 Возвращает Op::Op(static_cast<typename LargerInt<T1, T2>::type>(a), b)
```

<a id="sym-2023042"></a>

## rtc::safe_cmp_impl::Cmp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/safe_compare.h, строка 118 · function

```
bool rtc::safe_cmp_impl::Cmp(T1 a,T2 b)
```

AST · строки 118–120

```
119 Возвращает a < 0 ? Op::Op(-1, 0) : Op::Op(safe_cmp_impl::MakeUnsigned(a), b)
```

<a id="sym-2023043"></a>

## rtc::safe_cmp_impl::Cmp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/safe_compare.h, строка 130 · function

```
bool rtc::safe_cmp_impl::Cmp(T1 a,T2 b)
```

AST · строки 130–132

```
131 Возвращает b < 0 ? Op::Op(0, -1) : Op::Op(a, safe_cmp_impl::MakeUnsigned(b))
```

<a id="sym-2023044"></a>

## rtc::IsValueInRangeForNumericType

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/safe_conversions.h, строка 26 · function

```
bool rtc::IsValueInRangeForNumericType(Src value)
```

AST · строки 26–28

```
27 Возвращает internal::RangeCheck<Dst>(value) == internal::TYPE_VALID
```

<a id="sym-2023045"></a>

## rtc::checked_cast

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/safe_conversions.h, строка 35 · function

```
Dst rtc::checked_cast(Src value)
```

AST · строки 35–38

```
36 Вызывает RTC_CHECK(IsValueInRangeForNumericType<Dst>(value))
37 Возвращает static_cast<Dst>(value)
```

<a id="sym-2023046"></a>

## rtc::dchecked_cast

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/safe_conversions.h, строка 40 · function

```
Dst rtc::dchecked_cast(Src value)
```

AST · строки 40–43

```
41 Вызывает RTC_DCHECK(IsValueInRangeForNumericType<Dst>(value))
42 Возвращает static_cast<Dst>(value)
```

<a id="sym-2023047"></a>

## rtc::saturated_cast

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/safe_conversions.h, строка 49 · function

```
Dst rtc::saturated_cast(Src value)
```

AST · строки 49–70

```
51 Если (std::numeric_limits<Dst>::is_iec559)
52   Возвращает static_cast<Dst>(value)
54 Выбор ветви — switch (internal::RangeCheck<Dst>(value))
55   Ветка internal::TYPE_VALID
56     Возвращает static_cast<Dst>(value)
58   Ветка internal::TYPE_UNDERFLOW
59     Возвращает std::numeric_limits<Dst>::min()
61   Ветка internal::TYPE_OVERFLOW
62     Возвращает std::numeric_limits<Dst>::max()
65   Ветка internal::TYPE_INVALID
66     Вызывает RTC_CHECK_NOTREACHED()
69 Вызывает RTC_CHECK_NOTREACHED()
```

<a id="sym-2023048"></a>

## rtc::internal::RangeCheckImpl::Check

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/safe_conversions_impl.h, строка 104 · function

```
RangeCheckResult rtc::internal::RangeCheckImpl::Check(Src value)
```

AST · строки 104–104

```
104 Возвращает TYPE_VALID
```

<a id="sym-2023049"></a>

## rtc::internal::RangeCheckImpl::Check

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/safe_conversions_impl.h, строка 110 · function

```
RangeCheckResult rtc::internal::RangeCheckImpl::Check(Src value)
```

AST · строки 110–119

```
111 Операция — typedef std::numeric_limits<Dst> DstLimits;
112 Возвращает DstLimits::is_iec559 ? BASE_NUMERIC_RANGE_CHECK_RESULT( value <= static_cast<Src>(DstLimits::max()), value >= static_cast<Src>(DstLimits::max() * -1)) : BASE_NUMERIC_RANGE_CHECK_RESULT( value <= static_cast<Src>(DstLimits::max()), value >= static_cast<Src>(DstLimits::min()))
```

<a id="sym-2023050"></a>

## rtc::internal::RangeCheckImpl::Check

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/safe_conversions_impl.h, строка 125 · function

```
RangeCheckResult rtc::internal::RangeCheckImpl::Check(Src value)
```

AST · строки 125–129

```
126 Операция — typedef std::numeric_limits<Dst> DstLimits;
127 Возвращает BASE_NUMERIC_RANGE_CHECK_RESULT( value <= static_cast<Src>(DstLimits::max()), true)
```

<a id="sym-2023051"></a>

## rtc::internal::RangeCheckImpl::Check

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/safe_conversions_impl.h, строка 135 · function

```
RangeCheckResult rtc::internal::RangeCheckImpl::Check(Src value)
```

AST · строки 135–141

```
136 Операция — typedef std::numeric_limits<Dst> DstLimits;
137 Возвращает sizeof(Dst) > sizeof(Src) ? TYPE_VALID : BASE_NUMERIC_RANGE_CHECK_RESULT( value <= static_cast<Src>(DstLimits::max()), true)
```

<a id="sym-2023052"></a>

## rtc::internal::RangeCheckImpl::DstMaxExponent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/safe_conversions_impl.h, строка 150 · function

```
size_t rtc::internal::RangeCheckImpl::DstMaxExponent()
```

AST · строки 150–150

```
150 Возвращает sizeof(Dst) * 8
```

<a id="sym-2023053"></a>

## rtc::internal::RangeCheckImpl::SrcMaxExponent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/safe_conversions_impl.h, строка 151 · function

```
size_t rtc::internal::RangeCheckImpl::SrcMaxExponent()
```

AST · строки 151–154

```
152 Возвращает SrcLimits::is_iec559 ? SrcLimits::max_exponent : (sizeof(Src) * 8 - 1)
```

<a id="sym-2023054"></a>

## rtc::internal::RangeCheckImpl::Check

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/safe_conversions_impl.h, строка 155 · function

```
RangeCheckResult rtc::internal::RangeCheckImpl::Check(Src value)
```

AST · строки 155–162

```
156 Возвращает (DstMaxExponent() >= SrcMaxExponent()) ? BASE_NUMERIC_RANGE_CHECK_RESULT(true, value >= static_cast<Src>(0)) : BASE_NUMERIC_RANGE_CHECK_RESULT( value <= static_cast<Src>(DstLimits::max()), value >= static_cast<Src>(0))
```

<a id="sym-2023055"></a>

## rtc::internal::RangeCheck

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/safe_conversions_impl.h, строка 166 · function

```
RangeCheckResult rtc::internal::RangeCheck(Src value)
```

AST · строки 166–172

```
167 Операция — static_assert(std::numeric_limits<Src>::is_specialized, "argument must be numeric");
169 Операция — static_assert(std::numeric_limits<Dst>::is_specialized, "result must be numeric");
171 Возвращает RangeCheckImpl<Dst, Src>::Check(value)
```

<a id="sym-2023056"></a>

## rtc::safe_minmax_impl::MType::SafeNe

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/safe_minmax.h, строка 160 · prototype

```
static_assert (||SafeEq (Limits<T1>::lowest,Limits<T2>::lowest),"integer types with the same max should have the same min") rtc::safe_minmax_impl::MType::SafeNe(Limits<T1>::max,Limits<T2>::max)
```

Комментарий исходника

```
The type with the highest maximum value. In case of a tie, the types have
the same range (because in C++, integer types with the same maximum also
have the same minimum).
```

<a id="sym-2023057"></a>

## rtc::safe_minmax_impl::TypeOr::SafeLe

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/safe_minmax.h, строка 180 · prototype

```
static_assert (&& SafeGe (Limits<type>::max,Limits<B>::max),"The specified type isn't large enough") rtc::safe_minmax_impl::TypeOr::SafeLe(Limits<type>::lowest,Limits<B>::lowest)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023058"></a>

## rtc::SafeMin

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/safe_minmax.h, строка 200 · function

```
R2 rtc::SafeMin(T1 a,T2 b)
```

AST · строки 200–206

```
201 Операция — static_assert(IsIntlike<T1>::value || std::is_floating_point<T1>::value, "The first argument must be integral or floating-point");
203 Операция — static_assert(IsIntlike<T2>::value || std::is_floating_point<T2>::value, "The second argument must be integral or floating-point");
205 Возвращает SafeLt(a, b) ? static_cast<R2>(a) : static_cast<R2>(b)
```

<a id="sym-2023059"></a>

## rtc::SafeMax

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/safe_minmax.h, строка 217 · function

```
R2 rtc::SafeMax(T1 a,T2 b)
```

AST · строки 217–223

```
218 Операция — static_assert(IsIntlike<T1>::value || std::is_floating_point<T1>::value, "The first argument must be integral or floating-point");
220 Операция — static_assert(IsIntlike<T2>::value || std::is_floating_point<T2>::value, "The second argument must be integral or floating-point");
222 Возвращает SafeGt(a, b) ? static_cast<R2>(a) : static_cast<R2>(b)
```

<a id="sym-2023060"></a>

## rtc::SafeClamp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/safe_minmax.h, строка 320 · function

```
R2 rtc::SafeClamp(T x,L min,H max)
```

AST · строки 320–331

```
321 Операция — static_assert(IsIntlike<H>::value || std::is_floating_point<H>::value, "The first argument must be integral or floating-point");
323 Операция — static_assert(IsIntlike<T>::value || std::is_floating_point<T>::value, "The second argument must be integral or floating-point");
325 Операция — static_assert(IsIntlike<L>::value || std::is_floating_point<L>::value, "The third argument must be integral or floating-point");
327 Вызывает RTC_DCHECK_LE(min, max)
328 Возвращает SafeLe(x, min) ? static_cast<R2>(min) : SafeGe(x, max) ? static_cast<R2>(max) : static_cast<R2>(x)
```

<a id="sym-2023061"></a>

## rtc::SampleCounter::SampleCounter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_counter.h, строка 24 · prototype

```
rtc::SampleCounter::SampleCounter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023062"></a>

## rtc::SampleCounter::~SampleCounter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_counter.h, строка 25 · prototype

```
rtc::SampleCounter::~SampleCounter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023063"></a>

## rtc::SampleCounter::Add

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_counter.h, строка 26 · prototype

```
void rtc::SampleCounter::Add(int sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023064"></a>

## rtc::SampleCounter::Avg

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_counter.h, строка 27 · prototype

```
absl::optional<int> rtc::SampleCounter::Avg(int64_t min_required_samples) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023065"></a>

## rtc::SampleCounter::Max

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_counter.h, строка 28 · prototype

```
absl::optional<int> rtc::SampleCounter::Max() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023066"></a>

## rtc::SampleCounter::Sum

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_counter.h, строка 29 · prototype

```
absl::optional<int64_t> rtc::SampleCounter::Sum(int64_t min_required_samples) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023067"></a>

## rtc::SampleCounter::NumSamples

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_counter.h, строка 30 · prototype

```
int64_t rtc::SampleCounter::NumSamples() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023068"></a>

## rtc::SampleCounter::Reset

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_counter.h, строка 31 · prototype

```
void rtc::SampleCounter::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023069"></a>

## rtc::SampleCounter::Add

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_counter.h, строка 34 · prototype

```
void rtc::SampleCounter::Add(const SampleCounter & other)
```

Комментарий исходника

```
Adds all the samples from the `other` SampleCounter as if they were all
individually added using `Add(int)` method.
```

<a id="sym-2023070"></a>

## rtc::SampleCounterWithVariance::SampleCounterWithVariance

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_counter.h, строка 44 · prototype

```
rtc::SampleCounterWithVariance::SampleCounterWithVariance()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023071"></a>

## rtc::SampleCounterWithVariance::~SampleCounterWithVariance

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_counter.h, строка 45 · prototype

```
rtc::SampleCounterWithVariance::~SampleCounterWithVariance()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023072"></a>

## rtc::SampleCounterWithVariance::Add

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_counter.h, строка 46 · prototype

```
void rtc::SampleCounterWithVariance::Add(int sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023073"></a>

## rtc::SampleCounterWithVariance::Variance

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_counter.h, строка 47 · prototype

```
absl::optional<int64_t> rtc::SampleCounterWithVariance::Variance(int64_t min_required_samples) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023074"></a>

## rtc::SampleCounterWithVariance::Reset

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_counter.h, строка 48 · prototype

```
void rtc::SampleCounterWithVariance::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023075"></a>

## rtc::SampleCounterWithVariance::Add

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_counter.h, строка 51 · prototype

```
void rtc::SampleCounterWithVariance::Add(const SampleCounterWithVariance & other)
```

Комментарий исходника

```
Adds all the samples from the `other` SampleCounter as if they were all
individually added using `Add(int)` method.
```

<a id="sym-2023076"></a>

## webrtc::SampleStats::Max

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 26 · prototype

```
double webrtc::SampleStats::Max()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023077"></a>

## webrtc::SampleStats::Mean

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 27 · prototype

```
double webrtc::SampleStats::Mean()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023078"></a>

## webrtc::SampleStats::Median

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 28 · prototype

```
double webrtc::SampleStats::Median()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023079"></a>

## webrtc::SampleStats::Quantile

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 29 · prototype

```
double webrtc::SampleStats::Quantile(double quantile)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023080"></a>

## webrtc::SampleStats::Min

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 30 · prototype

```
double webrtc::SampleStats::Min()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023081"></a>

## webrtc::SampleStats::Variance

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 31 · prototype

```
double webrtc::SampleStats::Variance()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023082"></a>

## webrtc::SampleStats::StandardDeviation

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 32 · prototype

```
double webrtc::SampleStats::StandardDeviation()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023083"></a>

## webrtc::SampleStats::Count

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 33 · prototype

```
int webrtc::SampleStats::Count()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023084"></a>

## webrtc::SampleStats::AddSample

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 39 · prototype

```
void webrtc::SampleStats::AddSample(TimeDelta delta)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023085"></a>

## webrtc::SampleStats::AddSampleMs

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 40 · prototype

```
void webrtc::SampleStats::AddSampleMs(double delta_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023086"></a>

## webrtc::SampleStats::AddSamples

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 41 · prototype

```
void webrtc::SampleStats::AddSamples(const SampleStats<TimeDelta> & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023087"></a>

## webrtc::SampleStats::IsEmpty

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 42 · prototype

```
bool webrtc::SampleStats::IsEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023088"></a>

## webrtc::SampleStats::Max

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 43 · prototype

```
TimeDelta webrtc::SampleStats::Max()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023089"></a>

## webrtc::SampleStats::Mean

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 44 · prototype

```
TimeDelta webrtc::SampleStats::Mean()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023090"></a>

## webrtc::SampleStats::Median

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 45 · prototype

```
TimeDelta webrtc::SampleStats::Median()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023091"></a>

## webrtc::SampleStats::Quantile

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 46 · prototype

```
TimeDelta webrtc::SampleStats::Quantile(double quantile)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023092"></a>

## webrtc::SampleStats::Min

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 47 · prototype

```
TimeDelta webrtc::SampleStats::Min()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023093"></a>

## webrtc::SampleStats::Variance

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 48 · prototype

```
TimeDelta webrtc::SampleStats::Variance()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023094"></a>

## webrtc::SampleStats::StandardDeviation

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 49 · prototype

```
TimeDelta webrtc::SampleStats::StandardDeviation()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023095"></a>

## webrtc::SampleStats::Count

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 50 · prototype

```
int webrtc::SampleStats::Count()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023096"></a>

## webrtc::SampleStats::AddSample

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 59 · prototype

```
void webrtc::SampleStats::AddSample(DataRate rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023097"></a>

## webrtc::SampleStats::AddSampleBps

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 60 · prototype

```
void webrtc::SampleStats::AddSampleBps(double rate_bps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023098"></a>

## webrtc::SampleStats::AddSamples

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 61 · prototype

```
void webrtc::SampleStats::AddSamples(const SampleStats<DataRate> & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023099"></a>

## webrtc::SampleStats::IsEmpty

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 62 · prototype

```
bool webrtc::SampleStats::IsEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023100"></a>

## webrtc::SampleStats::Max

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 63 · prototype

```
DataRate webrtc::SampleStats::Max()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023101"></a>

## webrtc::SampleStats::Mean

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 64 · prototype

```
DataRate webrtc::SampleStats::Mean()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023102"></a>

## webrtc::SampleStats::Median

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 65 · prototype

```
DataRate webrtc::SampleStats::Median()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023103"></a>

## webrtc::SampleStats::Quantile

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 66 · prototype

```
DataRate webrtc::SampleStats::Quantile(double quantile)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023104"></a>

## webrtc::SampleStats::Min

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 67 · prototype

```
DataRate webrtc::SampleStats::Min()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023105"></a>

## webrtc::SampleStats::Variance

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 68 · prototype

```
DataRate webrtc::SampleStats::Variance()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023106"></a>

## webrtc::SampleStats::StandardDeviation

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 69 · prototype

```
DataRate webrtc::SampleStats::StandardDeviation()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023107"></a>

## webrtc::SampleStats::Count

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sample_stats.h, строка 70 · prototype

```
int webrtc::SampleStats::Count()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023108"></a>

## webrtc::AheadOrAt

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sequence_number_util.h, строка 31 · function

```
std::enable_if<(M>0),bool>::type webrtc::AheadOrAt(T a,T b)
```

AST · строки 31–38

```
32 Операция — static_assert(std::is_unsigned<T>::value, "Type must be an unsigned integer.");
34 Объявляет — const T maxDist = M / 2;
35 Если (!(M & 1) && MinDiff<T, M>(a, b) == maxDist)
36   Возвращает b < a
37 Возвращает ForwardDiff<T, M>(b, a) <= maxDist
```

<a id="sym-2023109"></a>

## webrtc::AheadOrAt

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sequence_number_util.h, строка 41 · function

```
std::enable_if<(M==0),bool>::type webrtc::AheadOrAt(T a,T b)
```

AST · строки 41–48

```
42 Операция — static_assert(std::is_unsigned<T>::value, "Type must be an unsigned integer.");
44 Объявляет — const T maxDist = std::numeric_limits<T>::max() / 2 + T(1);
45 Если (a - b == maxDist)
46   Возвращает b < a
47 Возвращает ForwardDiff(b, a) < maxDist
```

<a id="sym-2023110"></a>

## webrtc::AheadOrAt

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sequence_number_util.h, строка 51 · function

```
bool webrtc::AheadOrAt(T a,T b)
```

AST · строки 51–53

```
52 Возвращает AheadOrAt<T, 0>(a, b)
```

<a id="sym-2023111"></a>

## webrtc::AheadOf

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sequence_number_util.h, строка 61 · function

```
bool webrtc::AheadOf(T a,T b)
```

AST · строки 61–65

```
62 Операция — static_assert(std::is_unsigned<T>::value, "Type must be an unsigned integer.");
64 Возвращает a != b && AheadOrAt<T, M>(a, b)
```

<a id="sym-2023112"></a>

## webrtc::AscendingSeqNumComp::operator ()

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sequence_number_util.h, строка 73 · function

```
bool webrtc::AscendingSeqNumComp::operator ()(T a,T b) const
```

AST · строки 73–73

```
73 Возвращает AheadOf<T, M>(a, b)
```

<a id="sym-2023113"></a>

## webrtc::DescendingSeqNumComp::operator ()

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sequence_number_util.h, строка 82 · function

```
bool webrtc::DescendingSeqNumComp::operator ()(T a,T b) const
```

AST · строки 82–82

```
82 Возвращает AheadOf<T, M>(b, a)
```

<a id="sym-2023114"></a>

## webrtc::SeqNumUnwrapper::Unwrap

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sequence_number_util.h, строка 95 · function

```
int64_t webrtc::SeqNumUnwrapper::Unwrap(T value)
```

AST · строки 95–110

```
96 Если (!last_value_)
97   Записывает в last_unwrapped_ значение {value}
98 Иначе
99   Обновляет last_unwrapped_ операцией += с ForwardDiff<T, M>(*last_value_, value)
101   Если (!AheadOrAt<T, M>(value, *last_value_))
102     Объявляет — constexpr int64_t kBackwardAdjustment = M == 0 ? int64_t{std::numeric_limits<T>::max()} + 1 : M;
104     Обновляет last_unwrapped_ операцией -= с kBackwardAdjustment
108 Записывает в last_value_ значение value
109 Возвращает last_unwrapped_
```

<a id="sym-2023115"></a>

## webrtc::SeqNumUnwrapper::UnwrapForward

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sequence_number_util.h, строка 112 · function

```
int64_t webrtc::SeqNumUnwrapper::UnwrapForward(T value)
```

AST · строки 112–121

```
113 Если (!last_value_)
114   Записывает в last_unwrapped_ значение {value}
115 Иначе
116   Обновляет last_unwrapped_ операцией += с ForwardDiff<T, M>(*last_value_, value)
119 Записывает в last_value_ значение value
120 Возвращает last_unwrapped_
```

<a id="sym-2023116"></a>

## webrtc::SeqNumUnwrapper::UnwrapBackwards

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/sequence_number_util.h, строка 123 · function

```
int64_t webrtc::SeqNumUnwrapper::UnwrapBackwards(T value)
```

AST · строки 123–132

```
124 Если (!last_value_)
125   Записывает в last_unwrapped_ значение {value}
126 Иначе
127   Обновляет last_unwrapped_ операцией -= с ReverseDiff<T, M>(*last_value_, value)
130 Записывает в last_value_ значение value
131 Возвращает last_unwrapped_
```

<a id="sym-2023117"></a>

## webrtc::OneTimeEvent::OneTimeEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/one_time_event.h, строка 27 · function

```
webrtc::OneTimeEvent::OneTimeEvent()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-2023118"></a>

## webrtc::OneTimeEvent::operator ()

Source/ThirdParty/WebRTC/5414/Include/rtc_base/one_time_event.h, строка 28 · function

```
bool webrtc::OneTimeEvent::operator ()()
```

AST · строки 28–35

```
29 Объявляет — MutexLock lock(&mutex_);
30 Если (happened_)
31   Возвращает false
33 Записывает в happened_ значение true
34 Возвращает true
```

<a id="sym-2023119"></a>

## webrtc::ThreadUnsafeOneTimeEvent::ThreadUnsafeOneTimeEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/one_time_event.h, строка 45 · function

```
webrtc::ThreadUnsafeOneTimeEvent::ThreadUnsafeOneTimeEvent()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-2023120"></a>

## webrtc::ThreadUnsafeOneTimeEvent::operator ()

Source/ThirdParty/WebRTC/5414/Include/rtc_base/one_time_event.h, строка 46 · function

```
bool webrtc::ThreadUnsafeOneTimeEvent::operator ()()
```

AST · строки 46–52

```
47 Если (happened_)
48   Возвращает false
50 Записывает в happened_ значение true
51 Возвращает true
```

<a id="sym-2023121"></a>

## rtc::webrtc_openssl_adapter_internal::StrJoin

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 44 · prototype

```
std::string rtc::webrtc_openssl_adapter_internal::StrJoin(const std::vector<std::string> & list,char delimiter)
```

Комментарий исходника

```
Local definition, since absl::StrJoin is not allow-listed. Declared in header
file only for unittests.
```

<a id="sym-2023122"></a>

## rtc::OpenSSLAdapter::InitializeSSL

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 50 · prototype

```
bool rtc::OpenSSLAdapter::InitializeSSL()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023123"></a>

## rtc::OpenSSLAdapter::CleanupSSL

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 51 · prototype

```
bool rtc::OpenSSLAdapter::CleanupSSL()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023124"></a>

## rtc::OpenSSLAdapter::OpenSSLAdapter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 59 · prototype

```
rtc::OpenSSLAdapter::OpenSSLAdapter(Socket * socket,OpenSSLSessionCache * ssl_session_cache=nullptr,SSLCertificateVerifier * ssl_cert_verifier=nullptr)
```

Комментарий исходника

```
Creating an OpenSSLAdapter requires a socket to bind to, an optional
session cache if you wish to improve performance by caching sessions for
hostnames you have previously connected to and an optional
SSLCertificateVerifier which can override any existing trusted roots to
validate a peer certificate. The cache and verifier are effectively
immutable after the the SSL connection starts.
```

<a id="sym-2023125"></a>

## rtc::OpenSSLAdapter::SetIgnoreBadCert

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 64 · prototype

```
void rtc::OpenSSLAdapter::SetIgnoreBadCert(bool ignore)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023126"></a>

## rtc::OpenSSLAdapter::SetAlpnProtocols

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 65 · prototype

```
void rtc::OpenSSLAdapter::SetAlpnProtocols(const std::vector<std::string> & protos)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023127"></a>

## rtc::OpenSSLAdapter::SetEllipticCurves

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 66 · prototype

```
void rtc::OpenSSLAdapter::SetEllipticCurves(const std::vector<std::string> & curves)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023128"></a>

## rtc::OpenSSLAdapter::SetMode

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 67 · prototype

```
void rtc::OpenSSLAdapter::SetMode(SSLMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023129"></a>

## rtc::OpenSSLAdapter::SetCertVerifier

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 68 · prototype

```
void rtc::OpenSSLAdapter::SetCertVerifier(SSLCertificateVerifier * ssl_cert_verifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023130"></a>

## rtc::OpenSSLAdapter::SetIdentity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 69 · prototype

```
void rtc::OpenSSLAdapter::SetIdentity(std::unique_ptr<SSLIdentity> identity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023131"></a>

## rtc::OpenSSLAdapter::SetRole

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 70 · prototype

```
void rtc::OpenSSLAdapter::SetRole(SSLRole role)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023132"></a>

## rtc::OpenSSLAdapter::StartSSL

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 71 · prototype

```
int rtc::OpenSSLAdapter::StartSSL(absl::string_view hostname)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023133"></a>

## rtc::OpenSSLAdapter::Send

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 72 · prototype

```
int rtc::OpenSSLAdapter::Send(const void * pv,size_t cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023134"></a>

## rtc::OpenSSLAdapter::SendTo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 73 · prototype

```
int rtc::OpenSSLAdapter::SendTo(const void * pv,size_t cb,const SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023135"></a>

## rtc::OpenSSLAdapter::Recv

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 74 · prototype

```
int rtc::OpenSSLAdapter::Recv(void * pv,size_t cb,int64_t * timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023136"></a>

## rtc::OpenSSLAdapter::RecvFrom

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 75 · prototype

```
int rtc::OpenSSLAdapter::RecvFrom(void * pv,size_t cb,SocketAddress * paddr,int64_t * timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023137"></a>

## rtc::OpenSSLAdapter::Close

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 79 · prototype

```
int rtc::OpenSSLAdapter::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023138"></a>

## rtc::OpenSSLAdapter::GetState

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 81 · prototype

```
ConnState rtc::OpenSSLAdapter::GetState() const
```

Комментарий исходника

```
Note that the socket returns ST_CONNECTING while SSL is being negotiated.
```

<a id="sym-2023139"></a>

## rtc::OpenSSLAdapter::IsResumedSession

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 82 · prototype

```
bool rtc::OpenSSLAdapter::IsResumedSession()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023140"></a>

## rtc::OpenSSLAdapter::CreateContext

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 89 · prototype

```
SSL_CTX * rtc::OpenSSLAdapter::CreateContext(SSLMode mode,bool enable_cache)
```

Комментарий исходника

```
Creates a new SSL_CTX object, configured for client-to-server usage
with SSLMode `mode`, and if `enable_cache` is true, with support for
storing successful sessions so that they can be later resumed.
OpenSSLAdapterFactory will call this method to create its own internal
SSL_CTX, and OpenSSLAdapter will also call this when used without a
factory.
```

<a id="sym-2023141"></a>

## rtc::OpenSSLAdapter::OnConnectEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 92 · prototype

```
void rtc::OpenSSLAdapter::OnConnectEvent(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023142"></a>

## rtc::OpenSSLAdapter::OnReadEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 93 · prototype

```
void rtc::OpenSSLAdapter::OnReadEvent(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023143"></a>

## rtc::OpenSSLAdapter::OnWriteEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 94 · prototype

```
void rtc::OpenSSLAdapter::OnWriteEvent(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023144"></a>

## rtc::OpenSSLAdapter::OnCloseEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 95 · prototype

```
void rtc::OpenSSLAdapter::OnCloseEvent(Socket * socket,int err)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023145"></a>

## rtc::OpenSSLAdapter::EarlyExitCatcher::EarlyExitCatcher

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 100 · prototype

```
rtc::OpenSSLAdapter::EarlyExitCatcher::EarlyExitCatcher(OpenSSLAdapter & adapter_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023146"></a>

## rtc::OpenSSLAdapter::EarlyExitCatcher::disable

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 101 · prototype

```
void rtc::OpenSSLAdapter::EarlyExitCatcher::disable()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023147"></a>

## rtc::OpenSSLAdapter::EarlyExitCatcher::~EarlyExitCatcher

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 102 · prototype

```
rtc::OpenSSLAdapter::EarlyExitCatcher::~EarlyExitCatcher()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023148"></a>

## rtc::OpenSSLAdapter::BeginSSL

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 116 · prototype

```
int rtc::OpenSSLAdapter::BeginSSL()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023149"></a>

## rtc::OpenSSLAdapter::ContinueSSL

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 117 · prototype

```
int rtc::OpenSSLAdapter::ContinueSSL()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023150"></a>

## rtc::OpenSSLAdapter::Error

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 118 · prototype

```
void rtc::OpenSSLAdapter::Error(absl::string_view context,int err,bool signal=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023151"></a>

## rtc::OpenSSLAdapter::Cleanup

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 119 · prototype

```
void rtc::OpenSSLAdapter::Cleanup()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023152"></a>

## rtc::OpenSSLAdapter::OnTimeout

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 120 · prototype

```
void rtc::OpenSSLAdapter::OnTimeout()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023153"></a>

## rtc::OpenSSLAdapter::DoSslWrite

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 124 · prototype

```
int rtc::OpenSSLAdapter::DoSslWrite(const void * pv,size_t cb,int * error)
```

Комментарий исходника

```
Return value and arguments have the same meanings as for Send; `error` is
an output parameter filled with the result of SSL_get_error.
```

<a id="sym-2023154"></a>

## rtc::OpenSSLAdapter::SSLPostConnectionCheck

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 125 · prototype

```
bool rtc::OpenSSLAdapter::SSLPostConnectionCheck(SSL * ssl,absl::string_view host)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023155"></a>

## rtc::OpenSSLAdapter::SSLInfoCallback

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 129 · prototype

```
void rtc::OpenSSLAdapter::SSLInfoCallback(const SSL * ssl,int where,int ret)
```

Комментарий исходника

```
In debug builds, logs info about the state of the SSL connection.
```

<a id="sym-2023156"></a>

## rtc::OpenSSLAdapter::SSLVerifyCallback

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 134 · prototype

```
enum:ssl_verify_result_t rtc::OpenSSLAdapter::SSLVerifyCallback(SSL * ssl,uint8_t * out_alert)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023157"></a>

## rtc::OpenSSLAdapter::SSLVerifyInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 136 · prototype

```
enum:ssl_verify_result_t rtc::OpenSSLAdapter::SSLVerifyInternal(SSL * ssl,uint8_t * out_alert)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023158"></a>

## rtc::OpenSSLAdapter::SSLVerifyCallback

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 138 · prototype

```
int rtc::OpenSSLAdapter::SSLVerifyCallback(int ok,X509_STORE_CTX * store)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023159"></a>

## rtc::OpenSSLAdapter::SSLVerifyInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 141 · prototype

```
int rtc::OpenSSLAdapter::SSLVerifyInternal(int status_on_error,SSL * ssl,X509_STORE_CTX * store)
```

Комментарий исходника

```
Call a custom verifier, if installed.
Returns 1 on success, `status_on_error` on error or verification failure.
```

<a id="sym-2023160"></a>

## rtc::OpenSSLAdapter::NewSSLSessionCallback

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 148 · prototype

```
int rtc::OpenSSLAdapter::NewSSLSessionCallback(SSL * ssl,SSL_SESSION * session)
```

Комментарий исходника

```
If the SSL_CTX was created with `enable_cache` set to true, this callback
will be called when a SSL session has been successfully established,
to allow its SSL_SESSION* to be cached for later resumption.
```

<a id="sym-2023161"></a>

## rtc::OpenSSLAdapterFactory::OpenSSLAdapterFactory

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 195 · prototype

```
rtc::OpenSSLAdapterFactory::OpenSSLAdapterFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023162"></a>

## rtc::OpenSSLAdapterFactory::SetMode

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 200 · prototype

```
void rtc::OpenSSLAdapterFactory::SetMode(SSLMode mode)
```

Комментарий исходника

```
Set the SSL Mode to use with this factory. This should only be set before
the first adapter is created with the factory. If it is called after it
will DCHECK.
```

<a id="sym-2023163"></a>

## rtc::OpenSSLAdapterFactory::SetCertVerifier

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 205 · prototype

```
void rtc::OpenSSLAdapterFactory::SetCertVerifier(SSLCertificateVerifier * ssl_cert_verifier)
```

Комментарий исходника

```
Set a custom certificate verifier to be passed down to each instance
created with this factory. This should only ever be set before the first
call to the factory and cannot be changed after the fact.
```

<a id="sym-2023164"></a>

## rtc::OpenSSLAdapterFactory::SetIdentity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 207 · prototype

```
void rtc::OpenSSLAdapterFactory::SetIdentity(std::unique_ptr<SSLIdentity> identity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023165"></a>

## rtc::OpenSSLAdapterFactory::SetRole

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 210 · prototype

```
void rtc::OpenSSLAdapterFactory::SetRole(SSLRole role)
```

Комментарий исходника

```
Choose whether the socket acts as a server socket or client socket.
```

<a id="sym-2023166"></a>

## rtc::OpenSSLAdapterFactory::SetIgnoreBadCert

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 214 · prototype

```
void rtc::OpenSSLAdapterFactory::SetIgnoreBadCert(bool ignore)
```

Комментарий исходника

```
Methods that control server certificate verification, used in unit tests.
Do not call these methods in production code.
```

<a id="sym-2023167"></a>

## rtc::OpenSSLAdapterFactory::CreateAdapter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 219 · prototype

```
OpenSSLAdapter * rtc::OpenSSLAdapterFactory::CreateAdapter(Socket * socket)
```

Комментарий исходника

```
Constructs a new socket using the shared OpenSSLSessionCache. This means
existing SSLSessions already in the cache will be reused instead of
re-created for improved performance.
```

<a id="sym-2023168"></a>

## rtc::TransformAlpnProtocols

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_adapter.h, строка 243 · prototype

```
std::string rtc::TransformAlpnProtocols(const std::vector<std::string> & protos)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023169"></a>

## rtc::OpenSSLCertificate::OpenSSLCertificate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_certificate.h, строка 34 · prototype

```
rtc::OpenSSLCertificate::OpenSSLCertificate(X509 * x509)
```

Комментарий исходника

```
X509 object has its reference count incremented. So the caller and
OpenSSLCertificate share ownership.
```

<a id="sym-2023170"></a>

## rtc::OpenSSLCertificate::Generate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_certificate.h, строка 36 · prototype

```
std::unique_ptr<OpenSSLCertificate> rtc::OpenSSLCertificate::Generate(OpenSSLKeyPair * key_pair,const SSLIdentityParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023171"></a>

## rtc::OpenSSLCertificate::FromPEMString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_certificate.h, строка 39 · prototype

```
std::unique_ptr<OpenSSLCertificate> rtc::OpenSSLCertificate::FromPEMString(absl::string_view pem_string)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023172"></a>

## rtc::OpenSSLCertificate::OpenSSLCertificate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_certificate.h, строка 44 · prototype

```
rtc::OpenSSLCertificate::OpenSSLCertificate(const OpenSSLCertificate &)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023173"></a>

## rtc::OpenSSLCertificate::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_certificate.h, строка 45 · prototype

```
OpenSSLCertificate & rtc::OpenSSLCertificate::operator =(const OpenSSLCertificate &)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023174"></a>

## rtc::OpenSSLCertificate::Clone

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_certificate.h, строка 47 · prototype

```
std::unique_ptr<SSLCertificate> rtc::OpenSSLCertificate::Clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023175"></a>

## rtc::OpenSSLCertificate::x509

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_certificate.h, строка 49 · function

```
X509 * rtc::OpenSSLCertificate::x509() const
```

AST · строки 49–49

```
49 Возвращает x509_
```

<a id="sym-2023176"></a>

## rtc::OpenSSLCertificate::ToPEMString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_certificate.h, строка 51 · prototype

```
std::string rtc::OpenSSLCertificate::ToPEMString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023177"></a>

## rtc::OpenSSLCertificate::ToDER

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_certificate.h, строка 52 · prototype

```
void rtc::OpenSSLCertificate::ToDER(Buffer * der_buffer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023178"></a>

## rtc::OpenSSLCertificate::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_certificate.h, строка 53 · prototype

```
bool rtc::OpenSSLCertificate::operator ==(const OpenSSLCertificate & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023179"></a>

## rtc::OpenSSLCertificate::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_certificate.h, строка 54 · prototype

```
bool rtc::OpenSSLCertificate::operator !=(const OpenSSLCertificate & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023180"></a>

## rtc::OpenSSLCertificate::ComputeDigest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_certificate.h, строка 57 · prototype

```
bool rtc::OpenSSLCertificate::ComputeDigest(absl::string_view algorithm,unsigned char * digest,size_t size,size_t * length) const
```

Комментарий исходника

```
Compute the digest of the certificate given algorithm
```

<a id="sym-2023181"></a>

## rtc::OpenSSLCertificate::ComputeDigest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_certificate.h, строка 63 · prototype

```
bool rtc::OpenSSLCertificate::ComputeDigest(const X509 * x509,absl::string_view algorithm,unsigned char * digest,size_t size,size_t * length)
```

Комментарий исходника

```
Compute the digest of a certificate as an X509 *
```

<a id="sym-2023182"></a>

## rtc::OpenSSLCertificate::GetSignatureDigestAlgorithm

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_certificate.h, строка 69 · prototype

```
bool rtc::OpenSSLCertificate::GetSignatureDigestAlgorithm(std::string * algorithm) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023183"></a>

## rtc::OpenSSLCertificate::CertificateExpirationTime

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_certificate.h, строка 71 · prototype

```
int64_t rtc::OpenSSLCertificate::CertificateExpirationTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023184"></a>

## rtc::OpenSSLDigest::OpenSSLDigest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_digest.h, строка 28 · prototype

```
rtc::OpenSSLDigest::OpenSSLDigest(absl::string_view algorithm)
```

Комментарий исходника

```
Creates an OpenSSLDigest with `algorithm` as the hash algorithm.
```

<a id="sym-2023185"></a>

## rtc::OpenSSLDigest::Size

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_digest.h, строка 31 · prototype

```
size_t rtc::OpenSSLDigest::Size() const
```

Комментарий исходника

```
Returns the digest output size (e.g. 16 bytes for MD5).
```

<a id="sym-2023186"></a>

## rtc::OpenSSLDigest::Update

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_digest.h, строка 33 · prototype

```
void rtc::OpenSSLDigest::Update(const void * buf,size_t len)
```

Комментарий исходника

```
Updates the digest with `len` bytes from `buf`.
```

<a id="sym-2023187"></a>

## rtc::OpenSSLDigest::Finish

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_digest.h, строка 35 · prototype

```
size_t rtc::OpenSSLDigest::Finish(void * buf,size_t len)
```

Комментарий исходника

```
Outputs the digest value to `buf` with length `len`.
```

<a id="sym-2023188"></a>

## rtc::OpenSSLDigest::GetDigestEVP

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_digest.h, строка 38 · prototype

```
bool rtc::OpenSSLDigest::GetDigestEVP(absl::string_view algorithm,const EVP_MD ** md)
```

Комментарий исходника

```
Helper function to look up a digest's EVP by name.
```

<a id="sym-2023189"></a>

## rtc::OpenSSLDigest::GetDigestName

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_digest.h, строка 40 · prototype

```
bool rtc::OpenSSLDigest::GetDigestName(const EVP_MD * md,std::string * algorithm)
```

Комментарий исходника

```
Helper function to look up a digest's name by EVP.
```

<a id="sym-2023190"></a>

## rtc::OpenSSLDigest::GetDigestSize

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_digest.h, строка 42 · prototype

```
bool rtc::OpenSSLDigest::GetDigestSize(absl::string_view algorithm,size_t * len)
```

Комментарий исходника

```
Helper function to get the length of a digest.
```

<a id="sym-2023191"></a>

## rtc::OpenSSLIdentity::CreateWithExpiration

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_identity.h, строка 31 · prototype

```
std::unique_ptr<OpenSSLIdentity> rtc::OpenSSLIdentity::CreateWithExpiration(absl::string_view common_name,const KeyParams & key_params,time_t certificate_lifetime)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023192"></a>

## rtc::OpenSSLIdentity::CreateForTest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_identity.h, строка 35 · prototype

```
std::unique_ptr<OpenSSLIdentity> rtc::OpenSSLIdentity::CreateForTest(const SSLIdentityParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023193"></a>

## rtc::OpenSSLIdentity::CreateFromPEMStrings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_identity.h, строка 37 · prototype

```
std::unique_ptr<SSLIdentity> rtc::OpenSSLIdentity::CreateFromPEMStrings(absl::string_view private_key,absl::string_view certificate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023194"></a>

## rtc::OpenSSLIdentity::CreateFromPEMChainStrings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_identity.h, строка 40 · prototype

```
std::unique_ptr<SSLIdentity> rtc::OpenSSLIdentity::CreateFromPEMChainStrings(absl::string_view private_key,absl::string_view certificate_chain)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023195"></a>

## rtc::OpenSSLIdentity::OpenSSLIdentity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_identity.h, строка 45 · prototype

```
rtc::OpenSSLIdentity::OpenSSLIdentity(const OpenSSLIdentity &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023196"></a>

## rtc::OpenSSLIdentity::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_identity.h, строка 46 · prototype

```
OpenSSLIdentity & rtc::OpenSSLIdentity::operator =(const OpenSSLIdentity &)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023197"></a>

## rtc::OpenSSLIdentity::certificate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_identity.h, строка 48 · prototype

```
const OpenSSLCertificate & rtc::OpenSSLIdentity::certificate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023198"></a>

## rtc::OpenSSLIdentity::cert_chain

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_identity.h, строка 49 · prototype

```
const SSLCertChain & rtc::OpenSSLIdentity::cert_chain() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023199"></a>

## rtc::OpenSSLIdentity::ConfigureIdentity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_identity.h, строка 52 · prototype

```
bool rtc::OpenSSLIdentity::ConfigureIdentity(SSL_CTX * ctx)
```

Комментарий исходника

```
Configure an SSL context object to use our key and certificate.
```

<a id="sym-2023200"></a>

## rtc::OpenSSLIdentity::PrivateKeyToPEMString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_identity.h, строка 54 · prototype

```
std::string rtc::OpenSSLIdentity::PrivateKeyToPEMString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023201"></a>

## rtc::OpenSSLIdentity::PublicKeyToPEMString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_identity.h, строка 55 · prototype

```
std::string rtc::OpenSSLIdentity::PublicKeyToPEMString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023202"></a>

## rtc::OpenSSLIdentity::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_identity.h, строка 56 · prototype

```
bool rtc::OpenSSLIdentity::operator ==(const OpenSSLIdentity & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023203"></a>

## rtc::OpenSSLIdentity::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_identity.h, строка 57 · prototype

```
bool rtc::OpenSSLIdentity::operator !=(const OpenSSLIdentity & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023204"></a>

## rtc::OpenSSLIdentity::OpenSSLIdentity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_identity.h, строка 60 · prototype

```
rtc::OpenSSLIdentity::OpenSSLIdentity(std::unique_ptr<OpenSSLKeyPair> key_pair,std::unique_ptr<OpenSSLCertificate> certificate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023205"></a>

## rtc::OpenSSLIdentity::OpenSSLIdentity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_identity.h, строка 62 · prototype

```
rtc::OpenSSLIdentity::OpenSSLIdentity(std::unique_ptr<OpenSSLKeyPair> key_pair,std::unique_ptr<SSLCertChain> cert_chain)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023206"></a>

## rtc::OpenSSLIdentity::CloneInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_identity.h, строка 64 · prototype

```
std::unique_ptr<SSLIdentity> rtc::OpenSSLIdentity::CloneInternal() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023207"></a>

## rtc::OpenSSLIdentity::CreateInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_identity.h, строка 66 · prototype

```
std::unique_ptr<OpenSSLIdentity> rtc::OpenSSLIdentity::CreateInternal(const SSLIdentityParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023208"></a>

## rtc::OpenSSLKeyPair::OpenSSLKeyPair

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_key_pair.h, строка 30 · function

```
rtc::OpenSSLKeyPair::OpenSSLKeyPair(EVP_PKEY * pkey)
```

AST · строки 30–32

```
30 Инициализирует — : pkey_(pkey)
31 Вызывает RTC_DCHECK(pkey_ != nullptr)
```

<a id="sym-2023209"></a>

## rtc::OpenSSLKeyPair::Generate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_key_pair.h, строка 34 · prototype

```
std::unique_ptr<OpenSSLKeyPair> rtc::OpenSSLKeyPair::Generate(const KeyParams & key_params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023210"></a>

## rtc::OpenSSLKeyPair::FromPrivateKeyPEMString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_key_pair.h, строка 37 · prototype

```
std::unique_ptr<OpenSSLKeyPair> rtc::OpenSSLKeyPair::FromPrivateKeyPEMString(absl::string_view pem_string)
```

Комментарий исходника

```
Constructs a key pair from the private key PEM string. This must not result
in missing public key parameters. Returns null on error.
```

<a id="sym-2023211"></a>

## rtc::OpenSSLKeyPair::~OpenSSLKeyPair

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_key_pair.h, строка 40 · prototype

```
rtc::OpenSSLKeyPair::~OpenSSLKeyPair()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023212"></a>

## rtc::OpenSSLKeyPair::OpenSSLKeyPair

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_key_pair.h, строка 42 · prototype

```
rtc::OpenSSLKeyPair::OpenSSLKeyPair(const OpenSSLKeyPair &)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023213"></a>

## rtc::OpenSSLKeyPair::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_key_pair.h, строка 43 · prototype

```
OpenSSLKeyPair & rtc::OpenSSLKeyPair::operator =(const OpenSSLKeyPair &)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023214"></a>

## rtc::OpenSSLKeyPair::Clone

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_key_pair.h, строка 45 · prototype

```
std::unique_ptr<OpenSSLKeyPair> rtc::OpenSSLKeyPair::Clone()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023215"></a>

## rtc::OpenSSLKeyPair::pkey

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_key_pair.h, строка 47 · function

```
EVP_PKEY * rtc::OpenSSLKeyPair::pkey() const
```

AST · строки 47–47

```
47 Возвращает pkey_
```

<a id="sym-2023216"></a>

## rtc::OpenSSLKeyPair::PrivateKeyToPEMString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_key_pair.h, строка 48 · prototype

```
std::string rtc::OpenSSLKeyPair::PrivateKeyToPEMString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023217"></a>

## rtc::OpenSSLKeyPair::PublicKeyToPEMString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_key_pair.h, строка 49 · prototype

```
std::string rtc::OpenSSLKeyPair::PublicKeyToPEMString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023218"></a>

## rtc::OpenSSLKeyPair::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_key_pair.h, строка 50 · prototype

```
bool rtc::OpenSSLKeyPair::operator ==(const OpenSSLKeyPair & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023219"></a>

## rtc::OpenSSLKeyPair::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_key_pair.h, строка 51 · prototype

```
bool rtc::OpenSSLKeyPair::operator !=(const OpenSSLKeyPair & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023220"></a>

## rtc::OpenSSLKeyPair::AddReference

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_key_pair.h, строка 54 · prototype

```
void rtc::OpenSSLKeyPair::AddReference()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023221"></a>

## rtc::OpenSSLSessionCache::OpenSSLSessionCache

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_session_cache.h, строка 37 · prototype

```
rtc::OpenSSLSessionCache::OpenSSLSessionCache(SSLMode ssl_mode,SSL_CTX * ssl_ctx)
```

Комментарий исходника

```
Creates a new OpenSSLSessionCache using the provided the SSL_CTX and
the ssl_mode. The SSL_CTX will be up_refed. ssl_ctx cannot be nullptr,
the constructor immediately dchecks this.
```

<a id="sym-2023222"></a>

## rtc::OpenSSLSessionCache::~OpenSSLSessionCache

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_session_cache.h, строка 39 · prototype

```
rtc::OpenSSLSessionCache::~OpenSSLSessionCache()
```

Комментарий исходника

```
Frees the cached SSL_SESSIONS and then frees the SSL_CTX.
```

<a id="sym-2023223"></a>

## rtc::OpenSSLSessionCache::OpenSSLSessionCache

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_session_cache.h, строка 41 · prototype

```
rtc::OpenSSLSessionCache::OpenSSLSessionCache(const OpenSSLSessionCache &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023224"></a>

## rtc::OpenSSLSessionCache::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_session_cache.h, строка 42 · prototype

```
OpenSSLSessionCache & rtc::OpenSSLSessionCache::operator =(const OpenSSLSessionCache &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023225"></a>

## rtc::OpenSSLSessionCache::LookupSession

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_session_cache.h, строка 45 · prototype

```
SSL_SESSION * rtc::OpenSSLSessionCache::LookupSession(absl::string_view hostname) const
```

Комментарий исходника

```
Looks up a session by hostname. The returned SSL_SESSION is not up_refed.
```

<a id="sym-2023226"></a>

## rtc::OpenSSLSessionCache::AddSession

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_session_cache.h, строка 48 · prototype

```
void rtc::OpenSSLSessionCache::AddSession(absl::string_view hostname,SSL_SESSION * session)
```

Комментарий исходника

```
Adds a session to the cache, and up_refs it. Any existing session with the
same hostname is replaced.
```

<a id="sym-2023227"></a>

## rtc::OpenSSLSessionCache::GetSSLContext

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_session_cache.h, строка 50 · prototype

```
SSL_CTX * rtc::OpenSSLSessionCache::GetSSLContext() const
```

Комментарий исходника

```
Returns the true underlying SSL Context that holds these cached sessions.
```

<a id="sym-2023228"></a>

## rtc::OpenSSLSessionCache::GetSSLMode

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_session_cache.h, строка 53 · prototype

```
SSLMode rtc::OpenSSLSessionCache::GetSSLMode() const
```

Комментарий исходника

```
The SSL Mode tht the OpenSSLSessionCache was constructed with. This cannot
be changed after launch.
```

<a id="sym-2023229"></a>

## rtc::SetAllowLegacyTLSProtocols

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 71 · prototype

```
RTC_EXPORT void rtc::SetAllowLegacyTLSProtocols(const absl::optional<bool> & allow)
```

Комментарий исходника

```
If `allow` has a value, its value determines if legacy TLS protocols are
allowed, overriding the default configuration.
If `allow` has no value, any previous override is removed and the default
configuration is restored.
```

<a id="sym-2023230"></a>

## rtc::OpenSSLStreamAdapter::OpenSSLStreamAdapter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 75 · prototype

```
rtc::OpenSSLStreamAdapter::OpenSSLStreamAdapter(std::unique_ptr<StreamInterface> stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023231"></a>

## rtc::OpenSSLStreamAdapter::SetIdentity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 78 · prototype

```
void rtc::OpenSSLStreamAdapter::SetIdentity(std::unique_ptr<SSLIdentity> identity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023232"></a>

## rtc::OpenSSLStreamAdapter::GetIdentityForTesting

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 79 · prototype

```
SSLIdentity * rtc::OpenSSLStreamAdapter::GetIdentityForTesting() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023233"></a>

## rtc::OpenSSLStreamAdapter::SetServerRole

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 82 · prototype

```
void rtc::OpenSSLStreamAdapter::SetServerRole(SSLRole role=SSL_SERVER)
```

Комментарий исходника

```
Default argument is for compatibility
```

<a id="sym-2023234"></a>

## rtc::OpenSSLStreamAdapter::SetPeerCertificateDigest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 83 · prototype

```
bool rtc::OpenSSLStreamAdapter::SetPeerCertificateDigest(absl::string_view digest_alg,const unsigned char * digest_val,size_t digest_len,SSLPeerCertificateDigestError * error=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023235"></a>

## rtc::OpenSSLStreamAdapter::GetPeerSSLCertChain

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 89 · prototype

```
std::unique_ptr<SSLCertChain> rtc::OpenSSLStreamAdapter::GetPeerSSLCertChain() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023236"></a>

## rtc::OpenSSLStreamAdapter::StartSSL

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 93 · prototype

```
int rtc::OpenSSLStreamAdapter::StartSSL()
```

Комментарий исходника

```
Goes from state SSL_NONE to either SSL_CONNECTING or SSL_WAIT, depending
on whether the underlying stream is already open or not.
```

<a id="sym-2023237"></a>

## rtc::OpenSSLStreamAdapter::SetMode

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 94 · prototype

```
void rtc::OpenSSLStreamAdapter::SetMode(SSLMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023238"></a>

## rtc::OpenSSLStreamAdapter::SetMaxProtocolVersion

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 95 · prototype

```
void rtc::OpenSSLStreamAdapter::SetMaxProtocolVersion(SSLProtocolVersion version)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023239"></a>

## rtc::OpenSSLStreamAdapter::SetInitialRetransmissionTimeout

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 96 · prototype

```
void rtc::OpenSSLStreamAdapter::SetInitialRetransmissionTimeout(int timeout_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023240"></a>

## rtc::OpenSSLStreamAdapter::Read

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 99 · prototype

```
StreamResult rtc::OpenSSLStreamAdapter::Read(void * data,size_t data_len,size_t * read,int * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023241"></a>

## rtc::OpenSSLStreamAdapter::Read

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 100 · prototype

```
StreamResult rtc::OpenSSLStreamAdapter::Read(rtc::ArrayView<uint8_t> data,size_t & read,int & error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023242"></a>

## rtc::OpenSSLStreamAdapter::Write

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 103 · prototype

```
StreamResult rtc::OpenSSLStreamAdapter::Write(const void * data,size_t data_len,size_t * written,int * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023243"></a>

## rtc::OpenSSLStreamAdapter::Write

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 108 · prototype

```
StreamResult rtc::OpenSSLStreamAdapter::Write(rtc::ArrayView<const uint8_t> data,size_t & written,int & error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023244"></a>

## rtc::OpenSSLStreamAdapter::Close

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 111 · prototype

```
void rtc::OpenSSLStreamAdapter::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023245"></a>

## rtc::OpenSSLStreamAdapter::GetState

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 112 · prototype

```
StreamState rtc::OpenSSLStreamAdapter::GetState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023246"></a>

## rtc::OpenSSLStreamAdapter::SslCipherSuiteToName

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 115 · prototype

```
std::string rtc::OpenSSLStreamAdapter::SslCipherSuiteToName(int crypto_suite)
```

Комментарий исходника

```
TODO(guoweis): Move this away from a static class method.
```

<a id="sym-2023247"></a>

## rtc::OpenSSLStreamAdapter::GetSslCipherSuite

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 117 · prototype

```
bool rtc::OpenSSLStreamAdapter::GetSslCipherSuite(int * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023248"></a>

## rtc::OpenSSLStreamAdapter::GetSslVersion

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 119 · prototype

```
SSLProtocolVersion rtc::OpenSSLStreamAdapter::GetSslVersion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023249"></a>

## rtc::OpenSSLStreamAdapter::GetSslVersionBytes

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 120 · prototype

```
bool rtc::OpenSSLStreamAdapter::GetSslVersionBytes(int * version) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023250"></a>

## rtc::OpenSSLStreamAdapter::ExportKeyingMaterial

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 122 · prototype

```
bool rtc::OpenSSLStreamAdapter::ExportKeyingMaterial(absl::string_view label,const uint8_t * context,size_t context_len,bool use_context,uint8_t * result,size_t result_len)
```

Комментарий исходника

```
Key Extractor interface
```

<a id="sym-2023251"></a>

## rtc::OpenSSLStreamAdapter::SetDtlsSrtpCryptoSuites

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 130 · prototype

```
bool rtc::OpenSSLStreamAdapter::SetDtlsSrtpCryptoSuites(const std::vector<int> & crypto_suites)
```

Комментарий исходника

```
DTLS-SRTP interface
```

<a id="sym-2023252"></a>

## rtc::OpenSSLStreamAdapter::GetDtlsSrtpCryptoSuite

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 131 · prototype

```
bool rtc::OpenSSLStreamAdapter::GetDtlsSrtpCryptoSuite(int * crypto_suite)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023253"></a>

## rtc::OpenSSLStreamAdapter::IsTlsConnected

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 133 · prototype

```
bool rtc::OpenSSLStreamAdapter::IsTlsConnected()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023254"></a>

## rtc::OpenSSLStreamAdapter::IsBoringSsl

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 136 · prototype

```
bool rtc::OpenSSLStreamAdapter::IsBoringSsl()
```

Комментарий исходника

```
Capabilities interfaces.
```

<a id="sym-2023255"></a>

## rtc::OpenSSLStreamAdapter::IsAcceptableCipher

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 138 · prototype

```
bool rtc::OpenSSLStreamAdapter::IsAcceptableCipher(int cipher,KeyType key_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023256"></a>

## rtc::OpenSSLStreamAdapter::IsAcceptableCipher

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 139 · prototype

```
bool rtc::OpenSSLStreamAdapter::IsAcceptableCipher(absl::string_view cipher,KeyType key_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023257"></a>

## rtc::OpenSSLStreamAdapter::EnableTimeCallbackForTesting

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 143 · prototype

```
void rtc::OpenSSLStreamAdapter::EnableTimeCallbackForTesting()
```

Комментарий исходника

```
Use our timeutils.h source of timing in BoringSSL, allowing us to test
using a fake clock.
```

<a id="sym-2023258"></a>

## rtc::OpenSSLStreamAdapter::OnEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 157 · prototype

```
void rtc::OpenSSLStreamAdapter::OnEvent(StreamInterface * stream,int events,int err)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023259"></a>

## rtc::OpenSSLStreamAdapter::PostEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 159 · prototype

```
void rtc::OpenSSLStreamAdapter::PostEvent(int events,int err)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023260"></a>

## rtc::OpenSSLStreamAdapter::SetTimeout

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 160 · prototype

```
void rtc::OpenSSLStreamAdapter::SetTimeout(int delay_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023261"></a>

## rtc::OpenSSLStreamAdapter::BeginSSL

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 168 · prototype

```
int rtc::OpenSSLStreamAdapter::BeginSSL()
```

Комментарий исходника

```
Prepare SSL library, state is SSL_CONNECTING.
```

<a id="sym-2023262"></a>

## rtc::OpenSSLStreamAdapter::ContinueSSL

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 170 · prototype

```
int rtc::OpenSSLStreamAdapter::ContinueSSL()
```

Комментарий исходника

```
Perform SSL negotiation steps.
```

<a id="sym-2023263"></a>

## rtc::OpenSSLStreamAdapter::Error

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 181 · prototype

```
void rtc::OpenSSLStreamAdapter::Error(absl::string_view context,int err,uint8_t alert,bool signal)
```

Комментарий исходника

```
Error handler helper. signal is given as true for errors in
asynchronous contexts (when an error method was not returned
through some other method), and in that case an SE_CLOSE event is
raised on the stream with the specified error.
A 0 error means a graceful close, otherwise there is not really enough
context to interpret the error code.
`alert` indicates an alert description (one of the SSL_AD constants) to
send to the remote endpoint when closing the association. If 0, a normal
shutdown will be performed.
```

<a id="sym-2023264"></a>

## rtc::OpenSSLStreamAdapter::Cleanup

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 182 · prototype

```
void rtc::OpenSSLStreamAdapter::Cleanup(uint8_t alert)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023265"></a>

## rtc::OpenSSLStreamAdapter::FlushInput

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 185 · prototype

```
void rtc::OpenSSLStreamAdapter::FlushInput(unsigned int left)
```

Комментарий исходника

```
Flush the input buffers by reading left bytes (for DTLS)
```

<a id="sym-2023266"></a>

## rtc::OpenSSLStreamAdapter::SetupSSLContext

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 188 · prototype

```
SSL_CTX * rtc::OpenSSLStreamAdapter::SetupSSLContext()
```

Комментарий исходника

```
SSL library configuration
```

<a id="sym-2023267"></a>

## rtc::OpenSSLStreamAdapter::VerifyPeerCertificate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 190 · prototype

```
bool rtc::OpenSSLStreamAdapter::VerifyPeerCertificate()
```

Комментарий исходника

```
Verify the peer certificate matches the signaled digest.
```

<a id="sym-2023268"></a>

## rtc::OpenSSLStreamAdapter::SSLVerifyCallback

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 194 · prototype

```
enum:ssl_verify_result_t rtc::OpenSSLStreamAdapter::SSLVerifyCallback(SSL * ssl,uint8_t * out_alert)
```

Комментарий исходника

```
SSL certificate verification callback. See SSL_CTX_set_custom_verify.
```

<a id="sym-2023269"></a>

## rtc::OpenSSLStreamAdapter::SSLVerifyCallback

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 199 · prototype

```
int rtc::OpenSSLStreamAdapter::SSLVerifyCallback(X509_STORE_CTX * store,void * arg)
```

Комментарий исходника

```
SSL certificate verification callback. See
SSL_CTX_set_cert_verify_callback.
```

<a id="sym-2023270"></a>

## rtc::OpenSSLStreamAdapter::WaitingToVerifyPeerCertificate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 202 · function

```
bool rtc::OpenSSLStreamAdapter::WaitingToVerifyPeerCertificate() const
```

AST · строки 202–204

```
203 Возвращает GetClientAuthEnabled() && !peer_certificate_verified_
```

<a id="sym-2023271"></a>

## rtc::OpenSSLStreamAdapter::HasPeerCertificateDigest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_stream_adapter.h, строка 206 · function

```
bool rtc::OpenSSLStreamAdapter::HasPeerCertificateDigest() const
```

AST · строки 206–209

```
207 Возвращает !peer_certificate_digest_algorithm_.empty() && !peer_certificate_digest_value_.empty()
```

<a id="sym-2023272"></a>

## rtc::openssl::ParseCertificate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_utility.h, строка 30 · prototype

```
bool rtc::openssl::ParseCertificate(CRYPTO_BUFFER * cert_buffer,CBS * signature_algorithm_oid,int64_t * expiration_time)
```

Комментарий исходника

```
Does minimal parsing of a certificate (only verifying the presence of major
fields), primarily for the purpose of extracting the relevant out
parameters. Any that the caller is uninterested in can be null.
```

<a id="sym-2023273"></a>

## rtc::openssl::VerifyPeerCertMatchesHost

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_utility.h, строка 40 · prototype

```
bool rtc::openssl::VerifyPeerCertMatchesHost(SSL * ssl,absl::string_view host)
```

Комментарий исходника

```
Verifies that the hostname provided matches that in the peer certificate
attached to this SSL state.
TODO(crbug.com/webrtc/11710): When OS certificate verification is available,
skip compiling this as it adds a dependency on OpenSSL X509 objects, which we
are trying to avoid in favor of CRYPTO_BUFFERs (see crbug.com/webrtc/11410).
```

<a id="sym-2023274"></a>

## rtc::openssl::LogSSLErrors

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_utility.h, строка 44 · prototype

```
void rtc::openssl::LogSSLErrors(absl::string_view prefix)
```

Комментарий исходника

```
Logs all the errors in the OpenSSL errror queue from the current thread. A
prefix can be provided for context.
```

<a id="sym-2023275"></a>

## rtc::openssl::LoadBuiltinSSLRootCertificates

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_utility.h, строка 50 · prototype

```
bool rtc::openssl::LoadBuiltinSSLRootCertificates(SSL_CTX * ssl_ctx)
```

Комментарий исходника

```
Attempt to add the certificates from the loader into the SSL_CTX. False is
returned only if there are no certificates returned from the loader or none
of them can be added to the TrustStore for the provided context.
```

<a id="sym-2023276"></a>

## rtc::openssl::GetBufferPool

Source/ThirdParty/WebRTC/5414/Include/rtc_base/openssl_utility.h, строка 54 · prototype

```
CRYPTO_BUFFER_POOL * rtc::openssl::GetBufferPool()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023277"></a>

## rtc::rtc_operations_chain_internal::Operation::~Operation

Source/ThirdParty/WebRTC/5414/Include/rtc_base/operations_chain.h, строка 38 · function

```
rtc::rtc_operations_chain_internal::Operation::~Operation()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-2023278"></a>

## rtc::rtc_operations_chain_internal::Operation::Run

Source/ThirdParty/WebRTC/5414/Include/rtc_base/operations_chain.h, строка 40 · prototype

```
void rtc::rtc_operations_chain_internal::Operation::Run()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023279"></a>

## rtc::rtc_operations_chain_internal::OperationWithFunctor::OperationWithFunctor

Source/ThirdParty/WebRTC/5414/Include/rtc_base/operations_chain.h, строка 50 · function

```
rtc::rtc_operations_chain_internal::OperationWithFunctor::OperationWithFunctor(FunctorT && functor,std::function<void ()> callback)
```

AST · строки 50–52

```
51 Инициализирует — : functor_(std::forward<FunctorT>(functor)), callback_(std::move(callback))
52 Пустое тело функции.
```

<a id="sym-2023280"></a>

## rtc::rtc_operations_chain_internal::OperationWithFunctor::~OperationWithFunctor

Source/ThirdParty/WebRTC/5414/Include/rtc_base/operations_chain.h, строка 54 · function

```
rtc::rtc_operations_chain_internal::OperationWithFunctor::~OperationWithFunctor()
```

AST · строки 54–58

```
55 Ветка препроцессора — #if RTC_DCHECK_IS_ON
56   Вызывает RTC_DCHECK(has_run_)
```

<a id="sym-2023281"></a>

## rtc::rtc_operations_chain_internal::OperationWithFunctor::Run

Source/ThirdParty/WebRTC/5414/Include/rtc_base/operations_chain.h, строка 60 · function

```
void rtc::rtc_operations_chain_internal::OperationWithFunctor::Run()
```

AST · строки 60–73

```
61 Ветка препроцессора — #if RTC_DCHECK_IS_ON
62   Вызывает RTC_DCHECK(!has_run_)
63   Записывает в has_run_ значение true
70 Объявляет — auto functor = std::move(functor_);
71 Вызывает functor(std::move(callback_))
```

<a id="sym-2023282"></a>

## rtc::OperationsChain::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_base/operations_chain.h, строка 118 · prototype

```
scoped_refptr<OperationsChain> rtc::OperationsChain::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023283"></a>

## rtc::OperationsChain::~OperationsChain

Source/ThirdParty/WebRTC/5414/Include/rtc_base/operations_chain.h, строка 119 · prototype

```
rtc::OperationsChain::~OperationsChain()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023284"></a>

## rtc::OperationsChain::OperationsChain

Source/ThirdParty/WebRTC/5414/Include/rtc_base/operations_chain.h, строка 121 · prototype

```
rtc::OperationsChain::OperationsChain(const OperationsChain &)
```

Явное объявление · строки 121–121

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023285"></a>

## rtc::OperationsChain::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/operations_chain.h, строка 122 · prototype

```
OperationsChain & rtc::OperationsChain::operator =(const OperationsChain &)
```

Явное объявление · строки 122–122

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023286"></a>

## rtc::OperationsChain::SetOnChainEmptyCallback

Source/ThirdParty/WebRTC/5414/Include/rtc_base/operations_chain.h, строка 124 · prototype

```
void rtc::OperationsChain::SetOnChainEmptyCallback(std::function<void ()> on_chain_empty_callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023287"></a>

## rtc::OperationsChain::IsEmpty

Source/ThirdParty/WebRTC/5414/Include/rtc_base/operations_chain.h, строка 125 · prototype

```
bool rtc::OperationsChain::IsEmpty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023288"></a>

## rtc::OperationsChain::ChainOperation

Source/ThirdParty/WebRTC/5414/Include/rtc_base/operations_chain.h, строка 147 · function

```
void rtc::OperationsChain::ChainOperation(FunctorT && functor)
```

AST · строки 147–159

```
148 Вызывает RTC_DCHECK_RUN_ON(&sequence_checker_)
149 Вызывает chained_operations_.push( std::make_unique< rtc_operations_chain_internal::OperationWithFunctor<FunctorT>>( std::forward<FunctorT>(functor), CreateOperationsChainCallback()))
156 Если (chained_operations_.size() == 1)
157   Вызывает chained_operations_.front()->Run()
```

<a id="sym-2023289"></a>

## rtc::OperationsChain::CallbackHandle::CallbackHandle

Source/ThirdParty/WebRTC/5414/Include/rtc_base/operations_chain.h, строка 171 · prototype

```
rtc::OperationsChain::CallbackHandle::CallbackHandle(scoped_refptr<OperationsChain> operations_chain)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023290"></a>

## rtc::OperationsChain::CallbackHandle::~CallbackHandle

Source/ThirdParty/WebRTC/5414/Include/rtc_base/operations_chain.h, строка 172 · prototype

```
rtc::OperationsChain::CallbackHandle::~CallbackHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023291"></a>

## rtc::OperationsChain::CallbackHandle::CallbackHandle

Source/ThirdParty/WebRTC/5414/Include/rtc_base/operations_chain.h, строка 174 · prototype

```
rtc::OperationsChain::CallbackHandle::CallbackHandle(const CallbackHandle &)
```

Явное объявление · строки 174–174

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023292"></a>

## rtc::OperationsChain::CallbackHandle::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/operations_chain.h, строка 175 · prototype

```
CallbackHandle & rtc::OperationsChain::CallbackHandle::operator =(const CallbackHandle &)
```

Явное объявление · строки 175–175

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023293"></a>

## rtc::OperationsChain::CallbackHandle::OnOperationComplete

Source/ThirdParty/WebRTC/5414/Include/rtc_base/operations_chain.h, строка 177 · prototype

```
void rtc::OperationsChain::CallbackHandle::OnOperationComplete()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023294"></a>

## rtc::OperationsChain::OperationsChain

Source/ThirdParty/WebRTC/5414/Include/rtc_base/operations_chain.h, строка 186 · prototype

```
rtc::OperationsChain::OperationsChain()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023295"></a>

## rtc::OperationsChain::CreateOperationsChainCallback

Source/ThirdParty/WebRTC/5414/Include/rtc_base/operations_chain.h, строка 188 · prototype

```
std::function<void ()> rtc::OperationsChain::CreateOperationsChainCallback()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023296"></a>

## rtc::OperationsChain::OnOperationComplete

Source/ThirdParty/WebRTC/5414/Include/rtc_base/operations_chain.h, строка 189 · prototype

```
void rtc::OperationsChain::OnOperationComplete()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023297"></a>

## rtc::OperationsChain::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/operations_chain.h, строка 196 · prototype

```
std::queue<std::unique_ptr<rtc_operations_chain_internal::Operation>> chained_operations_ rtc::OperationsChain::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2023298"></a>

## rtc::OperationsChain::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/operations_chain.h, строка 198 · prototype

```
absl::optional<std::function<void ()>> on_chain_empty_callback_ rtc::OperationsChain::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2023299"></a>

## rtc::Dispatcher::~Dispatcher

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 52 · function

```
rtc::Dispatcher::~Dispatcher()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-2023300"></a>

## rtc::Dispatcher::GetRequestedEvents

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 53 · prototype

```
uint32_t rtc::Dispatcher::GetRequestedEvents()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023301"></a>

## rtc::Dispatcher::OnEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 54 · prototype

```
void rtc::Dispatcher::OnEvent(uint32_t ff,int err)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023302"></a>

## rtc::Dispatcher::GetWSAEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 56 · prototype

```
WSAEVENT rtc::Dispatcher::GetWSAEvent()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023303"></a>

## rtc::Dispatcher::GetSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 57 · prototype

```
SOCKET rtc::Dispatcher::GetSocket()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023304"></a>

## rtc::Dispatcher::CheckSignalClose

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 58 · prototype

```
bool rtc::Dispatcher::CheckSignalClose()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023305"></a>

## rtc::Dispatcher::GetDescriptor

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 60 · prototype

```
int rtc::Dispatcher::GetDescriptor()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023306"></a>

## rtc::Dispatcher::IsDescriptorClosed

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 61 · prototype

```
bool rtc::Dispatcher::IsDescriptorClosed()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023307"></a>

## rtc::PhysicalSocketServer::PhysicalSocketServer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 68 · prototype

```
rtc::PhysicalSocketServer::PhysicalSocketServer()
```

Вхождение вызова · строки 68–68

```
68 В теле другой функции вызывается PhysicalSocketServer(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2023308"></a>

## rtc::PhysicalSocketServer::CreateSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 72 · prototype

```
Socket * rtc::PhysicalSocketServer::CreateSocket(int family,int type)
```

Комментарий исходника

```
SocketFactory:
```

<a id="sym-2023309"></a>

## rtc::PhysicalSocketServer::WrapSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 75 · prototype

```
Socket * rtc::PhysicalSocketServer::WrapSocket(SOCKET s)
```

Комментарий исходника

```
Internal Factory for Accept (virtual so it can be overwritten in tests).
```

<a id="sym-2023310"></a>

## rtc::PhysicalSocketServer::Wait

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 78 · prototype

```
bool rtc::PhysicalSocketServer::Wait(webrtc::TimeDelta max_wait_duration,bool process_io)
```

Комментарий исходника

```
SocketServer:
```

<a id="sym-2023311"></a>

## rtc::PhysicalSocketServer::WakeUp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 79 · prototype

```
void rtc::PhysicalSocketServer::WakeUp()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023312"></a>

## rtc::PhysicalSocketServer::Add

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 81 · prototype

```
void rtc::PhysicalSocketServer::Add(Dispatcher * dispatcher)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023313"></a>

## rtc::PhysicalSocketServer::Remove

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 82 · prototype

```
void rtc::PhysicalSocketServer::Remove(Dispatcher * dispatcher)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023314"></a>

## rtc::PhysicalSocketServer::Update

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 83 · prototype

```
void rtc::PhysicalSocketServer::Update(Dispatcher * dispatcher)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023315"></a>

## rtc::PhysicalSocketServer::ToCmsWait

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 91 · prototype

```
int rtc::PhysicalSocketServer::ToCmsWait(webrtc::TimeDelta max_wait_duration)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023316"></a>

## rtc::PhysicalSocketServer::WaitSelect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 93 · prototype

```
bool rtc::PhysicalSocketServer::WaitSelect(int cmsWait,bool process_io)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023317"></a>

## rtc::PhysicalSocketServer::AddEpoll

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 96 · prototype

```
void rtc::PhysicalSocketServer::AddEpoll(Dispatcher * dispatcher,uint64_t key)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023318"></a>

## rtc::PhysicalSocketServer::RemoveEpoll

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 97 · prototype

```
void rtc::PhysicalSocketServer::RemoveEpoll(Dispatcher * dispatcher)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023319"></a>

## rtc::PhysicalSocketServer::UpdateEpoll

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 98 · prototype

```
void rtc::PhysicalSocketServer::UpdateEpoll(Dispatcher * dispatcher,uint64_t key)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023320"></a>

## rtc::PhysicalSocketServer::WaitEpoll

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 99 · prototype

```
bool rtc::PhysicalSocketServer::WaitEpoll(int cmsWait)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023321"></a>

## rtc::PhysicalSocketServer::WaitPoll

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 100 · prototype

```
bool rtc::PhysicalSocketServer::WaitPoll(int cmsWait,Dispatcher * dispatcher)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023322"></a>

## rtc::PhysicalSocketServer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 112 · prototype

```
uint64_t next_dispatcher_key_ rtc::PhysicalSocketServer::RTC_GUARDED_BY(crit_)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023323"></a>

## rtc::PhysicalSocketServer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 114 · prototype

```
std::unordered_map<uint64_t,Dispatcher * > dispatcher_by_key_ rtc::PhysicalSocketServer::RTC_GUARDED_BY(crit_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2023324"></a>

## rtc::PhysicalSocketServer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 117 · prototype

```
std::unordered_map<Dispatcher *,uint64_t> key_by_dispatcher_ rtc::PhysicalSocketServer::RTC_GUARDED_BY(crit_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2023325"></a>

## rtc::PhysicalSocket::PhysicalSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 138 · prototype

```
rtc::PhysicalSocket::PhysicalSocket(PhysicalSocketServer * ss,SOCKET s=INVALID_SOCKET)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023326"></a>

## rtc::PhysicalSocket::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 142 · prototype

```
bool rtc::PhysicalSocket::Create(int family,int type)
```

Комментарий исходника

```
Creates the underlying OS socket (same as the "socket" function).
```

<a id="sym-2023327"></a>

## rtc::PhysicalSocket::GetLocalAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 144 · prototype

```
SocketAddress rtc::PhysicalSocket::GetLocalAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023328"></a>

## rtc::PhysicalSocket::GetRemoteAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 145 · prototype

```
SocketAddress rtc::PhysicalSocket::GetRemoteAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023329"></a>

## rtc::PhysicalSocket::Bind

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 147 · prototype

```
int rtc::PhysicalSocket::Bind(const SocketAddress & bind_addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023330"></a>

## rtc::PhysicalSocket::Connect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 148 · prototype

```
int rtc::PhysicalSocket::Connect(const SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023331"></a>

## rtc::PhysicalSocket::GetError

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 150 · prototype

```
int rtc::PhysicalSocket::GetError() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023332"></a>

## rtc::PhysicalSocket::SetError

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 151 · prototype

```
void rtc::PhysicalSocket::SetError(int error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023333"></a>

## rtc::PhysicalSocket::GetState

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 153 · prototype

```
ConnState rtc::PhysicalSocket::GetState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023334"></a>

## rtc::PhysicalSocket::GetOption

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 155 · prototype

```
int rtc::PhysicalSocket::GetOption(Option opt,int * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023335"></a>

## rtc::PhysicalSocket::SetOption

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 156 · prototype

```
int rtc::PhysicalSocket::SetOption(Option opt,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023336"></a>

## rtc::PhysicalSocket::Send

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 158 · prototype

```
int rtc::PhysicalSocket::Send(const void * pv,size_t cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023337"></a>

## rtc::PhysicalSocket::SendTo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 159 · prototype

```
int rtc::PhysicalSocket::SendTo(const void * buffer,size_t length,const SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023338"></a>

## rtc::PhysicalSocket::Recv

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 163 · prototype

```
int rtc::PhysicalSocket::Recv(void * buffer,size_t length,int64_t * timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023339"></a>

## rtc::PhysicalSocket::RecvFrom

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 164 · prototype

```
int rtc::PhysicalSocket::RecvFrom(void * buffer,size_t length,SocketAddress * out_addr,int64_t * timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023340"></a>

## rtc::PhysicalSocket::Listen

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 169 · prototype

```
int rtc::PhysicalSocket::Listen(int backlog)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023341"></a>

## rtc::PhysicalSocket::Accept

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 170 · prototype

```
Socket * rtc::PhysicalSocket::Accept(SocketAddress * out_addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023342"></a>

## rtc::PhysicalSocket::Close

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 172 · prototype

```
int rtc::PhysicalSocket::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023343"></a>

## rtc::PhysicalSocket::socketserver

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 174 · function

```
SocketServer * rtc::PhysicalSocket::socketserver()
```

AST · строки 174–174

```
174 Возвращает ss_
```

<a id="sym-2023344"></a>

## rtc::PhysicalSocket::DoConnect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 177 · prototype

```
int rtc::PhysicalSocket::DoConnect(const SocketAddress & connect_addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023345"></a>

## rtc::PhysicalSocket::DoAccept

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 180 · prototype

```
SOCKET rtc::PhysicalSocket::DoAccept(SOCKET socket,sockaddr * addr,socklen_t * addrlen)
```

Комментарий исходника

```
Make virtual so ::accept can be overwritten in tests.
```

<a id="sym-2023346"></a>

## rtc::PhysicalSocket::DoSend

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 183 · prototype

```
int rtc::PhysicalSocket::DoSend(SOCKET socket,const char * buf,int len,int flags)
```

Комментарий исходника

```
Make virtual so ::send can be overwritten in tests.
```

<a id="sym-2023347"></a>

## rtc::PhysicalSocket::DoSendTo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 186 · prototype

```
int rtc::PhysicalSocket::DoSendTo(SOCKET socket,const char * buf,int len,int flags,const struct sockaddr * dest_addr,socklen_t addrlen)
```

Комментарий исходника

```
Make virtual so ::sendto can be overwritten in tests.
```

<a id="sym-2023348"></a>

## rtc::PhysicalSocket::DoReadFromSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 193 · prototype

```
int rtc::PhysicalSocket::DoReadFromSocket(void * buffer,size_t length,SocketAddress * out_addr,int64_t * timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023349"></a>

## rtc::PhysicalSocket::OnResolveResult

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 198 · prototype

```
void rtc::PhysicalSocket::OnResolveResult(AsyncResolverInterface * resolver)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023350"></a>

## rtc::PhysicalSocket::UpdateLastError

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 200 · prototype

```
void rtc::PhysicalSocket::UpdateLastError()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023351"></a>

## rtc::PhysicalSocket::MaybeRemapSendError

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 201 · prototype

```
void rtc::PhysicalSocket::MaybeRemapSendError()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023352"></a>

## rtc::PhysicalSocket::enabled_events

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 203 · function

```
uint8_t rtc::PhysicalSocket::enabled_events() const
```

AST · строки 203–203

```
203 Возвращает enabled_events_
```

<a id="sym-2023353"></a>

## rtc::PhysicalSocket::SetEnabledEvents

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 204 · prototype

```
void rtc::PhysicalSocket::SetEnabledEvents(uint8_t events)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023354"></a>

## rtc::PhysicalSocket::EnableEvents

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 205 · prototype

```
void rtc::PhysicalSocket::EnableEvents(uint8_t events)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023355"></a>

## rtc::PhysicalSocket::DisableEvents

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 206 · prototype

```
void rtc::PhysicalSocket::DisableEvents(uint8_t events)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023356"></a>

## rtc::PhysicalSocket::TranslateOption

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 208 · prototype

```
int rtc::PhysicalSocket::TranslateOption(Option opt,int * slevel,int * sopt)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023357"></a>

## rtc::PhysicalSocket::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 215 · prototype

```
int error_ rtc::PhysicalSocket::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2023358"></a>

## rtc::SocketDispatcher::SocketDispatcher

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 230 · prototype

```
rtc::SocketDispatcher::SocketDispatcher(PhysicalSocketServer * ss)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023359"></a>

## rtc::SocketDispatcher::SocketDispatcher

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 231 · prototype

```
rtc::SocketDispatcher::SocketDispatcher(SOCKET s,PhysicalSocketServer * ss)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023360"></a>

## rtc::SocketDispatcher::Initialize

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 234 · prototype

```
bool rtc::SocketDispatcher::Initialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023361"></a>

## rtc::SocketDispatcher::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 236 · prototype

```
bool rtc::SocketDispatcher::Create(int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023362"></a>

## rtc::SocketDispatcher::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 237 · prototype

```
bool rtc::SocketDispatcher::Create(int family,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023363"></a>

## rtc::SocketDispatcher::GetWSAEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 240 · prototype

```
WSAEVENT rtc::SocketDispatcher::GetWSAEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023364"></a>

## rtc::SocketDispatcher::GetSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 241 · prototype

```
SOCKET rtc::SocketDispatcher::GetSocket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023365"></a>

## rtc::SocketDispatcher::CheckSignalClose

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 242 · prototype

```
bool rtc::SocketDispatcher::CheckSignalClose()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023366"></a>

## rtc::SocketDispatcher::GetDescriptor

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 244 · prototype

```
int rtc::SocketDispatcher::GetDescriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023367"></a>

## rtc::SocketDispatcher::IsDescriptorClosed

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 245 · prototype

```
bool rtc::SocketDispatcher::IsDescriptorClosed()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023368"></a>

## rtc::SocketDispatcher::GetRequestedEvents

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 248 · prototype

```
uint32_t rtc::SocketDispatcher::GetRequestedEvents()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023369"></a>

## rtc::SocketDispatcher::OnEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 249 · prototype

```
void rtc::SocketDispatcher::OnEvent(uint32_t ff,int err)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023370"></a>

## rtc::SocketDispatcher::Close

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 251 · prototype

```
int rtc::SocketDispatcher::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023371"></a>

## rtc::SocketDispatcher::StartBatchedEventUpdates

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 255 · prototype

```
void rtc::SocketDispatcher::StartBatchedEventUpdates()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023372"></a>

## rtc::SocketDispatcher::FinishBatchedEventUpdates

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 256 · prototype

```
void rtc::SocketDispatcher::FinishBatchedEventUpdates()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023373"></a>

## rtc::SocketDispatcher::SetEnabledEvents

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 258 · prototype

```
void rtc::SocketDispatcher::SetEnabledEvents(uint8_t events)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023374"></a>

## rtc::SocketDispatcher::EnableEvents

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 259 · prototype

```
void rtc::SocketDispatcher::EnableEvents(uint8_t events)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023375"></a>

## rtc::SocketDispatcher::DisableEvents

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 260 · prototype

```
void rtc::SocketDispatcher::DisableEvents(uint8_t events)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023376"></a>

## rtc::SocketDispatcher::MaybeUpdateDispatcher

Source/ThirdParty/WebRTC/5414/Include/rtc_base/physical_socket_server.h, строка 271 · prototype

```
void rtc::SocketDispatcher::MaybeUpdateDispatcher(uint8_t old_events)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023377"></a>

## rtc::ThreadAttributes::SetPriority

Source/ThirdParty/WebRTC/5414/Include/rtc_base/platform_thread.h, строка 25 · function

```
ThreadAttributes & rtc::ThreadAttributes::SetPriority(ThreadPriority priority_param)
```

Границы Ctags · строки 25–28

```
26 Записывает в priority значение priority_param
27 Возвращает *this
```

<a id="sym-2023378"></a>

## rtc::PlatformThread::PlatformThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/platform_thread.h, строка 44 · prototype

```
rtc::PlatformThread::PlatformThread()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2023379"></a>

## rtc::PlatformThread::PlatformThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/platform_thread.h, строка 46 · prototype

```
rtc::PlatformThread::PlatformThread(const absl::string_view & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023380"></a>

## rtc::PlatformThread::PlatformThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/platform_thread.h, строка 47 · prototype

```
rtc::PlatformThread::PlatformThread(Handle handle,bool joinable,const absl::string_view & name,std::unique_ptr<PlatformThread> && personal_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023381"></a>

## rtc::PlatformThread::PlatformThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/platform_thread.h, строка 52 · prototype

```
rtc::PlatformThread::PlatformThread(PlatformThread && rhs)
```

Комментарий исходника

```
Moves `rhs` into this, storing an empty state in `rhs`.
TODO(bugs.webrtc.org/12727) Look into if default and move support can be
removed.
```

<a id="sym-2023382"></a>

## rtc::PlatformThread::PlatformThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/platform_thread.h, строка 55 · prototype

```
rtc::PlatformThread::PlatformThread(const PlatformThread &)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023383"></a>

## rtc::PlatformThread::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/platform_thread.h, строка 56 · prototype

```
PlatformThread & rtc::PlatformThread::operator =(const PlatformThread &)
```

Явное объявление · строки 56–56

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023384"></a>

## rtc::PlatformThread::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/platform_thread.h, строка 61 · prototype

```
PlatformThread & rtc::PlatformThread::operator =(PlatformThread && rhs)
```

Комментарий исходника

```
Moves `rhs` into this, storing an empty state in `rhs`.
TODO(bugs.webrtc.org/12727) Look into if default and move support can be
removed.
```

<a id="sym-2023385"></a>

## rtc::PlatformThread::~PlatformThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/platform_thread.h, строка 66 · prototype

```
rtc::PlatformThread::~PlatformThread()
```

Комментарий исходника

```
For a PlatformThread that's been spawned joinable, the destructor suspends
the calling thread until the created thread exits unless the thread has
already exited.
```

<a id="sym-2023386"></a>

## rtc::PlatformThread::name

Source/ThirdParty/WebRTC/5414/Include/rtc_base/platform_thread.h, строка 69 · function

```
const std::string & rtc::PlatformThread::name() const
```

Границы Ctags · строки 69–69

```
69 Возвращает name_
```

<a id="sym-2023387"></a>

## rtc::PlatformThread::Finalize

Source/ThirdParty/WebRTC/5414/Include/rtc_base/platform_thread.h, строка 76 · prototype

```
void rtc::PlatformThread::Finalize()
```

Комментарий исходника

```
Finalizes any allocated resources.
For a PlatformThread that's been spawned joinable, Finalize() suspends
the calling thread until the created thread exits unless the thread has
already exited.
empty() returns true after completion.
```

<a id="sym-2023388"></a>

## rtc::PlatformThread::empty

Source/ThirdParty/WebRTC/5414/Include/rtc_base/platform_thread.h, строка 79 · function

```
bool rtc::PlatformThread::empty() const
```

AST · строки 79–79

```
79 Возвращает !handle_.has_value()
```

<a id="sym-2023389"></a>

## rtc::PlatformThread::SpawnJoinable

Source/ThirdParty/WebRTC/5414/Include/rtc_base/platform_thread.h, строка 83 · prototype

```
PlatformThread rtc::PlatformThread::SpawnJoinable(std::function<void ()> thread_function,absl::string_view name,ThreadAttributes attributes=ThreadAttributes ())
```

Комментарий исходника

```
Creates a started joinable thread which will be joined when the returned
PlatformThread destructs or Finalize() is called.
```

<a id="sym-2023390"></a>

## rtc::PlatformThread::SpawnDetached

Source/ThirdParty/WebRTC/5414/Include/rtc_base/platform_thread.h, строка 90 · prototype

```
PlatformThread rtc::PlatformThread::SpawnDetached(std::function<void ()> thread_function,absl::string_view name,ThreadAttributes attributes=ThreadAttributes (),bool is_joinable_thread_check=true)
```

Комментарий исходника

```
Creates a started detached thread. The caller has to use external
synchronization as nothing is provided by the PlatformThread construct.
```

<a id="sym-2023391"></a>

## rtc::PlatformThread::GetHandle

Source/ThirdParty/WebRTC/5414/Include/rtc_base/platform_thread.h, строка 97 · prototype

```
absl::optional<Handle> rtc::PlatformThread::GetHandle() const
```

Комментарий исходника

```
Returns the base platform thread handle of this thread.
```

<a id="sym-2023392"></a>

## rtc::PlatformThread::QueueAPC

Source/ThirdParty/WebRTC/5414/Include/rtc_base/platform_thread.h, строка 101 · prototype

```
bool rtc::PlatformThread::QueueAPC(PAPCFUNC apc_function,ULONG_PTR data)
```

Комментарий исходника

```
Queue a Windows APC function that runs when the thread is alertable.
```

<a id="sym-2023393"></a>

## rtc::PlatformThread::SpawnThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/platform_thread.h, строка 105 · prototype

```
PlatformThread rtc::PlatformThread::SpawnThread(std::function<void ()> thread_function,absl::string_view name,ThreadAttributes attributes,bool joinable,bool is_joinable_thread_check=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023394"></a>

## rtc::PlatformThreadHelper::Initialize

Source/ThirdParty/WebRTC/5414/Include/rtc_base/platform_thread_helper.h, строка 21 · prototype

```
bool rtc::PlatformThreadHelper::Initialize(SetCurrentThreadAffinityMaskCallback callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023395"></a>

## rtc::PlatformThreadHelper::Shutdown

Source/ThirdParty/WebRTC/5414/Include/rtc_base/platform_thread_helper.h, строка 22 · prototype

```
void rtc::PlatformThreadHelper::Shutdown()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023396"></a>

## rtc::PlatformThreadHelper::SetCurrentThreadAffinityMask

Source/ThirdParty/WebRTC/5414/Include/rtc_base/platform_thread_helper.h, строка 24 · prototype

```
bool rtc::PlatformThreadHelper::SetCurrentThreadAffinityMask(ThreadAffinityMask affinity_mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023397"></a>

## rtc::CurrentThreadId

Source/ThirdParty/WebRTC/5414/Include/rtc_base/platform_thread_types.h, строка 49 · prototype

```
PlatformThreadId rtc::CurrentThreadId()
```

Комментарий исходника

```
Retrieve the ID of the current thread.
```

<a id="sym-2023398"></a>

## rtc::CurrentThreadRef

Source/ThirdParty/WebRTC/5414/Include/rtc_base/platform_thread_types.h, строка 54 · prototype

```
PlatformThreadRef rtc::CurrentThreadRef()
```

Комментарий исходника

```
Retrieves a reference to the current thread. On Windows, this is the same
as CurrentThreadId. On other platforms it's the pthread_t returned by
pthread_self().
```

<a id="sym-2023399"></a>

## rtc::IsThreadRefEqual

Source/ThirdParty/WebRTC/5414/Include/rtc_base/platform_thread_types.h, строка 57 · prototype

```
bool rtc::IsThreadRefEqual(const PlatformThreadRef & a,const PlatformThreadRef & b)
```

Комментарий исходника

```
Compares two thread identifiers for equality.
```

<a id="sym-2023400"></a>

## rtc::SetCurrentThreadName

Source/ThirdParty/WebRTC/5414/Include/rtc_base/platform_thread_types.h, строка 60 · prototype

```
void rtc::SetCurrentThreadName(const char * name)
```

Комментарий исходника

```
Sets the current thread name.
```

<a id="sym-2023401"></a>

## rtc::GetCurrentThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/platform_thread_types.h, строка 86 · prototype

```
ThreadHandle rtc::GetCurrentThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023402"></a>

## rtc::SetThreadPriority

Source/ThirdParty/WebRTC/5414/Include/rtc_base/platform_thread_types.h, строка 89 · prototype

```
bool rtc::SetThreadPriority(const ThreadHandle & thread_handle,ThreadPriority thread_priority)
```

Комментарий исходника

```
Sets the thread priority.
```

<a id="sym-2023403"></a>

## rtc::ProxyToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_info.h, строка 22 · prototype

```
const char * rtc::ProxyToString(ProxyType proxy)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023404"></a>

## rtc::ProxyInfo::ProxyInfo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_info.h, строка 33 · prototype

```
rtc::ProxyInfo::ProxyInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023405"></a>

## rtc::ProxyInfo::~ProxyInfo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_info.h, строка 34 · prototype

```
rtc::ProxyInfo::~ProxyInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023406"></a>

## rtc::ProxyBinding::ProxyBinding

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_server.h, строка 36 · prototype

```
rtc::ProxyBinding::ProxyBinding(AsyncProxyServerSocket * in_socket,Socket * out_socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023407"></a>

## rtc::ProxyBinding::ProxyBinding

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_server.h, строка 39 · prototype

```
rtc::ProxyBinding::ProxyBinding(const ProxyBinding &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023408"></a>

## rtc::ProxyBinding::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_server.h, строка 40 · prototype

```
ProxyBinding & rtc::ProxyBinding::operator =(const ProxyBinding &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023409"></a>

## rtc::ProxyBinding::OnConnectRequest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_server.h, строка 45 · prototype

```
void rtc::ProxyBinding::OnConnectRequest(AsyncProxyServerSocket * socket,const SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023410"></a>

## rtc::ProxyBinding::OnInternalRead

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_server.h, строка 47 · prototype

```
void rtc::ProxyBinding::OnInternalRead(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023411"></a>

## rtc::ProxyBinding::OnInternalWrite

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_server.h, строка 48 · prototype

```
void rtc::ProxyBinding::OnInternalWrite(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023412"></a>

## rtc::ProxyBinding::OnInternalClose

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_server.h, строка 49 · prototype

```
void rtc::ProxyBinding::OnInternalClose(Socket * socket,int err)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023413"></a>

## rtc::ProxyBinding::OnExternalConnect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_server.h, строка 50 · prototype

```
void rtc::ProxyBinding::OnExternalConnect(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023414"></a>

## rtc::ProxyBinding::OnExternalRead

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_server.h, строка 51 · prototype

```
void rtc::ProxyBinding::OnExternalRead(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023415"></a>

## rtc::ProxyBinding::OnExternalWrite

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_server.h, строка 52 · prototype

```
void rtc::ProxyBinding::OnExternalWrite(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023416"></a>

## rtc::ProxyBinding::OnExternalClose

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_server.h, строка 53 · prototype

```
void rtc::ProxyBinding::OnExternalClose(Socket * socket,int err)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023417"></a>

## rtc::ProxyBinding::Read

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_server.h, строка 55 · prototype

```
void rtc::ProxyBinding::Read(Socket * socket,FifoBuffer * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023418"></a>

## rtc::ProxyBinding::Write

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_server.h, строка 56 · prototype

```
void rtc::ProxyBinding::Write(Socket * socket,FifoBuffer * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023419"></a>

## rtc::ProxyBinding::Destroy

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_server.h, строка 57 · prototype

```
void rtc::ProxyBinding::Destroy()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023420"></a>

## rtc::ProxyServer::ProxyServer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_server.h, строка 69 · prototype

```
rtc::ProxyServer::ProxyServer(SocketFactory * int_factory,const SocketAddress & int_addr,SocketFactory * ext_factory,const SocketAddress & ext_ip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023421"></a>

## rtc::ProxyServer::ProxyServer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_server.h, строка 75 · prototype

```
rtc::ProxyServer::ProxyServer(const ProxyServer &)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023422"></a>

## rtc::ProxyServer::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_server.h, строка 76 · prototype

```
ProxyServer & rtc::ProxyServer::operator =(const ProxyServer &)
```

Явное объявление · строки 76–76

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023423"></a>

## rtc::ProxyServer::GetServerAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_server.h, строка 79 · prototype

```
SocketAddress rtc::ProxyServer::GetServerAddress()
```

Комментарий исходника

```
Returns the address to which the proxy server is bound
```

<a id="sym-2023424"></a>

## rtc::ProxyServer::OnAcceptEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_server.h, строка 82 · prototype

```
void rtc::ProxyServer::OnAcceptEvent(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023425"></a>

## rtc::ProxyServer::WrapSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_server.h, строка 83 · prototype

```
AsyncProxyServerSocket * rtc::ProxyServer::WrapSocket(Socket * socket)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023426"></a>

## rtc::SocksProxyServer::SocksProxyServer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_server.h, строка 95 · function

```
rtc::SocksProxyServer::SocksProxyServer(SocketFactory * int_factory,const SocketAddress & int_addr,SocketFactory * ext_factory,const SocketAddress & ext_ip)
```

AST · строки 95–99

```
99 Инициализирует — : ProxyServer(int_factory, int_addr, ext_factory, ext_ip)
99 Пустое тело функции.
```

<a id="sym-2023427"></a>

## rtc::SocksProxyServer::SocksProxyServer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_server.h, строка 101 · prototype

```
rtc::SocksProxyServer::SocksProxyServer(const SocksProxyServer &)
```

Явное объявление · строки 101–101

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023428"></a>

## rtc::SocksProxyServer::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_server.h, строка 102 · prototype

```
SocksProxyServer & rtc::SocksProxyServer::operator =(const SocksProxyServer &)
```

Явное объявление · строки 102–102

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023429"></a>

## rtc::SocksProxyServer::WrapSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/proxy_server.h, строка 105 · prototype

```
AsyncProxyServerSocket * rtc::SocksProxyServer::WrapSocket(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023430"></a>

## rtc::RaceChecker::RaceChecker

Source/ThirdParty/WebRTC/5414/Include/rtc_base/race_checker.h, строка 29 · prototype

```
rtc::RaceChecker::RaceChecker()
```

Вхождение вызова · строки 29–29

```
29 В теле другой функции вызывается RaceChecker(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2023431"></a>

## rtc::RaceChecker::Acquire

Source/ThirdParty/WebRTC/5414/Include/rtc_base/race_checker.h, строка 32 · prototype

```
bool rtc::RaceChecker::Acquire() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023432"></a>

## rtc::RaceChecker::Release

Source/ThirdParty/WebRTC/5414/Include/rtc_base/race_checker.h, строка 33 · prototype

```
void rtc::RaceChecker::Release() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023433"></a>

## rtc::internal::RaceCheckerScope::RTC_EXCLUSIVE_LOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/rtc_base/race_checker.h, строка 44 · prototype

```
const RaceChecker * race_checker rtc::internal::RaceCheckerScope::RTC_EXCLUSIVE_LOCK_FUNCTION(race_checker)
```

[Одноимённые определения макроса](macros.md#macro-1749)

<a id="sym-2023434"></a>

## rtc::internal::RaceCheckerScope::RaceDetected

Source/ThirdParty/WebRTC/5414/Include/rtc_base/race_checker.h, строка 46 · prototype

```
bool rtc::internal::RaceCheckerScope::RaceDetected() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023435"></a>

## rtc::internal::RaceCheckerScope::RTC_UNLOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/rtc_base/race_checker.h, строка 47 · prototype

```
~RaceCheckerScope () rtc::internal::RaceCheckerScope::RTC_UNLOCK_FUNCTION()
```

[Одноимённые определения макроса](macros.md#macro-1755)

<a id="sym-2023436"></a>

## rtc::internal::RaceCheckerScopeDoNothing::RTC_EXCLUSIVE_LOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/rtc_base/race_checker.h, строка 57 · function

```
const RaceChecker * race_checker rtc::internal::RaceCheckerScopeDoNothing::RTC_EXCLUSIVE_LOCK_FUNCTION(race_checker)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-2023437"></a>

## rtc::internal::RaceCheckerScopeDoNothing::RTC_UNLOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/rtc_base/race_checker.h, строка 59 · function

```
~RaceCheckerScopeDoNothing () rtc::internal::RaceCheckerScopeDoNothing::RTC_UNLOCK_FUNCTION()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-2023438"></a>

## webrtc::Random::Random

Source/ThirdParty/WebRTC/5414/Include/rtc_base/random.h, строка 35 · prototype

```
webrtc::Random::Random(uint64_t seed)
```

Комментарий исходника

```
TODO(tommi): Change this so that the seed can be initialized internally,
e.g. by offering two ways of constructing or offer a static method that
returns a seed that's suitable for initialization.
The problem now is that callers are calling clock_->TimeInMicroseconds()
which calls TickTime::Now().Ticks(), which can return a very low value on
Mac and can result in a seed of 0 after conversion to microseconds.
Besides the quality of the random seed being poor, this also requires
the client to take on extra dependencies to generate a seed.
If we go for a static seed generator in Random, we can use something from
webrtc/rtc_base and make sure that it works the same way across platforms.
See also discussion here: https://codereview.webrtc.org/1623543002/
```

<a id="sym-2023439"></a>

## webrtc::Random::Random

Source/ThirdParty/WebRTC/5414/Include/rtc_base/random.h, строка 37 · prototype

```
webrtc::Random::Random()
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023440"></a>

## webrtc::Random::Random

Source/ThirdParty/WebRTC/5414/Include/rtc_base/random.h, строка 38 · prototype

```
webrtc::Random::Random(const Random &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023441"></a>

## webrtc::Random::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/random.h, строка 39 · prototype

```
Random & webrtc::Random::operator =(const Random &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023442"></a>

## webrtc::Random::Rand

Source/ThirdParty/WebRTC/5414/Include/rtc_base/random.h, строка 44 · function

```
T webrtc::Random::Rand()
```

AST · строки 44–51

```
45 Операция — static_assert(std::numeric_limits<T>::is_integer && std::numeric_limits<T>::radix == 2 && std::numeric_limits<T>::digits <= 32, "Rand is only supported for built-in integer types that are " "32 bits or smaller.");
50 Возвращает static_cast<T>(NextOutput())
```

<a id="sym-2023443"></a>

## webrtc::Random::Rand

Source/ThirdParty/WebRTC/5414/Include/rtc_base/random.h, строка 54 · prototype

```
uint32_t webrtc::Random::Rand(uint32_t t)
```

Комментарий исходника

```
Uniformly distributed pseudo-random number in the interval [0, t].
```

<a id="sym-2023444"></a>

## webrtc::Random::Rand

Source/ThirdParty/WebRTC/5414/Include/rtc_base/random.h, строка 57 · prototype

```
uint32_t webrtc::Random::Rand(uint32_t low,uint32_t high)
```

Комментарий исходника

```
Uniformly distributed pseudo-random number in the interval [low, high].
```

<a id="sym-2023445"></a>

## webrtc::Random::Rand

Source/ThirdParty/WebRTC/5414/Include/rtc_base/random.h, строка 60 · prototype

```
int32_t webrtc::Random::Rand(int32_t low,int32_t high)
```

Комментарий исходника

```
Uniformly distributed pseudo-random number in the interval [low, high].
```

<a id="sym-2023446"></a>

## webrtc::Random::Gaussian

Source/ThirdParty/WebRTC/5414/Include/rtc_base/random.h, строка 63 · prototype

```
double webrtc::Random::Gaussian(double mean,double standard_deviation)
```

Комментарий исходника

```
Normal Distribution.
```

<a id="sym-2023447"></a>

## webrtc::Random::Exponential

Source/ThirdParty/WebRTC/5414/Include/rtc_base/random.h, строка 66 · prototype

```
double webrtc::Random::Exponential(double lambda)
```

Комментарий исходника

```
Exponential Distribution.
```

<a id="sym-2023448"></a>

## webrtc::Random::NextOutput

Source/ThirdParty/WebRTC/5414/Include/rtc_base/random.h, строка 71 · function

```
uint64_t webrtc::Random::NextOutput()
```

AST · строки 71–77

```
72 Обновляет state_ операцией ^= с state_ >> 12
73 Обновляет state_ операцией ^= с state_ << 25
74 Обновляет state_ операцией ^= с state_ >> 27
75 Вызывает RTC_DCHECK(state_ != 0x0ULL)
76 Возвращает state_ * 2685821657736338717ull
```

<a id="sym-2023449"></a>

## webrtc::Random::Rand

Source/ThirdParty/WebRTC/5414/Include/rtc_base/random.h, строка 84 · prototype

```
float webrtc::Random::Rand()
```

Комментарий исходника

```
Return pseudo-random number in the interval [0.0, 1.0).
```

<a id="sym-2023450"></a>

## webrtc::Random::Rand

Source/ThirdParty/WebRTC/5414/Include/rtc_base/random.h, строка 88 · prototype

```
double webrtc::Random::Rand()
```

Комментарий исходника

```
Return pseudo-random number in the interval [0.0, 1.0).
```

<a id="sym-2023451"></a>

## webrtc::Random::Rand

Source/ThirdParty/WebRTC/5414/Include/rtc_base/random.h, строка 92 · prototype

```
bool webrtc::Random::Rand()
```

Комментарий исходника

```
Return pseudo-random boolean value.
```

<a id="sym-2023452"></a>

## webrtc::RateLimiter::RateLimiter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_limiter.h, строка 30 · prototype

```
webrtc::RateLimiter::RateLimiter(Clock * clock,int64_t max_window_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023453"></a>

## webrtc::RateLimiter::RateLimiter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_limiter.h, строка 32 · prototype

```
webrtc::RateLimiter::RateLimiter()
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023454"></a>

## webrtc::RateLimiter::RateLimiter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_limiter.h, строка 33 · prototype

```
webrtc::RateLimiter::RateLimiter(const RateLimiter &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023455"></a>

## webrtc::RateLimiter::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_limiter.h, строка 34 · prototype

```
RateLimiter & webrtc::RateLimiter::operator =(const RateLimiter &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023456"></a>

## webrtc::RateLimiter::~RateLimiter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_limiter.h, строка 36 · prototype

```
webrtc::RateLimiter::~RateLimiter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023457"></a>

## webrtc::RateLimiter::TryUseRate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_limiter.h, строка 40 · prototype

```
bool webrtc::RateLimiter::TryUseRate(size_t packet_size_bytes)
```

Комментарий исходника

```
Try to use rate to send bytes. Returns true on success and if so updates
current rate.
```

<a id="sym-2023458"></a>

## webrtc::RateLimiter::SetMaxRate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_limiter.h, строка 43 · prototype

```
void webrtc::RateLimiter::SetMaxRate(uint32_t max_rate_bps)
```

Комментарий исходника

```
Set the maximum bitrate, in bps, that this limiter allows to send.
```

<a id="sym-2023459"></a>

## webrtc::RateLimiter::SetWindowSize

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_limiter.h, строка 48 · prototype

```
bool webrtc::RateLimiter::SetWindowSize(int64_t window_size_ms)
```

Комментарий исходника

```
Set the window size over which to measure the current bitrate.
For example, irt retransmissions, this is typically the RTT.
Returns true on success and false if window_size_ms is out of range.
```

<a id="sym-2023460"></a>

## webrtc::RateLimiter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_limiter.h, строка 53 · prototype

```
RateStatistics current_rate_ webrtc::RateLimiter::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2023461"></a>

## webrtc::RateLimiter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_limiter.h, строка 54 · prototype

```
int64_t window_size_ms_ webrtc::RateLimiter::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2023462"></a>

## webrtc::RateLimiter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_limiter.h, строка 55 · prototype

```
uint32_t max_rate_bps_ webrtc::RateLimiter::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2023463"></a>

## webrtc::RateStatistics::RateStatistics

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_statistics.h, строка 45 · prototype

```
webrtc::RateStatistics::RateStatistics(int64_t max_window_size_ms,float scale)
```

Комментарий исходника

```
max_window_size_ms = Maximum window size in ms for the rate estimation.
Initial window size is set to this, but may be changed
to something lower by calling SetWindowSize().
scale = coefficient to convert counts/ms to desired unit
ex: kBpsScale (8000) for bits/s if count represents bytes.
```

<a id="sym-2023464"></a>

## webrtc::RateStatistics::RateStatistics

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_statistics.h, строка 47 · prototype

```
webrtc::RateStatistics::RateStatistics(const RateStatistics & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023465"></a>

## webrtc::RateStatistics::RateStatistics

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_statistics.h, строка 49 · prototype

```
webrtc::RateStatistics::RateStatistics(RateStatistics && other)
```

Вхождение вызова · строки 49–49

```
49 В теле другой функции вызывается RateStatistics(RateStatistics&& other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2023466"></a>

## webrtc::RateStatistics::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_statistics.h, строка 51 · prototype

```
RateStatistics & webrtc::RateStatistics::operator =(RateStatistics && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023467"></a>

## webrtc::RateStatistics::~RateStatistics

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_statistics.h, строка 53 · prototype

```
webrtc::RateStatistics::~RateStatistics()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023468"></a>

## webrtc::RateStatistics::Reset

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_statistics.h, строка 56 · prototype

```
void webrtc::RateStatistics::Reset()
```

Комментарий исходника

```
Reset instance to original state.
```

<a id="sym-2023469"></a>

## webrtc::RateStatistics::Update

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_statistics.h, строка 59 · prototype

```
void webrtc::RateStatistics::Update(int64_t count,int64_t now_ms)
```

Комментарий исходника

```
Update rate with a new data point, moving averaging window as needed.
```

<a id="sym-2023470"></a>

## webrtc::RateStatistics::Rate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_statistics.h, строка 67 · prototype

```
absl::optional<int64_t> webrtc::RateStatistics::Rate(int64_t now_ms) const
```

Комментарий исходника

```
Note that despite this being a const method, it still updates the internal
state (moves averaging window), but it doesn't make any alterations that
are observable from the other methods, as long as supplied timestamps are
from a monotonic clock. Ie, it doesn't matter if this call moves the
window, since any subsequent call to Update or Rate would still have moved
the window as much or more.
```

<a id="sym-2023471"></a>

## webrtc::RateStatistics::SetWindowSize

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_statistics.h, строка 71 · prototype

```
bool webrtc::RateStatistics::SetWindowSize(int64_t window_size_ms,int64_t now_ms)
```

Комментарий исходника

```
Update the size of the averaging window. The maximum allowed value for
window_size_ms is max_window_size_ms as supplied in the constructor.
```

<a id="sym-2023472"></a>

## webrtc::RateStatistics::EraseOld

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_statistics.h, строка 74 · prototype

```
void webrtc::RateStatistics::EraseOld(int64_t now_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023473"></a>

## webrtc::RateStatistics::Bucket::Bucket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_statistics.h, строка 77 · prototype

```
webrtc::RateStatistics::Bucket::Bucket(int64_t timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023474"></a>

## rtc::RateTracker::RateTracker

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_tracker.h, строка 24 · prototype

```
rtc::RateTracker::RateTracker(int64_t bucket_milliseconds,size_t bucket_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023475"></a>

## rtc::RateTracker::~RateTracker

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_tracker.h, строка 25 · prototype

```
rtc::RateTracker::~RateTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023476"></a>

## rtc::RateTracker::ComputeRateForInterval

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_tracker.h, строка 30 · prototype

```
double rtc::RateTracker::ComputeRateForInterval(int64_t interval_milliseconds) const
```

Комментарий исходника

```
Computes the average rate over the most recent interval_milliseconds,
or if the first sample was added within this period, computes the rate
since the first sample was added.
```

<a id="sym-2023477"></a>

## rtc::RateTracker::ComputeRate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_tracker.h, строка 34 · function

```
double rtc::RateTracker::ComputeRate() const
```

AST · строки 34–37

```
35 Возвращает ComputeRateForInterval(bucket_milliseconds_ * static_cast<int64_t>(bucket_count_))
```

<a id="sym-2023478"></a>

## rtc::RateTracker::ComputeTotalRate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_tracker.h, строка 41 · prototype

```
double rtc::RateTracker::ComputeTotalRate() const
```

Комментарий исходника

```
Computes the average rate since the first sample was added to the
rate tracker.
```

<a id="sym-2023479"></a>

## rtc::RateTracker::TotalSampleCount

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_tracker.h, строка 44 · prototype

```
int64_t rtc::RateTracker::TotalSampleCount() const
```

Комментарий исходника

```
The total number of samples added.
```

<a id="sym-2023480"></a>

## rtc::RateTracker::AddSamples

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_tracker.h, строка 48 · prototype

```
void rtc::RateTracker::AddSamples(int64_t sample_count)
```

Комментарий исходника

```
Reads the current time in order to determine the appropriate bucket for
these samples, and increments the count for that bucket by sample_count.
```

<a id="sym-2023481"></a>

## rtc::RateTracker::AddSamplesAtTime

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_tracker.h, строка 51 · prototype

```
void rtc::RateTracker::AddSamplesAtTime(int64_t current_time_ms,int64_t sample_count)
```

Комментарий исходника

```
Increment count for bucket at `current_time_ms`.
```

<a id="sym-2023482"></a>

## rtc::RateTracker::Time

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_tracker.h, строка 55 · prototype

```
int64_t rtc::RateTracker::Time() const
```

Комментарий исходника

```
overrideable for tests
```

<a id="sym-2023483"></a>

## rtc::RateTracker::EnsureInitialized

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_tracker.h, строка 58 · prototype

```
void rtc::RateTracker::EnsureInitialized()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023484"></a>

## rtc::RateTracker::NextBucketIndex

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rate_tracker.h, строка 59 · prototype

```
size_t rtc::RateTracker::NextBucketIndex(size_t bucket_index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023485"></a>

## rtc::RefCountInterface::AddRef

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ref_count.h, строка 56 · prototype

```
void rtc::RefCountInterface::AddRef() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023486"></a>

## rtc::RefCountInterface::Release

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ref_count.h, строка 57 · prototype

```
RefCountReleaseStatus rtc::RefCountInterface::Release() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023487"></a>

## rtc::RefCountInterface::~RefCountInterface

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ref_count.h, строка 62 · function

```
rtc::RefCountInterface::~RefCountInterface()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-2023488"></a>

## rtc::RefCountedObject::RefCountedObject

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ref_counted_object.h, строка 22 · function

```
rtc::RefCountedObject::RefCountedObject()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-2023489"></a>

## rtc::RefCountedObject::RefCountedObject

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ref_counted_object.h, строка 24 · prototype

```
rtc::RefCountedObject::RefCountedObject(const RefCountedObject &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023490"></a>

## rtc::RefCountedObject::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ref_counted_object.h, строка 25 · prototype

```
RefCountedObject & rtc::RefCountedObject::operator =(const RefCountedObject &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023491"></a>

## rtc::RefCountedObject::RefCountedObject

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ref_counted_object.h, строка 28 · function

```
rtc::RefCountedObject::RefCountedObject(P0 && p0)
```

AST · строки 28–28

```
28 Инициализирует — : T(std::forward<P0>(p0))
28 Пустое тело функции.
```

<a id="sym-2023492"></a>

## rtc::RefCountedObject::RefCountedObject

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ref_counted_object.h, строка 31 · function

```
rtc::RefCountedObject::RefCountedObject(P0 && p0,P1 && p1,Args &&...args)
```

AST · строки 31–34

```
32 Инициализирует — : T(std::forward<P0>(p0), std::forward<P1>(p1), std::forward<Args>(args)...)
34 Пустое тело функции.
```

<a id="sym-2023493"></a>

## rtc::RefCountedObject::AddRef

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ref_counted_object.h, строка 36 · function

```
void rtc::RefCountedObject::AddRef() const
```

Передаёт управление ref_count_.IncRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–36

```
36 Вызывает ref_count_.IncRef()
```

<a id="sym-2023494"></a>

## rtc::RefCountedObject::Release

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ref_counted_object.h, строка 38 · function

```
RefCountReleaseStatus rtc::RefCountedObject::Release() const
```

AST · строки 38–44

```
39 Объявляет — const auto status = ref_count_.DecRef();
40 Если (status == RefCountReleaseStatus::kDroppedLastRef)
41   Операция — delete this
43 Возвращает status
```

<a id="sym-2023495"></a>

## rtc::RefCountedObject::HasOneRef

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ref_counted_object.h, строка 52 · function

```
bool rtc::RefCountedObject::HasOneRef() const
```

Возвращает результат ref_count_.HasOneRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает ref_count_.HasOneRef()
```

<a id="sym-2023496"></a>

## rtc::RefCountedObject::~RefCountedObject

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ref_counted_object.h, строка 55 · function

```
rtc::RefCountedObject::~RefCountedObject()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-2023497"></a>

## rtc::FinalRefCountedObject::FinalRefCountedObject

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ref_counted_object.h, строка 67 · function

```
rtc::FinalRefCountedObject::FinalRefCountedObject(T && other)
```

AST · строки 67–67

```
67 Инициализирует — : T(std::move(other))
67 Пустое тело функции.
```

<a id="sym-2023498"></a>

## rtc::FinalRefCountedObject::FinalRefCountedObject

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ref_counted_object.h, строка 68 · prototype

```
rtc::FinalRefCountedObject::FinalRefCountedObject(const FinalRefCountedObject &)
```

Явное объявление · строки 68–68

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023499"></a>

## rtc::FinalRefCountedObject::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ref_counted_object.h, строка 69 · prototype

```
FinalRefCountedObject & rtc::FinalRefCountedObject::operator =(const FinalRefCountedObject &)
```

Явное объявление · строки 69–69

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023500"></a>

## rtc::FinalRefCountedObject::AddRef

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ref_counted_object.h, строка 71 · function

```
void rtc::FinalRefCountedObject::AddRef() const
```

Передаёт управление ref_count_.IncRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 71–71

```
71 Вызывает ref_count_.IncRef()
```

<a id="sym-2023501"></a>

## rtc::FinalRefCountedObject::Release

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ref_counted_object.h, строка 72 · function

```
RefCountReleaseStatus rtc::FinalRefCountedObject::Release() const
```

AST · строки 72–78

```
73 Объявляет — const auto status = ref_count_.DecRef();
74 Если (status == RefCountReleaseStatus::kDroppedLastRef)
75   Операция — delete this
77 Возвращает status
```

<a id="sym-2023502"></a>

## rtc::FinalRefCountedObject::HasOneRef

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ref_counted_object.h, строка 79 · function

```
bool rtc::FinalRefCountedObject::HasOneRef() const
```

Возвращает результат ref_count_.HasOneRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает ref_count_.HasOneRef()
```

<a id="sym-2023503"></a>

## rtc::FinalRefCountedObject::~FinalRefCountedObject

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ref_counted_object.h, строка 82 · prototype

```
rtc::FinalRefCountedObject::~FinalRefCountedObject()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2023504"></a>

## webrtc::webrtc_impl::RefCounter::RefCounter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ref_counter.h, строка 22 · function

```
webrtc::webrtc_impl::RefCounter::RefCounter(int ref_count)
```

AST · строки 22–22

```
22 Инициализирует — : ref_count_(ref_count)
22 Пустое тело функции.
```

<a id="sym-2023505"></a>

## webrtc::webrtc_impl::RefCounter::RefCounter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ref_counter.h, строка 23 · prototype

```
webrtc::webrtc_impl::RefCounter::RefCounter()
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023506"></a>

## webrtc::webrtc_impl::RefCounter::IncRef

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ref_counter.h, строка 25 · function

```
void webrtc::webrtc_impl::RefCounter::IncRef()
```

Передаёт управление ref_count_.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 25–30

```
29 Вызывает ref_count_.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-2023507"></a>

## webrtc::webrtc_impl::RefCounter::DecRef

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ref_counter.h, строка 37 · function

```
rtc::RefCountReleaseStatus webrtc::webrtc_impl::RefCounter::DecRef()
```

AST · строки 37–52

```
47 Объявляет — int ref_count_after_subtract = ref_count_.fetch_sub(1, std::memory_order_acq_rel) - 1;
49 Возвращает ref_count_after_subtract == 0 ? rtc::RefCountReleaseStatus::kDroppedLastRef : rtc::RefCountReleaseStatus::kOtherRefsRemained
```

<a id="sym-2023508"></a>

## webrtc::webrtc_impl::RefCounter::HasOneRef

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ref_counter.h, строка 60 · function

```
bool webrtc::webrtc_impl::RefCounter::HasOneRef() const
```

AST · строки 60–66

```
65 Возвращает ref_count_.load(std::memory_order_acquire) == 1
```

<a id="sym-2023509"></a>

## rtc::RollingAccumulator::RollingAccumulator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rolling_accumulator.h, строка 31 · function

```
rtc::RollingAccumulator::RollingAccumulator(size_t max_count)
```

AST · строки 31–34

```
31 Инициализирует — : samples_(max_count)
32 Вызывает RTC_DCHECK(max_count > 0)
33 Вызывает Reset()
```

<a id="sym-2023510"></a>

## rtc::RollingAccumulator::~RollingAccumulator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rolling_accumulator.h, строка 35 · function

```
rtc::RollingAccumulator::~RollingAccumulator()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-2023511"></a>

## rtc::RollingAccumulator::RollingAccumulator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rolling_accumulator.h, строка 37 · prototype

```
rtc::RollingAccumulator::RollingAccumulator(const RollingAccumulator &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023512"></a>

## rtc::RollingAccumulator::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rolling_accumulator.h, строка 38 · prototype

```
RollingAccumulator & rtc::RollingAccumulator::operator =(const RollingAccumulator &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023513"></a>

## rtc::RollingAccumulator::max_count

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rolling_accumulator.h, строка 40 · function

```
size_t rtc::RollingAccumulator::max_count() const
```

Возвращает результат samples_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает samples_.size()
```

<a id="sym-2023514"></a>

## rtc::RollingAccumulator::count

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rolling_accumulator.h, строка 42 · function

```
size_t rtc::RollingAccumulator::count() const
```

AST · строки 42–42

```
42 Возвращает static_cast<size_t>(stats_.Size())
```

<a id="sym-2023515"></a>

## rtc::RollingAccumulator::Reset

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rolling_accumulator.h, строка 44 · function

```
void rtc::RollingAccumulator::Reset()
```

AST · строки 44–51

```
45 Записывает в stats_ значение webrtc::webrtc_impl::RunningStatistics<T>()
46 Записывает в next_index_ значение 0U
47 Записывает в max_ значение T()
48 Записывает в max_stale_ значение false
49 Записывает в min_ значение T()
50 Записывает в min_stale_ значение false
```

<a id="sym-2023516"></a>

## rtc::RollingAccumulator::AddSample

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rolling_accumulator.h, строка 53 · function

```
void rtc::RollingAccumulator::AddSample(T sample)
```

AST · строки 53–78

```
54 Если (count() == max_count())
56   Объявляет — T sample_to_remove = samples_[next_index_];
57   Вызывает stats_.RemoveSample(sample_to_remove)
58   Если (sample_to_remove >= max_)
59     Записывает в max_stale_ значение true
61   Если (sample_to_remove <= min_)
62     Записывает в min_stale_ значение true
66 Записывает в samples_[next_index_] значение sample
67 Если (count() == 0 || sample >= max_)
68   Записывает в max_ значение sample
69   Записывает в max_stale_ значение false
71 Если (count() == 0 || sample <= min_)
72   Записывает в min_ значение sample
73   Записывает в min_stale_ значение false
75 Вызывает stats_.AddSample(sample)
77 Записывает в next_index_ значение (next_index_ + 1) % max_count()
```

<a id="sym-2023517"></a>

## rtc::RollingAccumulator::ComputeMean

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rolling_accumulator.h, строка 80 · function

```
double rtc::RollingAccumulator::ComputeMean() const
```

AST · строки 80–80

```
80 Возвращает stats_.GetMean().value_or(0)
```

<a id="sym-2023518"></a>

## rtc::RollingAccumulator::ComputeMax

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rolling_accumulator.h, строка 82 · function

```
T rtc::RollingAccumulator::ComputeMax() const
```

AST · строки 82–93

```
83 Если (max_stale_)
84   Операция — RTC_DCHECK(count() > 0) << "It shouldn't be possible for max_stale_ && count() == 0"
86   Записывает в max_ значение samples_[next_index_]
87   Цикл — for (size_t i = 1u; i < count(); i++)
88     Записывает в max_ значение std::max(max_, samples_[(next_index_ + i) % max_count()])
90   Записывает в max_stale_ значение false
92 Возвращает max_
```

<a id="sym-2023519"></a>

## rtc::RollingAccumulator::ComputeMin

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rolling_accumulator.h, строка 95 · function

```
T rtc::RollingAccumulator::ComputeMin() const
```

AST · строки 95–106

```
96 Если (min_stale_)
97   Операция — RTC_DCHECK(count() > 0) << "It shouldn't be possible for min_stale_ && count() == 0"
99   Записывает в min_ значение samples_[next_index_]
100   Цикл — for (size_t i = 1u; i < count(); i++)
101     Записывает в min_ значение std::min(min_, samples_[(next_index_ + i) % max_count()])
103   Записывает в min_stale_ значение false
105 Возвращает min_
```

<a id="sym-2023520"></a>

## rtc::RollingAccumulator::ComputeWeightedMean

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rolling_accumulator.h, строка 111 · function

```
double rtc::RollingAccumulator::ComputeWeightedMean(double learning_rate) const
```

AST · строки 111–127

```
112 Если (count() < 1 || learning_rate <= 0.0 || learning_rate >= 1.0)
113   Возвращает ComputeMean()
115 Объявляет — double weighted_mean = 0.0;
116 Объявляет — double current_weight = 1.0;
117 Объявляет — double weight_sum = 0.0;
118 Объявляет — const size_t max_size = max_count();
119 Цикл — for (size_t i = 0; i < count(); ++i)
120   Обновляет current_weight операцией *= с learning_rate
121   Обновляет weight_sum операцией += с current_weight
123   Объявляет — size_t index = (next_index_ + max_size - i - 1) % max_size;
124   Обновляет weighted_mean операцией += с current_weight * samples_[index]
126 Возвращает weighted_mean / weight_sum
```

<a id="sym-2023521"></a>

## rtc::RollingAccumulator::ComputeVariance

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rolling_accumulator.h, строка 131 · function

```
double rtc::RollingAccumulator::ComputeVariance() const
```

AST · строки 131–131

```
131 Возвращает stats_.GetVariance().value_or(0)
```

<a id="sym-2023522"></a>

## rtc::RTCCertificatePEM::RTCCertificatePEM

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rtc_certificate.h, строка 39 · function

```
rtc::RTCCertificatePEM::RTCCertificatePEM(absl::string_view private_key,absl::string_view certificate)
```

AST · строки 39–41

```
41 Инициализирует — : private_key_(private_key), certificate_(certificate)
41 Пустое тело функции.
```

<a id="sym-2023523"></a>

## rtc::RTCCertificatePEM::private_key

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rtc_certificate.h, строка 43 · function

```
const std::string & rtc::RTCCertificatePEM::private_key() const
```

Границы Ctags · строки 43–43

```
43 Возвращает private_key_
```

<a id="sym-2023524"></a>

## rtc::RTCCertificatePEM::certificate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rtc_certificate.h, строка 44 · function

```
const std::string & rtc::RTCCertificatePEM::certificate() const
```

Границы Ctags · строки 44–44

```
44 Возвращает certificate_
```

<a id="sym-2023525"></a>

## rtc::RTCCertificate::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rtc_certificate.h, строка 58 · prototype

```
scoped_refptr<RTCCertificate> rtc::RTCCertificate::Create(std::unique_ptr<SSLIdentity> identity)
```

Комментарий исходника

```
Takes ownership of `identity`.
```

<a id="sym-2023526"></a>

## rtc::RTCCertificate::Expires

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rtc_certificate.h, строка 62 · prototype

```
uint64_t rtc::RTCCertificate::Expires() const
```

Комментарий исходника

```
Returns the expiration time in ms relative to epoch, 1970-01-01T00:00:00Z.
```

<a id="sym-2023527"></a>

## rtc::RTCCertificate::HasExpired

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rtc_certificate.h, строка 65 · prototype

```
bool rtc::RTCCertificate::HasExpired(uint64_t now) const
```

Комментарий исходника

```
Checks if the certificate has expired, where `now` is expressed in ms
relative to epoch, 1970-01-01T00:00:00Z.
```

<a id="sym-2023528"></a>

## rtc::RTCCertificate::GetSSLCertificate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rtc_certificate.h, строка 67 · prototype

```
const SSLCertificate & rtc::RTCCertificate::GetSSLCertificate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023529"></a>

## rtc::RTCCertificate::GetSSLCertificateChain

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rtc_certificate.h, строка 68 · prototype

```
const SSLCertChain & rtc::RTCCertificate::GetSSLCertificateChain() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023530"></a>

## rtc::RTCCertificate::identity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rtc_certificate.h, строка 74 · function

```
SSLIdentity * rtc::RTCCertificate::identity() const
```

Возвращает результат identity_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает identity_.get()
```

<a id="sym-2023531"></a>

## rtc::RTCCertificate::ToPEM

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rtc_certificate.h, строка 77 · prototype

```
RTCCertificatePEM rtc::RTCCertificate::ToPEM() const
```

Комментарий исходника

```
To/from PEM, a text representation of the RTCCertificate.
```

<a id="sym-2023532"></a>

## rtc::RTCCertificate::FromPEM

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rtc_certificate.h, строка 79 · prototype

```
scoped_refptr<RTCCertificate> rtc::RTCCertificate::FromPEM(const RTCCertificatePEM & pem)
```

Комментарий исходника

```
Can return nullptr if the certificate is invalid.
```

<a id="sym-2023533"></a>

## rtc::RTCCertificate::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rtc_certificate.h, строка 80 · prototype

```
bool rtc::RTCCertificate::operator ==(const RTCCertificate & certificate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023534"></a>

## rtc::RTCCertificate::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rtc_certificate.h, строка 81 · prototype

```
bool rtc::RTCCertificate::operator !=(const RTCCertificate & certificate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023535"></a>

## rtc::RTCCertificate::RTCCertificate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rtc_certificate.h, строка 84 · prototype

```
rtc::RTCCertificate::RTCCertificate(SSLIdentity * identity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023536"></a>

## rtc::RTCCertificate::~RTCCertificate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rtc_certificate.h, строка 87 · prototype

```
rtc::RTCCertificate::~RTCCertificate()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023537"></a>

## rtc::RTCCertificateGeneratorInterface::~RTCCertificateGeneratorInterface

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rtc_certificate_generator.h, строка 34 · prototype

```
rtc::RTCCertificateGeneratorInterface::~RTCCertificateGeneratorInterface()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2023538"></a>

## rtc::RTCCertificateGeneratorInterface::GenerateCertificateAsync

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rtc_certificate_generator.h, строка 41 · prototype

```
void rtc::RTCCertificateGeneratorInterface::GenerateCertificateAsync(const KeyParams & key_params,const absl::optional<uint64_t> & expires_ms,Callback callback)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023539"></a>

## rtc::RTCCertificateGenerator::GenerateCertificate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rtc_certificate_generator.h, строка 59 · prototype

```
scoped_refptr<RTCCertificate> rtc::RTCCertificateGenerator::GenerateCertificate(const KeyParams & key_params,const absl::optional<uint64_t> & expires_ms)
```

Комментарий исходника

```
Generates a certificate on the current thread. Returns null on failure.
If `expires_ms` is specified, the certificate will expire in approximately
that many milliseconds from now. `expires_ms` is limited to a year, a
larger value than that is clamped down to a year. If `expires_ms` is not
specified, a default expiration time is used.
```

<a id="sym-2023540"></a>

## rtc::RTCCertificateGenerator::RTCCertificateGenerator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rtc_certificate_generator.h, строка 63 · prototype

```
rtc::RTCCertificateGenerator::RTCCertificateGenerator(Thread * signaling_thread,Thread * worker_thread)
```

Вхождение вызова · строки 63–63

```
63 В теле другой функции вызывается RTCCertificateGenerator(Thread* signaling_thread, Thread* worker_thread). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2023541"></a>

## rtc::RTCCertificateGenerator::~RTCCertificateGenerator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rtc_certificate_generator.h, строка 64 · function

```
rtc::RTCCertificateGenerator::~RTCCertificateGenerator()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-2023542"></a>

## rtc::RTCCertificateGenerator::GenerateCertificateAsync

Source/ThirdParty/WebRTC/5414/Include/rtc_base/rtc_certificate_generator.h, строка 71 · prototype

```
void rtc::RTCCertificateGenerator::GenerateCertificateAsync(const KeyParams & key_params,const absl::optional<uint64_t> & expires_ms,Callback callback)
```

Комментарий исходника

```
`RTCCertificateGeneratorInterface` overrides.
If `expires_ms` is specified, the certificate will expire in approximately
that many milliseconds from now. `expires_ms` is limited to a year, a
larger value than that is clamped down to a year. If `expires_ms` is not
specified, a default expiration time is used.
```

<a id="sym-2023543"></a>

## rtc_AsanPoison

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sanitizer.h, строка 54 · function

```
void rtc_AsanPoison(const volatile void * ptr,size_t element_size,size_t num_elements)
```

AST · строки 54–60

```
57 Ветка препроцессора — #if RTC_HAS_ASAN
58   Вызывает ASAN_POISON_MEMORY_REGION(ptr, element_size * num_elements)
```

<a id="sym-2023544"></a>

## rtc_AsanUnpoison

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sanitizer.h, строка 65 · function

```
void rtc_AsanUnpoison(const volatile void * ptr,size_t element_size,size_t num_elements)
```

AST · строки 65–71

```
68 Ветка препроцессора — #if RTC_HAS_ASAN
69   Вызывает ASAN_UNPOISON_MEMORY_REGION(ptr, element_size * num_elements)
```

<a id="sym-2023545"></a>

## rtc_MsanMarkUninitialized

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sanitizer.h, строка 75 · function

```
void rtc_MsanMarkUninitialized(const volatile void * ptr,size_t element_size,size_t num_elements)
```

AST · строки 75–81

```
78 Ветка препроцессора — #if RTC_HAS_MSAN
79   Вызывает __msan_poison(ptr, element_size * num_elements)
```

<a id="sym-2023546"></a>

## rtc_MsanCheckInitialized

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sanitizer.h, строка 86 · function

```
void rtc_MsanCheckInitialized(const volatile void * ptr,size_t element_size,size_t num_elements)
```

AST · строки 86–92

```
89 Ветка препроцессора — #if RTC_HAS_MSAN
90   Вызывает __msan_check_mem_is_initialized(ptr, element_size * num_elements)
```

<a id="sym-2023547"></a>

## rtc::sanitizer_impl::IsTriviallyCopyable

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sanitizer.h, строка 100 · function

```
bool rtc::sanitizer_impl::IsTriviallyCopyable()
```

AST · строки 100–105

```
101 Возвращает static_cast<bool>(absl::is_trivially_copy_constructible<T>::value && (absl::is_trivially_copy_assignable<T>::value || !std::is_copy_assignable<T>::value) && absl::is_trivially_destructible<T>::value)
```

<a id="sym-2023548"></a>

## rtc::AsanPoison

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sanitizer.h, строка 110 · function

```
void rtc::AsanPoison(const T & mem)
```

AST · строки 110–112

```
111 Вызывает rtc_AsanPoison(mem.data(), sizeof(mem.data()[0]), mem.size())
```

<a id="sym-2023549"></a>

## rtc::AsanUnpoison

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sanitizer.h, строка 115 · function

```
void rtc::AsanUnpoison(const T & mem)
```

AST · строки 115–117

```
116 Вызывает rtc_AsanUnpoison(mem.data(), sizeof(mem.data()[0]), mem.size())
```

<a id="sym-2023550"></a>

## rtc::MsanMarkUninitialized

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sanitizer.h, строка 120 · function

```
void rtc::MsanMarkUninitialized(const T & mem)
```

AST · строки 120–122

```
121 Вызывает rtc_MsanMarkUninitialized(mem.data(), sizeof(mem.data()[0]), mem.size())
```

<a id="sym-2023551"></a>

## rtc::MsanUninitialized

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sanitizer.h, строка 125 · function

```
T rtc::MsanUninitialized(T t)
```

AST · строки 125–133

```
126 Ветка препроцессора — #if RTC_HAS_MSAN
129   Операция — static_assert(sanitizer_impl::IsTriviallyCopyable<T>(), "");
131 Вызывает rtc_MsanMarkUninitialized(&t, sizeof(T), 1)
132 Возвращает t
```

<a id="sym-2023552"></a>

## rtc::MsanCheckInitialized

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sanitizer.h, строка 136 · function

```
void rtc::MsanCheckInitialized(const T & mem)
```

AST · строки 136–138

```
137 Вызывает rtc_MsanCheckInitialized(mem.data(), sizeof(mem.data()[0]), mem.size())
```

<a id="sym-2023553"></a>

## rtc::AsyncProxyServerSocket::AsyncProxyServerSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/server_socket_adapters.h, строка 21 · prototype

```
rtc::AsyncProxyServerSocket::AsyncProxyServerSocket(Socket * socket,size_t buffer_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023554"></a>

## rtc::AsyncProxyServerSocket::SendConnectResult

Source/ThirdParty/WebRTC/5414/Include/rtc_base/server_socket_adapters.h, строка 25 · prototype

```
void rtc::AsyncProxyServerSocket::SendConnectResult(int err,const SocketAddress & addr)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023555"></a>

## rtc::AsyncSSLServerSocket::AsyncSSLServerSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/server_socket_adapters.h, строка 32 · prototype

```
rtc::AsyncSSLServerSocket::AsyncSSLServerSocket(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023556"></a>

## rtc::AsyncSSLServerSocket::AsyncSSLServerSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/server_socket_adapters.h, строка 34 · prototype

```
rtc::AsyncSSLServerSocket::AsyncSSLServerSocket(const AsyncSSLServerSocket &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023557"></a>

## rtc::AsyncSSLServerSocket::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/server_socket_adapters.h, строка 35 · prototype

```
AsyncSSLServerSocket & rtc::AsyncSSLServerSocket::operator =(const AsyncSSLServerSocket &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023558"></a>

## rtc::AsyncSSLServerSocket::ProcessInput

Source/ThirdParty/WebRTC/5414/Include/rtc_base/server_socket_adapters.h, строка 38 · prototype

```
void rtc::AsyncSSLServerSocket::ProcessInput(char * data,size_t * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023559"></a>

## rtc::AsyncSocksProxyServerSocket::AsyncSocksProxyServerSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/server_socket_adapters.h, строка 44 · prototype

```
rtc::AsyncSocksProxyServerSocket::AsyncSocksProxyServerSocket(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023560"></a>

## rtc::AsyncSocksProxyServerSocket::AsyncSocksProxyServerSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/server_socket_adapters.h, строка 46 · prototype

```
rtc::AsyncSocksProxyServerSocket::AsyncSocksProxyServerSocket(const AsyncSocksProxyServerSocket &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023561"></a>

## rtc::AsyncSocksProxyServerSocket::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/server_socket_adapters.h, строка 47 · prototype

```
AsyncSocksProxyServerSocket & rtc::AsyncSocksProxyServerSocket::operator =(const AsyncSocksProxyServerSocket &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023562"></a>

## rtc::AsyncSocksProxyServerSocket::ProcessInput

Source/ThirdParty/WebRTC/5414/Include/rtc_base/server_socket_adapters.h, строка 51 · prototype

```
void rtc::AsyncSocksProxyServerSocket::ProcessInput(char * data,size_t * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023563"></a>

## rtc::AsyncSocksProxyServerSocket::DirectSend

Source/ThirdParty/WebRTC/5414/Include/rtc_base/server_socket_adapters.h, строка 52 · prototype

```
void rtc::AsyncSocksProxyServerSocket::DirectSend(const ByteBufferWriter & buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023564"></a>

## rtc::AsyncSocksProxyServerSocket::HandleHello

Source/ThirdParty/WebRTC/5414/Include/rtc_base/server_socket_adapters.h, строка 54 · prototype

```
void rtc::AsyncSocksProxyServerSocket::HandleHello(ByteBufferReader * request)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023565"></a>

## rtc::AsyncSocksProxyServerSocket::SendHelloReply

Source/ThirdParty/WebRTC/5414/Include/rtc_base/server_socket_adapters.h, строка 55 · prototype

```
void rtc::AsyncSocksProxyServerSocket::SendHelloReply(uint8_t method)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023566"></a>

## rtc::AsyncSocksProxyServerSocket::HandleAuth

Source/ThirdParty/WebRTC/5414/Include/rtc_base/server_socket_adapters.h, строка 56 · prototype

```
void rtc::AsyncSocksProxyServerSocket::HandleAuth(ByteBufferReader * request)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023567"></a>

## rtc::AsyncSocksProxyServerSocket::SendAuthReply

Source/ThirdParty/WebRTC/5414/Include/rtc_base/server_socket_adapters.h, строка 57 · prototype

```
void rtc::AsyncSocksProxyServerSocket::SendAuthReply(uint8_t result)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023568"></a>

## rtc::AsyncSocksProxyServerSocket::HandleConnect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/server_socket_adapters.h, строка 58 · prototype

```
void rtc::AsyncSocksProxyServerSocket::HandleConnect(ByteBufferReader * request)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023569"></a>

## rtc::AsyncSocksProxyServerSocket::SendConnectResult

Source/ThirdParty/WebRTC/5414/Include/rtc_base/server_socket_adapters.h, строка 59 · prototype

```
void rtc::AsyncSocksProxyServerSocket::SendConnectResult(int result,const SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023570"></a>

## rtc::AsyncSocksProxyServerSocket::Error

Source/ThirdParty/WebRTC/5414/Include/rtc_base/server_socket_adapters.h, строка 61 · prototype

```
void rtc::AsyncSocksProxyServerSocket::Error(int error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023571"></a>

## rtc::SigslotTester0::SigslotTester0

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 48 · function

```
rtc::SigslotTester0::SigslotTester0(sigslot::signal0<> * signal)
```

AST · строки 48–50

```
48 Инициализирует — : callback_count_(0)
49 Вызывает signal->connect(this, &SigslotTester0::OnSignalCallback)
```

<a id="sym-2023572"></a>

## rtc::SigslotTester0::SigslotTester0

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 52 · prototype

```
rtc::SigslotTester0::SigslotTester0(const SigslotTester0 &)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023573"></a>

## rtc::SigslotTester0::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 53 · prototype

```
SigslotTester0 & rtc::SigslotTester0::operator =(const SigslotTester0 &)
```

Явное объявление · строки 53–53

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023574"></a>

## rtc::SigslotTester0::callback_count

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 55 · function

```
int rtc::SigslotTester0::callback_count() const
```

AST · строки 55–55

```
55 Возвращает callback_count_
```

<a id="sym-2023575"></a>

## rtc::SigslotTester0::OnSignalCallback

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 58 · function

```
void rtc::SigslotTester0::OnSignalCallback()
```

AST · строки 58–58

```
58 Операция — callback_count_++
```

<a id="sym-2023576"></a>

## rtc::SigslotTester1::SigslotTester1

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 72 · function

```
rtc::SigslotTester1::SigslotTester1(sigslot::signal1<A1> * signal,C1 * capture1)
```

AST · строки 72–75

```
73 Инициализирует — : callback_count_(0), capture1_(capture1)
74 Вызывает signal->connect(this, &SigslotTester1::OnSignalCallback)
```

<a id="sym-2023577"></a>

## rtc::SigslotTester1::SigslotTester1

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 77 · prototype

```
rtc::SigslotTester1::SigslotTester1(const SigslotTester1 &)
```

Явное объявление · строки 77–77

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023578"></a>

## rtc::SigslotTester1::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 78 · prototype

```
SigslotTester1 & rtc::SigslotTester1::operator =(const SigslotTester1 &)
```

Явное объявление · строки 78–78

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023579"></a>

## rtc::SigslotTester1::callback_count

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 80 · function

```
int rtc::SigslotTester1::callback_count() const
```

AST · строки 80–80

```
80 Возвращает callback_count_
```

<a id="sym-2023580"></a>

## rtc::SigslotTester1::OnSignalCallback

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 83 · function

```
void rtc::SigslotTester1::OnSignalCallback(A1 arg1)
```

AST · строки 83–86

```
84 Операция — callback_count_++
85 Записывает в *capture1_ значение arg1
```

<a id="sym-2023581"></a>

## rtc::SigslotTester2::SigslotTester2

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 95 · function

```
rtc::SigslotTester2::SigslotTester2(sigslot::signal2<A1,A2> * signal,C1 * capture1,C2 * capture2)
```

AST · строки 95–98

```
96 Инициализирует — : callback_count_(0), capture1_(capture1), capture2_(capture2)
97 Вызывает signal->connect(this, &SigslotTester2::OnSignalCallback)
```

<a id="sym-2023582"></a>

## rtc::SigslotTester2::SigslotTester2

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 100 · prototype

```
rtc::SigslotTester2::SigslotTester2(const SigslotTester2 &)
```

Явное объявление · строки 100–100

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023583"></a>

## rtc::SigslotTester2::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 101 · prototype

```
SigslotTester2 & rtc::SigslotTester2::operator =(const SigslotTester2 &)
```

Явное объявление · строки 101–101

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023584"></a>

## rtc::SigslotTester2::callback_count

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 103 · function

```
int rtc::SigslotTester2::callback_count() const
```

AST · строки 103–103

```
103 Возвращает callback_count_
```

<a id="sym-2023585"></a>

## rtc::SigslotTester2::OnSignalCallback

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 106 · function

```
void rtc::SigslotTester2::OnSignalCallback(A1 arg1,A2 arg2)
```

AST · строки 106–110

```
107 Операция — callback_count_++
108 Записывает в *capture1_ значение arg1
109 Записывает в *capture2_ значение arg2
```

<a id="sym-2023586"></a>

## rtc::SigslotTester3::SigslotTester3

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 120 · function

```
rtc::SigslotTester3::SigslotTester3(sigslot::signal3<A1,A2,A3> * signal,C1 * capture1,C2 * capture2,C3 * capture3)
```

AST · строки 120–129

```
124 Инициализирует — : callback_count_(0), capture1_(capture1), capture2_(capture2), capture3_(capture3)
128 Вызывает signal->connect(this, &SigslotTester3::OnSignalCallback)
```

<a id="sym-2023587"></a>

## rtc::SigslotTester3::SigslotTester3

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 131 · prototype

```
rtc::SigslotTester3::SigslotTester3(const SigslotTester3 &)
```

Явное объявление · строки 131–131

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023588"></a>

## rtc::SigslotTester3::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 132 · prototype

```
SigslotTester3 & rtc::SigslotTester3::operator =(const SigslotTester3 &)
```

Явное объявление · строки 132–132

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023589"></a>

## rtc::SigslotTester3::callback_count

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 134 · function

```
int rtc::SigslotTester3::callback_count() const
```

AST · строки 134–134

```
134 Возвращает callback_count_
```

<a id="sym-2023590"></a>

## rtc::SigslotTester3::OnSignalCallback

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 137 · function

```
void rtc::SigslotTester3::OnSignalCallback(A1 arg1,A2 arg2,A3 arg3)
```

AST · строки 137–142

```
138 Операция — callback_count_++
139 Записывает в *capture1_ значение arg1
140 Записывает в *capture2_ значение arg2
141 Записывает в *capture3_ значение arg3
```

<a id="sym-2023591"></a>

## rtc::SigslotTester4::SigslotTester4

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 160 · function

```
rtc::SigslotTester4::SigslotTester4(sigslot::signal4<A1,A2,A3,A4> * signal,C1 * capture1,C2 * capture2,C3 * capture3,C4 * capture4)
```

AST · строки 160–171

```
165 Инициализирует — : callback_count_(0), capture1_(capture1), capture2_(capture2), capture3_(capture3), capture4_(capture4)
170 Вызывает signal->connect(this, &SigslotTester4::OnSignalCallback)
```

<a id="sym-2023592"></a>

## rtc::SigslotTester4::SigslotTester4

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 173 · prototype

```
rtc::SigslotTester4::SigslotTester4(const SigslotTester4 &)
```

Явное объявление · строки 173–173

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023593"></a>

## rtc::SigslotTester4::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 174 · prototype

```
SigslotTester4 & rtc::SigslotTester4::operator =(const SigslotTester4 &)
```

Явное объявление · строки 174–174

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023594"></a>

## rtc::SigslotTester4::callback_count

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 176 · function

```
int rtc::SigslotTester4::callback_count() const
```

AST · строки 176–176

```
176 Возвращает callback_count_
```

<a id="sym-2023595"></a>

## rtc::SigslotTester4::OnSignalCallback

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 179 · function

```
void rtc::SigslotTester4::OnSignalCallback(A1 arg1,A2 arg2,A3 arg3,A4 arg4)
```

AST · строки 179–185

```
180 Операция — callback_count_++
181 Записывает в *capture1_ значение arg1
182 Записывает в *capture2_ значение arg2
183 Записывает в *capture3_ значение arg3
184 Записывает в *capture4_ значение arg4
```

<a id="sym-2023596"></a>

## rtc::SigslotTester5::SigslotTester5

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 206 · function

```
rtc::SigslotTester5::SigslotTester5(sigslot::signal5<A1,A2,A3,A4,A5> * signal,C1 * capture1,C2 * capture2,C3 * capture3,C4 * capture4,C5 * capture5)
```

AST · строки 206–219

```
212 Инициализирует — : callback_count_(0), capture1_(capture1), capture2_(capture2), capture3_(capture3), capture4_(capture4), capture5_(capture5)
218 Вызывает signal->connect(this, &SigslotTester5::OnSignalCallback)
```

<a id="sym-2023597"></a>

## rtc::SigslotTester5::SigslotTester5

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 221 · prototype

```
rtc::SigslotTester5::SigslotTester5(const SigslotTester5 &)
```

Явное объявление · строки 221–221

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023598"></a>

## rtc::SigslotTester5::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 222 · prototype

```
SigslotTester5 & rtc::SigslotTester5::operator =(const SigslotTester5 &)
```

Явное объявление · строки 222–222

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023599"></a>

## rtc::SigslotTester5::callback_count

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 224 · function

```
int rtc::SigslotTester5::callback_count() const
```

AST · строки 224–224

```
224 Возвращает callback_count_
```

<a id="sym-2023600"></a>

## rtc::SigslotTester5::OnSignalCallback

Source/ThirdParty/WebRTC/5414/Include/rtc_base/sigslot_tester.h, строка 227 · function

```
void rtc::SigslotTester5::OnSignalCallback(A1 arg1,A2 arg2,A3 arg3,A4 arg4,A5 arg5)
```

AST · строки 227–234

```
228 Операция — callback_count_++
229 Записывает в *capture1_ значение arg1
230 Записывает в *capture2_ значение arg2
231 Записывает в *capture3_ значение arg3
232 Записывает в *capture4_ значение arg4
233 Записывает в *capture5_ значение arg5
```

<a id="sym-2023601"></a>

## rtc::IsBlockingError

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket.h, строка 75 · function

```
bool rtc::IsBlockingError(int e)
```

AST · строки 75–77

```
76 Возвращает (e == EWOULDBLOCK) || (e == EAGAIN) || (e == EINPROGRESS)
```

<a id="sym-2023602"></a>

## rtc::Socket::~Socket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket.h, строка 83 · function

```
rtc::Socket::~Socket()
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-2023603"></a>

## rtc::Socket::Socket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket.h, строка 85 · prototype

```
rtc::Socket::Socket(const Socket &)
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023604"></a>

## rtc::Socket::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket.h, строка 86 · prototype

```
Socket & rtc::Socket::operator =(const Socket &)
```

Явное объявление · строки 86–86

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023605"></a>

## rtc::Socket::GetLocalAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket.h, строка 90 · prototype

```
SocketAddress rtc::Socket::GetLocalAddress() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023606"></a>

## rtc::Socket::GetRemoteAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket.h, строка 94 · prototype

```
SocketAddress rtc::Socket::GetRemoteAddress() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023607"></a>

## rtc::Socket::Bind

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket.h, строка 96 · prototype

```
int rtc::Socket::Bind(const SocketAddress & addr)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023608"></a>

## rtc::Socket::Connect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket.h, строка 97 · prototype

```
int rtc::Socket::Connect(const SocketAddress & addr)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023609"></a>

## rtc::Socket::Send

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket.h, строка 98 · prototype

```
int rtc::Socket::Send(const void * pv,size_t cb)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023610"></a>

## rtc::Socket::SendTo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket.h, строка 99 · prototype

```
int rtc::Socket::SendTo(const void * pv,size_t cb,const SocketAddress & addr)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023611"></a>

## rtc::Socket::Recv

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket.h, строка 101 · prototype

```
int rtc::Socket::Recv(void * pv,size_t cb,int64_t * timestamp)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023612"></a>

## rtc::Socket::RecvFrom

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket.h, строка 102 · prototype

```
int rtc::Socket::RecvFrom(void * pv,size_t cb,SocketAddress * paddr,int64_t * timestamp)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023613"></a>

## rtc::Socket::Listen

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket.h, строка 106 · prototype

```
int rtc::Socket::Listen(int backlog)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023614"></a>

## rtc::Socket::Accept

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket.h, строка 107 · prototype

```
Socket * rtc::Socket::Accept(SocketAddress * paddr)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023615"></a>

## rtc::Socket::Close

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket.h, строка 108 · prototype

```
int rtc::Socket::Close()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023616"></a>

## rtc::Socket::GetError

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket.h, строка 109 · prototype

```
int rtc::Socket::GetError() const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023617"></a>

## rtc::Socket::SetError

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket.h, строка 110 · prototype

```
void rtc::Socket::SetError(int error)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023618"></a>

## rtc::Socket::IsBlocking

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket.h, строка 111 · function

```
bool rtc::Socket::IsBlocking() const
```

AST · строки 111–111

```
111 Возвращает IsBlockingError(GetError())
```

<a id="sym-2023619"></a>

## rtc::Socket::GetState

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket.h, строка 114 · prototype

```
ConnState rtc::Socket::GetState() const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023620"></a>

## rtc::Socket::GetOption

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket.h, строка 127 · prototype

```
int rtc::Socket::GetOption(Option opt,int * value)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023621"></a>

## rtc::Socket::SetOption

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket.h, строка 128 · prototype

```
int rtc::Socket::SetOption(Option opt,int value)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023622"></a>

## rtc::Socket::Socket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket.h, строка 142 · function

```
rtc::Socket::Socket()
```

AST · строки 142–142

```
142 Пустое тело функции.
```

<a id="sym-2023623"></a>

## rtc::BufferedReadAdapter::BufferedReadAdapter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 34 · prototype

```
rtc::BufferedReadAdapter::BufferedReadAdapter(Socket * socket,size_t buffer_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023624"></a>

## rtc::BufferedReadAdapter::BufferedReadAdapter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 37 · prototype

```
rtc::BufferedReadAdapter::BufferedReadAdapter(const BufferedReadAdapter &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023625"></a>

## rtc::BufferedReadAdapter::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 38 · prototype

```
BufferedReadAdapter & rtc::BufferedReadAdapter::operator =(const BufferedReadAdapter &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023626"></a>

## rtc::BufferedReadAdapter::Send

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 40 · prototype

```
int rtc::BufferedReadAdapter::Send(const void * pv,size_t cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023627"></a>

## rtc::BufferedReadAdapter::Recv

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 41 · prototype

```
int rtc::BufferedReadAdapter::Recv(void * pv,size_t cb,int64_t * timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023628"></a>

## rtc::BufferedReadAdapter::DirectSend

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 44 · function

```
int rtc::BufferedReadAdapter::DirectSend(const void * pv,size_t cb)
```

Возвращает результат AsyncSocketAdapter::Send с аргументами pv, cb. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–46

```
45 Возвращает AsyncSocketAdapter::Send(pv, cb)
```

<a id="sym-2023629"></a>

## rtc::BufferedReadAdapter::BufferInput

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 48 · prototype

```
void rtc::BufferedReadAdapter::BufferInput(bool on=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023630"></a>

## rtc::BufferedReadAdapter::ProcessInput

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 49 · prototype

```
void rtc::BufferedReadAdapter::ProcessInput(char * data,size_t * len)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023631"></a>

## rtc::BufferedReadAdapter::OnReadEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 51 · prototype

```
void rtc::BufferedReadAdapter::OnReadEvent(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023632"></a>

## rtc::AsyncSSLSocket::SslClientHello

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 65 · prototype

```
ArrayView<const uint8_t> rtc::AsyncSSLSocket::SslClientHello()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023633"></a>

## rtc::AsyncSSLSocket::SslServerHello

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 66 · prototype

```
ArrayView<const uint8_t> rtc::AsyncSSLSocket::SslServerHello()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023634"></a>

## rtc::AsyncSSLSocket::AsyncSSLSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 68 · prototype

```
rtc::AsyncSSLSocket::AsyncSSLSocket(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023635"></a>

## rtc::AsyncSSLSocket::AsyncSSLSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 70 · prototype

```
rtc::AsyncSSLSocket::AsyncSSLSocket(const AsyncSSLSocket &)
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023636"></a>

## rtc::AsyncSSLSocket::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 71 · prototype

```
AsyncSSLSocket & rtc::AsyncSSLSocket::operator =(const AsyncSSLSocket &)
```

Явное объявление · строки 71–71

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023637"></a>

## rtc::AsyncSSLSocket::Connect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 73 · prototype

```
int rtc::AsyncSSLSocket::Connect(const SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023638"></a>

## rtc::AsyncSSLSocket::OnConnectEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 76 · prototype

```
void rtc::AsyncSSLSocket::OnConnectEvent(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023639"></a>

## rtc::AsyncSSLSocket::ProcessInput

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 77 · prototype

```
void rtc::AsyncSSLSocket::ProcessInput(char * data,size_t * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023640"></a>

## rtc::AsyncHttpsProxySocket::AsyncHttpsProxySocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 85 · prototype

```
rtc::AsyncHttpsProxySocket::AsyncHttpsProxySocket(Socket * socket,absl::string_view user_agent,const SocketAddress & proxy,absl::string_view username,const CryptString & password)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023641"></a>

## rtc::AsyncHttpsProxySocket::AsyncHttpsProxySocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 92 · prototype

```
rtc::AsyncHttpsProxySocket::AsyncHttpsProxySocket(const AsyncHttpsProxySocket &)
```

Явное объявление · строки 92–92

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023642"></a>

## rtc::AsyncHttpsProxySocket::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 93 · prototype

```
AsyncHttpsProxySocket & rtc::AsyncHttpsProxySocket::operator =(const AsyncHttpsProxySocket &)
```

Явное объявление · строки 93–93

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023643"></a>

## rtc::AsyncHttpsProxySocket::SetForceConnect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 98 · function

```
void rtc::AsyncHttpsProxySocket::SetForceConnect(bool force)
```

Выполняет присваивание force_connect_ из force. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–98

```
98 Записывает в force_connect_ значение force
```

<a id="sym-2023644"></a>

## rtc::AsyncHttpsProxySocket::Connect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 100 · prototype

```
int rtc::AsyncHttpsProxySocket::Connect(const SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023645"></a>

## rtc::AsyncHttpsProxySocket::GetRemoteAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 101 · prototype

```
SocketAddress rtc::AsyncHttpsProxySocket::GetRemoteAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023646"></a>

## rtc::AsyncHttpsProxySocket::Close

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 102 · prototype

```
int rtc::AsyncHttpsProxySocket::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023647"></a>

## rtc::AsyncHttpsProxySocket::GetState

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 103 · prototype

```
ConnState rtc::AsyncHttpsProxySocket::GetState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023648"></a>

## rtc::AsyncHttpsProxySocket::OnConnectEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 106 · prototype

```
void rtc::AsyncHttpsProxySocket::OnConnectEvent(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023649"></a>

## rtc::AsyncHttpsProxySocket::OnCloseEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 107 · prototype

```
void rtc::AsyncHttpsProxySocket::OnCloseEvent(Socket * socket,int err)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023650"></a>

## rtc::AsyncHttpsProxySocket::ProcessInput

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 108 · prototype

```
void rtc::AsyncHttpsProxySocket::ProcessInput(char * data,size_t * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023651"></a>

## rtc::AsyncHttpsProxySocket::ShouldIssueConnect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 110 · prototype

```
bool rtc::AsyncHttpsProxySocket::ShouldIssueConnect() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023652"></a>

## rtc::AsyncHttpsProxySocket::SendRequest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 111 · prototype

```
void rtc::AsyncHttpsProxySocket::SendRequest()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023653"></a>

## rtc::AsyncHttpsProxySocket::ProcessLine

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 112 · prototype

```
void rtc::AsyncHttpsProxySocket::ProcessLine(char * data,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023654"></a>

## rtc::AsyncHttpsProxySocket::EndResponse

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 113 · prototype

```
void rtc::AsyncHttpsProxySocket::EndResponse()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023655"></a>

## rtc::AsyncHttpsProxySocket::Error

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 114 · prototype

```
void rtc::AsyncHttpsProxySocket::Error(int error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023656"></a>

## rtc::AsyncSocksProxySocket::AsyncSocksProxySocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 145 · prototype

```
rtc::AsyncSocksProxySocket::AsyncSocksProxySocket(Socket * socket,const SocketAddress & proxy,absl::string_view username,const CryptString & password)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023657"></a>

## rtc::AsyncSocksProxySocket::AsyncSocksProxySocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 151 · prototype

```
rtc::AsyncSocksProxySocket::AsyncSocksProxySocket(const AsyncSocksProxySocket &)
```

Явное объявление · строки 151–151

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023658"></a>

## rtc::AsyncSocksProxySocket::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 152 · prototype

```
AsyncSocksProxySocket & rtc::AsyncSocksProxySocket::operator =(const AsyncSocksProxySocket &)
```

Явное объявление · строки 152–152

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023659"></a>

## rtc::AsyncSocksProxySocket::Connect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 154 · prototype

```
int rtc::AsyncSocksProxySocket::Connect(const SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023660"></a>

## rtc::AsyncSocksProxySocket::GetRemoteAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 155 · prototype

```
SocketAddress rtc::AsyncSocksProxySocket::GetRemoteAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023661"></a>

## rtc::AsyncSocksProxySocket::Close

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 156 · prototype

```
int rtc::AsyncSocksProxySocket::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023662"></a>

## rtc::AsyncSocksProxySocket::GetState

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 157 · prototype

```
ConnState rtc::AsyncSocksProxySocket::GetState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023663"></a>

## rtc::AsyncSocksProxySocket::OnConnectEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 160 · prototype

```
void rtc::AsyncSocksProxySocket::OnConnectEvent(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023664"></a>

## rtc::AsyncSocksProxySocket::ProcessInput

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 161 · prototype

```
void rtc::AsyncSocksProxySocket::ProcessInput(char * data,size_t * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023665"></a>

## rtc::AsyncSocksProxySocket::SendHello

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 163 · prototype

```
void rtc::AsyncSocksProxySocket::SendHello()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023666"></a>

## rtc::AsyncSocksProxySocket::SendConnect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 164 · prototype

```
void rtc::AsyncSocksProxySocket::SendConnect()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023667"></a>

## rtc::AsyncSocksProxySocket::SendAuth

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 165 · prototype

```
void rtc::AsyncSocksProxySocket::SendAuth()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023668"></a>

## rtc::AsyncSocksProxySocket::Error

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_adapters.h, строка 166 · prototype

```
void rtc::AsyncSocksProxySocket::Error(int error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023669"></a>

## rtc::SocketAddress::SocketAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 34 · prototype

```
rtc::SocketAddress::SocketAddress()
```

Комментарий исходника

```
Creates a nil address.
```

<a id="sym-2023670"></a>

## rtc::SocketAddress::SocketAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 39 · prototype

```
rtc::SocketAddress::SocketAddress(absl::string_view hostname,int port)
```

Комментарий исходника

```
Creates the address with the given host and port. Host may be a
literal IP string or a hostname to be resolved later.
DCHECKs that port is in valid range (0 to 2^16-1).
```

<a id="sym-2023671"></a>

## rtc::SocketAddress::SocketAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 44 · prototype

```
rtc::SocketAddress::SocketAddress(uint32_t ip_as_host_order_integer,int port)
```

Комментарий исходника

```
Creates the address with the given IP and port.
IP is given as an integer in host byte order. V4 only, to be deprecated.
DCHECKs that port is in valid range (0 to 2^16-1).
```

<a id="sym-2023672"></a>

## rtc::SocketAddress::SocketAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 48 · prototype

```
rtc::SocketAddress::SocketAddress(const IPAddress & ip,int port)
```

Комментарий исходника

```
Creates the address with the given IP and port.
DCHECKs that port is in valid range (0 to 2^16-1).
```

<a id="sym-2023673"></a>

## rtc::SocketAddress::SocketAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 51 · prototype

```
rtc::SocketAddress::SocketAddress(const SocketAddress & addr)
```

Комментарий исходника

```
Creates a copy of the given address.
```

<a id="sym-2023674"></a>

## rtc::SocketAddress::Clear

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 54 · prototype

```
void rtc::SocketAddress::Clear()
```

Комментарий исходника

```
Resets to the nil address.
```

<a id="sym-2023675"></a>

## rtc::SocketAddress::IsNil

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 57 · prototype

```
bool rtc::SocketAddress::IsNil() const
```

Комментарий исходника

```
Determines if this is a nil address (empty hostname, any IP, null port)
```

<a id="sym-2023676"></a>

## rtc::SocketAddress::IsComplete

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 60 · prototype

```
bool rtc::SocketAddress::IsComplete() const
```

Комментарий исходника

```
Returns true if ip and port are set.
```

<a id="sym-2023677"></a>

## rtc::SocketAddress::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 63 · prototype

```
SocketAddress & rtc::SocketAddress::operator =(const SocketAddress & addr)
```

Комментарий исходника

```
Replaces our address with the given one.
```

<a id="sym-2023678"></a>

## rtc::SocketAddress::SetIP

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 67 · prototype

```
void rtc::SocketAddress::SetIP(uint32_t ip_as_host_order_integer)
```

Комментарий исходника

```
Changes the IP of this address to the given one, and clears the hostname
IP is given as an integer in host byte order. V4 only, to be deprecated..
```

<a id="sym-2023679"></a>

## rtc::SocketAddress::SetIP

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 70 · prototype

```
void rtc::SocketAddress::SetIP(const IPAddress & ip)
```

Комментарий исходника

```
Changes the IP of this address to the given one, and clears the hostname.
```

<a id="sym-2023680"></a>

## rtc::SocketAddress::SetIP

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 74 · prototype

```
void rtc::SocketAddress::SetIP(absl::string_view hostname)
```

Комментарий исходника

```
Changes the hostname of this address to the given one.
Does not resolve the address; use Resolve to do so.
```

<a id="sym-2023681"></a>

## rtc::SocketAddress::SetResolvedIP

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 79 · prototype

```
void rtc::SocketAddress::SetResolvedIP(uint32_t ip_as_host_order_integer)
```

Комментарий исходника

```
Sets the IP address while retaining the hostname.  Useful for bypassing
DNS for a pre-resolved IP.
IP is given as an integer in host byte order. V4 only, to be deprecated.
```

<a id="sym-2023682"></a>

## rtc::SocketAddress::SetResolvedIP

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 83 · prototype

```
void rtc::SocketAddress::SetResolvedIP(const IPAddress & ip)
```

Комментарий исходника

```
Sets the IP address while retaining the hostname.  Useful for bypassing
DNS for a pre-resolved IP.
```

<a id="sym-2023683"></a>

## rtc::SocketAddress::SetPort

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 87 · prototype

```
void rtc::SocketAddress::SetPort(int port)
```

Комментарий исходника

```
Changes the port of this address to the given one.
DCHECKs that port is in valid range (0 to 2^16-1).
```

<a id="sym-2023684"></a>

## rtc::SocketAddress::hostname

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 90 · function

```
const std::string & rtc::SocketAddress::hostname() const
```

Границы Ctags · строки 90–90

```
90 Возвращает hostname_
```

<a id="sym-2023685"></a>

## rtc::SocketAddress::ip

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 94 · prototype

```
uint32_t rtc::SocketAddress::ip() const
```

Комментарий исходника

```
Returns the IP address as a host byte order integer.
Returns 0 for non-v4 addresses.
```

<a id="sym-2023686"></a>

## rtc::SocketAddress::ipaddr

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 96 · prototype

```
const IPAddress & rtc::SocketAddress::ipaddr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023687"></a>

## rtc::SocketAddress::family

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 98 · function

```
int rtc::SocketAddress::family() const
```

Возвращает результат ip_.family без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает ip_.family()
```

<a id="sym-2023688"></a>

## rtc::SocketAddress::port

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 101 · prototype

```
uint16_t rtc::SocketAddress::port() const
```

Комментарий исходника

```
Returns the port part of this address.
```

<a id="sym-2023689"></a>

## rtc::SocketAddress::scope_id

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 108 · function

```
int rtc::SocketAddress::scope_id() const
```

AST · строки 108–108

```
108 Возвращает scope_id_
```

<a id="sym-2023690"></a>

## rtc::SocketAddress::SetScopeID

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 109 · function

```
void rtc::SocketAddress::SetScopeID(int id)
```

Выполняет присваивание scope_id_ из id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–109

```
109 Записывает в scope_id_ значение id
```

<a id="sym-2023691"></a>

## rtc::SocketAddress::HostAsURIString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 114 · prototype

```
std::string rtc::SocketAddress::HostAsURIString() const
```

Комментарий исходника

```
Returns the 'host' portion of the address (hostname or IP) in a form
suitable for use in a URI. If both IP and hostname are present, hostname
is preferred. IPv6 addresses are enclosed in square brackets ('[' and ']').
```

<a id="sym-2023692"></a>

## rtc::SocketAddress::HostAsSensitiveURIString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 118 · prototype

```
std::string rtc::SocketAddress::HostAsSensitiveURIString() const
```

Комментарий исходника

```
Same as HostAsURIString but anonymizes IP addresses by hiding the last
part.
```

<a id="sym-2023693"></a>

## rtc::SocketAddress::PortAsString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 121 · prototype

```
std::string rtc::SocketAddress::PortAsString() const
```

Комментарий исходника

```
Returns the port as a string.
```

<a id="sym-2023694"></a>

## rtc::SocketAddress::ToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 124 · prototype

```
std::string rtc::SocketAddress::ToString() const
```

Комментарий исходника

```
Returns hostname:port or [hostname]:port.
```

<a id="sym-2023695"></a>

## rtc::SocketAddress::ToSensitiveString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 127 · prototype

```
std::string rtc::SocketAddress::ToSensitiveString() const
```

Комментарий исходника

```
Same as ToString but anonymizes it by hiding the last part.
```

<a id="sym-2023696"></a>

## rtc::SocketAddress::ToResolvedSensitiveString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 131 · prototype

```
std::string rtc::SocketAddress::ToResolvedSensitiveString() const
```

Комментарий исходника

```
Returns hostname:port string if address is resolved, otherwise returns
empty string.
```

<a id="sym-2023697"></a>

## rtc::SocketAddress::FromString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 134 · prototype

```
bool rtc::SocketAddress::FromString(absl::string_view str)
```

Комментарий исходника

```
Parses hostname:port and [hostname]:port.
```

<a id="sym-2023698"></a>

## rtc::SocketAddress::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 137 · function

```
std::ostream & rtc::SocketAddress::operator <<(std::ostream & os)
```

Границы Ctags · строки 137–140

```
139 Возвращает os << HostAsURIString() << ":" << port()
```

<a id="sym-2023699"></a>

## rtc::SocketAddress::IsAnyIP

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 146 · prototype

```
bool rtc::SocketAddress::IsAnyIP() const
```

Комментарий исходника

```
Determines whether this represents a missing / any IP address.
That is, 0.0.0.0 or ::.
Hostname and/or port may be set.
```

<a id="sym-2023700"></a>

## rtc::SocketAddress::IsLoopbackIP

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 151 · prototype

```
bool rtc::SocketAddress::IsLoopbackIP() const
```

Комментарий исходника

```
Determines whether the IP address refers to a loopback address.
For v4 addresses this means the address is in the range 127.0.0.0/8.
For v6 addresses this means the address is ::1.
```

<a id="sym-2023701"></a>

## rtc::SocketAddress::IsPrivateIP

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 156 · prototype

```
bool rtc::SocketAddress::IsPrivateIP() const
```

Комментарий исходника

```
Determines whether the IP address is in one of the private ranges:
For v4: 127.0.0.0/8 10.0.0.0/8 192.168.0.0/16 172.16.0.0/12.
For v6: FE80::/16 and ::1.
```

<a id="sym-2023702"></a>

## rtc::SocketAddress::IsUnresolvedIP

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 159 · prototype

```
bool rtc::SocketAddress::IsUnresolvedIP() const
```

Комментарий исходника

```
Determines whether the hostname has been resolved to an IP.
```

<a id="sym-2023703"></a>

## rtc::SocketAddress::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 162 · prototype

```
bool rtc::SocketAddress::operator ==(const SocketAddress & addr) const
```

Комментарий исходника

```
Determines whether this address is identical to the given one.
```

<a id="sym-2023704"></a>

## rtc::SocketAddress::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 163 · function

```
bool rtc::SocketAddress::operator !=(const SocketAddress & addr) const
```

AST с фрагментами · строки 163–165

```
164 Возвращает !this->operator==(addr)
```

<a id="sym-2023705"></a>

## rtc::SocketAddress::operator <

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 168 · prototype

```
bool rtc::SocketAddress::operator <(const SocketAddress & addr) const
```

Комментарий исходника

```
Compares based on IP and then port.
```

<a id="sym-2023706"></a>

## rtc::SocketAddress::EqualIPs

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 171 · prototype

```
bool rtc::SocketAddress::EqualIPs(const SocketAddress & addr) const
```

Комментарий исходника

```
Determines whether this address has the same IP as the one given.
```

<a id="sym-2023707"></a>

## rtc::SocketAddress::EqualPorts

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 174 · prototype

```
bool rtc::SocketAddress::EqualPorts(const SocketAddress & addr) const
```

Комментарий исходника

```
Determines whether this address has the same port as the one given.
```

<a id="sym-2023708"></a>

## rtc::SocketAddress::Hash

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 177 · prototype

```
size_t rtc::SocketAddress::Hash() const
```

Комментарий исходника

```
Hashes this address into a small number.
```

<a id="sym-2023709"></a>

## rtc::SocketAddress::ToSockAddr

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 181 · prototype

```
void rtc::SocketAddress::ToSockAddr(sockaddr_in * saddr) const
```

Комментарий исходника

```
Write this address to a sockaddr_in.
If IPv6, will zero out the sockaddr_in and sets family to AF_UNSPEC.
```

<a id="sym-2023710"></a>

## rtc::SocketAddress::FromSockAddr

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 184 · prototype

```
bool rtc::SocketAddress::FromSockAddr(const sockaddr_in & saddr)
```

Комментарий исходника

```
Read this address from a sockaddr_in.
```

<a id="sym-2023711"></a>

## rtc::SocketAddress::ToDualStackSockAddrStorage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 192 · prototype

```
size_t rtc::SocketAddress::ToDualStackSockAddrStorage(sockaddr_storage * saddr) const
```

Комментарий исходника

```
Read and write the address to/from a sockaddr_storage.
Dual stack version always sets family to AF_INET6, and maps v4 addresses.
The other version doesn't map, and outputs an AF_INET address for
v4 or mapped addresses, and AF_INET6 addresses for others.
Returns the size of the sockaddr_in or sockaddr_in6 structure that is
written to the sockaddr_storage, or zero on failure.
```

<a id="sym-2023712"></a>

## rtc::SocketAddress::ToSockAddrStorage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 193 · prototype

```
size_t rtc::SocketAddress::ToSockAddrStorage(sockaddr_storage * saddr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023713"></a>

## rtc::SocketAddressFromSockAddrStorage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 203 · prototype

```
RTC_EXPORT bool rtc::SocketAddressFromSockAddrStorage(const sockaddr_storage & saddr,SocketAddress * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023714"></a>

## rtc::EmptySocketAddressWithFamily

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address.h, строка 205 · prototype

```
SocketAddress rtc::EmptySocketAddressWithFamily(int family)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023715"></a>

## rtc::SocketAddressPair::SocketAddressPair

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address_pair.h, строка 25 · function

```
rtc::SocketAddressPair::SocketAddressPair()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-2023716"></a>

## rtc::SocketAddressPair::SocketAddressPair

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address_pair.h, строка 26 · prototype

```
rtc::SocketAddressPair::SocketAddressPair(const SocketAddress & srs,const SocketAddress & dest)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023717"></a>

## rtc::SocketAddressPair::source

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address_pair.h, строка 28 · function

```
const SocketAddress & rtc::SocketAddressPair::source() const
```

Границы Ctags · строки 28–28

```
28 Возвращает src_
```

<a id="sym-2023718"></a>

## rtc::SocketAddressPair::destination

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address_pair.h, строка 29 · function

```
const SocketAddress & rtc::SocketAddressPair::destination() const
```

Границы Ctags · строки 29–29

```
29 Возвращает dest_
```

<a id="sym-2023719"></a>

## rtc::SocketAddressPair::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address_pair.h, строка 31 · prototype

```
bool rtc::SocketAddressPair::operator ==(const SocketAddressPair & r) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023720"></a>

## rtc::SocketAddressPair::operator <

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address_pair.h, строка 32 · prototype

```
bool rtc::SocketAddressPair::operator <(const SocketAddressPair & r) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023721"></a>

## rtc::SocketAddressPair::Hash

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_address_pair.h, строка 34 · prototype

```
size_t rtc::SocketAddressPair::Hash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023722"></a>

## rtc::SocketFactory::~SocketFactory

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_factory.h, строка 20 · function

```
rtc::SocketFactory::~SocketFactory()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-2023723"></a>

## rtc::SocketFactory::CreateSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_factory.h, строка 23 · prototype

```
Socket * rtc::SocketFactory::CreateSocket(int family,int type)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023724"></a>

## rtc::SocketServer::CreateDefault

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_server.h, строка 37 · prototype

```
std::unique_ptr<SocketServer> rtc::SocketServer::CreateDefault()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023725"></a>

## rtc::SocketServer::SetMessageQueue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_server.h, строка 42 · function

```
void rtc::SocketServer::SetMessageQueue(Thread * queue)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-2023726"></a>

## rtc::SocketServer::Wait

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_server.h, строка 49 · prototype

```
bool rtc::SocketServer::Wait(webrtc::TimeDelta max_wait_duration,bool process_io)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023727"></a>

## rtc::SocketServer::WakeUp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_server.h, строка 52 · prototype

```
void rtc::SocketServer::WakeUp()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023728"></a>

## rtc::SocketServer::set_network_binder

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_server.h, строка 56 · function

```
void rtc::SocketServer::set_network_binder(NetworkBinderInterface * binder)
```

Выполняет присваивание network_binder_ из binder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–58

```
57 Записывает в network_binder_ значение binder
```

<a id="sym-2023729"></a>

## rtc::SocketServer::network_binder

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_server.h, строка 59 · function

```
NetworkBinderInterface * rtc::SocketServer::network_binder() const
```

AST · строки 59–59

```
59 Возвращает network_binder_
```

<a id="sym-2023730"></a>

## rtc::SocketStream::SocketStream

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_stream.h, строка 26 · prototype

```
rtc::SocketStream::SocketStream(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023731"></a>

## rtc::SocketStream::SocketStream

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_stream.h, строка 29 · prototype

```
rtc::SocketStream::SocketStream(const SocketStream &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023732"></a>

## rtc::SocketStream::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_stream.h, строка 30 · prototype

```
SocketStream & rtc::SocketStream::operator =(const SocketStream &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023733"></a>

## rtc::SocketStream::Attach

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_stream.h, строка 32 · prototype

```
void rtc::SocketStream::Attach(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023734"></a>

## rtc::SocketStream::Detach

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_stream.h, строка 33 · prototype

```
Socket * rtc::SocketStream::Detach()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023735"></a>

## rtc::SocketStream::GetSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_stream.h, строка 35 · function

```
Socket * rtc::SocketStream::GetSocket()
```

AST · строки 35–35

```
35 Возвращает socket_
```

<a id="sym-2023736"></a>

## rtc::SocketStream::GetState

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_stream.h, строка 37 · prototype

```
StreamState rtc::SocketStream::GetState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023737"></a>

## rtc::SocketStream::Read

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_stream.h, строка 39 · prototype

```
StreamResult rtc::SocketStream::Read(void * buffer,size_t buffer_len,size_t * read,int * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023738"></a>

## rtc::SocketStream::Write

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_stream.h, строка 44 · prototype

```
StreamResult rtc::SocketStream::Write(const void * data,size_t data_len,size_t * written,int * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023739"></a>

## rtc::SocketStream::Close

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_stream.h, строка 49 · prototype

```
void rtc::SocketStream::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023740"></a>

## rtc::SocketStream::OnConnectEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_stream.h, строка 52 · prototype

```
void rtc::SocketStream::OnConnectEvent(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023741"></a>

## rtc::SocketStream::OnReadEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_stream.h, строка 53 · prototype

```
void rtc::SocketStream::OnReadEvent(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023742"></a>

## rtc::SocketStream::OnWriteEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_stream.h, строка 54 · prototype

```
void rtc::SocketStream::OnWriteEvent(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023743"></a>

## rtc::SocketStream::OnCloseEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_stream.h, строка 55 · prototype

```
void rtc::SocketStream::OnCloseEvent(Socket * socket,int err)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023744"></a>

## rtc::SocketTest::SocketTest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 25 · function

```
rtc::SocketTest::SocketTest(rtc::SocketFactory * socket_factory)
```

AST · строки 25–28

```
26 Инициализирует — : kIPv4Loopback(INADDR_LOOPBACK), kIPv6Loopback(in6addr_loopback), socket_factory_(socket_factory)
28 Пустое тело функции.
```

<a id="sym-2023745"></a>

## rtc::SocketTest::TestConnectIPv4

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 29 · prototype

```
void rtc::SocketTest::TestConnectIPv4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023746"></a>

## rtc::SocketTest::TestConnectIPv6

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 30 · prototype

```
void rtc::SocketTest::TestConnectIPv6()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023747"></a>

## rtc::SocketTest::TestConnectWithDnsLookupIPv4

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 31 · prototype

```
void rtc::SocketTest::TestConnectWithDnsLookupIPv4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023748"></a>

## rtc::SocketTest::TestConnectWithDnsLookupIPv6

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 32 · prototype

```
void rtc::SocketTest::TestConnectWithDnsLookupIPv6()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023749"></a>

## rtc::SocketTest::TestConnectFailIPv4

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 33 · prototype

```
void rtc::SocketTest::TestConnectFailIPv4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023750"></a>

## rtc::SocketTest::TestConnectFailIPv6

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 34 · prototype

```
void rtc::SocketTest::TestConnectFailIPv6()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023751"></a>

## rtc::SocketTest::TestConnectWithDnsLookupFailIPv4

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 35 · prototype

```
void rtc::SocketTest::TestConnectWithDnsLookupFailIPv4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023752"></a>

## rtc::SocketTest::TestConnectWithDnsLookupFailIPv6

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 36 · prototype

```
void rtc::SocketTest::TestConnectWithDnsLookupFailIPv6()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023753"></a>

## rtc::SocketTest::TestConnectWithClosedSocketIPv4

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 37 · prototype

```
void rtc::SocketTest::TestConnectWithClosedSocketIPv4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023754"></a>

## rtc::SocketTest::TestConnectWithClosedSocketIPv6

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 38 · prototype

```
void rtc::SocketTest::TestConnectWithClosedSocketIPv6()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023755"></a>

## rtc::SocketTest::TestConnectWhileNotClosedIPv4

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 39 · prototype

```
void rtc::SocketTest::TestConnectWhileNotClosedIPv4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023756"></a>

## rtc::SocketTest::TestConnectWhileNotClosedIPv6

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 40 · prototype

```
void rtc::SocketTest::TestConnectWhileNotClosedIPv6()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023757"></a>

## rtc::SocketTest::TestServerCloseDuringConnectIPv4

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 41 · prototype

```
void rtc::SocketTest::TestServerCloseDuringConnectIPv4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023758"></a>

## rtc::SocketTest::TestServerCloseDuringConnectIPv6

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 42 · prototype

```
void rtc::SocketTest::TestServerCloseDuringConnectIPv6()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023759"></a>

## rtc::SocketTest::TestClientCloseDuringConnectIPv4

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 43 · prototype

```
void rtc::SocketTest::TestClientCloseDuringConnectIPv4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023760"></a>

## rtc::SocketTest::TestClientCloseDuringConnectIPv6

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 44 · prototype

```
void rtc::SocketTest::TestClientCloseDuringConnectIPv6()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023761"></a>

## rtc::SocketTest::TestServerCloseIPv4

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 45 · prototype

```
void rtc::SocketTest::TestServerCloseIPv4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023762"></a>

## rtc::SocketTest::TestServerCloseIPv6

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 46 · prototype

```
void rtc::SocketTest::TestServerCloseIPv6()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023763"></a>

## rtc::SocketTest::TestCloseInClosedCallbackIPv4

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 47 · prototype

```
void rtc::SocketTest::TestCloseInClosedCallbackIPv4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023764"></a>

## rtc::SocketTest::TestCloseInClosedCallbackIPv6

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 48 · prototype

```
void rtc::SocketTest::TestCloseInClosedCallbackIPv6()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023765"></a>

## rtc::SocketTest::TestDeleteInReadCallbackIPv4

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 49 · prototype

```
void rtc::SocketTest::TestDeleteInReadCallbackIPv4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023766"></a>

## rtc::SocketTest::TestDeleteInReadCallbackIPv6

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 50 · prototype

```
void rtc::SocketTest::TestDeleteInReadCallbackIPv6()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023767"></a>

## rtc::SocketTest::TestSocketServerWaitIPv4

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 51 · prototype

```
void rtc::SocketTest::TestSocketServerWaitIPv4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023768"></a>

## rtc::SocketTest::TestSocketServerWaitIPv6

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 52 · prototype

```
void rtc::SocketTest::TestSocketServerWaitIPv6()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023769"></a>

## rtc::SocketTest::TestTcpIPv4

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 53 · prototype

```
void rtc::SocketTest::TestTcpIPv4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023770"></a>

## rtc::SocketTest::TestTcpIPv6

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 54 · prototype

```
void rtc::SocketTest::TestTcpIPv6()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023771"></a>

## rtc::SocketTest::TestSingleFlowControlCallbackIPv4

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 55 · prototype

```
void rtc::SocketTest::TestSingleFlowControlCallbackIPv4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023772"></a>

## rtc::SocketTest::TestSingleFlowControlCallbackIPv6

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 56 · prototype

```
void rtc::SocketTest::TestSingleFlowControlCallbackIPv6()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023773"></a>

## rtc::SocketTest::TestUdpIPv4

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 57 · prototype

```
void rtc::SocketTest::TestUdpIPv4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023774"></a>

## rtc::SocketTest::TestUdpIPv6

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 58 · prototype

```
void rtc::SocketTest::TestUdpIPv6()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023775"></a>

## rtc::SocketTest::TestUdpReadyToSendIPv4

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 59 · prototype

```
void rtc::SocketTest::TestUdpReadyToSendIPv4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023776"></a>

## rtc::SocketTest::TestUdpReadyToSendIPv6

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 60 · prototype

```
void rtc::SocketTest::TestUdpReadyToSendIPv6()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023777"></a>

## rtc::SocketTest::TestGetSetOptionsIPv4

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 61 · prototype

```
void rtc::SocketTest::TestGetSetOptionsIPv4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023778"></a>

## rtc::SocketTest::TestGetSetOptionsIPv6

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 62 · prototype

```
void rtc::SocketTest::TestGetSetOptionsIPv6()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023779"></a>

## rtc::SocketTest::TestSocketRecvTimestampIPv4

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 63 · prototype

```
void rtc::SocketTest::TestSocketRecvTimestampIPv4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023780"></a>

## rtc::SocketTest::TestSocketRecvTimestampIPv6

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 64 · prototype

```
void rtc::SocketTest::TestSocketRecvTimestampIPv6()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023781"></a>

## rtc::SocketTest::TestUdpSocketRecvTimestampUseRtcEpochIPv4

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 65 · prototype

```
void rtc::SocketTest::TestUdpSocketRecvTimestampUseRtcEpochIPv4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023782"></a>

## rtc::SocketTest::TestUdpSocketRecvTimestampUseRtcEpochIPv6

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 66 · prototype

```
void rtc::SocketTest::TestUdpSocketRecvTimestampUseRtcEpochIPv6()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023783"></a>

## rtc::SocketTest::TcpInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 73 · prototype

```
void rtc::SocketTest::TcpInternal(const IPAddress & loopback,size_t data_size,ptrdiff_t max_send_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023784"></a>

## rtc::SocketTest::ConnectInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 78 · prototype

```
void rtc::SocketTest::ConnectInternal(const IPAddress & loopback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023785"></a>

## rtc::SocketTest::ConnectWithDnsLookupInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 79 · prototype

```
void rtc::SocketTest::ConnectWithDnsLookupInternal(const IPAddress & loopback,absl::string_view host)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023786"></a>

## rtc::SocketTest::ConnectFailInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 81 · prototype

```
void rtc::SocketTest::ConnectFailInternal(const IPAddress & loopback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023787"></a>

## rtc::SocketTest::ConnectWithDnsLookupFailInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 83 · prototype

```
void rtc::SocketTest::ConnectWithDnsLookupFailInternal(const IPAddress & loopback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023788"></a>

## rtc::SocketTest::ConnectWithClosedSocketInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 84 · prototype

```
void rtc::SocketTest::ConnectWithClosedSocketInternal(const IPAddress & loopback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023789"></a>

## rtc::SocketTest::ConnectWhileNotClosedInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 85 · prototype

```
void rtc::SocketTest::ConnectWhileNotClosedInternal(const IPAddress & loopback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023790"></a>

## rtc::SocketTest::ServerCloseDuringConnectInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 86 · prototype

```
void rtc::SocketTest::ServerCloseDuringConnectInternal(const IPAddress & loopback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023791"></a>

## rtc::SocketTest::ClientCloseDuringConnectInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 87 · prototype

```
void rtc::SocketTest::ClientCloseDuringConnectInternal(const IPAddress & loopback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023792"></a>

## rtc::SocketTest::ServerCloseInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 88 · prototype

```
void rtc::SocketTest::ServerCloseInternal(const IPAddress & loopback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023793"></a>

## rtc::SocketTest::CloseInClosedCallbackInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 89 · prototype

```
void rtc::SocketTest::CloseInClosedCallbackInternal(const IPAddress & loopback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023794"></a>

## rtc::SocketTest::DeleteInReadCallbackInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 90 · prototype

```
void rtc::SocketTest::DeleteInReadCallbackInternal(const IPAddress & loopback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023795"></a>

## rtc::SocketTest::SocketServerWaitInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 91 · prototype

```
void rtc::SocketTest::SocketServerWaitInternal(const IPAddress & loopback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023796"></a>

## rtc::SocketTest::SingleFlowControlCallbackInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 92 · prototype

```
void rtc::SocketTest::SingleFlowControlCallbackInternal(const IPAddress & loopback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023797"></a>

## rtc::SocketTest::UdpInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 93 · prototype

```
void rtc::SocketTest::UdpInternal(const IPAddress & loopback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023798"></a>

## rtc::SocketTest::UdpReadyToSend

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 94 · prototype

```
void rtc::SocketTest::UdpReadyToSend(const IPAddress & loopback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023799"></a>

## rtc::SocketTest::GetSetOptionsInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 95 · prototype

```
void rtc::SocketTest::GetSetOptionsInternal(const IPAddress & loopback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023800"></a>

## rtc::SocketTest::SocketRecvTimestamp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 96 · prototype

```
void rtc::SocketTest::SocketRecvTimestamp(const IPAddress & loopback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023801"></a>

## rtc::SocketTest::UdpSocketRecvTimestampUseRtcEpoch

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 97 · prototype

```
void rtc::SocketTest::UdpSocketRecvTimestampUseRtcEpoch(const IPAddress & loopback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023802"></a>

## rtc::IsUnspecOrEmptyIP

Source/ThirdParty/WebRTC/5414/Include/rtc_base/socket_unittest.h, строка 104 · prototype

```
bool rtc::IsUnspecOrEmptyIP(const IPAddress & address)
```

Комментарий исходника

```
For unbound sockets, GetLocalAddress / GetRemoteAddress return AF_UNSPEC
values on Windows, but an empty address of the same family on Linux/MacOS X.
```

<a id="sym-2023803"></a>

## rtc::SSLAdapterFactory::~SSLAdapterFactory

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_adapter.h, строка 35 · function

```
rtc::SSLAdapterFactory::~SSLAdapterFactory()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-2023804"></a>

## rtc::SSLAdapterFactory::SetMode

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_adapter.h, строка 38 · prototype

```
void rtc::SSLAdapterFactory::SetMode(SSLMode mode)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023805"></a>

## rtc::SSLAdapterFactory::SetCertVerifier

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_adapter.h, строка 41 · prototype

```
void rtc::SSLAdapterFactory::SetCertVerifier(SSLCertificateVerifier * ssl_cert_verifier)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023806"></a>

## rtc::SSLAdapterFactory::SetIdentity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_adapter.h, строка 45 · prototype

```
void rtc::SSLAdapterFactory::SetIdentity(std::unique_ptr<SSLIdentity> identity)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023807"></a>

## rtc::SSLAdapterFactory::SetRole

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_adapter.h, строка 48 · prototype

```
void rtc::SSLAdapterFactory::SetRole(SSLRole role)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023808"></a>

## rtc::SSLAdapterFactory::SetIgnoreBadCert

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_adapter.h, строка 52 · prototype

```
void rtc::SSLAdapterFactory::SetIgnoreBadCert(bool ignore)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023809"></a>

## rtc::SSLAdapterFactory::CreateAdapter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_adapter.h, строка 55 · prototype

```
SSLAdapter * rtc::SSLAdapterFactory::CreateAdapter(Socket * socket)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023810"></a>

## rtc::SSLAdapterFactory::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_adapter.h, строка 57 · prototype

```
std::unique_ptr<SSLAdapterFactory> rtc::SSLAdapterFactory::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023811"></a>

## rtc::SSLAdapter::SSLAdapter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_adapter.h, строка 67 · function

```
rtc::SSLAdapter::SSLAdapter(Socket * socket)
```

AST · строки 67–67

```
67 Инициализирует — : AsyncSocketAdapter(socket)
67 Пустое тело функции.
```

<a id="sym-2023812"></a>

## rtc::SSLAdapter::SetIgnoreBadCert

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_adapter.h, строка 73 · prototype

```
void rtc::SSLAdapter::SetIgnoreBadCert(bool ignore)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023813"></a>

## rtc::SSLAdapter::SetAlpnProtocols

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_adapter.h, строка 75 · prototype

```
void rtc::SSLAdapter::SetAlpnProtocols(const std::vector<std::string> & protos)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023814"></a>

## rtc::SSLAdapter::SetEllipticCurves

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_adapter.h, строка 76 · prototype

```
void rtc::SSLAdapter::SetEllipticCurves(const std::vector<std::string> & curves)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023815"></a>

## rtc::SSLAdapter::SetMode

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_adapter.h, строка 79 · prototype

```
void rtc::SSLAdapter::SetMode(SSLMode mode)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023816"></a>

## rtc::SSLAdapter::SetCertVerifier

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_adapter.h, строка 81 · prototype

```
void rtc::SSLAdapter::SetCertVerifier(SSLCertificateVerifier * ssl_cert_verifier)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023817"></a>

## rtc::SSLAdapter::SetIdentity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_adapter.h, строка 85 · prototype

```
void rtc::SSLAdapter::SetIdentity(std::unique_ptr<SSLIdentity> identity)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023818"></a>

## rtc::SSLAdapter::SetRole

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_adapter.h, строка 88 · prototype

```
void rtc::SSLAdapter::SetRole(SSLRole role)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023819"></a>

## rtc::SSLAdapter::StartSSL

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_adapter.h, строка 93 · prototype

```
int rtc::SSLAdapter::StartSSL(absl::string_view hostname)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023820"></a>

## rtc::SSLAdapter::IsResumedSession

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_adapter.h, строка 100 · prototype

```
bool rtc::SSLAdapter::IsResumedSession()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023821"></a>

## rtc::SSLAdapter::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_adapter.h, строка 105 · prototype

```
SSLAdapter * rtc::SSLAdapter::Create(Socket * socket)
```

Комментарий исходника

```
Create the default SSL adapter for this platform. On failure, returns null
and deletes `socket`. Otherwise, the returned SSLAdapter takes ownership
of `socket`.
```

<a id="sym-2023822"></a>

## rtc::SSLAdapter::Listen

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_adapter.h, строка 109 · function

```
int rtc::SSLAdapter::Listen(int backlog)
```

Передаёт управление RTC_CHECK с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 109–109

```
109 Вызывает RTC_CHECK(false)
```

<a id="sym-2023823"></a>

## rtc::SSLAdapter::Accept

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_adapter.h, строка 110 · function

```
Socket * rtc::SSLAdapter::Accept(SocketAddress * paddr)
```

Передаёт управление RTC_CHECK с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 110–110

```
110 Вызывает RTC_CHECK(false)
```

<a id="sym-2023824"></a>

## rtc::InitializeSSL

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_adapter.h, строка 117 · prototype

```
RTC_EXPORT bool rtc::InitializeSSL()
```

Комментарий исходника

```
Call this on the main thread, before using SSL.
Call CleanupSSL when finished with SSL.
```

<a id="sym-2023825"></a>

## rtc::CleanupSSL

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_adapter.h, строка 120 · prototype

```
RTC_EXPORT bool rtc::CleanupSSL()
```

Комментарий исходника

```
Call to cleanup additional threads, and also the main thread.
```

<a id="sym-2023826"></a>

## rtc::SSLCertificateStats::SSLCertificateStats

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_certificate.h, строка 32 · prototype

```
rtc::SSLCertificateStats::SSLCertificateStats(std::string && fingerprint,std::string && fingerprint_algorithm,std::string && base64_certificate,std::unique_ptr<SSLCertificateStats> issuer)
```

Вхождение вызова · строки 32–35

```
32 В теле другой функции вызывается SSLCertificateStats(std::string&& fingerprint, std::string&& fingerprint_algorithm, std::string&& base64_certificate, std::unique_ptr<SSLCertificateStats> issuer). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2023827"></a>

## rtc::SSLCertificateStats::~SSLCertificateStats

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_certificate.h, строка 36 · prototype

```
rtc::SSLCertificateStats::~SSLCertificateStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023828"></a>

## rtc::SSLCertificateStats::Copy

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_certificate.h, строка 42 · prototype

```
std::unique_ptr<SSLCertificateStats> rtc::SSLCertificateStats::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023829"></a>

## rtc::SSLCertificate::FromPEMString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_certificate.h, строка 60 · prototype

```
std::unique_ptr<SSLCertificate> rtc::SSLCertificate::FromPEMString(absl::string_view pem_string)
```

Комментарий исходника

```
Parses and builds a certificate from a PEM encoded string.
Returns null on failure.
The length of the string representation of the certificate is
stored in *pem_length if it is non-null, and only if
parsing was successful.
```

<a id="sym-2023830"></a>

## rtc::SSLCertificate::~SSLCertificate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_certificate.h, строка 62 · prototype

```
rtc::SSLCertificate::~SSLCertificate()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2023831"></a>

## rtc::SSLCertificate::Clone

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_certificate.h, строка 66 · prototype

```
std::unique_ptr<SSLCertificate> rtc::SSLCertificate::Clone() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023832"></a>

## rtc::SSLCertificate::ToPEMString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_certificate.h, строка 69 · prototype

```
std::string rtc::SSLCertificate::ToPEMString() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023833"></a>

## rtc::SSLCertificate::ToDER

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_certificate.h, строка 72 · prototype

```
void rtc::SSLCertificate::ToDER(Buffer * der_buffer) const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023834"></a>

## rtc::SSLCertificate::GetSignatureDigestAlgorithm

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_certificate.h, строка 76 · prototype

```
bool rtc::SSLCertificate::GetSignatureDigestAlgorithm(std::string * algorithm) const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023835"></a>

## rtc::SSLCertificate::ComputeDigest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_certificate.h, строка 79 · prototype

```
bool rtc::SSLCertificate::ComputeDigest(absl::string_view algorithm,unsigned char * digest,size_t size,size_t * length) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023836"></a>

## rtc::SSLCertificate::CertificateExpirationTime

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_certificate.h, строка 86 · prototype

```
int64_t rtc::SSLCertificate::CertificateExpirationTime() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023837"></a>

## rtc::SSLCertificate::GetStats

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_certificate.h, строка 91 · prototype

```
std::unique_ptr<SSLCertificateStats> rtc::SSLCertificate::GetStats() const
```

Комментарий исходника

```
Gets information (fingerprint, etc.) about this certificate. This is used
for certificate stats, see
https://w3c.github.io/webrtc-stats/#certificatestats-dict*.
```

<a id="sym-2023838"></a>

## rtc::SSLCertChain::SSLCertChain

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_certificate.h, строка 99 · prototype

```
rtc::SSLCertChain::SSLCertChain(std::unique_ptr<SSLCertificate> single_cert)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023839"></a>

## rtc::SSLCertChain::SSLCertChain

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_certificate.h, строка 100 · prototype

```
rtc::SSLCertChain::SSLCertChain(std::vector<std::unique_ptr<SSLCertificate>> certs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023840"></a>

## rtc::SSLCertChain::SSLCertChain

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_certificate.h, строка 102 · prototype

```
rtc::SSLCertChain::SSLCertChain(SSLCertChain &&)
```

Комментарий исходника

```
Allow move semantics for the object.
```

<a id="sym-2023841"></a>

## rtc::SSLCertChain::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_certificate.h, строка 103 · prototype

```
SSLCertChain & rtc::SSLCertChain::operator =(SSLCertChain &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023842"></a>

## rtc::SSLCertChain::~SSLCertChain

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_certificate.h, строка 105 · prototype

```
rtc::SSLCertChain::~SSLCertChain()
```

Реализация для этой записи пока не установлена.

<a id="sym-2023843"></a>

## rtc::SSLCertChain::SSLCertChain

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_certificate.h, строка 107 · prototype

```
rtc::SSLCertChain::SSLCertChain(const SSLCertChain &)
```

Явное объявление · строки 107–107

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023844"></a>

## rtc::SSLCertChain::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_certificate.h, строка 108 · prototype

```
SSLCertChain & rtc::SSLCertChain::operator =(const SSLCertChain &)
```

Явное объявление · строки 108–108

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023845"></a>

## rtc::SSLCertChain::GetSize

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_certificate.h, строка 111 · function

```
size_t rtc::SSLCertChain::GetSize() const
```

Возвращает результат certs_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает certs_.size()
```

<a id="sym-2023846"></a>

## rtc::SSLCertChain::Get

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_certificate.h, строка 114 · function

```
const SSLCertificate & rtc::SSLCertChain::Get(size_t pos) const
```

Границы Ctags · строки 114–114

```
114 Возвращает *(certs_[pos])
```

<a id="sym-2023847"></a>

## rtc::SSLCertChain::Clone

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_certificate.h, строка 118 · prototype

```
std::unique_ptr<SSLCertChain> rtc::SSLCertChain::Clone() const
```

Комментарий исходника

```
Returns a new SSLCertChain object instance wrapping the same underlying
certificate chain.
```

<a id="sym-2023848"></a>

## rtc::SSLCertChain::GetStats

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_certificate.h, строка 123 · prototype

```
std::unique_ptr<SSLCertificateStats> rtc::SSLCertChain::GetStats() const
```

Комментарий исходника

```
Gets information (fingerprint, etc.) about this certificate chain. This is
used for certificate stats, see
https://w3c.github.io/webrtc-stats/#certificatestats-dict*.
```

<a id="sym-2023849"></a>

## rtc::SSLCertificateVerifier::~SSLCertificateVerifier

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_certificate.h, строка 134 · prototype

```
rtc::SSLCertificateVerifier::~SSLCertificateVerifier()
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2023850"></a>

## rtc::SSLCertificateVerifier::Verify

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_certificate.h, строка 137 · prototype

```
bool rtc::SSLCertificateVerifier::Verify(const SSLCertificate & certificate)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023851"></a>

## rtc::SSLFingerprint::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_fingerprint.h, строка 31 · prototype

```
SSLFingerprint * rtc::SSLFingerprint::Create(absl::string_view algorithm,const rtc::SSLIdentity * identity)
```

Комментарий исходника

```
TODO(steveanton): Remove once downstream projects have moved off of this.
```

<a id="sym-2023852"></a>

## rtc::SSLFingerprint::CreateUnique

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_fingerprint.h, строка 34 · prototype

```
std::unique_ptr<SSLFingerprint> rtc::SSLFingerprint::CreateUnique(absl::string_view algorithm,const rtc::SSLIdentity & identity)
```

Комментарий исходника

```
TODO(steveanton): Rename to Create once projects have migrated.
```

<a id="sym-2023853"></a>

## rtc::SSLFingerprint::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_fingerprint.h, строка 38 · prototype

```
std::unique_ptr<SSLFingerprint> rtc::SSLFingerprint::Create(absl::string_view algorithm,const rtc::SSLCertificate & cert)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023854"></a>

## rtc::SSLFingerprint::CreateFromRfc4572

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_fingerprint.h, строка 43 · prototype

```
SSLFingerprint * rtc::SSLFingerprint::CreateFromRfc4572(absl::string_view algorithm,absl::string_view fingerprint)
```

Комментарий исходника

```
TODO(steveanton): Remove once downstream projects have moved off of this.
```

<a id="sym-2023855"></a>

## rtc::SSLFingerprint::CreateUniqueFromRfc4572

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_fingerprint.h, строка 46 · prototype

```
std::unique_ptr<SSLFingerprint> rtc::SSLFingerprint::CreateUniqueFromRfc4572(absl::string_view algorithm,absl::string_view fingerprint)
```

Комментарий исходника

```
TODO(steveanton): Rename to CreateFromRfc4572 once projects have migrated.
```

<a id="sym-2023856"></a>

## rtc::SSLFingerprint::CreateFromCertificate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_fingerprint.h, строка 52 · prototype

```
std::unique_ptr<SSLFingerprint> rtc::SSLFingerprint::CreateFromCertificate(const RTCCertificate & cert)
```

Комментарий исходника

```
Creates a fingerprint from a certificate, using the same digest algorithm
as the certificate's signature.
```

<a id="sym-2023857"></a>

## rtc::SSLFingerprint::SSLFingerprint

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_fingerprint.h, строка 55 · prototype

```
rtc::SSLFingerprint::SSLFingerprint(absl::string_view algorithm,ArrayView<const uint8_t> digest_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023858"></a>

## rtc::SSLFingerprint::SSLFingerprint

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_fingerprint.h, строка 58 · prototype

```
rtc::SSLFingerprint::SSLFingerprint(absl::string_view algorithm,const uint8_t * digest_in,size_t digest_len)
```

Комментарий исходника

```
TODO(steveanton): Remove once downstream projects have moved off of this.
```

<a id="sym-2023859"></a>

## rtc::SSLFingerprint::SSLFingerprint

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_fingerprint.h, строка 62 · prototype

```
rtc::SSLFingerprint::SSLFingerprint(const SSLFingerprint & from)
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2023860"></a>

## rtc::SSLFingerprint::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_fingerprint.h, строка 63 · prototype

```
SSLFingerprint & rtc::SSLFingerprint::operator =(const SSLFingerprint & from)
```

Явное объявление · строки 63–63

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2023861"></a>

## rtc::SSLFingerprint::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_fingerprint.h, строка 65 · prototype

```
bool rtc::SSLFingerprint::operator ==(const SSLFingerprint & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023862"></a>

## rtc::SSLFingerprint::GetRfc4572Fingerprint

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_fingerprint.h, строка 67 · prototype

```
std::string rtc::SSLFingerprint::GetRfc4572Fingerprint() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023863"></a>

## rtc::SSLFingerprint::ToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_fingerprint.h, строка 69 · prototype

```
std::string rtc::SSLFingerprint::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023864"></a>

## rtc::KeyParams::KeyParams

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_identity.h, строка 57 · prototype

```
rtc::KeyParams::KeyParams(KeyType key_type=KT_DEFAULT)
```

Комментарий исходника

```
Generate a KeyParams object from a simple KeyType, using default params.
```

<a id="sym-2023865"></a>

## rtc::KeyParams::RSA

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_identity.h, строка 60 · prototype

```
KeyParams rtc::KeyParams::RSA(int mod_size=kRsaDefaultModSize,int pub_exp=kRsaDefaultExponent)
```

Комментарий исходника

```
Generate a a KeyParams for RSA with explicit parameters.
```

<a id="sym-2023866"></a>

## rtc::KeyParams::ECDSA

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_identity.h, строка 64 · prototype

```
KeyParams rtc::KeyParams::ECDSA(ECCurve curve=EC_NIST_P256)
```

Комментарий исходника

```
Generate a a KeyParams for ECDSA specifying the curve.
```

<a id="sym-2023867"></a>

## rtc::KeyParams::IsValid

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_identity.h, строка 69 · prototype

```
bool rtc::KeyParams::IsValid() const
```

Комментарий исходника

```
Check validity of a KeyParams object. Since the factory functions have
no way of returning errors, this function can be called after creation
to make sure the parameters are OK.
```

<a id="sym-2023868"></a>

## rtc::KeyParams::rsa_params

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_identity.h, строка 71 · prototype

```
RSAParams rtc::KeyParams::rsa_params() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023869"></a>

## rtc::KeyParams::ec_curve

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_identity.h, строка 73 · prototype

```
ECCurve rtc::KeyParams::ec_curve() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2023870"></a>

## rtc::KeyParams::type

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_identity.h, строка 75 · function

```
KeyType rtc::KeyParams::type() const
```

AST · строки 75–75

```
75 Возвращает type_
```

<a id="sym-2023871"></a>

## rtc::IntKeyTypeFamilyToKeyType

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_identity.h, строка 88 · prototype

```
KeyType rtc::IntKeyTypeFamilyToKeyType(int key_type_family)
```

Комментарий исходника

```
TODO(hbos): Remove once rtc::KeyType (to be modified) and
blink::WebRTCKeyType (to be landed) match. By using this function in Chromium
appropriately we can change KeyType enum -> class without breaking Chromium.
```

<a id="sym-2023872"></a>

## rtc::SSLIdentity::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_identity.h, строка 113 · prototype

```
std::unique_ptr<SSLIdentity> rtc::SSLIdentity::Create(absl::string_view common_name,const KeyParams & key_param,time_t certificate_lifetime)
```

Комментарий исходника

```
Generates an identity (keypair and self-signed certificate). If
`common_name` is non-empty, it will be used for the certificate's subject
and issuer name, otherwise a random string will be used. The key type and
parameters are defined in `key_param`. The certificate's lifetime in
seconds from the current time is defined in `certificate_lifetime`; it
should be a non-negative number.
Returns null on failure.
Caller is responsible for freeing the returned object.
```

<a id="sym-2023873"></a>

## rtc::SSLIdentity::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_identity.h, строка 116 · prototype

```
std::unique_ptr<SSLIdentity> rtc::SSLIdentity::Create(absl::string_view common_name,const KeyParams & key_param)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023874"></a>

## rtc::SSLIdentity::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_identity.h, строка 118 · prototype

```
std::unique_ptr<SSLIdentity> rtc::SSLIdentity::Create(absl::string_view common_name,KeyType key_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023875"></a>

## rtc::SSLIdentity::CreateForTest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_identity.h, строка 122 · prototype

```
std::unique_ptr<SSLIdentity> rtc::SSLIdentity::CreateForTest(const SSLIdentityParams & params)
```

Комментарий исходника

```
Allows fine-grained control over expiration time.
```

<a id="sym-2023876"></a>

## rtc::SSLIdentity::CreateFromPEMStrings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_identity.h, строка 126 · prototype

```
std::unique_ptr<SSLIdentity> rtc::SSLIdentity::CreateFromPEMStrings(absl::string_view private_key,absl::string_view certificate)
```

Комментарий исходника

```
Construct an identity from a private key and a certificate.
```

<a id="sym-2023877"></a>

## rtc::SSLIdentity::CreateFromPEMChainStrings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_identity.h, строка 131 · prototype

```
std::unique_ptr<SSLIdentity> rtc::SSLIdentity::CreateFromPEMChainStrings(absl::string_view private_key,absl::string_view certificate_chain)
```

Комментарий исходника

```
Construct an identity from a private key and a certificate chain.
```

<a id="sym-2023878"></a>

## rtc::SSLIdentity::~SSLIdentity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_identity.h, строка 135 · function

```
rtc::SSLIdentity::~SSLIdentity()
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-2023879"></a>

## rtc::SSLIdentity::Clone

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_identity.h, строка 139 · function

```
std::unique_ptr<SSLIdentity> rtc::SSLIdentity::Clone() const
```

Возвращает результат CloneInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает CloneInternal()
```

<a id="sym-2023880"></a>

## rtc::SSLIdentity::certificate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_identity.h, строка 142 · prototype

```
const SSLCertificate & rtc::SSLIdentity::certificate() const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023881"></a>

## rtc::SSLIdentity::cert_chain

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_identity.h, строка 144 · prototype

```
const SSLCertChain & rtc::SSLIdentity::cert_chain() const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023882"></a>

## rtc::SSLIdentity::PrivateKeyToPEMString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_identity.h, строка 145 · prototype

```
std::string rtc::SSLIdentity::PrivateKeyToPEMString() const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023883"></a>

## rtc::SSLIdentity::PublicKeyToPEMString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_identity.h, строка 146 · prototype

```
std::string rtc::SSLIdentity::PublicKeyToPEMString() const
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023884"></a>

## rtc::SSLIdentity::PemToDer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_identity.h, строка 149 · prototype

```
bool rtc::SSLIdentity::PemToDer(absl::string_view pem_type,absl::string_view pem_string,std::string * der)
```

Комментарий исходника

```
Helpers for parsing converting between PEM and DER format.
```

<a id="sym-2023885"></a>

## rtc::SSLIdentity::DerToPem

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_identity.h, строка 152 · prototype

```
std::string rtc::SSLIdentity::DerToPem(absl::string_view pem_type,const unsigned char * data,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023886"></a>

## rtc::SSLIdentity::CloneInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_identity.h, строка 157 · prototype

```
std::unique_ptr<SSLIdentity> rtc::SSLIdentity::CloneInternal() const
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023887"></a>

## rtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_identity.h, строка 160 · prototype

```
bool rtc::operator ==(const SSLIdentity & a,const SSLIdentity & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023888"></a>

## rtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_identity.h, строка 161 · prototype

```
bool rtc::operator !=(const SSLIdentity & a,const SSLIdentity & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023889"></a>

## rtc::ASN1TimeToSec

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_identity.h, строка 166 · prototype

```
int64_t rtc::ASN1TimeToSec(const unsigned char * s,size_t length,bool long_format)
```

Комментарий исходника

```
Convert from ASN1 time as restricted by RFC 5280 to seconds from 1970-01-01
00.00 ("epoch").  If the ASN1 time cannot be read, return -1.  The data at
`s` is not 0-terminated; its char count is defined by `length`.
```

<a id="sym-2023890"></a>

## rtc::SrtpCryptoSuiteToName

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 55 · prototype

```
std::string rtc::SrtpCryptoSuiteToName(int crypto_suite)
```

Комментарий исходника

```
Given the DTLS-SRTP protection profile ID, as defined in
https://tools.ietf.org/html/rfc4568#section-6.2 , return the SRTP profile
name, as defined in https://tools.ietf.org/html/rfc5764#section-4.1.2.
```

<a id="sym-2023891"></a>

## rtc::SrtpCryptoSuiteFromName

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 58 · prototype

```
int rtc::SrtpCryptoSuiteFromName(absl::string_view crypto_suite)
```

Комментарий исходника

```
The reverse of above conversion.
```

<a id="sym-2023892"></a>

## rtc::GetSrtpKeyAndSaltLengths

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 62 · prototype

```
bool rtc::GetSrtpKeyAndSaltLengths(int crypto_suite,int * key_length,int * salt_length)
```

Комментарий исходника

```
Get key length and salt length for given crypto suite. Returns true for
valid suites, otherwise false.
```

<a id="sym-2023893"></a>

## rtc::IsGcmCryptoSuite

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 67 · prototype

```
bool rtc::IsGcmCryptoSuite(int crypto_suite)
```

Комментарий исходника

```
Returns true if the given crypto suite id uses a GCM cipher.
```

<a id="sym-2023894"></a>

## rtc::IsGcmCryptoSuiteName

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 70 · prototype

```
bool rtc::IsGcmCryptoSuiteName(absl::string_view crypto_suite)
```

Комментарий исходника

```
Returns true if the given crypto suite name uses a GCM cipher.
```

<a id="sym-2023895"></a>

## rtc::SSLStreamAdapter::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 120 · prototype

```
std::unique_ptr<SSLStreamAdapter> rtc::SSLStreamAdapter::Create(std::unique_ptr<StreamInterface> stream)
```

Комментарий исходника

```
Instantiate an SSLStreamAdapter wrapping the given stream,
(using the selected implementation for the platform).
Caller is responsible for freeing the returned object.
```

<a id="sym-2023896"></a>

## rtc::SSLStreamAdapter::SSLStreamAdapter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 123 · prototype

```
rtc::SSLStreamAdapter::SSLStreamAdapter()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2023897"></a>

## rtc::SSLStreamAdapter::~SSLStreamAdapter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 124 · prototype

```
rtc::SSLStreamAdapter::~SSLStreamAdapter()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2023898"></a>

## rtc::SSLStreamAdapter::SetIdentity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 129 · prototype

```
void rtc::SSLStreamAdapter::SetIdentity(std::unique_ptr<SSLIdentity> identity)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023899"></a>

## rtc::SSLStreamAdapter::GetIdentityForTesting

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 130 · prototype

```
SSLIdentity * rtc::SSLStreamAdapter::GetIdentityForTesting() const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023900"></a>

## rtc::SSLStreamAdapter::SetServerRole

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 136 · prototype

```
void rtc::SSLStreamAdapter::SetServerRole(SSLRole role=SSL_SERVER)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023901"></a>

## rtc::SSLStreamAdapter::SetMode

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 139 · prototype

```
void rtc::SSLStreamAdapter::SetMode(SSLMode mode)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023902"></a>

## rtc::SSLStreamAdapter::SetMaxProtocolVersion

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 146 · prototype

```
void rtc::SSLStreamAdapter::SetMaxProtocolVersion(SSLProtocolVersion version)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023903"></a>

## rtc::SSLStreamAdapter::SetInitialRetransmissionTimeout

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 152 · prototype

```
void rtc::SSLStreamAdapter::SetInitialRetransmissionTimeout(int timeout_ms)
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023904"></a>

## rtc::SSLStreamAdapter::StartSSL

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 170 · prototype

```
int rtc::SSLStreamAdapter::StartSSL()
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023905"></a>

## rtc::SSLStreamAdapter::SetPeerCertificateDigest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 180 · prototype

```
bool rtc::SSLStreamAdapter::SetPeerCertificateDigest(absl::string_view digest_alg,const unsigned char * digest_val,size_t digest_len,SSLPeerCertificateDigestError * error=nullptr)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023906"></a>

## rtc::SSLStreamAdapter::GetPeerSSLCertChain

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 188 · prototype

```
std::unique_ptr<SSLCertChain> rtc::SSLStreamAdapter::GetPeerSSLCertChain() const
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023907"></a>

## rtc::SSLStreamAdapter::GetSslCipherSuite

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 192 · prototype

```
bool rtc::SSLStreamAdapter::GetSslCipherSuite(int * cipher_suite)
```

Комментарий исходника

```
Retrieves the IANA registration id of the cipher suite used for the
connection (e.g. 0x2F for "TLS_RSA_WITH_AES_128_CBC_SHA").
```

<a id="sym-2023908"></a>

## rtc::SSLStreamAdapter::GetSslVersion

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 196 · prototype

```
SSLProtocolVersion rtc::SSLStreamAdapter::GetSslVersion() const
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023909"></a>

## rtc::SSLStreamAdapter::GetSslVersionBytes

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 199 · prototype

```
bool rtc::SSLStreamAdapter::GetSslVersionBytes(int * version) const
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023910"></a>

## rtc::SSLStreamAdapter::ExportKeyingMaterial

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 213 · prototype

```
bool rtc::SSLStreamAdapter::ExportKeyingMaterial(absl::string_view label,const uint8_t * context,size_t context_len,bool use_context,uint8_t * result,size_t result_len)
```

Комментарий исходника

```
Key Exporter interface from RFC 5705
Arguments are:
label               -- the exporter label.
part of the RFC defining each exporter
usage (IN)
context/context_len -- a context to bind to for this connection;
optional, can be null, 0 (IN)
use_context         -- whether to use the context value
(needed to distinguish no context from
zero-length ones).
result              -- where to put the computed value
result_len          -- the length of the computed value
```

<a id="sym-2023911"></a>

## rtc::SSLStreamAdapter::SetDtlsSrtpCryptoSuites

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 221 · prototype

```
bool rtc::SSLStreamAdapter::SetDtlsSrtpCryptoSuites(const std::vector<int> & crypto_suites)
```

Комментарий исходника

```
DTLS-SRTP interface
```

<a id="sym-2023912"></a>

## rtc::SSLStreamAdapter::GetDtlsSrtpCryptoSuite

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 222 · prototype

```
bool rtc::SSLStreamAdapter::GetDtlsSrtpCryptoSuite(int * crypto_suite)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023913"></a>

## rtc::SSLStreamAdapter::IsTlsConnected

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 228 · prototype

```
bool rtc::SSLStreamAdapter::IsTlsConnected()
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023914"></a>

## rtc::SSLStreamAdapter::IsBoringSsl

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 233 · prototype

```
bool rtc::SSLStreamAdapter::IsBoringSsl()
```

Комментарий исходника

```
Capabilities testing.
Used to have "DTLS supported", "DTLS-SRTP supported" etc. methods, but now
that's assumed.
```

<a id="sym-2023915"></a>

## rtc::SSLStreamAdapter::IsAcceptableCipher

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 237 · prototype

```
bool rtc::SSLStreamAdapter::IsAcceptableCipher(int cipher,KeyType key_type)
```

Комментарий исходника

```
Returns true iff the supplied cipher is deemed to be strong.
TODO(torbjorng): Consider removing the KeyType argument.
```

<a id="sym-2023916"></a>

## rtc::SSLStreamAdapter::IsAcceptableCipher

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 238 · prototype

```
bool rtc::SSLStreamAdapter::IsAcceptableCipher(absl::string_view cipher,KeyType key_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023917"></a>

## rtc::SSLStreamAdapter::SslCipherSuiteToName

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 243 · prototype

```
std::string rtc::SSLStreamAdapter::SslCipherSuiteToName(int cipher_suite)
```

Комментарий исходника

```
TODO(guoweis): Move this away from a static class method. Currently this is
introduced such that any caller could depend on sslstreamadapter.h without
depending on specific SSL implementation.
```

<a id="sym-2023918"></a>

## rtc::SSLStreamAdapter::EnableTimeCallbackForTesting

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 251 · prototype

```
void rtc::SSLStreamAdapter::EnableTimeCallbackForTesting()
```

Комментарий исходника

```
Use our timeutils.h source of timing in BoringSSL, allowing us to test
using a fake clock.
```

<a id="sym-2023919"></a>

## rtc::SSLStreamAdapter::SetClientAuthEnabledForTesting

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 255 · function

```
void rtc::SSLStreamAdapter::SetClientAuthEnabledForTesting(bool enabled)
```

Выполняет присваивание client_auth_enabled_ из enabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 255–257

```
256 Записывает в client_auth_enabled_ значение enabled
```

<a id="sym-2023920"></a>

## rtc::SSLStreamAdapter::GetClientAuthEnabled

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ssl_stream_adapter.h, строка 262 · function

```
bool rtc::SSLStreamAdapter::GetClientAuthEnabled() const
```

AST · строки 262–262

```
262 Возвращает client_auth_enabled_
```

<a id="sym-2023921"></a>

## rtc::StreamInterface::~StreamInterface

Source/ThirdParty/WebRTC/5414/Include/rtc_base/stream.h, строка 52 · function

```
rtc::StreamInterface::~StreamInterface()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-2023922"></a>

## rtc::StreamInterface::StreamInterface

Source/ThirdParty/WebRTC/5414/Include/rtc_base/stream.h, строка 54 · prototype

```
rtc::StreamInterface::StreamInterface(const StreamInterface &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2023923"></a>

## rtc::StreamInterface::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/stream.h, строка 55 · prototype

```
StreamInterface & rtc::StreamInterface::operator =(const StreamInterface &)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2023924"></a>

## rtc::StreamInterface::GetState

Source/ThirdParty/WebRTC/5414/Include/rtc_base/stream.h, строка 57 · prototype

```
StreamState rtc::StreamInterface::GetState() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023925"></a>

## rtc::StreamInterface::Read

Source/ThirdParty/WebRTC/5414/Include/rtc_base/stream.h, строка 78 · function

```
StreamResult rtc::StreamInterface::Read(void * buffer,size_t buffer_len,size_t * read,int * error)
```

Передаёт управление RTC_CHECK_NOTREACHED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–80

```
79 Вызывает RTC_CHECK_NOTREACHED()
```

<a id="sym-2023926"></a>

## rtc::StreamInterface::Read

Source/ThirdParty/WebRTC/5414/Include/rtc_base/stream.h, строка 90 · function

```
StreamResult rtc::StreamInterface::Read(rtc::ArrayView<uint8_t> buffer,size_t & read,int & error)
```

AST · строки 90–94

```
93 Возвращает Read(buffer.data(), buffer.size(), &read, &error)
```

<a id="sym-2023927"></a>

## rtc::StreamInterface::Write

Source/ThirdParty/WebRTC/5414/Include/rtc_base/stream.h, строка 104 · function

```
StreamResult rtc::StreamInterface::Write(const void * data,size_t data_len,size_t * written,int * error)
```

Передаёт управление RTC_CHECK_NOTREACHED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–106

```
105 Вызывает RTC_CHECK_NOTREACHED()
```

<a id="sym-2023928"></a>

## rtc::StreamInterface::Write

Source/ThirdParty/WebRTC/5414/Include/rtc_base/stream.h, строка 112 · function

```
StreamResult rtc::StreamInterface::Write(rtc::ArrayView<const uint8_t> data,size_t & written,int & error)
```

AST · строки 112–116

```
115 Возвращает Write(data.data(), data.size(), &written, &error)
```

<a id="sym-2023929"></a>

## rtc::StreamInterface::Close

Source/ThirdParty/WebRTC/5414/Include/rtc_base/stream.h, строка 123 · prototype

```
void rtc::StreamInterface::Close()
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2023930"></a>

## rtc::StreamInterface::Flush

Source/ThirdParty/WebRTC/5414/Include/rtc_base/stream.h, строка 136 · prototype

```
bool rtc::StreamInterface::Flush()
```

Комментарий исходника

```
Return true if flush is successful.
```

<a id="sym-2023931"></a>

## rtc::StreamInterface::WriteAll

Source/ThirdParty/WebRTC/5414/Include/rtc_base/stream.h, строка 150 · prototype

```
StreamResult rtc::StreamInterface::WriteAll(const void * data,size_t data_len,size_t * written,int * error)
```

Комментарий исходника

```
WriteAll is a helper function which repeatedly calls Write until all the
data is written, or something other than SR_SUCCESS is returned.  Note that
unlike Write, the argument 'written' is always set, and may be non-zero
on results other than SR_SUCCESS.  The remaining arguments have the
same semantics as Write.
```

<a id="sym-2023932"></a>

## rtc::StreamInterface::WriteAll

Source/ThirdParty/WebRTC/5414/Include/rtc_base/stream.h, строка 158 · function

```
StreamResult rtc::StreamInterface::WriteAll(ArrayView<const uint8_t> data,size_t & written,int & error)
```

AST · строки 158–162

```
161 Возвращает WriteAll(data.data(), data.size(), &written, &error)
```

<a id="sym-2023933"></a>

## rtc::StreamInterface::StreamInterface

Source/ThirdParty/WebRTC/5414/Include/rtc_base/stream.h, строка 168 · prototype

```
rtc::StreamInterface::StreamInterface()
```

Вхождение вызова · строки 168–168

```
168 В теле другой функции вызывается StreamInterface(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2023934"></a>

## rtc::hex_encode

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_encode.h, строка 32 · prototype

```
std::string rtc::hex_encode(absl::string_view str)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 53](symbols-2008.md#sym-2007639)

<a id="sym-2023935"></a>

## rtc::hex_encode_with_delimiter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_encode.h, строка 33 · prototype

```
std::string rtc::hex_encode_with_delimiter(absl::string_view source,char delimiter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023936"></a>

## rtc::hex_decode

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_encode.h, строка 36 · prototype

```
size_t rtc::hex_decode(ArrayView<char> buffer,absl::string_view source)
```

Комментарий исходника

```
hex_decode converts ascii hex to binary.
```

<a id="sym-2023937"></a>

## rtc::hex_decode_with_delimiter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_encode.h, строка 42 · prototype

```
size_t rtc::hex_decode_with_delimiter(ArrayView<char> buffer,absl::string_view source,char delimiter)
```

Комментарий исходника

```
hex_decode, assuming that there is a delimiter between every byte
pair.
`delimiter` == 0 means no delimiter
If the buffer is too short or the data is invalid, we return 0.
```

<a id="sym-2023938"></a>

## rtc::split

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_encode.h, строка 49 · prototype

```
std::vector<absl::string_view> rtc::split(absl::string_view source,char delimiter)
```

Комментарий исходника

```
Splits the source string into multiple fields separated by delimiter,
with duplicates of delimiter creating empty fields. Empty input produces a
single, empty, field.
```

<a id="sym-2023939"></a>

## rtc::tokenize

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_encode.h, строка 53 · prototype

```
size_t rtc::tokenize(absl::string_view source,char delimiter,std::vector<std::string> * fields)
```

Комментарий исходника

```
Splits the source string into multiple fields separated by delimiter,
with duplicates of delimiter ignored.  Trailing delimiter ignored.
```

<a id="sym-2023940"></a>

## rtc::tokenize_first

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_encode.h, строка 60 · prototype

```
bool rtc::tokenize_first(absl::string_view source,char delimiter,std::string * token,std::string * rest)
```

Комментарий исходника

```
Extract the first token from source as separated by delimiter, with
duplicates of delimiter ignored. Return false if the delimiter could not be
found, otherwise return true.
```

<a id="sym-2023941"></a>

## rtc::ToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_encode.h, строка 67 · prototype

```
std::string rtc::ToString(bool b)
```

Комментарий исходника

```
Convert arbitrary values to/from a string.
TODO(jonasolsson): Remove these when absl::StrCat becomes available.
```

<a id="sym-2023942"></a>

## rtc::ToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_encode.h, строка 69 · prototype

```
std::string rtc::ToString(absl::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023943"></a>

## rtc::ToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_encode.h, строка 72 · prototype

```
std::string rtc::ToString(const char * s)
```

Комментарий исходника

```
The const char* overload is needed for correct overload resolution because of
the const void* version of ToString() below.
```

<a id="sym-2023944"></a>

## rtc::ToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_encode.h, строка 74 · prototype

```
std::string rtc::ToString(short s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023945"></a>

## rtc::ToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_encode.h, строка 75 · prototype

```
std::string rtc::ToString(unsigned short s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023946"></a>

## rtc::ToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_encode.h, строка 76 · prototype

```
std::string rtc::ToString(int s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023947"></a>

## rtc::ToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_encode.h, строка 77 · prototype

```
std::string rtc::ToString(unsigned int s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023948"></a>

## rtc::ToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_encode.h, строка 78 · prototype

```
std::string rtc::ToString(long int s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023949"></a>

## rtc::ToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_encode.h, строка 79 · prototype

```
std::string rtc::ToString(unsigned long int s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023950"></a>

## rtc::ToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_encode.h, строка 80 · prototype

```
std::string rtc::ToString(long long int s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023951"></a>

## rtc::ToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_encode.h, строка 81 · prototype

```
std::string rtc::ToString(unsigned long long int s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023952"></a>

## rtc::ToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_encode.h, строка 83 · prototype

```
std::string rtc::ToString(double t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023953"></a>

## rtc::ToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_encode.h, строка 84 · prototype

```
std::string rtc::ToString(long double t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023954"></a>

## rtc::ToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_encode.h, строка 86 · prototype

```
std::string rtc::ToString(const void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023955"></a>

## rtc::FromString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_encode.h, строка 92 · function

```
bool rtc::FromString(absl::string_view s,T * t)
```

AST · строки 92–100

```
93 Вызывает RTC_DCHECK(t)
94 Объявляет — absl::optional<T> result = StringToNumber<T>(s);
96 Если (result)
97   Записывает в *t значение *result
99 Возвращает result.has_value()
```

<a id="sym-2023956"></a>

## rtc::FromString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_encode.h, строка 102 · prototype

```
bool rtc::FromString(absl::string_view s,bool * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023957"></a>

## rtc::FromString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_encode.h, строка 105 · function

```
T rtc::FromString(absl::string_view str)
```

AST · строки 105–109

```
106 Объявляет — T val;
107 Вызывает FromString(str, &val)
108 Возвращает val
```

<a id="sym-2023958"></a>

## rtc::string_to_number_internal::ParseSigned

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_to_number.h, строка 47 · prototype

```
absl::optional<signed_type> rtc::string_to_number_internal::ParseSigned(absl::string_view str,int base)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023959"></a>

## rtc::string_to_number_internal::ParseUnsigned

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_to_number.h, строка 48 · prototype

```
absl::optional<unsigned_type> rtc::string_to_number_internal::ParseUnsigned(absl::string_view str,int base)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023960"></a>

## rtc::string_to_number_internal::ParseFloatingPoint

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_to_number.h, строка 51 · prototype

```
absl::optional<T> rtc::string_to_number_internal::ParseFloatingPoint(absl::string_view str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023961"></a>

## rtc::StringToNumber

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_to_number.h, строка 57 · function

```
rtc::StringToNumber(absl::string_view str,int base=10)
```

AST · строки 57–72

```
58 Объявляет — using string_to_number_internal::signed_type;
59 Операция — static_assert( std::numeric_limits<T>::max() <= std::numeric_limits<signed_type>::max() && std::numeric_limits<T>::lowest() >= std::numeric_limits<signed_type>::lowest(), "StringToNumber only supports signed integers as large as long long int");
65 Объявляет — absl::optional<signed_type> value = string_to_number_internal::ParseSigned(str, base);
67 Если (value && *value >= std::numeric_limits<T>::lowest() && *value <= std::numeric_limits<T>::max())
69   Возвращает static_cast<T>(*value)
71 Возвращает absl::nullopt
```

<a id="sym-2023962"></a>

## rtc::StringToNumber

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_to_number.h, строка 78 · function

```
rtc::StringToNumber(absl::string_view str,int base=10)
```

AST · строки 78–90

```
79 Объявляет — using string_to_number_internal::unsigned_type;
80 Операция — static_assert(std::numeric_limits<T>::max() <= std::numeric_limits<unsigned_type>::max(), "StringToNumber only supports unsigned integers as large as " "unsigned long long int");
84 Объявляет — absl::optional<unsigned_type> value = string_to_number_internal::ParseUnsigned(str, base);
86 Если (value && *value <= std::numeric_limits<T>::max())
87   Возвращает static_cast<T>(*value)
89 Возвращает absl::nullopt
```

<a id="sym-2023963"></a>

## rtc::StringToNumber

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_to_number.h, строка 95 · function

```
std::enable_if<std::is_floating_point<T>::value,absl::optional<T>>::type rtc::StringToNumber(absl::string_view str,int base=10)
```

AST · строки 95–101

```
96 Операция — static_assert( std::numeric_limits<T>::max() <= std::numeric_limits<long double>::max(), "StringToNumber only supports floating-point numbers as large " "as long double");
100 Возвращает string_to_number_internal::ParseFloatingPoint<T>(str)
```

<a id="sym-2023964"></a>

## rtc::AbslStringViewCmp::operator ()

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_utils.h, строка 46 · function

```
bool rtc::AbslStringViewCmp::operator ()(absl::string_view a,absl::string_view b) const
```

Результат определяет оператор < для левого операнда a и правого операнда b.

AST · строки 46–48

```
47 Возвращает a < b
```

<a id="sym-2023965"></a>

## rtc::strcpyn

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_utils.h, строка 52 · prototype

```
size_t rtc::strcpyn(char * buffer,size_t buflen,absl::string_view source)
```

Комментарий исходника

```
Safe version of strncpy that always nul-terminate.
```

<a id="sym-2023966"></a>

## rtc::ToUtf16

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_utils.h, строка 60 · function

```
std::wstring rtc::ToUtf16(const char * utf8,size_t len)
```

AST · строки 60–69

```
61 Если (len == 0)
62   Возвращает std::wstring()
63 Объявляет — int len16 = ::MultiByteToWideChar(CP_UTF8, 0, utf8, static_cast<int>(len), nullptr, 0);
65 Объявляет — std::wstring ws(len16, 0);
66 Вызывает ::MultiByteToWideChar(CP_UTF8, 0, utf8, static_cast<int>(len), &*ws.begin(), len16)
68 Возвращает ws
```

<a id="sym-2023967"></a>

## rtc::ToUtf16

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_utils.h, строка 71 · function

```
std::wstring rtc::ToUtf16(absl::string_view str)
```

AST · строки 71–73

```
72 Возвращает ToUtf16(str.data(), str.length())
```

<a id="sym-2023968"></a>

## rtc::ToUtf8

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_utils.h, строка 75 · function

```
std::string rtc::ToUtf8(const wchar_t * wide,size_t len)
```

AST · строки 75–84

```
76 Если (len == 0)
77   Возвращает std::string()
78 Объявляет — int len8 = ::WideCharToMultiByte(CP_UTF8, 0, wide, static_cast<int>(len), nullptr, 0, nullptr, nullptr);
80 Объявляет — std::string ns(len8, 0);
81 Вызывает ::WideCharToMultiByte(CP_UTF8, 0, wide, static_cast<int>(len), &*ns.begin(), len8, nullptr, nullptr)
83 Возвращает ns
```

<a id="sym-2023969"></a>

## rtc::ToUtf8

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_utils.h, строка 86 · function

```
std::string rtc::ToUtf8(const wchar_t * wide)
```

AST · строки 86–88

```
87 Возвращает ToUtf8(wide, wcslen(wide))
```

<a id="sym-2023970"></a>

## rtc::ToUtf8

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_utils.h, строка 90 · function

```
std::string rtc::ToUtf8(const std::wstring & wstr)
```

AST · строки 90–92

```
91 Возвращает ToUtf8(wstr.data(), wstr.length())
```

<a id="sym-2023971"></a>

## rtc::ToHex

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_utils.h, строка 97 · prototype

```
std::string rtc::ToHex(int i)
```

Комментарий исходника

```
TODO(jonasolsson): replace with absl::Hex when that becomes available.
```

<a id="sym-2023972"></a>

## rtc::rtc_base_string_utils_internal::CompileTimeString::CompileTimeString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_utils.h, строка 106 · prototype

```
rtc::rtc_base_string_utils_internal::CompileTimeString::CompileTimeString()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2023973"></a>

## rtc::rtc_base_string_utils_internal::CompileTimeString::CompileTimeString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_utils.h, строка 108 · function

```
rtc::rtc_base_string_utils_internal::CompileTimeString::CompileTimeString(const char (& chars)[MPlus1])
```

AST · строки 108–112

```
109 Объявляет — char* chars_pointer = string;
110 Перебор — for (auto c : chars)
111   Записывает в *chars_pointer++ значение c
```

<a id="sym-2023974"></a>

## rtc::rtc_base_string_utils_internal::CompileTimeString::Concat

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_utils.h, строка 114 · function

```
auto rtc::rtc_base_string_utils_internal::CompileTimeString::Concat(CompileTimeString<MPlus1> b)
```

AST · строки 114–124

```
115 Объявляет — CompileTimeString<NPlus1 + MPlus1 - 1> result;
116 Объявляет — char* chars_pointer = result.string;
117 Перебор — for (auto c : string)
118   Записывает в *chars_pointer++ значение c
119 Записывает в chars_pointer значение result.string + NPlus1 - 1
120 Перебор — for (auto c : b.string)
121   Записывает в *chars_pointer++ значение c
122 Записывает в result.string[NPlus1 + MPlus1 - 2] значение 0
123 Возвращает result
```

<a id="sym-2023975"></a>

## rtc::rtc_base_string_utils_internal::CompileTimeString::operator const char*

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_utils.h, строка 125 · function

```
rtc::rtc_base_string_utils_internal::CompileTimeString::operator const char*()
```

Границы Ctags · строки 125–125

```
125 Возвращает string
```

<a id="sym-2023976"></a>

## rtc::MakeCompileTimeString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/string_utils.h, строка 132 · function

```
auto rtc::MakeCompileTimeString(const char (& a)[N])
```

AST · строки 132–134

```
133 Возвращает rtc_base_string_utils_internal::CompileTimeString<N>(a)
```

<a id="sym-2023977"></a>

## rtc::ToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/audio_format_to_string.h, строка 19 · prototype

```
std::string rtc::ToString(const webrtc::SdpAudioFormat & saf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023978"></a>

## rtc::ToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/audio_format_to_string.h, строка 20 · prototype

```
std::string rtc::ToString(const webrtc::AudioCodecInfo & saf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023979"></a>

## rtc::ToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/audio_format_to_string.h, строка 21 · prototype

```
std::string rtc::ToString(const webrtc::AudioCodecSpec & acs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023980"></a>

## rtc::GetIntFromJson

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 32 · prototype

```
bool rtc::GetIntFromJson(const Json::Value & in,int * out)
```

Комментарий исходника

```
Robust conversion operators, better than the ones in JsonCpp.
```

<a id="sym-2023981"></a>

## rtc::GetUIntFromJson

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 33 · prototype

```
bool rtc::GetUIntFromJson(const Json::Value & in,unsigned int * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023982"></a>

## rtc::GetStringFromJson

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 34 · prototype

```
bool rtc::GetStringFromJson(const Json::Value & in,std::string * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023983"></a>

## rtc::GetBoolFromJson

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 35 · prototype

```
bool rtc::GetBoolFromJson(const Json::Value & in,bool * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023984"></a>

## rtc::GetDoubleFromJson

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 36 · prototype

```
bool rtc::GetDoubleFromJson(const Json::Value & in,double * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023985"></a>

## rtc::GetValueFromJsonArray

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 39 · prototype

```
bool rtc::GetValueFromJsonArray(const Json::Value & in,size_t n,Json::Value * out)
```

Комментарий исходника

```
Pull values out of a JSON array.
```

<a id="sym-2023986"></a>

## rtc::GetIntFromJsonArray

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 40 · prototype

```
bool rtc::GetIntFromJsonArray(const Json::Value & in,size_t n,int * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023987"></a>

## rtc::GetUIntFromJsonArray

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 41 · prototype

```
bool rtc::GetUIntFromJsonArray(const Json::Value & in,size_t n,unsigned int * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023988"></a>

## rtc::GetStringFromJsonArray

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 42 · prototype

```
bool rtc::GetStringFromJsonArray(const Json::Value & in,size_t n,std::string * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023989"></a>

## rtc::GetBoolFromJsonArray

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 43 · prototype

```
bool rtc::GetBoolFromJsonArray(const Json::Value & in,size_t n,bool * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023990"></a>

## rtc::GetDoubleFromJsonArray

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 44 · prototype

```
bool rtc::GetDoubleFromJsonArray(const Json::Value & in,size_t n,double * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023991"></a>

## rtc::JsonArrayToValueVector

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 47 · prototype

```
bool rtc::JsonArrayToValueVector(const Json::Value & in,std::vector<Json::Value> * out)
```

Комментарий исходника

```
Convert json arrays to std::vector
```

<a id="sym-2023992"></a>

## rtc::JsonArrayToIntVector

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 49 · prototype

```
bool rtc::JsonArrayToIntVector(const Json::Value & in,std::vector<int> * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023993"></a>

## rtc::JsonArrayToUIntVector

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 50 · prototype

```
bool rtc::JsonArrayToUIntVector(const Json::Value & in,std::vector<unsigned int> * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023994"></a>

## rtc::JsonArrayToStringVector

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 52 · prototype

```
bool rtc::JsonArrayToStringVector(const Json::Value & in,std::vector<std::string> * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023995"></a>

## rtc::JsonArrayToBoolVector

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 54 · prototype

```
bool rtc::JsonArrayToBoolVector(const Json::Value & in,std::vector<bool> * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023996"></a>

## rtc::JsonArrayToDoubleVector

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 55 · prototype

```
bool rtc::JsonArrayToDoubleVector(const Json::Value & in,std::vector<double> * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023997"></a>

## rtc::ValueVectorToJsonArray

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 58 · prototype

```
Json::Value rtc::ValueVectorToJsonArray(const std::vector<Json::Value> & in)
```

Комментарий исходника

```
Convert std::vector to json array
```

<a id="sym-2023998"></a>

## rtc::IntVectorToJsonArray

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 59 · prototype

```
Json::Value rtc::IntVectorToJsonArray(const std::vector<int> & in)
```

Реализация для этой записи пока не установлена.

<a id="sym-2023999"></a>

## rtc::UIntVectorToJsonArray

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 60 · prototype

```
Json::Value rtc::UIntVectorToJsonArray(const std::vector<unsigned int> & in)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024000"></a>

## rtc::StringVectorToJsonArray

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 61 · prototype

```
Json::Value rtc::StringVectorToJsonArray(const std::vector<std::string> & in)
```

Реализация для этой записи пока не установлена.

