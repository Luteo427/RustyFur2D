# Записи 1985001–1986000

[По модулям](README.md) · [Предыдущий том](symbols-1985.md) · [Следующий том](symbols-1987.md)

<a id="sym-1985001"></a>

## webrtc::ToLogString

Source/ThirdParty/WebRTC/5414/Include/api/units/data_size.h, строка 52 · function

```
std::string webrtc::ToLogString(DataSize value)
```

Возвращает результат ToString с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–54

```
53 Возвращает ToString(value)
```

<a id="sym-1985002"></a>

## webrtc::operator <<

Source/ThirdParty/WebRTC/5414/Include/api/units/data_size.h, строка 57 · function

```
std::ostream & webrtc::operator <<(std::ostream & stream,DataSize value)
```

Границы Ctags · строки 57–61

```
60 Возвращает stream << ToString(value)
```

<a id="sym-1985003"></a>

## webrtc::Frequency::MilliHertz

Source/ThirdParty/WebRTC/5414/Include/api/units/frequency.h, строка 30 · function

```
Frequency webrtc::Frequency::MilliHertz(T value)
```

AST · строки 30–33

```
31 Операция — static_assert(std::is_arithmetic<T>::value, "");
32 Возвращает FromValue(value)
```

<a id="sym-1985004"></a>

## webrtc::Frequency::Hertz

Source/ThirdParty/WebRTC/5414/Include/api/units/frequency.h, строка 35 · function

```
Frequency webrtc::Frequency::Hertz(T value)
```

AST · строки 35–38

```
36 Операция — static_assert(std::is_arithmetic<T>::value, "");
37 Возвращает FromFraction(1'000, value)
```

<a id="sym-1985005"></a>

## webrtc::Frequency::KiloHertz

Source/ThirdParty/WebRTC/5414/Include/api/units/frequency.h, строка 40 · function

```
Frequency webrtc::Frequency::KiloHertz(T value)
```

AST · строки 40–43

```
41 Операция — static_assert(std::is_arithmetic<T>::value, "");
42 Возвращает FromFraction(1'000'000, value)
```

<a id="sym-1985006"></a>

## webrtc::Frequency::Frequency

Source/ThirdParty/WebRTC/5414/Include/api/units/frequency.h, строка 45 · prototype

```
webrtc::Frequency::Frequency()
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1985007"></a>

## webrtc::Frequency::hertz

Source/ThirdParty/WebRTC/5414/Include/api/units/frequency.h, строка 48 · function

```
T webrtc::Frequency::hertz() const
```

AST · строки 48–50

```
49 Возвращает ToFraction<1000, T>()
```

<a id="sym-1985008"></a>

## webrtc::Frequency::millihertz

Source/ThirdParty/WebRTC/5414/Include/api/units/frequency.h, строка 52 · function

```
T webrtc::Frequency::millihertz() const
```

AST · строки 52–54

```
53 Возвращает ToValue<T>()
```

<a id="sym-1985009"></a>

## webrtc::operator /

Source/ThirdParty/WebRTC/5414/Include/api/units/frequency.h, строка 62 · function

```
Frequency webrtc::operator /(int64_t nominator,const TimeDelta & interval)
```

AST · строки 62–69

```
64 Объявляет — constexpr int64_t kKiloPerMicro = 1000 * 1000000;
65 Вызывает RTC_DCHECK_LE(nominator, std::numeric_limits<int64_t>::max() / kKiloPerMicro)
66 Вызывает RTC_CHECK(interval.IsFinite())
67 Вызывает RTC_CHECK(!interval.IsZero())
68 Возвращает Frequency::MilliHertz(nominator * kKiloPerMicro / interval.us())
```

<a id="sym-1985010"></a>

## webrtc::operator /

Source/ThirdParty/WebRTC/5414/Include/api/units/frequency.h, строка 71 · function

```
TimeDelta webrtc::operator /(int64_t nominator,const Frequency & frequency)
```

AST · строки 71–78

```
73 Объявляет — constexpr int64_t kMegaPerMilli = 1000000 * 1000;
74 Вызывает RTC_DCHECK_LE(nominator, std::numeric_limits<int64_t>::max() / kMegaPerMilli)
75 Вызывает RTC_CHECK(frequency.IsFinite())
76 Вызывает RTC_CHECK(!frequency.IsZero())
77 Возвращает TimeDelta::Micros(nominator * kMegaPerMilli / frequency.millihertz())
```

<a id="sym-1985011"></a>

## webrtc::operator *

Source/ThirdParty/WebRTC/5414/Include/api/units/frequency.h, строка 80 · function

```
double webrtc::operator *(Frequency frequency,TimeDelta time_delta)
```

AST · строки 80–82

```
81 Возвращает frequency.hertz<double>() * time_delta.seconds<double>()
```

<a id="sym-1985012"></a>

## webrtc::operator *

Source/ThirdParty/WebRTC/5414/Include/api/units/frequency.h, строка 83 · function

```
double webrtc::operator *(TimeDelta time_delta,Frequency frequency)
```

AST · строки 83–85

```
84 Возвращает frequency * time_delta
```

<a id="sym-1985013"></a>

## webrtc::ToString

Source/ThirdParty/WebRTC/5414/Include/api/units/frequency.h, строка 87 · prototype

```
std::string webrtc::ToString(Frequency value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 142](symbols-1985.md#sym-1984993) · [строка 53](symbols-1986.md#sym-1985001) · [строка 89](symbols-1986.md#sym-1985014) · [строка 97](symbols-1986.md#sym-1985030)

<a id="sym-1985014"></a>

## webrtc::ToLogString

Source/ThirdParty/WebRTC/5414/Include/api/units/frequency.h, строка 88 · function

```
std::string webrtc::ToLogString(Frequency value)
```

Возвращает результат ToString с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–90

```
89 Возвращает ToString(value)
```

<a id="sym-1985015"></a>

## webrtc::operator <<

Source/ThirdParty/WebRTC/5414/Include/api/units/frequency.h, строка 93 · function

```
std::ostream & webrtc::operator <<(std::ostream & stream,Frequency value)
```

Границы Ctags · строки 93–97

```
96 Возвращает stream << ToString(value)
```

<a id="sym-1985016"></a>

## webrtc::TimeDelta::Minutes

Source/ThirdParty/WebRTC/5414/Include/api/units/time_delta.h, строка 36 · function

```
TimeDelta webrtc::TimeDelta::Minutes(T value)
```

AST · строки 36–39

```
37 Операция — static_assert(std::is_arithmetic<T>::value, "");
38 Возвращает Seconds(value * 60)
```

<a id="sym-1985017"></a>

## webrtc::TimeDelta::Seconds

Source/ThirdParty/WebRTC/5414/Include/api/units/time_delta.h, строка 41 · function

```
TimeDelta webrtc::TimeDelta::Seconds(T value)
```

AST · строки 41–44

```
42 Операция — static_assert(std::is_arithmetic<T>::value, "");
43 Возвращает FromFraction(1'000'000, value)
```

<a id="sym-1985018"></a>

## webrtc::TimeDelta::Millis

Source/ThirdParty/WebRTC/5414/Include/api/units/time_delta.h, строка 46 · function

```
TimeDelta webrtc::TimeDelta::Millis(T value)
```

AST · строки 46–49

```
47 Операция — static_assert(std::is_arithmetic<T>::value, "");
48 Возвращает FromFraction(1'000, value)
```

<a id="sym-1985019"></a>

## webrtc::TimeDelta::Micros

Source/ThirdParty/WebRTC/5414/Include/api/units/time_delta.h, строка 51 · function

```
TimeDelta webrtc::TimeDelta::Micros(T value)
```

AST · строки 51–54

```
52 Операция — static_assert(std::is_arithmetic<T>::value, "");
53 Возвращает FromValue(value)
```

<a id="sym-1985020"></a>

## webrtc::TimeDelta::TimeDelta

Source/ThirdParty/WebRTC/5414/Include/api/units/time_delta.h, строка 56 · prototype

```
webrtc::TimeDelta::TimeDelta()
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1985021"></a>

## webrtc::TimeDelta::seconds

Source/ThirdParty/WebRTC/5414/Include/api/units/time_delta.h, строка 59 · function

```
T webrtc::TimeDelta::seconds() const
```

AST · строки 59–61

```
60 Возвращает ToFraction<1000000, T>()
```

<a id="sym-1985022"></a>

## webrtc::TimeDelta::ms

Source/ThirdParty/WebRTC/5414/Include/api/units/time_delta.h, строка 63 · function

```
T webrtc::TimeDelta::ms() const
```

AST · строки 63–65

```
64 Возвращает ToFraction<1000, T>()
```

<a id="sym-1985023"></a>

## webrtc::TimeDelta::us

Source/ThirdParty/WebRTC/5414/Include/api/units/time_delta.h, строка 67 · function

```
T webrtc::TimeDelta::us() const
```

AST · строки 67–69

```
68 Возвращает ToValue<T>()
```

<a id="sym-1985024"></a>

## webrtc::TimeDelta::ns

Source/ThirdParty/WebRTC/5414/Include/api/units/time_delta.h, строка 71 · function

```
T webrtc::TimeDelta::ns() const
```

AST · строки 71–73

```
72 Возвращает ToMultiple<1000, T>()
```

<a id="sym-1985025"></a>

## webrtc::TimeDelta::seconds_or

Source/ThirdParty/WebRTC/5414/Include/api/units/time_delta.h, строка 75 · function

```
int64_t webrtc::TimeDelta::seconds_or(int64_t fallback_value) const
```

AST · строки 75–77

```
76 Возвращает ToFractionOr<1000000>(fallback_value)
```

<a id="sym-1985026"></a>

## webrtc::TimeDelta::ms_or

Source/ThirdParty/WebRTC/5414/Include/api/units/time_delta.h, строка 78 · function

```
int64_t webrtc::TimeDelta::ms_or(int64_t fallback_value) const
```

AST · строки 78–80

```
79 Возвращает ToFractionOr<1000>(fallback_value)
```

<a id="sym-1985027"></a>

## webrtc::TimeDelta::us_or

Source/ThirdParty/WebRTC/5414/Include/api/units/time_delta.h, строка 81 · function

```
int64_t webrtc::TimeDelta::us_or(int64_t fallback_value) const
```

Возвращает результат ToValueOr с аргументами fallback_value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–83

```
82 Возвращает ToValueOr(fallback_value)
```

<a id="sym-1985028"></a>

## webrtc::TimeDelta::Abs

Source/ThirdParty/WebRTC/5414/Include/api/units/time_delta.h, строка 85 · function

```
TimeDelta webrtc::TimeDelta::Abs() const
```

AST · строки 85–87

```
86 Возвращает us() < 0 ? TimeDelta::Micros(-us()) : *this
```

<a id="sym-1985029"></a>

## webrtc::ToString

Source/ThirdParty/WebRTC/5414/Include/api/units/time_delta.h, строка 95 · prototype

```
std::string webrtc::ToString(TimeDelta value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 142](symbols-1985.md#sym-1984993) · [строка 53](symbols-1986.md#sym-1985001) · [строка 89](symbols-1986.md#sym-1985014) · [строка 97](symbols-1986.md#sym-1985030)

<a id="sym-1985030"></a>

## webrtc::ToLogString

Source/ThirdParty/WebRTC/5414/Include/api/units/time_delta.h, строка 96 · function

```
std::string webrtc::ToLogString(TimeDelta value)
```

Возвращает результат ToString с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–98

```
97 Возвращает ToString(value)
```

<a id="sym-1985031"></a>

## webrtc::operator <<

Source/ThirdParty/WebRTC/5414/Include/api/units/time_delta.h, строка 101 · function

```
std::ostream & webrtc::operator <<(std::ostream & stream,TimeDelta value)
```

Границы Ctags · строки 101–105

```
104 Возвращает stream << ToString(value)
```

<a id="sym-1985032"></a>

## webrtc::Timestamp::Seconds

Source/ThirdParty/WebRTC/5414/Include/api/units/timestamp.h, строка 33 · function

```
Timestamp webrtc::Timestamp::Seconds(T value)
```

AST · строки 33–36

```
34 Операция — static_assert(std::is_arithmetic<T>::value, "");
35 Возвращает FromFraction(1'000'000, value)
```

<a id="sym-1985033"></a>

## webrtc::Timestamp::Millis

Source/ThirdParty/WebRTC/5414/Include/api/units/timestamp.h, строка 38 · function

```
Timestamp webrtc::Timestamp::Millis(T value)
```

AST · строки 38–41

```
39 Операция — static_assert(std::is_arithmetic<T>::value, "");
40 Возвращает FromFraction(1'000, value)
```

<a id="sym-1985034"></a>

## webrtc::Timestamp::Micros

Source/ThirdParty/WebRTC/5414/Include/api/units/timestamp.h, строка 43 · function

```
Timestamp webrtc::Timestamp::Micros(T value)
```

AST · строки 43–46

```
44 Операция — static_assert(std::is_arithmetic<T>::value, "");
45 Возвращает FromValue(value)
```

<a id="sym-1985035"></a>

## webrtc::Timestamp::Timestamp

Source/ThirdParty/WebRTC/5414/Include/api/units/timestamp.h, строка 48 · prototype

```
webrtc::Timestamp::Timestamp()
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1985036"></a>

## webrtc::Timestamp::seconds

Source/ThirdParty/WebRTC/5414/Include/api/units/timestamp.h, строка 51 · function

```
T webrtc::Timestamp::seconds() const
```

AST · строки 51–53

```
52 Возвращает ToFraction<1000000, T>()
```

<a id="sym-1985037"></a>

## webrtc::Timestamp::ms

Source/ThirdParty/WebRTC/5414/Include/api/units/timestamp.h, строка 55 · function

```
T webrtc::Timestamp::ms() const
```

AST · строки 55–57

```
56 Возвращает ToFraction<1000, T>()
```

<a id="sym-1985038"></a>

## webrtc::Timestamp::us

Source/ThirdParty/WebRTC/5414/Include/api/units/timestamp.h, строка 59 · function

```
T webrtc::Timestamp::us() const
```

AST · строки 59–61

```
60 Возвращает ToValue<T>()
```

<a id="sym-1985039"></a>

## webrtc::Timestamp::seconds_or

Source/ThirdParty/WebRTC/5414/Include/api/units/timestamp.h, строка 63 · function

```
int64_t webrtc::Timestamp::seconds_or(int64_t fallback_value) const
```

AST · строки 63–65

```
64 Возвращает ToFractionOr<1000000>(fallback_value)
```

<a id="sym-1985040"></a>

## webrtc::Timestamp::ms_or

Source/ThirdParty/WebRTC/5414/Include/api/units/timestamp.h, строка 66 · function

```
int64_t webrtc::Timestamp::ms_or(int64_t fallback_value) const
```

AST · строки 66–68

```
67 Возвращает ToFractionOr<1000>(fallback_value)
```

<a id="sym-1985041"></a>

## webrtc::Timestamp::us_or

Source/ThirdParty/WebRTC/5414/Include/api/units/timestamp.h, строка 69 · function

```
int64_t webrtc::Timestamp::us_or(int64_t fallback_value) const
```

Возвращает результат ToValueOr с аргументами fallback_value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–71

```
70 Возвращает ToValueOr(fallback_value)
```

<a id="sym-1985042"></a>

## webrtc::Timestamp::operator +

Source/ThirdParty/WebRTC/5414/Include/api/units/timestamp.h, строка 73 · function

```
Timestamp webrtc::Timestamp::operator +(const TimeDelta delta) const
```

AST · строки 73–84

```
74 Если (IsPlusInfinity() || delta.IsPlusInfinity())
75   Вызывает RTC_DCHECK(!IsMinusInfinity())
76   Вызывает RTC_DCHECK(!delta.IsMinusInfinity())
77   Возвращает PlusInfinity()
78 Иначе
78   Если (IsMinusInfinity() || delta.IsMinusInfinity())
79     Вызывает RTC_DCHECK(!IsPlusInfinity())
80     Вызывает RTC_DCHECK(!delta.IsPlusInfinity())
81     Возвращает MinusInfinity()
83 Возвращает Timestamp::Micros(us() + delta.us())
```

<a id="sym-1985043"></a>

## webrtc::Timestamp::operator -

Source/ThirdParty/WebRTC/5414/Include/api/units/timestamp.h, строка 85 · function

```
Timestamp webrtc::Timestamp::operator -(const TimeDelta delta) const
```

AST · строки 85–96

```
86 Если (IsPlusInfinity() || delta.IsMinusInfinity())
87   Вызывает RTC_DCHECK(!IsMinusInfinity())
88   Вызывает RTC_DCHECK(!delta.IsPlusInfinity())
89   Возвращает PlusInfinity()
90 Иначе
90   Если (IsMinusInfinity() || delta.IsPlusInfinity())
91     Вызывает RTC_DCHECK(!IsPlusInfinity())
92     Вызывает RTC_DCHECK(!delta.IsMinusInfinity())
93     Возвращает MinusInfinity()
95 Возвращает Timestamp::Micros(us() - delta.us())
```

<a id="sym-1985044"></a>

## webrtc::Timestamp::operator -

Source/ThirdParty/WebRTC/5414/Include/api/units/timestamp.h, строка 97 · function

```
TimeDelta webrtc::Timestamp::operator -(const Timestamp other) const
```

AST · строки 97–108

```
98 Если (IsPlusInfinity() || other.IsMinusInfinity())
99   Вызывает RTC_DCHECK(!IsMinusInfinity())
100   Вызывает RTC_DCHECK(!other.IsPlusInfinity())
101   Возвращает TimeDelta::PlusInfinity()
102 Иначе
102   Если (IsMinusInfinity() || other.IsPlusInfinity())
103     Вызывает RTC_DCHECK(!IsPlusInfinity())
104     Вызывает RTC_DCHECK(!other.IsMinusInfinity())
105     Возвращает TimeDelta::MinusInfinity()
107 Возвращает TimeDelta::Micros(us() - other.us())
```

<a id="sym-1985045"></a>

## webrtc::Timestamp::operator -=

Source/ThirdParty/WebRTC/5414/Include/api/units/timestamp.h, строка 109 · function

```
Timestamp & webrtc::Timestamp::operator -=(const TimeDelta delta)
```

Границы Ctags · строки 109–112

```
110 Записывает в *this значение *this - delta
111 Возвращает *this
```

<a id="sym-1985046"></a>

## webrtc::Timestamp::operator +=

Source/ThirdParty/WebRTC/5414/Include/api/units/timestamp.h, строка 113 · function

```
Timestamp & webrtc::Timestamp::operator +=(const TimeDelta delta)
```

Границы Ctags · строки 113–116

```
114 Записывает в *this значение *this + delta
115 Возвращает *this
```

<a id="sym-1985047"></a>

## webrtc::ToString

Source/ThirdParty/WebRTC/5414/Include/api/units/timestamp.h, строка 124 · prototype

```
std::string webrtc::ToString(Timestamp value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 142](symbols-1985.md#sym-1984993) · [строка 53](symbols-1986.md#sym-1985001) · [строка 89](symbols-1986.md#sym-1985014) · [строка 97](symbols-1986.md#sym-1985030)

<a id="sym-1985048"></a>

## webrtc::ToLogString

Source/ThirdParty/WebRTC/5414/Include/api/units/timestamp.h, строка 125 · function

```
std::string webrtc::ToLogString(Timestamp value)
```

Возвращает результат ToString с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–127

```
126 Возвращает ToString(value)
```

<a id="sym-1985049"></a>

## webrtc::operator <<

Source/ThirdParty/WebRTC/5414/Include/api/units/timestamp.h, строка 130 · function

```
std::ostream & webrtc::operator <<(std::ostream & stream,Timestamp value)
```

Границы Ctags · строки 130–134

```
133 Возвращает stream << ToString(value)
```

<a id="sym-1985050"></a>

## webrtc::CreateBuiltinVideoBitrateAllocatorFactory

Source/ThirdParty/WebRTC/5414/Include/api/video/builtin_video_bitrate_allocator_factory.h, строка 21 · prototype

```
std::unique_ptr<VideoBitrateAllocatorFactory> webrtc::CreateBuiltinVideoBitrateAllocatorFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985051"></a>

## webrtc::ColorSpace::ColorSpace

Source/ThirdParty/WebRTC/5414/Include/api/video/color_space.h, строка 125 · prototype

```
webrtc::ColorSpace::ColorSpace()
```

Вхождение вызова · строки 125–125

```
125 В теле другой функции вызывается ColorSpace(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1985052"></a>

## webrtc::ColorSpace::ColorSpace

Source/ThirdParty/WebRTC/5414/Include/api/video/color_space.h, строка 126 · prototype

```
webrtc::ColorSpace::ColorSpace(const ColorSpace & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985053"></a>

## webrtc::ColorSpace::ColorSpace

Source/ThirdParty/WebRTC/5414/Include/api/video/color_space.h, строка 127 · prototype

```
webrtc::ColorSpace::ColorSpace(ColorSpace && other)
```

Вхождение вызова · строки 127–127

```
127 В теле другой функции вызывается ColorSpace(ColorSpace&& other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1985054"></a>

## webrtc::ColorSpace::operator =

Source/ThirdParty/WebRTC/5414/Include/api/video/color_space.h, строка 128 · prototype

```
ColorSpace & webrtc::ColorSpace::operator =(const ColorSpace & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985055"></a>

## webrtc::ColorSpace::ColorSpace

Source/ThirdParty/WebRTC/5414/Include/api/video/color_space.h, строка 129 · prototype

```
webrtc::ColorSpace::ColorSpace(PrimaryID primaries,TransferID transfer,MatrixID matrix,RangeID range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985056"></a>

## webrtc::ColorSpace::ColorSpace

Source/ThirdParty/WebRTC/5414/Include/api/video/color_space.h, строка 133 · prototype

```
webrtc::ColorSpace::ColorSpace(PrimaryID primaries,TransferID transfer,MatrixID matrix,RangeID range,ChromaSiting chroma_siting_horizontal,ChromaSiting chroma_siting_vertical,const HdrMetadata * hdr_metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985057"></a>

## webrtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/video/color_space.h, строка 140 · function

```
bool webrtc::operator ==(const ColorSpace & lhs,const ColorSpace & rhs)
```

AST · строки 140–146

```
141 Возвращает lhs.primaries_ == rhs.primaries_ && lhs.transfer_ == rhs.transfer_ && lhs.matrix_ == rhs.matrix_ && lhs.range_ == rhs.range_ && lhs.chroma_siting_horizontal_ == rhs.chroma_siting_horizontal_ && lhs.chroma_siting_vertical_ == rhs.chroma_siting_vertical_ && lhs.hdr_metadata_ == rhs.hdr_metadata_
```

<a id="sym-1985058"></a>

## webrtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/video/color_space.h, строка 147 · function

```
bool webrtc::operator !=(const ColorSpace & lhs,const ColorSpace & rhs)
```

AST · строки 147–149

```
148 Возвращает !(lhs == rhs)
```

<a id="sym-1985059"></a>

## webrtc::ColorSpace::primaries

Source/ThirdParty/WebRTC/5414/Include/api/video/color_space.h, строка 151 · prototype

```
PrimaryID webrtc::ColorSpace::primaries() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985060"></a>

## webrtc::ColorSpace::transfer

Source/ThirdParty/WebRTC/5414/Include/api/video/color_space.h, строка 152 · prototype

```
TransferID webrtc::ColorSpace::transfer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985061"></a>

## webrtc::ColorSpace::matrix

Source/ThirdParty/WebRTC/5414/Include/api/video/color_space.h, строка 153 · prototype

```
MatrixID webrtc::ColorSpace::matrix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985062"></a>

## webrtc::ColorSpace::range

Source/ThirdParty/WebRTC/5414/Include/api/video/color_space.h, строка 154 · prototype

```
RangeID webrtc::ColorSpace::range() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985063"></a>

## webrtc::ColorSpace::chroma_siting_horizontal

Source/ThirdParty/WebRTC/5414/Include/api/video/color_space.h, строка 155 · prototype

```
ChromaSiting webrtc::ColorSpace::chroma_siting_horizontal() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985064"></a>

## webrtc::ColorSpace::chroma_siting_vertical

Source/ThirdParty/WebRTC/5414/Include/api/video/color_space.h, строка 156 · prototype

```
ChromaSiting webrtc::ColorSpace::chroma_siting_vertical() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985065"></a>

## webrtc::ColorSpace::hdr_metadata

Source/ThirdParty/WebRTC/5414/Include/api/video/color_space.h, строка 157 · prototype

```
const HdrMetadata * webrtc::ColorSpace::hdr_metadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985066"></a>

## webrtc::ColorSpace::set_primaries_from_uint8

Source/ThirdParty/WebRTC/5414/Include/api/video/color_space.h, строка 159 · prototype

```
bool webrtc::ColorSpace::set_primaries_from_uint8(uint8_t enum_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985067"></a>

## webrtc::ColorSpace::set_transfer_from_uint8

Source/ThirdParty/WebRTC/5414/Include/api/video/color_space.h, строка 160 · prototype

```
bool webrtc::ColorSpace::set_transfer_from_uint8(uint8_t enum_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985068"></a>

## webrtc::ColorSpace::set_matrix_from_uint8

Source/ThirdParty/WebRTC/5414/Include/api/video/color_space.h, строка 161 · prototype

```
bool webrtc::ColorSpace::set_matrix_from_uint8(uint8_t enum_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985069"></a>

## webrtc::ColorSpace::set_range_from_uint8

Source/ThirdParty/WebRTC/5414/Include/api/video/color_space.h, строка 162 · prototype

```
bool webrtc::ColorSpace::set_range_from_uint8(uint8_t enum_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985070"></a>

## webrtc::ColorSpace::set_chroma_siting_horizontal_from_uint8

Source/ThirdParty/WebRTC/5414/Include/api/video/color_space.h, строка 163 · prototype

```
bool webrtc::ColorSpace::set_chroma_siting_horizontal_from_uint8(uint8_t enum_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985071"></a>

## webrtc::ColorSpace::set_chroma_siting_vertical_from_uint8

Source/ThirdParty/WebRTC/5414/Include/api/video/color_space.h, строка 164 · prototype

```
bool webrtc::ColorSpace::set_chroma_siting_vertical_from_uint8(uint8_t enum_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985072"></a>

## webrtc::ColorSpace::set_hdr_metadata

Source/ThirdParty/WebRTC/5414/Include/api/video/color_space.h, строка 165 · prototype

```
void webrtc::ColorSpace::set_hdr_metadata(const HdrMetadata * hdr_metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985073"></a>

## webrtc::EncodedFrame::EncodedFrame

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_frame.h, строка 30 · prototype

```
webrtc::EncodedFrame::EncodedFrame()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985074"></a>

## webrtc::EncodedFrame::EncodedFrame

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_frame.h, строка 31 · prototype

```
webrtc::EncodedFrame::EncodedFrame(const EncodedFrame &)
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985075"></a>

## webrtc::EncodedFrame::~EncodedFrame

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_frame.h, строка 32 · function

```
webrtc::EncodedFrame::~EncodedFrame()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1985076"></a>

## webrtc::EncodedFrame::ReceivedTime

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_frame.h, строка 36 · prototype

```
int64_t webrtc::EncodedFrame::ReceivedTime() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985077"></a>

## webrtc::EncodedFrame::ReceivedTimestamp

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_frame.h, строка 39 · prototype

```
absl::optional<webrtc::Timestamp> webrtc::EncodedFrame::ReceivedTimestamp() const
```

Комментарий исходника

```
Returns a Timestamp from `ReceivedTime`, or nullopt if there is no receive
time.
```

<a id="sym-1985078"></a>

## webrtc::EncodedFrame::RenderTime

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_frame.h, строка 43 · prototype

```
int64_t webrtc::EncodedFrame::RenderTime() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985079"></a>

## webrtc::EncodedFrame::RenderTimestamp

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_frame.h, строка 46 · prototype

```
absl::optional<webrtc::Timestamp> webrtc::EncodedFrame::RenderTimestamp() const
```

Комментарий исходника

```
Returns a Timestamp from `RenderTime`, or nullopt if there is no
render time.
```

<a id="sym-1985080"></a>

## webrtc::EncodedFrame::delayed_by_retransmission

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_frame.h, строка 51 · prototype

```
bool webrtc::EncodedFrame::delayed_by_retransmission() const
```

Комментарий исходника

```
This information is currently needed by the timing calculation class.
TODO(philipel): Remove this function when a new timing class has
been implemented.
```

<a id="sym-1985081"></a>

## webrtc::EncodedFrame::is_keyframe

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_frame.h, строка 53 · function

```
bool webrtc::EncodedFrame::is_keyframe() const
```

Результат определяет оператор == для левого операнда num_references и правого операнда 0.

AST · строки 53–53

```
53 Возвращает num_references == 0
```

<a id="sym-1985082"></a>

## webrtc::EncodedFrame::SetId

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_frame.h, строка 55 · function

```
void webrtc::EncodedFrame::SetId(int64_t id)
```

Выполняет присваивание id_ из id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–55

```
55 Записывает в id_ значение id
```

<a id="sym-1985083"></a>

## webrtc::EncodedFrame::Id

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_frame.h, строка 56 · function

```
int64_t webrtc::EncodedFrame::Id() const
```

AST · строки 56–56

```
56 Возвращает id_
```

<a id="sym-1985084"></a>

## webrtc::EncodedImageBufferInterface::data

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 39 · prototype

```
const uint8_t * webrtc::EncodedImageBufferInterface::data() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985085"></a>

## webrtc::EncodedImageBufferInterface::data

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 42 · prototype

```
uint8_t * webrtc::EncodedImageBufferInterface::data()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985086"></a>

## webrtc::EncodedImageBufferInterface::size

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 43 · prototype

```
size_t webrtc::EncodedImageBufferInterface::size() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985087"></a>

## webrtc::EncodedImageBuffer::Create

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 49 · function

```
rtc::scoped_refptr<EncodedImageBuffer> webrtc::EncodedImageBuffer::Create()
```

Возвращает результат Create с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает Create(0)
```

<a id="sym-1985088"></a>

## webrtc::EncodedImageBuffer::Create

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 50 · prototype

```
rtc::scoped_refptr<EncodedImageBuffer> webrtc::EncodedImageBuffer::Create(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985089"></a>

## webrtc::EncodedImageBuffer::Create

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 51 · prototype

```
rtc::scoped_refptr<EncodedImageBuffer> webrtc::EncodedImageBuffer::Create(const uint8_t * data,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985090"></a>

## webrtc::EncodedImageBuffer::data

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 54 · prototype

```
const uint8_t * webrtc::EncodedImageBuffer::data() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985091"></a>

## webrtc::EncodedImageBuffer::data

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 55 · prototype

```
uint8_t * webrtc::EncodedImageBuffer::data()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985092"></a>

## webrtc::EncodedImageBuffer::size

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 56 · prototype

```
size_t webrtc::EncodedImageBuffer::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985093"></a>

## webrtc::EncodedImageBuffer::Realloc

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 57 · prototype

```
void webrtc::EncodedImageBuffer::Realloc(size_t t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985094"></a>

## webrtc::EncodedImageBuffer::EncodedImageBuffer

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 60 · prototype

```
webrtc::EncodedImageBuffer::EncodedImageBuffer(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985095"></a>

## webrtc::EncodedImageBuffer::EncodedImageBuffer

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 61 · prototype

```
webrtc::EncodedImageBuffer::EncodedImageBuffer(const uint8_t * data,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985096"></a>

## webrtc::EncodedImageBuffer::~EncodedImageBuffer

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 62 · prototype

```
webrtc::EncodedImageBuffer::~EncodedImageBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985097"></a>

## webrtc::EncodedImage::EncodedImage

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 72 · prototype

```
webrtc::EncodedImage::EncodedImage()
```

Вхождение вызова · строки 72–72

```
72 В теле другой функции вызывается EncodedImage(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1985098"></a>

## webrtc::EncodedImage::EncodedImage

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 73 · prototype

```
webrtc::EncodedImage::EncodedImage(EncodedImage &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985099"></a>

## webrtc::EncodedImage::EncodedImage

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 74 · prototype

```
webrtc::EncodedImage::EncodedImage(const EncodedImage &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985100"></a>

## webrtc::EncodedImage::~EncodedImage

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 76 · prototype

```
webrtc::EncodedImage::~EncodedImage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985101"></a>

## webrtc::EncodedImage::operator =

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 78 · prototype

```
EncodedImage & webrtc::EncodedImage::operator =(EncodedImage &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985102"></a>

## webrtc::EncodedImage::operator =

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 79 · prototype

```
EncodedImage & webrtc::EncodedImage::operator =(const EncodedImage &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985103"></a>

## webrtc::EncodedImage::SetTimestamp

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 83 · function

```
void webrtc::EncodedImage::SetTimestamp(uint32_t timestamp)
```

Выполняет присваивание timestamp_rtp_ из timestamp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–83

```
83 Записывает в timestamp_rtp_ значение timestamp
```

<a id="sym-1985104"></a>

## webrtc::EncodedImage::Timestamp

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 86 · function

```
uint32_t webrtc::EncodedImage::Timestamp() const
```

AST · строки 86–86

```
86 Возвращает timestamp_rtp_
```

<a id="sym-1985105"></a>

## webrtc::EncodedImage::SetEncodeTime

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 88 · prototype

```
void webrtc::EncodedImage::SetEncodeTime(int64_t encode_start_ms,int64_t encode_finish_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985106"></a>

## webrtc::EncodedImage::NtpTimeMs

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 90 · function

```
int64_t webrtc::EncodedImage::NtpTimeMs() const
```

AST · строки 90–90

```
90 Возвращает ntp_time_ms_
```

<a id="sym-1985107"></a>

## webrtc::EncodedImage::SpatialIndex

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 92 · function

```
absl::optional<int> webrtc::EncodedImage::SpatialIndex() const
```

AST · строки 92–92

```
92 Возвращает spatial_index_
```

<a id="sym-1985108"></a>

## webrtc::EncodedImage::SetSpatialIndex

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 93 · function

```
void webrtc::EncodedImage::SetSpatialIndex(absl::optional<int> spatial_index)
```

AST · строки 93–97

```
94 Вызывает RTC_DCHECK_GE(spatial_index.value_or(0), 0)
95 Вызывает RTC_DCHECK_LT(spatial_index.value_or(0), kMaxSpatialLayers)
96 Записывает в spatial_index_ значение spatial_index
```

<a id="sym-1985109"></a>

## webrtc::EncodedImage::TemporalIndex

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 99 · function

```
absl::optional<int> webrtc::EncodedImage::TemporalIndex() const
```

AST · строки 99–99

```
99 Возвращает temporal_index_
```

<a id="sym-1985110"></a>

## webrtc::EncodedImage::SetTemporalIndex

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 100 · function

```
void webrtc::EncodedImage::SetTemporalIndex(absl::optional<int> temporal_index)
```

AST · строки 100–104

```
101 Вызывает RTC_DCHECK_GE(temporal_index_.value_or(0), 0)
102 Вызывает RTC_DCHECK_LT(temporal_index_.value_or(0), kMaxTemporalStreams)
103 Записывает в temporal_index_ значение temporal_index
```

<a id="sym-1985111"></a>

## webrtc::EncodedImage::SpatialLayerFrameSize

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 108 · prototype

```
absl::optional<size_t> webrtc::EncodedImage::SpatialLayerFrameSize(int spatial_index) const
```

Комментарий исходника

```
These methods can be used to set/get size of subframe with spatial index
`spatial_index` on encoded frames that consist of multiple spatial layers.
```

<a id="sym-1985112"></a>

## webrtc::EncodedImage::SetSpatialLayerFrameSize

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 109 · prototype

```
void webrtc::EncodedImage::SetSpatialLayerFrameSize(int spatial_index,size_t size_bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985113"></a>

## webrtc::EncodedImage::ColorSpace

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 111 · function

```
const webrtc::ColorSpace * webrtc::EncodedImage::ColorSpace() const
```

AST · строки 111–113

```
112 Возвращает color_space_ ? &*color_space_ : nullptr
```

<a id="sym-1985114"></a>

## webrtc::EncodedImage::SetColorSpace

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 114 · function

```
void webrtc::EncodedImage::SetColorSpace(const absl::optional<webrtc::ColorSpace> & color_space)
```

Выполняет присваивание color_space_ из color_space. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–116

```
115 Записывает в color_space_ значение color_space
```

<a id="sym-1985115"></a>

## webrtc::EncodedImage::VideoFrameTrackingId

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 120 · function

```
absl::optional<uint16_t> webrtc::EncodedImage::VideoFrameTrackingId() const
```

AST · строки 120–122

```
121 Возвращает video_frame_tracking_id_
```

<a id="sym-1985116"></a>

## webrtc::EncodedImage::SetVideoFrameTrackingId

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 123 · function

```
void webrtc::EncodedImage::SetVideoFrameTrackingId(absl::optional<uint16_t> tracking_id)
```

Выполняет присваивание video_frame_tracking_id_ из tracking_id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–125

```
124 Записывает в video_frame_tracking_id_ значение tracking_id
```

<a id="sym-1985117"></a>

## webrtc::EncodedImage::PacketInfos

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 127 · function

```
const RtpPacketInfos & webrtc::EncodedImage::PacketInfos() const
```

Границы Ctags · строки 127–127

```
127 Возвращает packet_infos_
```

<a id="sym-1985118"></a>

## webrtc::EncodedImage::SetPacketInfos

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 128 · function

```
void webrtc::EncodedImage::SetPacketInfos(RtpPacketInfos packet_infos)
```

AST · строки 128–130

```
129 Записывает в packet_infos_ значение std::move(packet_infos)
```

<a id="sym-1985119"></a>

## webrtc::EncodedImage::RetransmissionAllowed

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 132 · function

```
bool webrtc::EncodedImage::RetransmissionAllowed() const
```

AST · строки 132–132

```
132 Возвращает retransmission_allowed_
```

<a id="sym-1985120"></a>

## webrtc::EncodedImage::SetRetransmissionAllowed

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 133 · function

```
void webrtc::EncodedImage::SetRetransmissionAllowed(bool retransmission_allowed)
```

Выполняет присваивание retransmission_allowed_ из retransmission_allowed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–135

```
134 Записывает в retransmission_allowed_ значение retransmission_allowed
```

<a id="sym-1985121"></a>

## webrtc::EncodedImage::size

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 137 · function

```
size_t webrtc::EncodedImage::size() const
```

AST · строки 137–137

```
137 Возвращает size_
```

<a id="sym-1985122"></a>

## webrtc::EncodedImage::set_size

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 138 · function

```
void webrtc::EncodedImage::set_size(size_t new_size)
```

AST · строки 138–142

```
140 Вызывает RTC_DCHECK_LE(new_size, new_size == 0 ? 0 : capacity())
141 Записывает в size_ значение new_size
```

<a id="sym-1985123"></a>

## webrtc::EncodedImage::SetEncodedData

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 144 · function

```
void webrtc::EncodedImage::SetEncodedData(rtc::scoped_refptr<EncodedImageBufferInterface> encoded_data)
```

AST · строки 144–148

```
146 Записывает в encoded_data_ значение encoded_data
147 Записывает в size_ значение encoded_data->size()
```

<a id="sym-1985124"></a>

## webrtc::EncodedImage::ClearEncodedData

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 150 · function

```
void webrtc::EncodedImage::ClearEncodedData()
```

AST · строки 150–153

```
151 Записывает в encoded_data_ значение nullptr
152 Записывает в size_ значение 0
```

<a id="sym-1985125"></a>

## webrtc::EncodedImage::GetEncodedData

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 155 · function

```
rtc::scoped_refptr<EncodedImageBufferInterface> webrtc::EncodedImage::GetEncodedData() const
```

AST · строки 155–157

```
156 Возвращает encoded_data_
```

<a id="sym-1985126"></a>

## webrtc::EncodedImage::data

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 159 · function

```
const uint8_t * webrtc::EncodedImage::data() const
```

AST · строки 159–161

```
160 Возвращает encoded_data_ ? encoded_data_->data() : nullptr
```

<a id="sym-1985127"></a>

## webrtc::EncodedImage::IsAtTargetQuality

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 165 · function

```
bool webrtc::EncodedImage::IsAtTargetQuality() const
```

AST · строки 165–165

```
165 Возвращает at_target_quality_
```

<a id="sym-1985128"></a>

## webrtc::EncodedImage::SetAtTargetQuality

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 169 · function

```
void webrtc::EncodedImage::SetAtTargetQuality(bool at_target_quality)
```

Выполняет присваивание at_target_quality_ из at_target_quality. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 169–171

```
170 Записывает в at_target_quality_ значение at_target_quality
```

<a id="sym-1985129"></a>

## webrtc::EncodedImage::capacity

Source/ThirdParty/WebRTC/5414/Include/api/video/encoded_image.h, строка 202 · function

```
size_t webrtc::EncodedImage::capacity() const
```

AST · строки 202–202

```
202 Возвращает encoded_data_ ? encoded_data_->size() : 0
```

<a id="sym-1985130"></a>

## webrtc::FrameBuffer::FrameBuffer

Source/ThirdParty/WebRTC/5414/Include/api/video/frame_buffer.h, строка 41 · prototype

```
webrtc::FrameBuffer::FrameBuffer(int max_size,int max_decode_history,const FieldTrialsView & field_trials)
```

Комментарий исходника

```
The `max_size` determines the maximum number of frames the buffer will
store, and max_decode_history determines how far back (by frame ID) the
buffer will store if a frame was decoded or not.
```

<a id="sym-1985131"></a>

## webrtc::FrameBuffer::FrameBuffer

Source/ThirdParty/WebRTC/5414/Include/api/video/frame_buffer.h, строка 45 · prototype

```
webrtc::FrameBuffer::FrameBuffer(const FrameBuffer &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1985132"></a>

## webrtc::FrameBuffer::operator =

Source/ThirdParty/WebRTC/5414/Include/api/video/frame_buffer.h, строка 46 · prototype

```
FrameBuffer & webrtc::FrameBuffer::operator =(const FrameBuffer &)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1985133"></a>

## webrtc::FrameBuffer::~FrameBuffer

Source/ThirdParty/WebRTC/5414/Include/api/video/frame_buffer.h, строка 47 · prototype

```
webrtc::FrameBuffer::~FrameBuffer()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985134"></a>

## webrtc::FrameBuffer::InsertFrame

Source/ThirdParty/WebRTC/5414/Include/api/video/frame_buffer.h, строка 53 · prototype

```
bool webrtc::FrameBuffer::InsertFrame(std::unique_ptr<EncodedFrame> frame)
```

Комментарий исходника

```
Inserted frames may only reference backwards, and must have no duplicate
references. Frame insertion will fail if `frame` is a duplicate, has
already been decoded, invalid, or if the buffer is full and the frame is
not a keyframe. Returns true if the frame was successfully inserted.
```

<a id="sym-1985135"></a>

## webrtc::FrameBuffer::ExtractNextDecodableTemporalUnit

Source/ThirdParty/WebRTC/5414/Include/api/video/frame_buffer.h, строка 58 · prototype

```
absl::InlinedVector<std::unique_ptr<EncodedFrame>,4> webrtc::FrameBuffer::ExtractNextDecodableTemporalUnit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985136"></a>

## webrtc::FrameBuffer::DropNextDecodableTemporalUnit

Source/ThirdParty/WebRTC/5414/Include/api/video/frame_buffer.h, строка 61 · prototype

```
void webrtc::FrameBuffer::DropNextDecodableTemporalUnit()
```

Комментарий исходника

```
Drop all frames in the next decodable unit.
```

<a id="sym-1985137"></a>

## webrtc::FrameBuffer::LastContinuousFrameId

Source/ThirdParty/WebRTC/5414/Include/api/video/frame_buffer.h, строка 63 · prototype

```
absl::optional<int64_t> webrtc::FrameBuffer::LastContinuousFrameId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985138"></a>

## webrtc::FrameBuffer::LastContinuousTemporalUnitFrameId

Source/ThirdParty/WebRTC/5414/Include/api/video/frame_buffer.h, строка 64 · prototype

```
absl::optional<int64_t> webrtc::FrameBuffer::LastContinuousTemporalUnitFrameId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985139"></a>

## webrtc::FrameBuffer::DecodableTemporalUnitsInfo

Source/ThirdParty/WebRTC/5414/Include/api/video/frame_buffer.h, строка 65 · prototype

```
absl::optional<DecodabilityInfo> webrtc::FrameBuffer::DecodableTemporalUnitsInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985140"></a>

## webrtc::FrameBuffer::GetTotalNumberOfContinuousTemporalUnits

Source/ThirdParty/WebRTC/5414/Include/api/video/frame_buffer.h, строка 67 · prototype

```
int webrtc::FrameBuffer::GetTotalNumberOfContinuousTemporalUnits() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985141"></a>

## webrtc::FrameBuffer::GetTotalNumberOfDroppedFrames

Source/ThirdParty/WebRTC/5414/Include/api/video/frame_buffer.h, строка 68 · prototype

```
int webrtc::FrameBuffer::GetTotalNumberOfDroppedFrames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985142"></a>

## webrtc::FrameBuffer::CurrentSize

Source/ThirdParty/WebRTC/5414/Include/api/video/frame_buffer.h, строка 69 · prototype

```
size_t webrtc::FrameBuffer::CurrentSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985143"></a>

## webrtc::FrameBuffer::IsContinuous

Source/ThirdParty/WebRTC/5414/Include/api/video/frame_buffer.h, строка 86 · prototype

```
bool webrtc::FrameBuffer::IsContinuous(const FrameIterator & it) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985144"></a>

## webrtc::FrameBuffer::PropagateContinuity

Source/ThirdParty/WebRTC/5414/Include/api/video/frame_buffer.h, строка 87 · prototype

```
void webrtc::FrameBuffer::PropagateContinuity(const FrameIterator & frame_it)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985145"></a>

## webrtc::FrameBuffer::FindNextAndLastDecodableTemporalUnit

Source/ThirdParty/WebRTC/5414/Include/api/video/frame_buffer.h, строка 88 · prototype

```
void webrtc::FrameBuffer::FindNextAndLastDecodableTemporalUnit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985146"></a>

## webrtc::FrameBuffer::Clear

Source/ThirdParty/WebRTC/5414/Include/api/video/frame_buffer.h, строка 89 · prototype

```
void webrtc::FrameBuffer::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985147"></a>

## webrtc::HdrMasteringMetadata::Chromaticity::Chromaticity

Source/ThirdParty/WebRTC/5414/Include/api/video/hdr_metadata.h, строка 20 · prototype

```
webrtc::HdrMasteringMetadata::Chromaticity::Chromaticity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985148"></a>

## webrtc::HdrMasteringMetadata::Chromaticity::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/video/hdr_metadata.h, строка 22 · function

```
bool webrtc::HdrMasteringMetadata::Chromaticity::operator ==(const Chromaticity & rhs) const
```

AST · строки 22–24

```
23 Возвращает x == rhs.x && y == rhs.y
```

<a id="sym-1985149"></a>

## webrtc::HdrMasteringMetadata::Chromaticity::Validate

Source/ThirdParty/WebRTC/5414/Include/api/video/hdr_metadata.h, строка 26 · function

```
bool webrtc::HdrMasteringMetadata::Chromaticity::Validate() const
```

AST · строки 26–28

```
27 Возвращает x >= 0.0 && x <= 1.0 && y >= 0.0 && y <= 1.0
```

<a id="sym-1985150"></a>

## webrtc::HdrMasteringMetadata::HdrMasteringMetadata

Source/ThirdParty/WebRTC/5414/Include/api/video/hdr_metadata.h, строка 39 · prototype

```
webrtc::HdrMasteringMetadata::HdrMasteringMetadata()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985151"></a>

## webrtc::HdrMasteringMetadata::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/video/hdr_metadata.h, строка 41 · function

```
bool webrtc::HdrMasteringMetadata::operator ==(const HdrMasteringMetadata & rhs) const
```

AST · строки 41–46

```
42 Возвращает ((primary_r == rhs.primary_r) && (primary_g == rhs.primary_g) && (primary_b == rhs.primary_b) && (white_point == rhs.white_point) && (luminance_max == rhs.luminance_max) && (luminance_min == rhs.luminance_min))
```

<a id="sym-1985152"></a>

## webrtc::HdrMasteringMetadata::Validate

Source/ThirdParty/WebRTC/5414/Include/api/video/hdr_metadata.h, строка 48 · function

```
bool webrtc::HdrMasteringMetadata::Validate() const
```

AST · строки 48–53

```
49 Возвращает luminance_max >= 0.0 && luminance_max <= 20000.0 && luminance_min >= 0.0 && luminance_min <= 5.0 && primary_r.Validate() && primary_g.Validate() && primary_b.Validate() && white_point.Validate()
```

<a id="sym-1985153"></a>

## webrtc::HdrMetadata::HdrMetadata

Source/ThirdParty/WebRTC/5414/Include/api/video/hdr_metadata.h, строка 78 · prototype

```
webrtc::HdrMetadata::HdrMetadata()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985154"></a>

## webrtc::HdrMetadata::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/video/hdr_metadata.h, строка 80 · function

```
bool webrtc::HdrMetadata::operator ==(const HdrMetadata & rhs) const
```

AST · строки 80–85

```
81 Возвращает ( (max_content_light_level == rhs.max_content_light_level) && (max_frame_average_light_level == rhs.max_frame_average_light_level) && (mastering_metadata == rhs.mastering_metadata))
```

<a id="sym-1985155"></a>

## webrtc::HdrMetadata::Validate

Source/ThirdParty/WebRTC/5414/Include/api/video/hdr_metadata.h, строка 87 · function

```
bool webrtc::HdrMetadata::Validate() const
```

AST · строки 87–92

```
88 Возвращает max_content_light_level >= 0 && max_content_light_level <= 20000 && max_frame_average_light_level >= 0 && max_frame_average_light_level <= 20000 && mastering_metadata.Validate()
```

<a id="sym-1985156"></a>

## webrtc::I010Buffer::Create

Source/ThirdParty/WebRTC/5414/Include/api/video/i010_buffer.h, строка 29 · prototype

```
rtc::scoped_refptr<I010Buffer> webrtc::I010Buffer::Create(int width,int height)
```

Комментарий исходника

```
Create a new buffer.
```

<a id="sym-1985157"></a>

## webrtc::I010Buffer::Copy

Source/ThirdParty/WebRTC/5414/Include/api/video/i010_buffer.h, строка 32 · prototype

```
rtc::scoped_refptr<I010Buffer> webrtc::I010Buffer::Copy(const I010BufferInterface & buffer)
```

Комментарий исходника

```
Create a new buffer and copy the pixel data.
```

<a id="sym-1985158"></a>

## webrtc::I010Buffer::Copy

Source/ThirdParty/WebRTC/5414/Include/api/video/i010_buffer.h, строка 35 · prototype

```
rtc::scoped_refptr<I010Buffer> webrtc::I010Buffer::Copy(const I420BufferInterface & buffer)
```

Комментарий исходника

```
Convert and put I420 buffer into a new buffer.
```

<a id="sym-1985159"></a>

## webrtc::I010Buffer::Rotate

Source/ThirdParty/WebRTC/5414/Include/api/video/i010_buffer.h, строка 38 · prototype

```
rtc::scoped_refptr<I010Buffer> webrtc::I010Buffer::Rotate(const I010BufferInterface & src,VideoRotation rotation)
```

Комментарий исходника

```
Return a rotated copy of `src`.
```

<a id="sym-1985160"></a>

## webrtc::I010Buffer::ToI420

Source/ThirdParty/WebRTC/5414/Include/api/video/i010_buffer.h, строка 42 · prototype

```
rtc::scoped_refptr<I420BufferInterface> webrtc::I010Buffer::ToI420()
```

Комментарий исходника

```
VideoFrameBuffer implementation.
```

<a id="sym-1985161"></a>

## webrtc::I010Buffer::width

Source/ThirdParty/WebRTC/5414/Include/api/video/i010_buffer.h, строка 45 · prototype

```
int webrtc::I010Buffer::width() const
```

Комментарий исходника

```
PlanarYuv16BBuffer implementation.
```

<a id="sym-1985162"></a>

## webrtc::I010Buffer::height

Source/ThirdParty/WebRTC/5414/Include/api/video/i010_buffer.h, строка 46 · prototype

```
int webrtc::I010Buffer::height() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985163"></a>

## webrtc::I010Buffer::DataY

Source/ThirdParty/WebRTC/5414/Include/api/video/i010_buffer.h, строка 47 · prototype

```
const uint16_t * webrtc::I010Buffer::DataY() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985164"></a>

## webrtc::I010Buffer::DataU

Source/ThirdParty/WebRTC/5414/Include/api/video/i010_buffer.h, строка 48 · prototype

```
const uint16_t * webrtc::I010Buffer::DataU() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985165"></a>

## webrtc::I010Buffer::DataV

Source/ThirdParty/WebRTC/5414/Include/api/video/i010_buffer.h, строка 49 · prototype

```
const uint16_t * webrtc::I010Buffer::DataV() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985166"></a>

## webrtc::I010Buffer::StrideY

Source/ThirdParty/WebRTC/5414/Include/api/video/i010_buffer.h, строка 50 · prototype

```
int webrtc::I010Buffer::StrideY() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985167"></a>

## webrtc::I010Buffer::StrideU

Source/ThirdParty/WebRTC/5414/Include/api/video/i010_buffer.h, строка 51 · prototype

```
int webrtc::I010Buffer::StrideU() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985168"></a>

## webrtc::I010Buffer::StrideV

Source/ThirdParty/WebRTC/5414/Include/api/video/i010_buffer.h, строка 52 · prototype

```
int webrtc::I010Buffer::StrideV() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985169"></a>

## webrtc::I010Buffer::MutableDataY

Source/ThirdParty/WebRTC/5414/Include/api/video/i010_buffer.h, строка 54 · prototype

```
uint16_t * webrtc::I010Buffer::MutableDataY()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985170"></a>

## webrtc::I010Buffer::MutableDataU

Source/ThirdParty/WebRTC/5414/Include/api/video/i010_buffer.h, строка 55 · prototype

```
uint16_t * webrtc::I010Buffer::MutableDataU()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985171"></a>

## webrtc::I010Buffer::MutableDataV

Source/ThirdParty/WebRTC/5414/Include/api/video/i010_buffer.h, строка 56 · prototype

```
uint16_t * webrtc::I010Buffer::MutableDataV()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985172"></a>

## webrtc::I010Buffer::CropAndScaleFrom

Source/ThirdParty/WebRTC/5414/Include/api/video/i010_buffer.h, строка 60 · prototype

```
void webrtc::I010Buffer::CropAndScaleFrom(const I010BufferInterface & src,int offset_x,int offset_y,int crop_width,int crop_height)
```

Комментарий исходника

```
Scale the cropped area of `src` to the size of `this` buffer, and
write the result into `this`.
```

<a id="sym-1985173"></a>

## webrtc::I010Buffer::ScaleFrom

Source/ThirdParty/WebRTC/5414/Include/api/video/i010_buffer.h, строка 67 · prototype

```
void webrtc::I010Buffer::ScaleFrom(const I010BufferInterface & src)
```

Комментарий исходника

```
Scale all of `src` to the size of `this` buffer, with no cropping.
```

<a id="sym-1985174"></a>

## webrtc::I010Buffer::I010Buffer

Source/ThirdParty/WebRTC/5414/Include/api/video/i010_buffer.h, строка 70 · prototype

```
webrtc::I010Buffer::I010Buffer(int width,int height,int stride_y,int stride_u,int stride_v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985175"></a>

## webrtc::I210Buffer::Create

Source/ThirdParty/WebRTC/5414/Include/api/video/i210_buffer.h, строка 29 · prototype

```
rtc::scoped_refptr<I210Buffer> webrtc::I210Buffer::Create(int width,int height)
```

Комментарий исходника

```
Create a new buffer.
```

<a id="sym-1985176"></a>

## webrtc::I210Buffer::Copy

Source/ThirdParty/WebRTC/5414/Include/api/video/i210_buffer.h, строка 32 · prototype

```
rtc::scoped_refptr<I210Buffer> webrtc::I210Buffer::Copy(const I210BufferInterface & buffer)
```

Комментарий исходника

```
Create a new buffer and copy the pixel data.
```

<a id="sym-1985177"></a>

## webrtc::I210Buffer::Copy

Source/ThirdParty/WebRTC/5414/Include/api/video/i210_buffer.h, строка 35 · prototype

```
rtc::scoped_refptr<I210Buffer> webrtc::I210Buffer::Copy(const I420BufferInterface & buffer)
```

Комментарий исходника

```
Convert and put I420 buffer into a new buffer.
```

<a id="sym-1985178"></a>

## webrtc::I210Buffer::Rotate

Source/ThirdParty/WebRTC/5414/Include/api/video/i210_buffer.h, строка 38 · prototype

```
rtc::scoped_refptr<I210Buffer> webrtc::I210Buffer::Rotate(const I210BufferInterface & src,VideoRotation rotation)
```

Комментарий исходника

```
Return a rotated copy of `src`.
```

<a id="sym-1985179"></a>

## webrtc::I210Buffer::ToI420

Source/ThirdParty/WebRTC/5414/Include/api/video/i210_buffer.h, строка 42 · prototype

```
rtc::scoped_refptr<I420BufferInterface> webrtc::I210Buffer::ToI420()
```

Комментарий исходника

```
VideoFrameBuffer implementation.
```

<a id="sym-1985180"></a>

## webrtc::I210Buffer::width

Source/ThirdParty/WebRTC/5414/Include/api/video/i210_buffer.h, строка 45 · prototype

```
int webrtc::I210Buffer::width() const
```

Комментарий исходника

```
PlanarYuv16BBuffer implementation.
```

<a id="sym-1985181"></a>

## webrtc::I210Buffer::height

Source/ThirdParty/WebRTC/5414/Include/api/video/i210_buffer.h, строка 46 · prototype

```
int webrtc::I210Buffer::height() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985182"></a>

## webrtc::I210Buffer::DataY

Source/ThirdParty/WebRTC/5414/Include/api/video/i210_buffer.h, строка 47 · prototype

```
const uint16_t * webrtc::I210Buffer::DataY() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985183"></a>

## webrtc::I210Buffer::DataU

Source/ThirdParty/WebRTC/5414/Include/api/video/i210_buffer.h, строка 48 · prototype

```
const uint16_t * webrtc::I210Buffer::DataU() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985184"></a>

## webrtc::I210Buffer::DataV

Source/ThirdParty/WebRTC/5414/Include/api/video/i210_buffer.h, строка 49 · prototype

```
const uint16_t * webrtc::I210Buffer::DataV() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985185"></a>

## webrtc::I210Buffer::StrideY

Source/ThirdParty/WebRTC/5414/Include/api/video/i210_buffer.h, строка 50 · prototype

```
int webrtc::I210Buffer::StrideY() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985186"></a>

## webrtc::I210Buffer::StrideU

Source/ThirdParty/WebRTC/5414/Include/api/video/i210_buffer.h, строка 51 · prototype

```
int webrtc::I210Buffer::StrideU() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985187"></a>

## webrtc::I210Buffer::StrideV

Source/ThirdParty/WebRTC/5414/Include/api/video/i210_buffer.h, строка 52 · prototype

```
int webrtc::I210Buffer::StrideV() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985188"></a>

## webrtc::I210Buffer::MutableDataY

Source/ThirdParty/WebRTC/5414/Include/api/video/i210_buffer.h, строка 54 · prototype

```
uint16_t * webrtc::I210Buffer::MutableDataY()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985189"></a>

## webrtc::I210Buffer::MutableDataU

Source/ThirdParty/WebRTC/5414/Include/api/video/i210_buffer.h, строка 55 · prototype

```
uint16_t * webrtc::I210Buffer::MutableDataU()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985190"></a>

## webrtc::I210Buffer::MutableDataV

Source/ThirdParty/WebRTC/5414/Include/api/video/i210_buffer.h, строка 56 · prototype

```
uint16_t * webrtc::I210Buffer::MutableDataV()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985191"></a>

## webrtc::I210Buffer::CropAndScaleFrom

Source/ThirdParty/WebRTC/5414/Include/api/video/i210_buffer.h, строка 60 · prototype

```
void webrtc::I210Buffer::CropAndScaleFrom(const I210BufferInterface & src,int offset_x,int offset_y,int crop_width,int crop_height)
```

Комментарий исходника

```
Scale the cropped area of `src` to the size of `this` buffer, and
write the result into `this`.
```

<a id="sym-1985192"></a>

## webrtc::I210Buffer::ScaleFrom

Source/ThirdParty/WebRTC/5414/Include/api/video/i210_buffer.h, строка 67 · prototype

```
void webrtc::I210Buffer::ScaleFrom(const I210BufferInterface & src)
```

Комментарий исходника

```
Scale all of `src` to the size of `this` buffer, with no cropping.
```

<a id="sym-1985193"></a>

## webrtc::I210Buffer::I210Buffer

Source/ThirdParty/WebRTC/5414/Include/api/video/i210_buffer.h, строка 70 · prototype

```
webrtc::I210Buffer::I210Buffer(int width,int height,int stride_y,int stride_u,int stride_v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985194"></a>

## webrtc::I420Buffer::Create

Source/ThirdParty/WebRTC/5414/Include/api/video/i420_buffer.h, строка 29 · prototype

```
rtc::scoped_refptr<I420Buffer> webrtc::I420Buffer::Create(int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985195"></a>

## webrtc::I420Buffer::Create

Source/ThirdParty/WebRTC/5414/Include/api/video/i420_buffer.h, строка 30 · prototype

```
rtc::scoped_refptr<I420Buffer> webrtc::I420Buffer::Create(int width,int height,int stride_y,int stride_u,int stride_v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985196"></a>

## webrtc::I420Buffer::Copy

Source/ThirdParty/WebRTC/5414/Include/api/video/i420_buffer.h, строка 37 · prototype

```
rtc::scoped_refptr<I420Buffer> webrtc::I420Buffer::Copy(const I420BufferInterface & buffer)
```

Комментарий исходника

```
Create a new buffer and copy the pixel data.
```

<a id="sym-1985197"></a>

## webrtc::I420Buffer::Copy

Source/ThirdParty/WebRTC/5414/Include/api/video/i420_buffer.h, строка 39 · function

```
rtc::scoped_refptr<I420Buffer> webrtc::I420Buffer::Copy(const VideoFrameBuffer & buffer)
```

AST · строки 39–41

```
40 Возвращает Copy(*buffer.GetI420())
```

<a id="sym-1985198"></a>

## webrtc::I420Buffer::Copy

Source/ThirdParty/WebRTC/5414/Include/api/video/i420_buffer.h, строка 43 · prototype

```
rtc::scoped_refptr<I420Buffer> webrtc::I420Buffer::Copy(int width,int height,const uint8_t * data_y,int stride_y,const uint8_t * data_u,int stride_u,const uint8_t * data_v,int stride_v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985199"></a>

## webrtc::I420Buffer::Rotate

Source/ThirdParty/WebRTC/5414/Include/api/video/i420_buffer.h, строка 53 · prototype

```
rtc::scoped_refptr<I420Buffer> webrtc::I420Buffer::Rotate(const I420BufferInterface & src,VideoRotation rotation)
```

Комментарий исходника

```
Returns a rotated copy of `src`.
```

<a id="sym-1985200"></a>

## webrtc::I420Buffer::Rotate

Source/ThirdParty/WebRTC/5414/Include/api/video/i420_buffer.h, строка 56 · function

```
rtc::scoped_refptr<I420Buffer> webrtc::I420Buffer::Rotate(const VideoFrameBuffer & src,VideoRotation rotation)
```

AST · строки 56–59

```
58 Возвращает Rotate(*src.GetI420(), rotation)
```

<a id="sym-1985201"></a>

## webrtc::I420Buffer::SetBlack

Source/ThirdParty/WebRTC/5414/Include/api/video/i420_buffer.h, строка 62 · prototype

```
void webrtc::I420Buffer::SetBlack(I420Buffer * buffer)
```

Комментарий исходника

```
Sets the buffer to all black.
```

<a id="sym-1985202"></a>

## webrtc::I420Buffer::InitializeData

Source/ThirdParty/WebRTC/5414/Include/api/video/i420_buffer.h, строка 70 · prototype

```
void webrtc::I420Buffer::InitializeData()
```

Комментарий исходника

```
Sets all three planes to all zeros. Used to work around for
quirks in memory checkers
(https://bugs.chromium.org/p/libyuv/issues/detail?id=377) and
ffmpeg (http://crbug.com/390941).
TODO(https://crbug.com/390941): Deprecated. Should be deleted if/when those
issues are resolved in a better way. Or in the mean time, use SetBlack.
```

<a id="sym-1985203"></a>

## webrtc::I420Buffer::width

Source/ThirdParty/WebRTC/5414/Include/api/video/i420_buffer.h, строка 72 · prototype

```
int webrtc::I420Buffer::width() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985204"></a>

## webrtc::I420Buffer::height

Source/ThirdParty/WebRTC/5414/Include/api/video/i420_buffer.h, строка 73 · prototype

```
int webrtc::I420Buffer::height() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985205"></a>

## webrtc::I420Buffer::DataY

Source/ThirdParty/WebRTC/5414/Include/api/video/i420_buffer.h, строка 74 · prototype

```
const uint8_t * webrtc::I420Buffer::DataY() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985206"></a>

## webrtc::I420Buffer::DataU

Source/ThirdParty/WebRTC/5414/Include/api/video/i420_buffer.h, строка 75 · prototype

```
const uint8_t * webrtc::I420Buffer::DataU() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985207"></a>

## webrtc::I420Buffer::DataV

Source/ThirdParty/WebRTC/5414/Include/api/video/i420_buffer.h, строка 76 · prototype

```
const uint8_t * webrtc::I420Buffer::DataV() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985208"></a>

## webrtc::I420Buffer::StrideY

Source/ThirdParty/WebRTC/5414/Include/api/video/i420_buffer.h, строка 78 · prototype

```
int webrtc::I420Buffer::StrideY() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985209"></a>

## webrtc::I420Buffer::StrideU

Source/ThirdParty/WebRTC/5414/Include/api/video/i420_buffer.h, строка 79 · prototype

```
int webrtc::I420Buffer::StrideU() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985210"></a>

## webrtc::I420Buffer::StrideV

Source/ThirdParty/WebRTC/5414/Include/api/video/i420_buffer.h, строка 80 · prototype

```
int webrtc::I420Buffer::StrideV() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985211"></a>

## webrtc::I420Buffer::MutableDataY

Source/ThirdParty/WebRTC/5414/Include/api/video/i420_buffer.h, строка 82 · prototype

```
uint8_t * webrtc::I420Buffer::MutableDataY()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985212"></a>

## webrtc::I420Buffer::MutableDataU

Source/ThirdParty/WebRTC/5414/Include/api/video/i420_buffer.h, строка 83 · prototype

```
uint8_t * webrtc::I420Buffer::MutableDataU()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985213"></a>

## webrtc::I420Buffer::MutableDataV

Source/ThirdParty/WebRTC/5414/Include/api/video/i420_buffer.h, строка 84 · prototype

```
uint8_t * webrtc::I420Buffer::MutableDataV()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985214"></a>

## webrtc::I420Buffer::CropAndScaleFrom

Source/ThirdParty/WebRTC/5414/Include/api/video/i420_buffer.h, строка 88 · prototype

```
void webrtc::I420Buffer::CropAndScaleFrom(const I420BufferInterface & src,int offset_x,int offset_y,int crop_width,int crop_height)
```

Комментарий исходника

```
Scale the cropped area of `src` to the size of `this` buffer, and
write the result into `this`.
```

<a id="sym-1985215"></a>

## webrtc::I420Buffer::CropAndScaleFrom

Source/ThirdParty/WebRTC/5414/Include/api/video/i420_buffer.h, строка 96 · prototype

```
void webrtc::I420Buffer::CropAndScaleFrom(const I420BufferInterface & src)
```

Комментарий исходника

```
The common case of a center crop, when needed to adjust the
aspect ratio without distorting the image.
```

<a id="sym-1985216"></a>

## webrtc::I420Buffer::ScaleFrom

Source/ThirdParty/WebRTC/5414/Include/api/video/i420_buffer.h, строка 99 · prototype

```
void webrtc::I420Buffer::ScaleFrom(const I420BufferInterface & src)
```

Комментарий исходника

```
Scale all of `src` to the size of `this` buffer, with no cropping.
```

<a id="sym-1985217"></a>

## webrtc::I420Buffer::I420Buffer

Source/ThirdParty/WebRTC/5414/Include/api/video/i420_buffer.h, строка 102 · prototype

```
webrtc::I420Buffer::I420Buffer(int width,int height)
```

Вхождение вызова · строки 102–102

```
102 В теле другой функции вызывается I420Buffer(int width, int height). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1985218"></a>

## webrtc::I420Buffer::I420Buffer

Source/ThirdParty/WebRTC/5414/Include/api/video/i420_buffer.h, строка 103 · prototype

```
webrtc::I420Buffer::I420Buffer(int width,int height,int stride_y,int stride_u,int stride_v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985219"></a>

## webrtc::I422Buffer::Create

Source/ThirdParty/WebRTC/5414/Include/api/video/i422_buffer.h, строка 29 · prototype

```
rtc::scoped_refptr<I422Buffer> webrtc::I422Buffer::Create(int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985220"></a>

## webrtc::I422Buffer::Create

Source/ThirdParty/WebRTC/5414/Include/api/video/i422_buffer.h, строка 30 · prototype

```
rtc::scoped_refptr<I422Buffer> webrtc::I422Buffer::Create(int width,int height,int stride_y,int stride_u,int stride_v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985221"></a>

## webrtc::I422Buffer::Copy

Source/ThirdParty/WebRTC/5414/Include/api/video/i422_buffer.h, строка 37 · prototype

```
rtc::scoped_refptr<I422Buffer> webrtc::I422Buffer::Copy(const I422BufferInterface & buffer)
```

Комментарий исходника

```
Create a new buffer and copy the pixel data.
```

<a id="sym-1985222"></a>

## webrtc::I422Buffer::Copy

Source/ThirdParty/WebRTC/5414/Include/api/video/i422_buffer.h, строка 39 · prototype

```
rtc::scoped_refptr<I422Buffer> webrtc::I422Buffer::Copy(const I420BufferInterface & buffer)
```

Комментарий исходника

```
Convert and put I420 buffer into a new buffer.
```

<a id="sym-1985223"></a>

## webrtc::I422Buffer::Copy

Source/ThirdParty/WebRTC/5414/Include/api/video/i422_buffer.h, строка 41 · prototype

```
rtc::scoped_refptr<I422Buffer> webrtc::I422Buffer::Copy(int width,int height,const uint8_t * data_y,int stride_y,const uint8_t * data_u,int stride_u,const uint8_t * data_v,int stride_v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985224"></a>

## webrtc::I422Buffer::Rotate

Source/ThirdParty/WebRTC/5414/Include/api/video/i422_buffer.h, строка 51 · prototype

```
rtc::scoped_refptr<I422Buffer> webrtc::I422Buffer::Rotate(const I422BufferInterface & src,VideoRotation rotation)
```

Комментарий исходника

```
Returns a rotated copy of `src`.
```

<a id="sym-1985225"></a>

## webrtc::I422Buffer::ToI420

Source/ThirdParty/WebRTC/5414/Include/api/video/i422_buffer.h, строка 54 · prototype

```
rtc::scoped_refptr<I420BufferInterface> webrtc::I422Buffer::ToI420()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985226"></a>

## webrtc::I422Buffer::GetI420

Source/ThirdParty/WebRTC/5414/Include/api/video/i422_buffer.h, строка 55 · function

```
const I420BufferInterface * webrtc::I422Buffer::GetI420() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 55–55

```
55 Возвращает nullptr
```

<a id="sym-1985227"></a>

## webrtc::I422Buffer::SetBlack

Source/ThirdParty/WebRTC/5414/Include/api/video/i422_buffer.h, строка 58 · prototype

```
void webrtc::I422Buffer::SetBlack(I422Buffer * buffer)
```

Комментарий исходника

```
Sets the buffer to all black.
```

<a id="sym-1985228"></a>

## webrtc::I422Buffer::InitializeData

Source/ThirdParty/WebRTC/5414/Include/api/video/i422_buffer.h, строка 66 · prototype

```
void webrtc::I422Buffer::InitializeData()
```

Комментарий исходника

```
Sets all three planes to all zeros. Used to work around for
quirks in memory checkers
(https://bugs.chromium.org/p/libyuv/issues/detail?id=377) and
ffmpeg (http://crbug.com/390941).
TODO(https://crbug.com/390941): Deprecated. Should be deleted if/when those
issues are resolved in a better way. Or in the mean time, use SetBlack.
```

<a id="sym-1985229"></a>

## webrtc::I422Buffer::width

Source/ThirdParty/WebRTC/5414/Include/api/video/i422_buffer.h, строка 68 · prototype

```
int webrtc::I422Buffer::width() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985230"></a>

## webrtc::I422Buffer::height

Source/ThirdParty/WebRTC/5414/Include/api/video/i422_buffer.h, строка 69 · prototype

```
int webrtc::I422Buffer::height() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985231"></a>

## webrtc::I422Buffer::DataY

Source/ThirdParty/WebRTC/5414/Include/api/video/i422_buffer.h, строка 70 · prototype

```
const uint8_t * webrtc::I422Buffer::DataY() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985232"></a>

## webrtc::I422Buffer::DataU

Source/ThirdParty/WebRTC/5414/Include/api/video/i422_buffer.h, строка 71 · prototype

```
const uint8_t * webrtc::I422Buffer::DataU() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985233"></a>

## webrtc::I422Buffer::DataV

Source/ThirdParty/WebRTC/5414/Include/api/video/i422_buffer.h, строка 72 · prototype

```
const uint8_t * webrtc::I422Buffer::DataV() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985234"></a>

## webrtc::I422Buffer::StrideY

Source/ThirdParty/WebRTC/5414/Include/api/video/i422_buffer.h, строка 74 · prototype

```
int webrtc::I422Buffer::StrideY() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985235"></a>

## webrtc::I422Buffer::StrideU

Source/ThirdParty/WebRTC/5414/Include/api/video/i422_buffer.h, строка 75 · prototype

```
int webrtc::I422Buffer::StrideU() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985236"></a>

## webrtc::I422Buffer::StrideV

Source/ThirdParty/WebRTC/5414/Include/api/video/i422_buffer.h, строка 76 · prototype

```
int webrtc::I422Buffer::StrideV() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985237"></a>

## webrtc::I422Buffer::MutableDataY

Source/ThirdParty/WebRTC/5414/Include/api/video/i422_buffer.h, строка 78 · prototype

```
uint8_t * webrtc::I422Buffer::MutableDataY()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985238"></a>

## webrtc::I422Buffer::MutableDataU

Source/ThirdParty/WebRTC/5414/Include/api/video/i422_buffer.h, строка 79 · prototype

```
uint8_t * webrtc::I422Buffer::MutableDataU()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985239"></a>

## webrtc::I422Buffer::MutableDataV

Source/ThirdParty/WebRTC/5414/Include/api/video/i422_buffer.h, строка 80 · prototype

```
uint8_t * webrtc::I422Buffer::MutableDataV()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985240"></a>

## webrtc::I422Buffer::CropAndScaleFrom

Source/ThirdParty/WebRTC/5414/Include/api/video/i422_buffer.h, строка 84 · prototype

```
void webrtc::I422Buffer::CropAndScaleFrom(const I422BufferInterface & src,int offset_x,int offset_y,int crop_width,int crop_height)
```

Комментарий исходника

```
Scale the cropped area of `src` to the size of `this` buffer, and
write the result into `this`.
```

<a id="sym-1985241"></a>

## webrtc::I422Buffer::CropAndScaleFrom

Source/ThirdParty/WebRTC/5414/Include/api/video/i422_buffer.h, строка 92 · prototype

```
void webrtc::I422Buffer::CropAndScaleFrom(const I422BufferInterface & src)
```

Комментарий исходника

```
The common case of a center crop, when needed to adjust the
aspect ratio without distorting the image.
```

<a id="sym-1985242"></a>

## webrtc::I422Buffer::ScaleFrom

Source/ThirdParty/WebRTC/5414/Include/api/video/i422_buffer.h, строка 95 · prototype

```
void webrtc::I422Buffer::ScaleFrom(const I422BufferInterface & src)
```

Комментарий исходника

```
Scale all of `src` to the size of `this` buffer, with no cropping.
```

<a id="sym-1985243"></a>

## webrtc::I422Buffer::I422Buffer

Source/ThirdParty/WebRTC/5414/Include/api/video/i422_buffer.h, строка 98 · prototype

```
webrtc::I422Buffer::I422Buffer(int width,int height)
```

Вхождение вызова · строки 98–98

```
98 В теле другой функции вызывается I422Buffer(int width, int height). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1985244"></a>

## webrtc::I422Buffer::I422Buffer

Source/ThirdParty/WebRTC/5414/Include/api/video/i422_buffer.h, строка 99 · prototype

```
webrtc::I422Buffer::I422Buffer(int width,int height,int stride_y,int stride_u,int stride_v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985245"></a>

## webrtc::I444Buffer::Create

Source/ThirdParty/WebRTC/5414/Include/api/video/i444_buffer.h, строка 31 · prototype

```
rtc::scoped_refptr<I444Buffer> webrtc::I444Buffer::Create(int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985246"></a>

## webrtc::I444Buffer::Create

Source/ThirdParty/WebRTC/5414/Include/api/video/i444_buffer.h, строка 32 · prototype

```
rtc::scoped_refptr<I444Buffer> webrtc::I444Buffer::Create(int width,int height,int stride_y,int stride_u,int stride_v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985247"></a>

## webrtc::I444Buffer::Copy

Source/ThirdParty/WebRTC/5414/Include/api/video/i444_buffer.h, строка 39 · prototype

```
rtc::scoped_refptr<I444Buffer> webrtc::I444Buffer::Copy(const I444BufferInterface & buffer)
```

Комментарий исходника

```
Create a new buffer and copy the pixel data.
```

<a id="sym-1985248"></a>

## webrtc::I444Buffer::Copy

Source/ThirdParty/WebRTC/5414/Include/api/video/i444_buffer.h, строка 41 · prototype

```
rtc::scoped_refptr<I444Buffer> webrtc::I444Buffer::Copy(int width,int height,const uint8_t * data_y,int stride_y,const uint8_t * data_u,int stride_u,const uint8_t * data_v,int stride_v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985249"></a>

## webrtc::I444Buffer::Rotate

Source/ThirdParty/WebRTC/5414/Include/api/video/i444_buffer.h, строка 51 · prototype

```
rtc::scoped_refptr<I444Buffer> webrtc::I444Buffer::Rotate(const I444BufferInterface & src,VideoRotation rotation)
```

Комментарий исходника

```
Returns a rotated copy of |src|.
```

<a id="sym-1985250"></a>

## webrtc::I444Buffer::ToI420

Source/ThirdParty/WebRTC/5414/Include/api/video/i444_buffer.h, строка 54 · prototype

```
rtc::scoped_refptr<I420BufferInterface> webrtc::I444Buffer::ToI420()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985251"></a>

## webrtc::I444Buffer::GetI420

Source/ThirdParty/WebRTC/5414/Include/api/video/i444_buffer.h, строка 55 · function

```
const I420BufferInterface * webrtc::I444Buffer::GetI420() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 55–55

```
55 Возвращает nullptr
```

<a id="sym-1985252"></a>

## webrtc::I444Buffer::InitializeData

Source/ThirdParty/WebRTC/5414/Include/api/video/i444_buffer.h, строка 63 · prototype

```
void webrtc::I444Buffer::InitializeData()
```

Комментарий исходника

```
Sets all three planes to all zeros. Used to work around for
quirks in memory checkers
(https://bugs.chromium.org/p/libyuv/issues/detail?id=377) and
ffmpeg (http://crbug.com/390941).
TODO(https://crbug.com/390941): Deprecated. Should be deleted if/when those
issues are resolved in a better way. Or in the mean time, use SetBlack.
```

<a id="sym-1985253"></a>

## webrtc::I444Buffer::width

Source/ThirdParty/WebRTC/5414/Include/api/video/i444_buffer.h, строка 65 · prototype

```
int webrtc::I444Buffer::width() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985254"></a>

## webrtc::I444Buffer::height

Source/ThirdParty/WebRTC/5414/Include/api/video/i444_buffer.h, строка 66 · prototype

```
int webrtc::I444Buffer::height() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985255"></a>

## webrtc::I444Buffer::DataY

Source/ThirdParty/WebRTC/5414/Include/api/video/i444_buffer.h, строка 67 · prototype

```
const uint8_t * webrtc::I444Buffer::DataY() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985256"></a>

## webrtc::I444Buffer::DataU

Source/ThirdParty/WebRTC/5414/Include/api/video/i444_buffer.h, строка 68 · prototype

```
const uint8_t * webrtc::I444Buffer::DataU() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985257"></a>

## webrtc::I444Buffer::DataV

Source/ThirdParty/WebRTC/5414/Include/api/video/i444_buffer.h, строка 69 · prototype

```
const uint8_t * webrtc::I444Buffer::DataV() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985258"></a>

## webrtc::I444Buffer::StrideY

Source/ThirdParty/WebRTC/5414/Include/api/video/i444_buffer.h, строка 71 · prototype

```
int webrtc::I444Buffer::StrideY() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985259"></a>

## webrtc::I444Buffer::StrideU

Source/ThirdParty/WebRTC/5414/Include/api/video/i444_buffer.h, строка 72 · prototype

```
int webrtc::I444Buffer::StrideU() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985260"></a>

## webrtc::I444Buffer::StrideV

Source/ThirdParty/WebRTC/5414/Include/api/video/i444_buffer.h, строка 73 · prototype

```
int webrtc::I444Buffer::StrideV() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985261"></a>

## webrtc::I444Buffer::MutableDataY

Source/ThirdParty/WebRTC/5414/Include/api/video/i444_buffer.h, строка 75 · prototype

```
uint8_t * webrtc::I444Buffer::MutableDataY()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985262"></a>

## webrtc::I444Buffer::MutableDataU

Source/ThirdParty/WebRTC/5414/Include/api/video/i444_buffer.h, строка 76 · prototype

```
uint8_t * webrtc::I444Buffer::MutableDataU()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985263"></a>

## webrtc::I444Buffer::MutableDataV

Source/ThirdParty/WebRTC/5414/Include/api/video/i444_buffer.h, строка 77 · prototype

```
uint8_t * webrtc::I444Buffer::MutableDataV()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985264"></a>

## webrtc::I444Buffer::CropAndScaleFrom

Source/ThirdParty/WebRTC/5414/Include/api/video/i444_buffer.h, строка 81 · prototype

```
void webrtc::I444Buffer::CropAndScaleFrom(const I444BufferInterface & src,int offset_x,int offset_y,int crop_width,int crop_height)
```

Комментарий исходника

```
Scale the cropped area of |src| to the size of |this| buffer, and
write the result into |this|.
```

<a id="sym-1985265"></a>

## webrtc::I444Buffer::I444Buffer

Source/ThirdParty/WebRTC/5414/Include/api/video/i444_buffer.h, строка 88 · prototype

```
webrtc::I444Buffer::I444Buffer(int width,int height)
```

Вхождение вызова · строки 88–88

```
88 В теле другой функции вызывается I444Buffer(int width, int height). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1985266"></a>

## webrtc::I444Buffer::I444Buffer

Source/ThirdParty/WebRTC/5414/Include/api/video/i444_buffer.h, строка 89 · prototype

```
webrtc::I444Buffer::I444Buffer(int width,int height,int stride_y,int stride_u,int stride_v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985267"></a>

## webrtc::NV12Buffer::Create

Source/ThirdParty/WebRTC/5414/Include/api/video/nv12_buffer.h, строка 29 · prototype

```
rtc::scoped_refptr<NV12Buffer> webrtc::NV12Buffer::Create(int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985268"></a>

## webrtc::NV12Buffer::Create

Source/ThirdParty/WebRTC/5414/Include/api/video/nv12_buffer.h, строка 30 · prototype

```
rtc::scoped_refptr<NV12Buffer> webrtc::NV12Buffer::Create(int width,int height,int stride_y,int stride_uv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985269"></a>

## webrtc::NV12Buffer::Copy

Source/ThirdParty/WebRTC/5414/Include/api/video/nv12_buffer.h, строка 34 · prototype

```
rtc::scoped_refptr<NV12Buffer> webrtc::NV12Buffer::Copy(const I420BufferInterface & i420_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985270"></a>

## webrtc::NV12Buffer::ToI420

Source/ThirdParty/WebRTC/5414/Include/api/video/nv12_buffer.h, строка 37 · prototype

```
rtc::scoped_refptr<I420BufferInterface> webrtc::NV12Buffer::ToI420()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985271"></a>

## webrtc::NV12Buffer::width

Source/ThirdParty/WebRTC/5414/Include/api/video/nv12_buffer.h, строка 39 · prototype

```
int webrtc::NV12Buffer::width() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985272"></a>

## webrtc::NV12Buffer::height

Source/ThirdParty/WebRTC/5414/Include/api/video/nv12_buffer.h, строка 40 · prototype

```
int webrtc::NV12Buffer::height() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985273"></a>

## webrtc::NV12Buffer::StrideY

Source/ThirdParty/WebRTC/5414/Include/api/video/nv12_buffer.h, строка 42 · prototype

```
int webrtc::NV12Buffer::StrideY() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985274"></a>

## webrtc::NV12Buffer::StrideUV

Source/ThirdParty/WebRTC/5414/Include/api/video/nv12_buffer.h, строка 43 · prototype

```
int webrtc::NV12Buffer::StrideUV() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985275"></a>

## webrtc::NV12Buffer::DataY

Source/ThirdParty/WebRTC/5414/Include/api/video/nv12_buffer.h, строка 45 · prototype

```
const uint8_t * webrtc::NV12Buffer::DataY() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985276"></a>

## webrtc::NV12Buffer::DataUV

Source/ThirdParty/WebRTC/5414/Include/api/video/nv12_buffer.h, строка 46 · prototype

```
const uint8_t * webrtc::NV12Buffer::DataUV() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985277"></a>

## webrtc::NV12Buffer::MutableDataY

Source/ThirdParty/WebRTC/5414/Include/api/video/nv12_buffer.h, строка 48 · prototype

```
uint8_t * webrtc::NV12Buffer::MutableDataY()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985278"></a>

## webrtc::NV12Buffer::MutableDataUV

Source/ThirdParty/WebRTC/5414/Include/api/video/nv12_buffer.h, строка 49 · prototype

```
uint8_t * webrtc::NV12Buffer::MutableDataUV()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985279"></a>

## webrtc::NV12Buffer::InitializeData

Source/ThirdParty/WebRTC/5414/Include/api/video/nv12_buffer.h, строка 57 · prototype

```
void webrtc::NV12Buffer::InitializeData()
```

Комментарий исходника

```
Sets all three planes to all zeros. Used to work around for
quirks in memory checkers
(https://bugs.chromium.org/p/libyuv/issues/detail?id=377) and
ffmpeg (http://crbug.com/390941).
TODO(https://crbug.com/390941): Deprecated. Should be deleted if/when those
issues are resolved in a better way. Or in the mean time, use SetBlack.
```

<a id="sym-1985280"></a>

## webrtc::NV12Buffer::CropAndScaleFrom

Source/ThirdParty/WebRTC/5414/Include/api/video/nv12_buffer.h, строка 61 · prototype

```
void webrtc::NV12Buffer::CropAndScaleFrom(const NV12BufferInterface & src,int offset_x,int offset_y,int crop_width,int crop_height)
```

Комментарий исходника

```
Scale the cropped area of `src` to the size of `this` buffer, and
write the result into `this`.
```

<a id="sym-1985281"></a>

## webrtc::NV12Buffer::NV12Buffer

Source/ThirdParty/WebRTC/5414/Include/api/video/nv12_buffer.h, строка 68 · prototype

```
webrtc::NV12Buffer::NV12Buffer(int width,int height)
```

Вхождение вызова · строки 68–68

```
68 В теле другой функции вызывается NV12Buffer(int width, int height). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1985282"></a>

## webrtc::NV12Buffer::NV12Buffer

Source/ThirdParty/WebRTC/5414/Include/api/video/nv12_buffer.h, строка 69 · prototype

```
webrtc::NV12Buffer::NV12Buffer(int width,int height,int stride_y,int stride_uv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985283"></a>

## webrtc::NV12Buffer::UVOffset

Source/ThirdParty/WebRTC/5414/Include/api/video/nv12_buffer.h, строка 74 · prototype

```
size_t webrtc::NV12Buffer::UVOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985284"></a>

## webrtc::RecordableEncodedFrame::EncodedResolution::empty

Source/ThirdParty/WebRTC/5414/Include/api/video/recordable_encoded_frame.h, строка 29 · function

```
bool webrtc::RecordableEncodedFrame::EncodedResolution::empty() const
```

AST · строки 29–29

```
29 Возвращает width == 0 && height == 0
```

<a id="sym-1985285"></a>

## webrtc::RecordableEncodedFrame::~RecordableEncodedFrame

Source/ThirdParty/WebRTC/5414/Include/api/video/recordable_encoded_frame.h, строка 35 · prototype

```
webrtc::RecordableEncodedFrame::~RecordableEncodedFrame()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985286"></a>

## webrtc::RecordableEncodedFrame::encoded_buffer

Source/ThirdParty/WebRTC/5414/Include/api/video/recordable_encoded_frame.h, строка 38 · prototype

```
rtc::scoped_refptr<const EncodedImageBufferInterface> webrtc::RecordableEncodedFrame::encoded_buffer() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985287"></a>

## webrtc::RecordableEncodedFrame::color_space

Source/ThirdParty/WebRTC/5414/Include/api/video/recordable_encoded_frame.h, строка 43 · prototype

```
absl::optional<webrtc::ColorSpace> webrtc::RecordableEncodedFrame::color_space() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985288"></a>

## webrtc::RecordableEncodedFrame::codec

Source/ThirdParty/WebRTC/5414/Include/api/video/recordable_encoded_frame.h, строка 46 · prototype

```
VideoCodecType webrtc::RecordableEncodedFrame::codec() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985289"></a>

## webrtc::RecordableEncodedFrame::is_key_frame

Source/ThirdParty/WebRTC/5414/Include/api/video/recordable_encoded_frame.h, строка 49 · prototype

```
bool webrtc::RecordableEncodedFrame::is_key_frame() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985290"></a>

## webrtc::RecordableEncodedFrame::resolution

Source/ThirdParty/WebRTC/5414/Include/api/video/recordable_encoded_frame.h, строка 53 · prototype

```
EncodedResolution webrtc::RecordableEncodedFrame::resolution() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985291"></a>

## webrtc::RecordableEncodedFrame::render_time

Source/ThirdParty/WebRTC/5414/Include/api/video/recordable_encoded_frame.h, строка 56 · prototype

```
Timestamp webrtc::RecordableEncodedFrame::render_time() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985292"></a>

## webrtc::RenderResolution::RenderResolution

Source/ThirdParty/WebRTC/5414/Include/api/video/render_resolution.h, строка 19 · prototype

```
webrtc::RenderResolution::RenderResolution()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985293"></a>

## webrtc::RenderResolution::RenderResolution

Source/ThirdParty/WebRTC/5414/Include/api/video/render_resolution.h, строка 20 · function

```
webrtc::RenderResolution::RenderResolution(int width,int height)
```

AST · строки 20–21

```
21 Инициализирует — : width_(width), height_(height)
21 Пустое тело функции.
```

<a id="sym-1985294"></a>

## webrtc::RenderResolution::RenderResolution

Source/ThirdParty/WebRTC/5414/Include/api/video/render_resolution.h, строка 22 · prototype

```
webrtc::RenderResolution::RenderResolution(const RenderResolution &)
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985295"></a>

## webrtc::RenderResolution::operator =

Source/ThirdParty/WebRTC/5414/Include/api/video/render_resolution.h, строка 23 · prototype

```
RenderResolution & webrtc::RenderResolution::operator =(const RenderResolution &)
```

Явное объявление · строки 23–23

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1985296"></a>

## webrtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/video/render_resolution.h, строка 25 · function

```
bool webrtc::operator ==(const RenderResolution & lhs,const RenderResolution & rhs)
```

AST · строки 25–28

```
27 Возвращает lhs.width_ == rhs.width_ && lhs.height_ == rhs.height_
```

<a id="sym-1985297"></a>

## webrtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/video/render_resolution.h, строка 29 · function

```
bool webrtc::operator !=(const RenderResolution & lhs,const RenderResolution & rhs)
```

AST · строки 29–32

```
31 Возвращает !(lhs == rhs)
```

<a id="sym-1985298"></a>

## webrtc::RenderResolution::Valid

Source/ThirdParty/WebRTC/5414/Include/api/video/render_resolution.h, строка 34 · function

```
bool webrtc::RenderResolution::Valid() const
```

AST · строки 34–34

```
34 Возвращает width_ > 0 && height_ > 0
```

<a id="sym-1985299"></a>

## webrtc::RenderResolution::Width

Source/ThirdParty/WebRTC/5414/Include/api/video/render_resolution.h, строка 36 · function

```
int webrtc::RenderResolution::Width() const
```

AST · строки 36–36

```
36 Возвращает width_
```

<a id="sym-1985300"></a>

## webrtc::RenderResolution::Height

Source/ThirdParty/WebRTC/5414/Include/api/video/render_resolution.h, строка 37 · function

```
int webrtc::RenderResolution::Height() const
```

AST · строки 37–37

```
37 Возвращает height_
```

<a id="sym-1985301"></a>

## webrtc::Resolution::PixelCount

Source/ThirdParty/WebRTC/5414/Include/api/video/resolution.h, строка 24 · function

```
int webrtc::Resolution::PixelCount() const
```

AST · строки 24–24

```
24 Возвращает width * height
```

<a id="sym-1985302"></a>

## webrtc::Resolution::ToPair

Source/ThirdParty/WebRTC/5414/Include/api/video/resolution.h, строка 25 · function

```
std::pair<int,int> webrtc::Resolution::ToPair() const
```

Возвращает результат std::make_pair с аргументами width, height. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает std::make_pair(width, height)
```

<a id="sym-1985303"></a>

## webrtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/video/resolution.h, строка 28 · function

```
bool webrtc::operator ==(const Resolution & lhs,const Resolution & rhs)
```

AST · строки 28–30

```
29 Возвращает lhs.width == rhs.width && lhs.height == rhs.height
```

<a id="sym-1985304"></a>

## webrtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/video/resolution.h, строка 32 · function

```
bool webrtc::operator !=(const Resolution & lhs,const Resolution & rhs)
```

AST · строки 32–34

```
33 Возвращает !(lhs == rhs)
```

<a id="sym-1985305"></a>

## webrtc::RtpVideoFrameAssembler::AssembledFrame::AssembledFrame

Source/ThirdParty/WebRTC/5414/Include/api/video/rtp_video_frame_assembler.h, строка 35 · function

```
webrtc::RtpVideoFrameAssembler::AssembledFrame::AssembledFrame(uint16_t rtp_seq_num_start,uint16_t rtp_seq_num_end,std::unique_ptr<EncodedFrame> frame)
```

AST · строки 35–40

```
38 Инициализирует — : rtp_seq_num_start_(rtp_seq_num_start), rtp_seq_num_end_(rtp_seq_num_end), frame_(std::move(frame))
40 Пустое тело функции.
```

<a id="sym-1985306"></a>

## webrtc::RtpVideoFrameAssembler::AssembledFrame::RtpSeqNumStart

Source/ThirdParty/WebRTC/5414/Include/api/video/rtp_video_frame_assembler.h, строка 42 · function

```
uint16_t webrtc::RtpVideoFrameAssembler::AssembledFrame::RtpSeqNumStart() const
```

AST · строки 42–42

```
42 Возвращает rtp_seq_num_start_
```

<a id="sym-1985307"></a>

## webrtc::RtpVideoFrameAssembler::AssembledFrame::RtpSeqNumEnd

Source/ThirdParty/WebRTC/5414/Include/api/video/rtp_video_frame_assembler.h, строка 43 · function

```
uint16_t webrtc::RtpVideoFrameAssembler::AssembledFrame::RtpSeqNumEnd() const
```

AST · строки 43–43

```
43 Возвращает rtp_seq_num_end_
```

<a id="sym-1985308"></a>

## webrtc::RtpVideoFrameAssembler::AssembledFrame::ExtractFrame

Source/ThirdParty/WebRTC/5414/Include/api/video/rtp_video_frame_assembler.h, строка 44 · function

```
std::unique_ptr<EncodedFrame> webrtc::RtpVideoFrameAssembler::AssembledFrame::ExtractFrame()
```

Возвращает результат std::move с аргументами frame_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает std::move(frame_)
```

<a id="sym-1985309"></a>

## webrtc::RtpVideoFrameAssembler::RtpVideoFrameAssembler

Source/ThirdParty/WebRTC/5414/Include/api/video/rtp_video_frame_assembler.h, строка 57 · prototype

```
webrtc::RtpVideoFrameAssembler::RtpVideoFrameAssembler(PayloadFormat payload_format)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985310"></a>

## webrtc::RtpVideoFrameAssembler::RtpVideoFrameAssembler

Source/ThirdParty/WebRTC/5414/Include/api/video/rtp_video_frame_assembler.h, строка 58 · prototype

```
webrtc::RtpVideoFrameAssembler::RtpVideoFrameAssembler(const RtpVideoFrameAssembler & other)
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1985311"></a>

## webrtc::RtpVideoFrameAssembler::operator =

Source/ThirdParty/WebRTC/5414/Include/api/video/rtp_video_frame_assembler.h, строка 59 · prototype

```
RtpVideoFrameAssembler & webrtc::RtpVideoFrameAssembler::operator =(const RtpVideoFrameAssembler & other)
```

Явное объявление · строки 59–59

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1985312"></a>

## webrtc::RtpVideoFrameAssembler::~RtpVideoFrameAssembler

Source/ThirdParty/WebRTC/5414/Include/api/video/rtp_video_frame_assembler.h, строка 61 · prototype

```
webrtc::RtpVideoFrameAssembler::~RtpVideoFrameAssembler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985313"></a>

## webrtc::RtpVideoFrameAssembler::InsertPacket

Source/ThirdParty/WebRTC/5414/Include/api/video/rtp_video_frame_assembler.h, строка 67 · prototype

```
FrameVector webrtc::RtpVideoFrameAssembler::InsertPacket(const RtpPacketReceived & packet)
```

Комментарий исходника

```
Typically when a packet is inserted zero or one frame is completed. In the
case of RTP packets being inserted out of order then sometime multiple
frames could be completed from a single packet, hence the 'FrameVector'
return type.
```

<a id="sym-1985314"></a>

## webrtc::VideoAdaptationCounters::VideoAdaptationCounters

Source/ThirdParty/WebRTC/5414/Include/api/video/video_adaptation_counters.h, строка 23 · function

```
webrtc::VideoAdaptationCounters::VideoAdaptationCounters()
```

AST · строки 23–23

```
23 Инициализирует — : resolution_adaptations(0), fps_adaptations(0)
23 Пустое тело функции.
```

<a id="sym-1985315"></a>

## webrtc::VideoAdaptationCounters::VideoAdaptationCounters

Source/ThirdParty/WebRTC/5414/Include/api/video/video_adaptation_counters.h, строка 24 · function

```
webrtc::VideoAdaptationCounters::VideoAdaptationCounters(int resolution_adaptations,int fps_adaptations)
```

AST · строки 24–29

```
25 Инициализирует — : resolution_adaptations(resolution_adaptations), fps_adaptations(fps_adaptations)
27 Вызывает RTC_DCHECK_GE(resolution_adaptations, 0)
28 Вызывает RTC_DCHECK_GE(fps_adaptations, 0)
```

<a id="sym-1985316"></a>

## webrtc::VideoAdaptationCounters::Total

Source/ThirdParty/WebRTC/5414/Include/api/video/video_adaptation_counters.h, строка 31 · function

```
int webrtc::VideoAdaptationCounters::Total() const
```

AST · строки 31–31

```
31 Возвращает fps_adaptations + resolution_adaptations
```

<a id="sym-1985317"></a>

## webrtc::VideoAdaptationCounters::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/video/video_adaptation_counters.h, строка 33 · prototype

```
bool webrtc::VideoAdaptationCounters::operator ==(const VideoAdaptationCounters & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985318"></a>

## webrtc::VideoAdaptationCounters::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/video/video_adaptation_counters.h, строка 34 · prototype

```
bool webrtc::VideoAdaptationCounters::operator !=(const VideoAdaptationCounters & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985319"></a>

## webrtc::VideoAdaptationCounters::operator +

Source/ThirdParty/WebRTC/5414/Include/api/video/video_adaptation_counters.h, строка 36 · prototype

```
VideoAdaptationCounters webrtc::VideoAdaptationCounters::operator +(const VideoAdaptationCounters & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985320"></a>

## webrtc::VideoAdaptationCounters::ToString

Source/ThirdParty/WebRTC/5414/Include/api/video/video_adaptation_counters.h, строка 38 · prototype

```
std::string webrtc::VideoAdaptationCounters::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985321"></a>

## webrtc::VideoBitrateAllocation::VideoBitrateAllocation

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocation.h, строка 36 · prototype

```
webrtc::VideoBitrateAllocation::VideoBitrateAllocation()
```

Вхождение вызова · строки 36–36

```
36 В теле другой функции вызывается VideoBitrateAllocation(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1985322"></a>

## webrtc::VideoBitrateAllocation::SetBitrate

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocation.h, строка 38 · prototype

```
bool webrtc::VideoBitrateAllocation::SetBitrate(size_t spatial_index,size_t temporal_index,uint32_t bitrate_bps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985323"></a>

## webrtc::VideoBitrateAllocation::HasBitrate

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocation.h, строка 42 · prototype

```
bool webrtc::VideoBitrateAllocation::HasBitrate(size_t spatial_index,size_t temporal_index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985324"></a>

## webrtc::VideoBitrateAllocation::GetBitrate

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocation.h, строка 44 · prototype

```
uint32_t webrtc::VideoBitrateAllocation::GetBitrate(size_t spatial_index,size_t temporal_index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985325"></a>

## webrtc::VideoBitrateAllocation::IsSpatialLayerUsed

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocation.h, строка 48 · prototype

```
bool webrtc::VideoBitrateAllocation::IsSpatialLayerUsed(size_t spatial_index) const
```

Комментарий исходника

```
Whether the specific spatial layers has the bitrate set in any of its
temporal layers.
```

<a id="sym-1985326"></a>

## webrtc::VideoBitrateAllocation::GetSpatialLayerSum

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocation.h, строка 51 · prototype

```
uint32_t webrtc::VideoBitrateAllocation::GetSpatialLayerSum(size_t spatial_index) const
```

Комментарий исходника

```
Get the sum of all the temporal layer for a specific spatial layer.
```

<a id="sym-1985327"></a>

## webrtc::VideoBitrateAllocation::GetTemporalLayerSum

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocation.h, строка 56 · prototype

```
uint32_t webrtc::VideoBitrateAllocation::GetTemporalLayerSum(size_t spatial_index,size_t temporal_index) const
```

Комментарий исходника

```
Sum of bitrates of temporal layers, from layer 0 to `temporal_index`
inclusive, of specified spatial layer `spatial_index`. Bitrates of lower
spatial layers are not included.
```

<a id="sym-1985328"></a>

## webrtc::VideoBitrateAllocation::GetTemporalLayerAllocation

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocation.h, строка 62 · prototype

```
std::vector<uint32_t> webrtc::VideoBitrateAllocation::GetTemporalLayerAllocation(size_t spatial_index) const
```

Комментарий исходника

```
Returns a vector of the temporal layer bitrates for the specific spatial
layer. Length of the returned vector is cropped to the highest temporal
layer with a defined bitrate.
```

<a id="sym-1985329"></a>

## webrtc::VideoBitrateAllocation::GetSimulcastAllocations

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocation.h, строка 67 · prototype

```
std::vector<absl::optional<VideoBitrateAllocation>> webrtc::VideoBitrateAllocation::GetSimulcastAllocations() const
```

Комментарий исходника

```
Returns one VideoBitrateAllocation for each spatial layer. This is used to
configure simulcast streams. Note that the length of the returned vector is
always kMaxSpatialLayers, the optional is unset for unused layers.
```

<a id="sym-1985330"></a>

## webrtc::VideoBitrateAllocation::get_sum_bps

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocation.h, строка 70 · function

```
uint32_t webrtc::VideoBitrateAllocation::get_sum_bps() const
```

AST · строки 70–70

```
70 Возвращает sum_
```

<a id="sym-1985331"></a>

## webrtc::VideoBitrateAllocation::get_sum_kbps

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocation.h, строка 71 · function

```
uint32_t webrtc::VideoBitrateAllocation::get_sum_kbps() const
```

AST · строки 71–74

```
73 Возвращает sum_ / 1000
```

<a id="sym-1985332"></a>

## webrtc::VideoBitrateAllocation::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocation.h, строка 76 · prototype

```
bool webrtc::VideoBitrateAllocation::operator ==(const VideoBitrateAllocation & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985333"></a>

## webrtc::VideoBitrateAllocation::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocation.h, строка 77 · function

```
bool webrtc::VideoBitrateAllocation::operator !=(const VideoBitrateAllocation & other) const
```

AST · строки 77–79

```
78 Возвращает !(*this == other)
```

<a id="sym-1985334"></a>

## webrtc::VideoBitrateAllocation::ToString

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocation.h, строка 81 · prototype

```
std::string webrtc::VideoBitrateAllocation::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985335"></a>

## webrtc::VideoBitrateAllocation::set_bw_limited

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocation.h, строка 85 · function

```
void webrtc::VideoBitrateAllocation::set_bw_limited(bool limited)
```

Выполняет присваивание is_bw_limited_ из limited. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–85

```
85 Записывает в is_bw_limited_ значение limited
```

<a id="sym-1985336"></a>

## webrtc::VideoBitrateAllocation::is_bw_limited

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocation.h, строка 86 · function

```
bool webrtc::VideoBitrateAllocation::is_bw_limited() const
```

AST · строки 86–86

```
86 Возвращает is_bw_limited_
```

<a id="sym-1985337"></a>

## webrtc::VideoBitrateAllocationParameters::VideoBitrateAllocationParameters

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocator.h, строка 20 · prototype

```
webrtc::VideoBitrateAllocationParameters::VideoBitrateAllocationParameters(uint32_t total_bitrate_bps,uint32_t framerate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985338"></a>

## webrtc::VideoBitrateAllocationParameters::VideoBitrateAllocationParameters

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocator.h, строка 22 · prototype

```
webrtc::VideoBitrateAllocationParameters::VideoBitrateAllocationParameters(DataRate total_bitrate,double framerate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985339"></a>

## webrtc::VideoBitrateAllocationParameters::VideoBitrateAllocationParameters

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocator.h, строка 23 · prototype

```
webrtc::VideoBitrateAllocationParameters::VideoBitrateAllocationParameters(DataRate total_bitrate,DataRate stable_bitrate,double framerate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985340"></a>

## webrtc::VideoBitrateAllocationParameters::~VideoBitrateAllocationParameters

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocator.h, строка 26 · prototype

```
webrtc::VideoBitrateAllocationParameters::~VideoBitrateAllocationParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985341"></a>

## webrtc::VideoBitrateAllocator::VideoBitrateAllocator

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocator.h, строка 35 · function

```
webrtc::VideoBitrateAllocator::VideoBitrateAllocator()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1985342"></a>

## webrtc::VideoBitrateAllocator::~VideoBitrateAllocator

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocator.h, строка 36 · function

```
webrtc::VideoBitrateAllocator::~VideoBitrateAllocator()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1985343"></a>

## webrtc::VideoBitrateAllocator::GetAllocation

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocator.h, строка 38 · prototype

```
VideoBitrateAllocation webrtc::VideoBitrateAllocator::GetAllocation(uint32_t total_bitrate_bps,uint32_t framerate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985344"></a>

## webrtc::VideoBitrateAllocator::Allocate

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocator.h, строка 41 · prototype

```
VideoBitrateAllocation webrtc::VideoBitrateAllocator::Allocate(VideoBitrateAllocationParameters parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985345"></a>

## webrtc::VideoBitrateAllocator::SetLegacyConferenceMode

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocator.h, строка 46 · prototype

```
void webrtc::VideoBitrateAllocator::SetLegacyConferenceMode(bool enabled)
```

Комментарий исходника

```
Deprecated: Only used to work around issues with the legacy conference
screenshare mode and shouldn't be needed by any subclasses.
```

<a id="sym-1985346"></a>

## webrtc::VideoBitrateAllocationObserver::VideoBitrateAllocationObserver

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocator.h, строка 51 · function

```
webrtc::VideoBitrateAllocationObserver::VideoBitrateAllocationObserver()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1985347"></a>

## webrtc::VideoBitrateAllocationObserver::~VideoBitrateAllocationObserver

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocator.h, строка 52 · function

```
webrtc::VideoBitrateAllocationObserver::~VideoBitrateAllocationObserver()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1985348"></a>

## webrtc::VideoBitrateAllocationObserver::OnBitrateAllocationUpdated

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocator.h, строка 54 · prototype

```
void webrtc::VideoBitrateAllocationObserver::OnBitrateAllocationUpdated(const VideoBitrateAllocation & allocation)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985349"></a>

## webrtc::VideoBitrateAllocatorFactory::~VideoBitrateAllocatorFactory

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocator_factory.h, строка 25 · prototype

```
webrtc::VideoBitrateAllocatorFactory::~VideoBitrateAllocatorFactory()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985350"></a>

## webrtc::VideoBitrateAllocatorFactory::CreateVideoBitrateAllocator

Source/ThirdParty/WebRTC/5414/Include/api/video/video_bitrate_allocator_factory.h, строка 27 · prototype

```
std::unique_ptr<VideoBitrateAllocator> webrtc::VideoBitrateAllocatorFactory::CreateVideoBitrateAllocator(const VideoCodec & codec)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985351"></a>

## webrtc::videocontenttypehelpers::SetExperimentId

Source/ThirdParty/WebRTC/5414/Include/api/video/video_content_type.h, строка 24 · prototype

```
bool webrtc::videocontenttypehelpers::SetExperimentId(VideoContentType * content_type,uint8_t experiment_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985352"></a>

## webrtc::videocontenttypehelpers::SetSimulcastId

Source/ThirdParty/WebRTC/5414/Include/api/video/video_content_type.h, строка 25 · prototype

```
bool webrtc::videocontenttypehelpers::SetSimulcastId(VideoContentType * content_type,uint8_t simulcast_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985353"></a>

## webrtc::videocontenttypehelpers::GetExperimentId

Source/ThirdParty/WebRTC/5414/Include/api/video/video_content_type.h, строка 27 · prototype

```
uint8_t webrtc::videocontenttypehelpers::GetExperimentId(const VideoContentType & content_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985354"></a>

## webrtc::videocontenttypehelpers::GetSimulcastId

Source/ThirdParty/WebRTC/5414/Include/api/video/video_content_type.h, строка 28 · prototype

```
uint8_t webrtc::videocontenttypehelpers::GetSimulcastId(const VideoContentType & content_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985355"></a>

## webrtc::videocontenttypehelpers::IsScreenshare

Source/ThirdParty/WebRTC/5414/Include/api/video/video_content_type.h, строка 30 · prototype

```
bool webrtc::videocontenttypehelpers::IsScreenshare(const VideoContentType & content_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985356"></a>

## webrtc::videocontenttypehelpers::IsValidContentType

Source/ThirdParty/WebRTC/5414/Include/api/video/video_content_type.h, строка 32 · prototype

```
bool webrtc::videocontenttypehelpers::IsValidContentType(uint8_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985357"></a>

## webrtc::videocontenttypehelpers::ToString

Source/ThirdParty/WebRTC/5414/Include/api/video/video_content_type.h, строка 34 · prototype

```
const char * webrtc::videocontenttypehelpers::ToString(const VideoContentType & content_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985358"></a>

## webrtc::VideoFrame::UpdateRect::Union

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 42 · prototype

```
void webrtc::VideoFrame::UpdateRect::Union(const UpdateRect & other)
```

Комментарий исходника

```
Makes this UpdateRect a bounding box of this and other rect.
```

<a id="sym-1985359"></a>

## webrtc::VideoFrame::UpdateRect::Intersect

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 45 · prototype

```
void webrtc::VideoFrame::UpdateRect::Intersect(const UpdateRect & other)
```

Комментарий исходника

```
Makes this UpdateRect an intersection of this and other rect.
```

<a id="sym-1985360"></a>

## webrtc::VideoFrame::UpdateRect::MakeEmptyUpdate

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 48 · prototype

```
void webrtc::VideoFrame::UpdateRect::MakeEmptyUpdate()
```

Комментарий исходника

```
Sets everything to 0, making this UpdateRect a zero-size (empty) update.
```

<a id="sym-1985361"></a>

## webrtc::VideoFrame::UpdateRect::IsEmpty

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 50 · prototype

```
bool webrtc::VideoFrame::UpdateRect::IsEmpty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985362"></a>

## webrtc::VideoFrame::UpdateRect::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 54 · function

```
bool webrtc::VideoFrame::UpdateRect::operator ==(const UpdateRect & other) const
```

AST · строки 54–57

```
55 Возвращает other.offset_x == offset_x && other.offset_y == offset_y && other.width == width && other.height == height
```

<a id="sym-1985363"></a>

## webrtc::VideoFrame::UpdateRect::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 59 · function

```
bool webrtc::VideoFrame::UpdateRect::operator !=(const UpdateRect & other) const
```

AST · строки 59–59

```
59 Возвращает !(*this == other)
```

<a id="sym-1985364"></a>

## webrtc::VideoFrame::UpdateRect::ScaleWithFrame

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 68 · prototype

```
UpdateRect webrtc::VideoFrame::UpdateRect::ScaleWithFrame(int frame_width,int frame_height,int crop_x,int crop_y,int crop_width,int crop_height,int scaled_width,int scaled_height) const
```

Комментарий исходника

```
Scales update_rect given original frame dimensions.
Cropping is applied first, then rect is scaled down.
Update rect is snapped to 2x2 grid due to possible UV subsampling and
then expanded by additional 2 pixels in each direction to accommodate any
possible scaling artifacts.
Note, close but not equal update_rects on original frame may result in
the same scaled update rects.
```

<a id="sym-1985365"></a>

## webrtc::VideoFrame::ProcessingTime::Elapsed

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 79 · function

```
TimeDelta webrtc::VideoFrame::ProcessingTime::Elapsed() const
```

AST · строки 79–79

```
79 Возвращает finish - start
```

<a id="sym-1985366"></a>

## webrtc::VideoFrame::RenderParameters::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 88 · function

```
bool webrtc::VideoFrame::RenderParameters::operator ==(const RenderParameters & other) const
```

AST · строки 88–92

```
89 Возвращает other.use_low_latency_rendering == use_low_latency_rendering && other.max_composition_delay_in_frames == max_composition_delay_in_frames
```

<a id="sym-1985367"></a>

## webrtc::VideoFrame::RenderParameters::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 94 · function

```
bool webrtc::VideoFrame::RenderParameters::operator !=(const RenderParameters & other) const
```

AST · строки 94–96

```
95 Возвращает !(*this == other)
```

<a id="sym-1985368"></a>

## webrtc::VideoFrame::Builder::Builder

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 102 · prototype

```
webrtc::VideoFrame::Builder::Builder()
```

Вхождение вызова · строки 102–102

```
102 В теле другой функции вызывается Builder(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1985369"></a>

## webrtc::VideoFrame::Builder::~Builder

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 103 · prototype

```
webrtc::VideoFrame::Builder::~Builder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985370"></a>

## webrtc::VideoFrame::Builder::build

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 105 · prototype

```
VideoFrame webrtc::VideoFrame::Builder::build()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985371"></a>

## webrtc::VideoFrame::Builder::set_video_frame_buffer

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 106 · prototype

```
Builder & webrtc::VideoFrame::Builder::set_video_frame_buffer(const rtc::scoped_refptr<VideoFrameBuffer> & buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985372"></a>

## webrtc::VideoFrame::Builder::set_timestamp_ms

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 108 · prototype

```
Builder & webrtc::VideoFrame::Builder::set_timestamp_ms(int64_t timestamp_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985373"></a>

## webrtc::VideoFrame::Builder::set_timestamp_us

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 109 · prototype

```
Builder & webrtc::VideoFrame::Builder::set_timestamp_us(int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985374"></a>

## webrtc::VideoFrame::Builder::set_timestamp_rtp

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 110 · prototype

```
Builder & webrtc::VideoFrame::Builder::set_timestamp_rtp(uint32_t timestamp_rtp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985375"></a>

## webrtc::VideoFrame::Builder::set_ntp_time_ms

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 111 · prototype

```
Builder & webrtc::VideoFrame::Builder::set_ntp_time_ms(int64_t ntp_time_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985376"></a>

## webrtc::VideoFrame::Builder::set_rotation

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 112 · prototype

```
Builder & webrtc::VideoFrame::Builder::set_rotation(VideoRotation rotation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985377"></a>

## webrtc::VideoFrame::Builder::set_color_space

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 113 · prototype

```
Builder & webrtc::VideoFrame::Builder::set_color_space(const absl::optional<ColorSpace> & color_space)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985378"></a>

## webrtc::VideoFrame::Builder::set_color_space

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 114 · prototype

```
Builder & webrtc::VideoFrame::Builder::set_color_space(const ColorSpace * color_space)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985379"></a>

## webrtc::VideoFrame::Builder::set_id

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 115 · prototype

```
Builder & webrtc::VideoFrame::Builder::set_id(uint16_t id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985380"></a>

## webrtc::VideoFrame::Builder::set_update_rect

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 116 · prototype

```
Builder & webrtc::VideoFrame::Builder::set_update_rect(const absl::optional<UpdateRect> & update_rect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985381"></a>

## webrtc::VideoFrame::Builder::set_packet_infos

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 117 · prototype

```
Builder & webrtc::VideoFrame::Builder::set_packet_infos(RtpPacketInfos packet_infos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985382"></a>

## webrtc::VideoFrame::VideoFrame

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 133 · prototype

```
webrtc::VideoFrame::VideoFrame(const rtc::scoped_refptr<VideoFrameBuffer> & buffer,webrtc::VideoRotation rotation,int64_t timestamp_us)
```

Комментарий исходника

```
To be deprecated. Migrate all use to Builder.
```

<a id="sym-1985383"></a>

## webrtc::VideoFrame::VideoFrame

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 136 · prototype

```
webrtc::VideoFrame::VideoFrame(const rtc::scoped_refptr<VideoFrameBuffer> & buffer,uint32_t timestamp_rtp,int64_t render_time_ms,VideoRotation rotation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985384"></a>

## webrtc::VideoFrame::~VideoFrame

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 141 · prototype

```
webrtc::VideoFrame::~VideoFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985385"></a>

## webrtc::VideoFrame::VideoFrame

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 144 · prototype

```
webrtc::VideoFrame::VideoFrame(const VideoFrame &)
```

Комментарий исходника

```
Support move and copy.
```

<a id="sym-1985386"></a>

## webrtc::VideoFrame::VideoFrame

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 145 · prototype

```
webrtc::VideoFrame::VideoFrame(VideoFrame &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985387"></a>

## webrtc::VideoFrame::operator =

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 146 · prototype

```
VideoFrame & webrtc::VideoFrame::operator =(const VideoFrame &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985388"></a>

## webrtc::VideoFrame::operator =

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 147 · prototype

```
VideoFrame & webrtc::VideoFrame::operator =(VideoFrame &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985389"></a>

## webrtc::VideoFrame::width

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 150 · prototype

```
int webrtc::VideoFrame::width() const
```

Комментарий исходника

```
Get frame width.
```

<a id="sym-1985390"></a>

## webrtc::VideoFrame::height

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 152 · prototype

```
int webrtc::VideoFrame::height() const
```

Комментарий исходника

```
Get frame height.
```

<a id="sym-1985391"></a>

## webrtc::VideoFrame::size

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 154 · prototype

```
uint32_t webrtc::VideoFrame::size() const
```

Комментарий исходника

```
Get frame size in pixels.
```

<a id="sym-1985392"></a>

## webrtc::VideoFrame::id

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 162 · function

```
uint16_t webrtc::VideoFrame::id() const
```

AST · строки 162–162

```
162 Возвращает id_
```

<a id="sym-1985393"></a>

## webrtc::VideoFrame::set_id

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 163 · function

```
void webrtc::VideoFrame::set_id(uint16_t id)
```

Выполняет присваивание id_ из id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–163

```
163 Записывает в id_ значение id
```

<a id="sym-1985394"></a>

## webrtc::VideoFrame::timestamp_us

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 166 · function

```
int64_t webrtc::VideoFrame::timestamp_us() const
```

AST · строки 166–166

```
166 Возвращает timestamp_us_
```

<a id="sym-1985395"></a>

## webrtc::VideoFrame::set_timestamp_us

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 167 · function

```
void webrtc::VideoFrame::set_timestamp_us(int64_t timestamp_us)
```

Выполняет присваивание timestamp_us_ из timestamp_us. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–167

```
167 Записывает в timestamp_us_ значение timestamp_us
```

<a id="sym-1985396"></a>

## webrtc::VideoFrame::set_timestamp

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 170 · function

```
void webrtc::VideoFrame::set_timestamp(uint32_t timestamp)
```

Выполняет присваивание timestamp_rtp_ из timestamp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 170–170

```
170 Записывает в timestamp_rtp_ значение timestamp
```

<a id="sym-1985397"></a>

## webrtc::VideoFrame::timestamp

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 173 · function

```
uint32_t webrtc::VideoFrame::timestamp() const
```

AST · строки 173–173

```
173 Возвращает timestamp_rtp_
```

<a id="sym-1985398"></a>

## webrtc::VideoFrame::set_ntp_time_ms

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 176 · function

```
void webrtc::VideoFrame::set_ntp_time_ms(int64_t ntp_time_ms)
```

Выполняет присваивание ntp_time_ms_ из ntp_time_ms. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 176–176

```
176 Записывает в ntp_time_ms_ значение ntp_time_ms
```

<a id="sym-1985399"></a>

## webrtc::VideoFrame::ntp_time_ms

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 179 · function

```
int64_t webrtc::VideoFrame::ntp_time_ms() const
```

AST · строки 179–179

```
179 Возвращает ntp_time_ms_
```

<a id="sym-1985400"></a>

## webrtc::VideoFrame::rotation

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 191 · function

```
VideoRotation webrtc::VideoFrame::rotation() const
```

AST · строки 191–191

```
191 Возвращает rotation_
```

<a id="sym-1985401"></a>

## webrtc::VideoFrame::set_rotation

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 192 · function

```
void webrtc::VideoFrame::set_rotation(VideoRotation rotation)
```

Выполняет присваивание rotation_ из rotation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 192–192

```
192 Записывает в rotation_ значение rotation
```

<a id="sym-1985402"></a>

## webrtc::VideoFrame::color_space

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 195 · function

```
const absl::optional<ColorSpace> & webrtc::VideoFrame::color_space() const
```

Границы Ctags · строки 195–195

```
195 Возвращает color_space_
```

<a id="sym-1985403"></a>

## webrtc::VideoFrame::set_color_space

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 196 · function

```
void webrtc::VideoFrame::set_color_space(const absl::optional<ColorSpace> & color_space)
```

Выполняет присваивание color_space_ из color_space. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 196–198

```
197 Записывает в color_space_ значение color_space
```

<a id="sym-1985404"></a>

## webrtc::VideoFrame::render_parameters

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 200 · function

```
RenderParameters webrtc::VideoFrame::render_parameters() const
```

AST · строки 200–200

```
200 Возвращает render_parameters_
```

<a id="sym-1985405"></a>

## webrtc::VideoFrame::set_render_parameters

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 201 · function

```
void webrtc::VideoFrame::set_render_parameters(const RenderParameters & render_parameters)
```

Выполняет присваивание render_parameters_ из render_parameters. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 201–203

```
202 Записывает в render_parameters_ значение render_parameters
```

<a id="sym-1985406"></a>

## webrtc::VideoFrame::max_composition_delay_in_frames

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 209 · function

```
absl::optional<int32_t> webrtc::VideoFrame::max_composition_delay_in_frames() const
```

AST · строки 209–211

```
210 Возвращает render_parameters_.max_composition_delay_in_frames
```

<a id="sym-1985407"></a>

## webrtc::VideoFrame::render_time_ms

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 214 · prototype

```
int64_t webrtc::VideoFrame::render_time_ms() const
```

Комментарий исходника

```
Get render time in milliseconds.
```

<a id="sym-1985408"></a>

## webrtc::VideoFrame::video_frame_buffer

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 218 · prototype

```
rtc::scoped_refptr<webrtc::VideoFrameBuffer> webrtc::VideoFrame::video_frame_buffer() const
```

Комментарий исходника

```
Return the underlying buffer. Never nullptr for a properly
initialized VideoFrame.
```

<a id="sym-1985409"></a>

## webrtc::VideoFrame::set_video_frame_buffer

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 220 · prototype

```
void webrtc::VideoFrame::set_video_frame_buffer(const rtc::scoped_refptr<VideoFrameBuffer> & buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985410"></a>

## webrtc::VideoFrame::is_texture

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 224 · function

```
bool webrtc::VideoFrame::is_texture() const
```

AST · строки 224–226

```
225 Возвращает video_frame_buffer()->type() == VideoFrameBuffer::Type::kNative
```

<a id="sym-1985411"></a>

## webrtc::VideoFrame::has_update_rect

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 228 · function

```
bool webrtc::VideoFrame::has_update_rect() const
```

Возвращает результат update_rect_.has_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает update_rect_.has_value()
```

<a id="sym-1985412"></a>

## webrtc::VideoFrame::update_rect

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 232 · function

```
UpdateRect webrtc::VideoFrame::update_rect() const
```

AST · строки 232–234

```
233 Возвращает update_rect_.value_or(UpdateRect{0, 0, width(), height()})
```

<a id="sym-1985413"></a>

## webrtc::VideoFrame::set_update_rect

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 237 · function

```
void webrtc::VideoFrame::set_update_rect(const VideoFrame::UpdateRect & update_rect)
```

AST · строки 237–243

```
238 Вызывает RTC_DCHECK_GE(update_rect.offset_x, 0)
239 Вызывает RTC_DCHECK_GE(update_rect.offset_y, 0)
240 Вызывает RTC_DCHECK_LE(update_rect.offset_x + update_rect.width, width())
241 Вызывает RTC_DCHECK_LE(update_rect.offset_y + update_rect.height, height())
242 Записывает в update_rect_ значение update_rect
```

<a id="sym-1985414"></a>

## webrtc::VideoFrame::clear_update_rect

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 245 · function

```
void webrtc::VideoFrame::clear_update_rect()
```

Выполняет присваивание update_rect_ из absl::nullopt. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 245–245

```
245 Записывает в update_rect_ значение absl::nullopt
```

<a id="sym-1985415"></a>

## webrtc::VideoFrame::packet_infos

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 249 · function

```
const RtpPacketInfos & webrtc::VideoFrame::packet_infos() const
```

Границы Ctags · строки 249–249

```
249 Возвращает packet_infos_
```

<a id="sym-1985416"></a>

## webrtc::VideoFrame::set_packet_infos

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 250 · function

```
void webrtc::VideoFrame::set_packet_infos(RtpPacketInfos value)
```

AST · строки 250–252

```
251 Записывает в packet_infos_ значение std::move(value)
```

<a id="sym-1985417"></a>

## webrtc::VideoFrame::processing_time

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 254 · function

```
const absl::optional<ProcessingTime> webrtc::VideoFrame::processing_time() const
```

AST · строки 254–256

```
255 Возвращает processing_time_
```

<a id="sym-1985418"></a>

## webrtc::VideoFrame::set_processing_time

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 257 · function

```
void webrtc::VideoFrame::set_processing_time(const ProcessingTime & processing_time)
```

Выполняет присваивание processing_time_ из processing_time. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 257–259

```
258 Записывает в processing_time_ значение processing_time
```

<a id="sym-1985419"></a>

## webrtc::VideoFrame::VideoFrame

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame.h, строка 262 · prototype

```
webrtc::VideoFrame::VideoFrame(uint16_t id,const rtc::scoped_refptr<VideoFrameBuffer> & buffer,int64_t timestamp_us,uint32_t timestamp_rtp,int64_t ntp_time_ms,VideoRotation rotation,const absl::optional<ColorSpace> & color_space,const RenderParameters & render_parameters,const absl::optional<UpdateRect> & update_rect,RtpPacketInfos packet_infos)
```

Вхождение вызова · строки 262–271

```
262 В теле другой функции вызывается VideoFrame(uint16_t id, const rtc::scoped_refptr<VideoFrameBuffer>& buffer, int64_t timestamp_us, uint32_t timestamp_rtp, int64_t ntp_time_ms, VideoRotation rotation, const absl::optional<ColorSpace>& color_space, const RenderParameters& render_parameters, const absl::optional<UpdateRect>& update_rect, RtpPacketInfos packet_infos). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1985420"></a>

## webrtc::VideoFrameBuffer::type

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 65 · prototype

```
Type webrtc::VideoFrameBuffer::type() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985421"></a>

## webrtc::VideoFrameBuffer::width

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 69 · prototype

```
int webrtc::VideoFrameBuffer::width() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985422"></a>

## webrtc::VideoFrameBuffer::height

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 70 · prototype

```
int webrtc::VideoFrameBuffer::height() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985423"></a>

## webrtc::VideoFrameBuffer::ToI420

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 78 · prototype

```
rtc::scoped_refptr<I420BufferInterface> webrtc::VideoFrameBuffer::ToI420()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985424"></a>

## webrtc::VideoFrameBuffer::GetI420

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 88 · prototype

```
const I420BufferInterface * webrtc::VideoFrameBuffer::GetI420() const
```

Комментарий исходника

```
GetI420() methods should return I420 buffer if conversion is trivial, i.e
no change for binary data is needed. Otherwise these methods should return
nullptr. One example of buffer with that property is
WebrtcVideoFrameAdapter in Chrome - it's I420 buffer backed by a shared
memory buffer. Therefore it must have type kNative. Yet, ToI420()
doesn't affect binary data at all. Another example is any I420A buffer.
TODO(https://crbug.com/webrtc/12021): Make this method non-virtual and
behave as the other GetXXX methods below.
```

<a id="sym-1985425"></a>

## webrtc::VideoFrameBuffer::CropAndScale

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 95 · prototype

```
rtc::scoped_refptr<VideoFrameBuffer> webrtc::VideoFrameBuffer::CropAndScale(int offset_x,int offset_y,int crop_width,int crop_height,int scaled_width,int scaled_height)
```

Комментарий исходника

```
A format specific scale function. Default implementation works by
converting to I420. But more efficient implementations may override it,
especially for kNative.
First, the image is cropped to `crop_width` and `crop_height` and then
scaled to `scaled_width` and `scaled_height`.
```

<a id="sym-1985426"></a>

## webrtc::VideoFrameBuffer::Scale

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 103 · function

```
rtc::scoped_refptr<VideoFrameBuffer> webrtc::VideoFrameBuffer::Scale(int scaled_width,int scaled_height)
```

AST · строки 103–106

```
105 Возвращает CropAndScale(0, 0, width(), height(), scaled_width, scaled_height)
```

<a id="sym-1985427"></a>

## webrtc::VideoFrameBuffer::GetI420A

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 110 · prototype

```
const I420ABufferInterface * webrtc::VideoFrameBuffer::GetI420A() const
```

Комментарий исходника

```
These functions should only be called if type() is of the correct type.
Calling with a different type will result in a crash.
```

<a id="sym-1985428"></a>

## webrtc::VideoFrameBuffer::GetI422

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 111 · prototype

```
const I422BufferInterface * webrtc::VideoFrameBuffer::GetI422() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985429"></a>

## webrtc::VideoFrameBuffer::GetI444

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 112 · prototype

```
const I444BufferInterface * webrtc::VideoFrameBuffer::GetI444() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985430"></a>

## webrtc::VideoFrameBuffer::GetI010

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 113 · prototype

```
const I010BufferInterface * webrtc::VideoFrameBuffer::GetI010() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985431"></a>

## webrtc::VideoFrameBuffer::GetI210

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 114 · prototype

```
const I210BufferInterface * webrtc::VideoFrameBuffer::GetI210() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985432"></a>

## webrtc::VideoFrameBuffer::GetNV12

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 115 · prototype

```
const NV12BufferInterface * webrtc::VideoFrameBuffer::GetNV12() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985433"></a>

## webrtc::VideoFrameBuffer::GetMappedFrameBuffer

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 122 · prototype

```
rtc::scoped_refptr<VideoFrameBuffer> webrtc::VideoFrameBuffer::GetMappedFrameBuffer(rtc::ArrayView<Type> types)
```

Комментарий исходника

```
From a kNative frame, returns a VideoFrameBuffer with a pixel format in
the list of types that is in the main memory with a pixel perfect
conversion for encoding with a software encoder. Returns nullptr if the
frame type is not supported, mapping is not possible, or if the kNative
frame has not implemented this method. Only callable if type() is kNative.
```

<a id="sym-1985434"></a>

## webrtc::VideoFrameBuffer::~VideoFrameBuffer

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 126 · function

```
webrtc::VideoFrameBuffer::~VideoFrameBuffer()
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-1985435"></a>

## webrtc::VideoFrameBufferTypeToString

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 130 · prototype

```
const char * webrtc::VideoFrameBufferTypeToString(VideoFrameBuffer::Type type)
```

Комментарий исходника

```
Update when VideoFrameBuffer::Type is updated.
```

<a id="sym-1985436"></a>

## webrtc::PlanarYuvBuffer::ChromaWidth

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 135 · prototype

```
int webrtc::PlanarYuvBuffer::ChromaWidth() const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985437"></a>

## webrtc::PlanarYuvBuffer::ChromaHeight

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 136 · prototype

```
int webrtc::PlanarYuvBuffer::ChromaHeight() const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985438"></a>

## webrtc::PlanarYuvBuffer::StrideY

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 140 · prototype

```
int webrtc::PlanarYuvBuffer::StrideY() const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985439"></a>

## webrtc::PlanarYuvBuffer::StrideU

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 141 · prototype

```
int webrtc::PlanarYuvBuffer::StrideU() const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985440"></a>

## webrtc::PlanarYuvBuffer::StrideV

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 142 · prototype

```
int webrtc::PlanarYuvBuffer::StrideV() const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985441"></a>

## webrtc::PlanarYuvBuffer::~PlanarYuvBuffer

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 145 · function

```
webrtc::PlanarYuvBuffer::~PlanarYuvBuffer()
```

AST · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-1985442"></a>

## webrtc::PlanarYuv8Buffer::DataY

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 154 · prototype

```
const uint8_t * webrtc::PlanarYuv8Buffer::DataY() const
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985443"></a>

## webrtc::PlanarYuv8Buffer::DataU

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 155 · prototype

```
const uint8_t * webrtc::PlanarYuv8Buffer::DataU() const
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985444"></a>

## webrtc::PlanarYuv8Buffer::DataV

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 156 · prototype

```
const uint8_t * webrtc::PlanarYuv8Buffer::DataV() const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985445"></a>

## webrtc::PlanarYuv8Buffer::~PlanarYuv8Buffer

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 159 · function

```
webrtc::PlanarYuv8Buffer::~PlanarYuv8Buffer()
```

AST · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-1985446"></a>

## webrtc::I420BufferInterface::type

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 164 · prototype

```
Type webrtc::I420BufferInterface::type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985447"></a>

## webrtc::I420BufferInterface::ChromaWidth

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 166 · prototype

```
int webrtc::I420BufferInterface::ChromaWidth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985448"></a>

## webrtc::I420BufferInterface::ChromaHeight

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 167 · prototype

```
int webrtc::I420BufferInterface::ChromaHeight() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985449"></a>

## webrtc::I420BufferInterface::ToI420

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 169 · prototype

```
rtc::scoped_refptr<I420BufferInterface> webrtc::I420BufferInterface::ToI420()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985450"></a>

## webrtc::I420BufferInterface::GetI420

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 170 · prototype

```
const I420BufferInterface * webrtc::I420BufferInterface::GetI420() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985451"></a>

## webrtc::I420BufferInterface::~I420BufferInterface

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 173 · function

```
webrtc::I420BufferInterface::~I420BufferInterface()
```

AST · строки 173–173

```
173 Пустое тело функции.
```

<a id="sym-1985452"></a>

## webrtc::I420ABufferInterface::type

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 178 · prototype

```
Type webrtc::I420ABufferInterface::type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985453"></a>

## webrtc::I420ABufferInterface::DataA

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 179 · prototype

```
const uint8_t * webrtc::I420ABufferInterface::DataA() const
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985454"></a>

## webrtc::I420ABufferInterface::StrideA

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 180 · prototype

```
int webrtc::I420ABufferInterface::StrideA() const
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985455"></a>

## webrtc::I420ABufferInterface::~I420ABufferInterface

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 183 · function

```
webrtc::I420ABufferInterface::~I420ABufferInterface()
```

AST · строки 183–183

```
183 Пустое тело функции.
```

<a id="sym-1985456"></a>

## webrtc::I422BufferInterface::type

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 189 · prototype

```
Type webrtc::I422BufferInterface::type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985457"></a>

## webrtc::I422BufferInterface::ChromaWidth

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 191 · prototype

```
int webrtc::I422BufferInterface::ChromaWidth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985458"></a>

## webrtc::I422BufferInterface::ChromaHeight

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 192 · prototype

```
int webrtc::I422BufferInterface::ChromaHeight() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985459"></a>

## webrtc::I422BufferInterface::CropAndScale

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 194 · prototype

```
rtc::scoped_refptr<VideoFrameBuffer> webrtc::I422BufferInterface::CropAndScale(int offset_x,int offset_y,int crop_width,int crop_height,int scaled_width,int scaled_height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985460"></a>

## webrtc::I422BufferInterface::~I422BufferInterface

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 202 · function

```
webrtc::I422BufferInterface::~I422BufferInterface()
```

AST · строки 202–202

```
202 Пустое тело функции.
```

<a id="sym-1985461"></a>

## webrtc::I444BufferInterface::type

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 208 · prototype

```
Type webrtc::I444BufferInterface::type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985462"></a>

## webrtc::I444BufferInterface::ChromaWidth

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 210 · prototype

```
int webrtc::I444BufferInterface::ChromaWidth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985463"></a>

## webrtc::I444BufferInterface::ChromaHeight

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 211 · prototype

```
int webrtc::I444BufferInterface::ChromaHeight() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985464"></a>

## webrtc::I444BufferInterface::CropAndScale

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 213 · prototype

```
rtc::scoped_refptr<VideoFrameBuffer> webrtc::I444BufferInterface::CropAndScale(int offset_x,int offset_y,int crop_width,int crop_height,int scaled_width,int scaled_height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985465"></a>

## webrtc::I444BufferInterface::~I444BufferInterface

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 221 · function

```
webrtc::I444BufferInterface::~I444BufferInterface()
```

AST · строки 221–221

```
221 Пустое тело функции.
```

<a id="sym-1985466"></a>

## webrtc::PlanarYuv16BBuffer::DataY

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 230 · prototype

```
const uint16_t * webrtc::PlanarYuv16BBuffer::DataY() const
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985467"></a>

## webrtc::PlanarYuv16BBuffer::DataU

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 231 · prototype

```
const uint16_t * webrtc::PlanarYuv16BBuffer::DataU() const
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985468"></a>

## webrtc::PlanarYuv16BBuffer::DataV

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 232 · prototype

```
const uint16_t * webrtc::PlanarYuv16BBuffer::DataV() const
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985469"></a>

## webrtc::PlanarYuv16BBuffer::~PlanarYuv16BBuffer

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 235 · function

```
webrtc::PlanarYuv16BBuffer::~PlanarYuv16BBuffer()
```

AST · строки 235–235

```
235 Пустое тело функции.
```

<a id="sym-1985470"></a>

## webrtc::I010BufferInterface::type

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 242 · prototype

```
Type webrtc::I010BufferInterface::type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985471"></a>

## webrtc::I010BufferInterface::ChromaWidth

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 244 · prototype

```
int webrtc::I010BufferInterface::ChromaWidth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985472"></a>

## webrtc::I010BufferInterface::ChromaHeight

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 245 · prototype

```
int webrtc::I010BufferInterface::ChromaHeight() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985473"></a>

## webrtc::I010BufferInterface::~I010BufferInterface

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 248 · function

```
webrtc::I010BufferInterface::~I010BufferInterface()
```

AST · строки 248–248

```
248 Пустое тело функции.
```

<a id="sym-1985474"></a>

## webrtc::I210BufferInterface::type

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 255 · prototype

```
Type webrtc::I210BufferInterface::type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985475"></a>

## webrtc::I210BufferInterface::ChromaWidth

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 257 · prototype

```
int webrtc::I210BufferInterface::ChromaWidth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985476"></a>

## webrtc::I210BufferInterface::ChromaHeight

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 258 · prototype

```
int webrtc::I210BufferInterface::ChromaHeight() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985477"></a>

## webrtc::I210BufferInterface::~I210BufferInterface

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 261 · function

```
webrtc::I210BufferInterface::~I210BufferInterface()
```

AST · строки 261–261

```
261 Пустое тело функции.
```

<a id="sym-1985478"></a>

## webrtc::BiplanarYuvBuffer::ChromaWidth

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 266 · prototype

```
int webrtc::BiplanarYuvBuffer::ChromaWidth() const
```

Явное объявление · строки 266–266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985479"></a>

## webrtc::BiplanarYuvBuffer::ChromaHeight

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 267 · prototype

```
int webrtc::BiplanarYuvBuffer::ChromaHeight() const
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985480"></a>

## webrtc::BiplanarYuvBuffer::StrideY

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 271 · prototype

```
int webrtc::BiplanarYuvBuffer::StrideY() const
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985481"></a>

## webrtc::BiplanarYuvBuffer::StrideUV

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 272 · prototype

```
int webrtc::BiplanarYuvBuffer::StrideUV() const
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985482"></a>

## webrtc::BiplanarYuvBuffer::~BiplanarYuvBuffer

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 275 · function

```
webrtc::BiplanarYuvBuffer::~BiplanarYuvBuffer()
```

AST · строки 275–275

```
275 Пустое тело функции.
```

<a id="sym-1985483"></a>

## webrtc::BiplanarYuv8Buffer::DataY

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 280 · prototype

```
const uint8_t * webrtc::BiplanarYuv8Buffer::DataY() const
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985484"></a>

## webrtc::BiplanarYuv8Buffer::DataUV

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 281 · prototype

```
const uint8_t * webrtc::BiplanarYuv8Buffer::DataUV() const
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985485"></a>

## webrtc::BiplanarYuv8Buffer::~BiplanarYuv8Buffer

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 284 · function

```
webrtc::BiplanarYuv8Buffer::~BiplanarYuv8Buffer()
```

AST · строки 284–284

```
284 Пустое тело функции.
```

<a id="sym-1985486"></a>

## webrtc::NV12BufferInterface::type

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 291 · prototype

```
Type webrtc::NV12BufferInterface::type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985487"></a>

## webrtc::NV12BufferInterface::ChromaWidth

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 293 · prototype

```
int webrtc::NV12BufferInterface::ChromaWidth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985488"></a>

## webrtc::NV12BufferInterface::ChromaHeight

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 294 · prototype

```
int webrtc::NV12BufferInterface::ChromaHeight() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985489"></a>

## webrtc::NV12BufferInterface::CropAndScale

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 296 · prototype

```
rtc::scoped_refptr<VideoFrameBuffer> webrtc::NV12BufferInterface::CropAndScale(int offset_x,int offset_y,int crop_width,int crop_height,int scaled_width,int scaled_height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985490"></a>

## webrtc::NV12BufferInterface::~NV12BufferInterface

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_buffer.h, строка 304 · function

```
webrtc::NV12BufferInterface::~NV12BufferInterface()
```

AST · строки 304–304

```
304 Пустое тело функции.
```

<a id="sym-1985491"></a>

## webrtc::VideoFrameMetadata::VideoFrameMetadata

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_metadata.h, строка 29 · prototype

```
webrtc::VideoFrameMetadata::VideoFrameMetadata(const RTPVideoHeader & header)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985492"></a>

## webrtc::VideoFrameMetadata::VideoFrameMetadata

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_metadata.h, строка 30 · prototype

```
webrtc::VideoFrameMetadata::VideoFrameMetadata(const VideoFrameMetadata &)
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985493"></a>

## webrtc::VideoFrameMetadata::operator =

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_metadata.h, строка 31 · prototype

```
VideoFrameMetadata & webrtc::VideoFrameMetadata::operator =(const VideoFrameMetadata &)
```

Явное объявление · строки 31–31

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1985494"></a>

## webrtc::VideoFrameMetadata::GetWidth

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_metadata.h, строка 33 · function

```
uint16_t webrtc::VideoFrameMetadata::GetWidth() const
```

AST · строки 33–33

```
33 Возвращает width_
```

<a id="sym-1985495"></a>

## webrtc::VideoFrameMetadata::GetHeight

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_metadata.h, строка 34 · function

```
uint16_t webrtc::VideoFrameMetadata::GetHeight() const
```

AST · строки 34–34

```
34 Возвращает height_
```

<a id="sym-1985496"></a>

## webrtc::VideoFrameMetadata::GetFrameId

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_metadata.h, строка 35 · function

```
absl::optional<int64_t> webrtc::VideoFrameMetadata::GetFrameId() const
```

AST · строки 35–35

```
35 Возвращает frame_id_
```

<a id="sym-1985497"></a>

## webrtc::VideoFrameMetadata::GetSpatialIndex

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_metadata.h, строка 36 · function

```
int webrtc::VideoFrameMetadata::GetSpatialIndex() const
```

AST · строки 36–36

```
36 Возвращает spatial_index_
```

<a id="sym-1985498"></a>

## webrtc::VideoFrameMetadata::GetTemporalIndex

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_metadata.h, строка 37 · function

```
int webrtc::VideoFrameMetadata::GetTemporalIndex() const
```

AST · строки 37–37

```
37 Возвращает temporal_index_
```

<a id="sym-1985499"></a>

## webrtc::VideoFrameMetadata::GetFrameDependencies

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_metadata.h, строка 39 · function

```
rtc::ArrayView<const int64_t> webrtc::VideoFrameMetadata::GetFrameDependencies() const
```

AST · строки 39–41

```
40 Возвращает frame_dependencies_
```

<a id="sym-1985500"></a>

## webrtc::VideoFrameMetadata::GetDecodeTargetIndications

Source/ThirdParty/WebRTC/5414/Include/api/video/video_frame_metadata.h, строка 43 · function

```
rtc::ArrayView<const DecodeTargetIndication> webrtc::VideoFrameMetadata::GetDecodeTargetIndications() const
```

AST · строки 43–46

```
45 Возвращает decode_target_indications_
```

<a id="sym-1985501"></a>

## webrtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/video/video_layers_allocation.h, строка 27 · function

```
bool webrtc::operator ==(const VideoLayersAllocation & lhs,const VideoLayersAllocation & rhs)
```

AST · строки 27–33

```
29 Возвращает lhs.rtp_stream_index == rhs.rtp_stream_index && lhs.resolution_and_frame_rate_is_valid == rhs.resolution_and_frame_rate_is_valid && lhs.active_spatial_layers == rhs.active_spatial_layers
```

<a id="sym-1985502"></a>

## webrtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/video/video_layers_allocation.h, строка 35 · function

```
bool webrtc::operator !=(const VideoLayersAllocation & lhs,const VideoLayersAllocation & rhs)
```

AST · строки 35–38

```
37 Возвращает !(lhs == rhs)
```

<a id="sym-1985503"></a>

## webrtc::VideoLayersAllocation::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/video/video_layers_allocation.h, строка 41 · function

```
bool webrtc::VideoLayersAllocation::operator ==(const SpatialLayer & lhs,const SpatialLayer & rhs)
```

AST · строки 41–48

```
42 Возвращает lhs.rtp_stream_index == rhs.rtp_stream_index && lhs.spatial_id == rhs.spatial_id && lhs.target_bitrate_per_temporal_layer == rhs.target_bitrate_per_temporal_layer && lhs.width == rhs.width && lhs.height == rhs.height && lhs.frame_rate_fps == rhs.frame_rate_fps
```

<a id="sym-1985504"></a>

## webrtc::VideoLayersAllocation::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/video/video_layers_allocation.h, строка 50 · function

```
bool webrtc::VideoLayersAllocation::operator !=(const SpatialLayer & lhs,const SpatialLayer & rhs)
```

AST · строки 50–52

```
51 Возвращает !(lhs == rhs)
```

<a id="sym-1985505"></a>

## rtc::VideoSinkInterface::~VideoSinkInterface

Source/ThirdParty/WebRTC/5414/Include/api/video/video_sink_interface.h, строка 23 · prototype

```
rtc::VideoSinkInterface::~VideoSinkInterface()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985506"></a>

## rtc::VideoSinkInterface::OnFrame

Source/ThirdParty/WebRTC/5414/Include/api/video/video_sink_interface.h, строка 25 · prototype

```
void rtc::VideoSinkInterface::OnFrame(const VideoFrameT & frame)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985507"></a>

## rtc::VideoSinkInterface::OnDiscardedFrame

Source/ThirdParty/WebRTC/5414/Include/api/video/video_sink_interface.h, строка 29 · function

```
void rtc::VideoSinkInterface::OnDiscardedFrame()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1985508"></a>

## rtc::VideoSinkInterface::OnConstraintsChanged

Source/ThirdParty/WebRTC/5414/Include/api/video/video_sink_interface.h, строка 33 · function

```
void rtc::VideoSinkInterface::OnConstraintsChanged(const webrtc::VideoTrackSourceConstraints & constraints)
```

AST · строки 33–34

```
34 Пустое тело функции.
```

<a id="sym-1985509"></a>

## rtc::VideoSinkWants::FrameSize::FrameSize

Source/ThirdParty/WebRTC/5414/Include/api/video/video_source_interface.h, строка 27 · function

```
rtc::VideoSinkWants::FrameSize::FrameSize(int width,int height)
```

AST · строки 27–27

```
27 Инициализирует — : width(width), height(height)
27 Пустое тело функции.
```

<a id="sym-1985510"></a>

## rtc::VideoSinkWants::FrameSize::FrameSize

Source/ThirdParty/WebRTC/5414/Include/api/video/video_source_interface.h, строка 28 · prototype

```
rtc::VideoSinkWants::FrameSize::FrameSize(const FrameSize &)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985511"></a>

## rtc::VideoSinkWants::FrameSize::~FrameSize

Source/ThirdParty/WebRTC/5414/Include/api/video/video_source_interface.h, строка 29 · prototype

```
rtc::VideoSinkWants::FrameSize::~FrameSize()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985512"></a>

## rtc::VideoSinkWants::VideoSinkWants

Source/ThirdParty/WebRTC/5414/Include/api/video/video_source_interface.h, строка 35 · prototype

```
rtc::VideoSinkWants::VideoSinkWants()
```

Вхождение вызова · строки 35–35

```
35 В теле другой функции вызывается VideoSinkWants(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1985513"></a>

## rtc::VideoSinkWants::VideoSinkWants

Source/ThirdParty/WebRTC/5414/Include/api/video/video_source_interface.h, строка 36 · prototype

```
rtc::VideoSinkWants::VideoSinkWants(const VideoSinkWants &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985514"></a>

## rtc::VideoSinkWants::~VideoSinkWants

Source/ThirdParty/WebRTC/5414/Include/api/video/video_source_interface.h, строка 37 · prototype

```
rtc::VideoSinkWants::~VideoSinkWants()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985515"></a>

## rtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/video/video_source_interface.h, строка 103 · function

```
bool rtc::operator ==(const VideoSinkWants::FrameSize & a,const VideoSinkWants::FrameSize & b)
```

AST · строки 103–106

```
105 Возвращает a.width == b.width && a.height == b.height
```

<a id="sym-1985516"></a>

## rtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/video/video_source_interface.h, строка 108 · function

```
bool rtc::operator !=(const VideoSinkWants::FrameSize & a,const VideoSinkWants::FrameSize & b)
```

AST · строки 108–111

```
110 Возвращает !(a == b)
```

<a id="sym-1985517"></a>

## rtc::VideoSourceInterface::~VideoSourceInterface

Source/ThirdParty/WebRTC/5414/Include/api/video/video_source_interface.h, строка 116 · prototype

```
rtc::VideoSourceInterface::~VideoSourceInterface()
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985518"></a>

## rtc::VideoSourceInterface::AddOrUpdateSink

Source/ThirdParty/WebRTC/5414/Include/api/video/video_source_interface.h, строка 118 · prototype

```
void rtc::VideoSourceInterface::AddOrUpdateSink(VideoSinkInterface<VideoFrameT> * sink,const VideoSinkWants & wants)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985519"></a>

## rtc::VideoSourceInterface::RemoveSink

Source/ThirdParty/WebRTC/5414/Include/api/video/video_source_interface.h, строка 122 · prototype

```
void rtc::VideoSourceInterface::RemoveSink(VideoSinkInterface<VideoFrameT> * sink)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985520"></a>

## rtc::VideoSourceInterface::RequestRefreshFrame

Source/ThirdParty/WebRTC/5414/Include/api/video/video_source_interface.h, строка 126 · function

```
void rtc::VideoSourceInterface::RequestRefreshFrame()
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-1985521"></a>

## webrtc::VideoStreamDecoderInterface::Callbacks::~Callbacks

Source/ThirdParty/WebRTC/5414/Include/api/video/video_stream_decoder.h, строка 31 · prototype

```
webrtc::VideoStreamDecoderInterface::Callbacks::~Callbacks()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985522"></a>

## webrtc::VideoStreamDecoderInterface::Callbacks::OnNonDecodableState

Source/ThirdParty/WebRTC/5414/Include/api/video/video_stream_decoder.h, строка 39 · prototype

```
void webrtc::VideoStreamDecoderInterface::Callbacks::OnNonDecodableState()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985523"></a>

## webrtc::VideoStreamDecoderInterface::Callbacks::OnContinuousUntil

Source/ThirdParty/WebRTC/5414/Include/api/video/video_stream_decoder.h, строка 41 · function

```
void webrtc::VideoStreamDecoderInterface::Callbacks::OnContinuousUntil(int64_t frame_id)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1985524"></a>

## webrtc::VideoStreamDecoderInterface::Callbacks::OnDecodedFrame

Source/ThirdParty/WebRTC/5414/Include/api/video/video_stream_decoder.h, строка 43 · prototype

```
void webrtc::VideoStreamDecoderInterface::Callbacks::OnDecodedFrame(VideoFrame frame,const FrameInfo & frame_info)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985525"></a>

## webrtc::VideoStreamDecoderInterface::~VideoStreamDecoderInterface

Source/ThirdParty/WebRTC/5414/Include/api/video/video_stream_decoder.h, строка 47 · prototype

```
webrtc::VideoStreamDecoderInterface::~VideoStreamDecoderInterface()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985526"></a>

## webrtc::VideoStreamDecoderInterface::OnFrame

Source/ThirdParty/WebRTC/5414/Include/api/video/video_stream_decoder.h, строка 49 · prototype

```
void webrtc::VideoStreamDecoderInterface::OnFrame(std::unique_ptr<EncodedFrame> frame)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985527"></a>

## webrtc::VideoStreamDecoderInterface::SetMinPlayoutDelay

Source/ThirdParty/WebRTC/5414/Include/api/video/video_stream_decoder.h, строка 51 · prototype

```
void webrtc::VideoStreamDecoderInterface::SetMinPlayoutDelay(TimeDelta min_delay)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985528"></a>

## webrtc::VideoStreamDecoderInterface::SetMaxPlayoutDelay

Source/ThirdParty/WebRTC/5414/Include/api/video/video_stream_decoder.h, строка 52 · prototype

```
void webrtc::VideoStreamDecoderInterface::SetMaxPlayoutDelay(TimeDelta max_delay)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985529"></a>

## webrtc::CreateVideoStreamDecoder

Source/ThirdParty/WebRTC/5414/Include/api/video/video_stream_decoder_create.h, строка 28 · prototype

```
std::unique_ptr<VideoStreamDecoderInterface> webrtc::CreateVideoStreamDecoder(VideoStreamDecoderInterface::Callbacks * callbacks,VideoDecoderFactory * decoder_factory,TaskQueueFactory * task_queue_factory,std::map<int,std::pair<SdpVideoFormat,int>> decoder_settings,const FieldTrialsView * field_trials=nullptr)
```

Комментарий исходника

```
The `decoder_settings` parameter is a map between:
<payload type> -->  <<video format>, <number of cores>>.
The video format is used when instantiating a decoder, and
the number of cores is used when initializing the decoder.
```

<a id="sym-1985530"></a>

## webrtc::EncoderSwitchRequestCallback::~EncoderSwitchRequestCallback

Source/ThirdParty/WebRTC/5414/Include/api/video/video_stream_encoder_settings.h, строка 24 · function

```
webrtc::EncoderSwitchRequestCallback::~EncoderSwitchRequestCallback()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1985531"></a>

## webrtc::EncoderSwitchRequestCallback::RequestEncoderFallback

Source/ThirdParty/WebRTC/5414/Include/api/video/video_stream_encoder_settings.h, строка 27 · prototype

```
void webrtc::EncoderSwitchRequestCallback::RequestEncoderFallback()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985532"></a>

## webrtc::EncoderSwitchRequestCallback::RequestEncoderSwitch

Source/ThirdParty/WebRTC/5414/Include/api/video/video_stream_encoder_settings.h, строка 31 · prototype

```
void webrtc::EncoderSwitchRequestCallback::RequestEncoderSwitch(const SdpVideoFormat & format,bool allow_default_fallback)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985533"></a>

## webrtc::VideoStreamEncoderSettings::VideoStreamEncoderSettings

Source/ThirdParty/WebRTC/5414/Include/api/video/video_stream_encoder_settings.h, строка 36 · function

```
webrtc::VideoStreamEncoderSettings::VideoStreamEncoderSettings(const VideoEncoder::Capabilities & capabilities)
```

AST · строки 36–38

```
38 Инициализирует — : capabilities(capabilities)
38 Пустое тело функции.
```

<a id="sym-1985534"></a>

## webrtc::VideoSendTiming::GetDeltaCappedMs

Source/ThirdParty/WebRTC/5414/Include/api/video/video_timing.h, строка 38 · prototype

```
uint16_t webrtc::VideoSendTiming::GetDeltaCappedMs(int64_t base_ms,int64_t time_ms)
```

Комментарий исходника

```
Returns |time_ms - base_ms| capped at max 16-bit value.
Used to fill this data structure as per
https://webrtc.org/experiments/rtp-hdrext/video-timing/ extension stores
16-bit deltas of timestamps from packet capture time.
```

<a id="sym-1985535"></a>

## webrtc::VideoSendTiming::GetDeltaCappedMs

Source/ThirdParty/WebRTC/5414/Include/api/video/video_timing.h, строка 39 · prototype

```
uint16_t webrtc::VideoSendTiming::GetDeltaCappedMs(TimeDelta delta)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985536"></a>

## webrtc::TimingFrameInfo::TimingFrameInfo

Source/ThirdParty/WebRTC/5414/Include/api/video/video_timing.h, строка 55 · prototype

```
webrtc::TimingFrameInfo::TimingFrameInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985537"></a>

## webrtc::TimingFrameInfo::EndToEndDelay

Source/ThirdParty/WebRTC/5414/Include/api/video/video_timing.h, строка 59 · prototype

```
int64_t webrtc::TimingFrameInfo::EndToEndDelay() const
```

Комментарий исходника

```
Returns end-to-end delay of a frame, if sender and receiver timestamps are
synchronized, -1 otherwise.
```

<a id="sym-1985538"></a>

## webrtc::TimingFrameInfo::IsLongerThan

Source/ThirdParty/WebRTC/5414/Include/api/video/video_timing.h, строка 64 · prototype

```
bool webrtc::TimingFrameInfo::IsLongerThan(const TimingFrameInfo & other) const
```

Комментарий исходника

```
Returns true if current frame took longer to process than `other` frame.
If other frame's clocks are not synchronized, current frame is always
preferred.
```

<a id="sym-1985539"></a>

## webrtc::TimingFrameInfo::IsOutlier

Source/ThirdParty/WebRTC/5414/Include/api/video/video_timing.h, строка 68 · prototype

```
bool webrtc::TimingFrameInfo::IsOutlier() const
```

Комментарий исходника

```
Returns true if flags are set to indicate this frame was marked for tracing
due to the size being outside some limit.
```

<a id="sym-1985540"></a>

## webrtc::TimingFrameInfo::IsTimerTriggered

Source/ThirdParty/WebRTC/5414/Include/api/video/video_timing.h, строка 72 · prototype

```
bool webrtc::TimingFrameInfo::IsTimerTriggered() const
```

Комментарий исходника

```
Returns true if flags are set to indicate this frame was marked fro tracing
due to cyclic timer.
```

<a id="sym-1985541"></a>

## webrtc::TimingFrameInfo::IsInvalid

Source/ThirdParty/WebRTC/5414/Include/api/video/video_timing.h, строка 76 · prototype

```
bool webrtc::TimingFrameInfo::IsInvalid() const
```

Комментарий исходника

```
Returns true if the timing data is marked as invalid, in which case it
should be ignored.
```

<a id="sym-1985542"></a>

## webrtc::TimingFrameInfo::ToString

Source/ThirdParty/WebRTC/5414/Include/api/video/video_timing.h, строка 78 · prototype

```
std::string webrtc::TimingFrameInfo::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985543"></a>

## webrtc::TimingFrameInfo::operator <

Source/ThirdParty/WebRTC/5414/Include/api/video/video_timing.h, строка 80 · prototype

```
bool webrtc::TimingFrameInfo::operator <(const TimingFrameInfo & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985544"></a>

## webrtc::TimingFrameInfo::operator <=

Source/ThirdParty/WebRTC/5414/Include/api/video/video_timing.h, строка 82 · prototype

```
bool webrtc::TimingFrameInfo::operator <=(const TimingFrameInfo & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985545"></a>

## webrtc::VideoPlayoutDelay::VideoPlayoutDelay

Source/ThirdParty/WebRTC/5414/Include/api/video/video_timing.h, строка 117 · prototype

```
webrtc::VideoPlayoutDelay::VideoPlayoutDelay()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985546"></a>

## webrtc::VideoPlayoutDelay::VideoPlayoutDelay

Source/ThirdParty/WebRTC/5414/Include/api/video/video_timing.h, строка 118 · function

```
webrtc::VideoPlayoutDelay::VideoPlayoutDelay(int min_ms,int max_ms)
```

AST · строки 118–118

```
118 Инициализирует — : min_ms(min_ms), max_ms(max_ms)
118 Пустое тело функции.
```

<a id="sym-1985547"></a>

## webrtc::VideoPlayoutDelay::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/video/video_timing.h, строка 122 · function

```
bool webrtc::VideoPlayoutDelay::operator ==(const VideoPlayoutDelay & rhs) const
```

AST · строки 122–124

```
123 Возвращает min_ms == rhs.min_ms && max_ms == rhs.max_ms
```

<a id="sym-1985548"></a>

## webrtc::AV1ProfileToString

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/av1_profile.h, строка 37 · prototype

```
RTC_EXPORT absl::string_view webrtc::AV1ProfileToString(AV1Profile profile)
```

Комментарий исходника

```
Helper function which converts an AV1Profile to std::string. Returns "0" if
an unknown value is passed in.
```

<a id="sym-1985549"></a>

## webrtc::StringToAV1Profile

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/av1_profile.h, строка 41 · prototype

```
absl::optional<AV1Profile> webrtc::StringToAV1Profile(absl::string_view profile)
```

Комментарий исходника

```
Helper function which converts a std::string to AV1Profile. Returns null if
|profile| is not a valid profile string.
```

<a id="sym-1985550"></a>

## webrtc::ParseSdpForAV1Profile

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/av1_profile.h, строка 47 · prototype

```
RTC_EXPORT absl::optional<AV1Profile> webrtc::ParseSdpForAV1Profile(const SdpVideoFormat::Parameters & params)
```

Комментарий исходника

```
Parses an SDP key-value map of format parameters to retrive an AV1 profile.
Returns an AV1Profile if one has been specified, `kProfile0` if no profile is
specified and an empty value if the profile key is present but contains an
invalid value.
```

<a id="sym-1985551"></a>

## webrtc::AV1IsSameProfile

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/av1_profile.h, строка 52 · prototype

```
bool webrtc::AV1IsSameProfile(const SdpVideoFormat::Parameters & params1,const SdpVideoFormat::Parameters & params2)
```

Комментарий исходника

```
Returns true if the parameters have the same AV1 profile or neither contains
an AV1 profile, otherwise false.
```

<a id="sym-1985552"></a>

## webrtc::BitstreamParser::~BitstreamParser

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/bitstream_parser.h, строка 25 · prototype

```
webrtc::BitstreamParser::~BitstreamParser()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985553"></a>

## webrtc::BitstreamParser::ParseBitstream

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/bitstream_parser.h, строка 28 · prototype

```
void webrtc::BitstreamParser::ParseBitstream(rtc::ArrayView<const uint8_t> bitstream)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985554"></a>

## webrtc::BitstreamParser::GetLastSliceQp

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/bitstream_parser.h, строка 32 · prototype

```
absl::optional<int> webrtc::BitstreamParser::GetLastSliceQp() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985555"></a>

## webrtc::CreateBuiltinVideoDecoderFactory

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/builtin_video_decoder_factory.h, строка 23 · prototype

```
RTC_EXPORT std::unique_ptr<VideoDecoderFactory> webrtc::CreateBuiltinVideoDecoderFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985556"></a>

## webrtc::CreateBuiltinVideoEncoderFactory

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/builtin_video_encoder_factory.h, строка 24 · prototype

```
RTC_EXPORT std::unique_ptr<VideoEncoderFactory> webrtc::CreateBuiltinVideoEncoderFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985557"></a>

## webrtc::H264ProfileLevelId::H264ProfileLevelId

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/h264_profile_level_id.h, строка 54 · function

```
webrtc::H264ProfileLevelId::H264ProfileLevelId(H264Profile profile,H264Level level)
```

AST · строки 54–55

```
55 Инициализирует — : profile(profile), level(level)
55 Пустое тело функции.
```

<a id="sym-1985558"></a>

## webrtc::ParseH264ProfileLevelId

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/h264_profile_level_id.h, строка 63 · prototype

```
absl::optional<H264ProfileLevelId> webrtc::ParseH264ProfileLevelId(const char * str)
```

Комментарий исходника

```
Parse profile level id that is represented as a string of 3 hex bytes.
Nothing will be returned if the string is not a recognized H264
profile level id.
```

<a id="sym-1985559"></a>

## webrtc::ParseSdpForH264ProfileLevelId

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/h264_profile_level_id.h, строка 69 · prototype

```
RTC_EXPORT absl::optional<H264ProfileLevelId> webrtc::ParseSdpForH264ProfileLevelId(const SdpVideoFormat::Parameters & params)
```

Комментарий исходника

```
Parse profile level id that is represented as a string of 3 hex bytes
contained in an SDP key-value map. A default profile level id will be
returned if the profile-level-id key is missing. Nothing will be returned if
the key is present but the string is invalid.
```

<a id="sym-1985560"></a>

## webrtc::H264SupportedLevel

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/h264_profile_level_id.h, строка 76 · prototype

```
RTC_EXPORT absl::optional<H264Level> webrtc::H264SupportedLevel(int max_frame_pixel_count,float max_fps)
```

Комментарий исходника

```
Given that a decoder supports up to a given frame size (in pixels) at up to a
given number of frames per second, return the highest H.264 level where it
can guarantee that it will be able to support all valid encoded streams that
are within that level.
```

<a id="sym-1985561"></a>

## webrtc::H264ProfileLevelIdToString

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/h264_profile_level_id.h, строка 82 · prototype

```
RTC_EXPORT absl::optional<std::string> webrtc::H264ProfileLevelIdToString(const H264ProfileLevelId & profile_level_id)
```

Комментарий исходника

```
Returns canonical string representation as three hex bytes of the profile
level id, or returns nothing for invalid profile level ids.
```

<a id="sym-1985562"></a>

## webrtc::H264IsSameProfile

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/h264_profile_level_id.h, строка 87 · prototype

```
RTC_EXPORT bool webrtc::H264IsSameProfile(const SdpVideoFormat::Parameters & params1,const SdpVideoFormat::Parameters & params2)
```

Комментарий исходника

```
Returns true if the parameters have the same H264 profile (Baseline, High,
etc).
```

<a id="sym-1985563"></a>

## webrtc::ScalabilityModeToString

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/scalability_mode.h, строка 107 · prototype

```
RTC_EXPORT absl::string_view webrtc::ScalabilityModeToString(ScalabilityMode scalability_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985564"></a>

## webrtc::ScalabilityModeStringToNumSpatialLayers

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/scalability_mode_helper.h, строка 21 · prototype

```
absl::optional<int> webrtc::ScalabilityModeStringToNumSpatialLayers(absl::string_view scalability_mode_string)
```

Комментарий исходника

```
Returns the number of spatial layers from the `scalability_mode_string`
or nullopt if the given mode is unknown.
```

<a id="sym-1985565"></a>

## webrtc::ScalabilityModeStringToNumTemporalLayers

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/scalability_mode_helper.h, строка 26 · prototype

```
absl::optional<int> webrtc::ScalabilityModeStringToNumTemporalLayers(absl::string_view scalability_mode_string)
```

Комментарий исходника

```
Returns the number of temporal layers from the `scalability_mode_string`
or nullopt if the given mode is unknown.
```

<a id="sym-1985566"></a>

## webrtc::SdpVideoFormat::SdpVideoFormat

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/sdp_video_format.h, строка 30 · prototype

```
webrtc::SdpVideoFormat::SdpVideoFormat(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985567"></a>

## webrtc::SdpVideoFormat::SdpVideoFormat

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/sdp_video_format.h, строка 31 · prototype

```
webrtc::SdpVideoFormat::SdpVideoFormat(const std::string & name,const Parameters & parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985568"></a>

## webrtc::SdpVideoFormat::SdpVideoFormat

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/sdp_video_format.h, строка 32 · prototype

```
webrtc::SdpVideoFormat::SdpVideoFormat(const std::string & name,const Parameters & parameters,const absl::InlinedVector<ScalabilityMode,kScalabilityModeCount> & scalability_modes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985569"></a>

## webrtc::SdpVideoFormat::SdpVideoFormat

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/sdp_video_format.h, строка 37 · prototype

```
webrtc::SdpVideoFormat::SdpVideoFormat(const SdpVideoFormat &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985570"></a>

## webrtc::SdpVideoFormat::SdpVideoFormat

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/sdp_video_format.h, строка 38 · prototype

```
webrtc::SdpVideoFormat::SdpVideoFormat(SdpVideoFormat &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985571"></a>

## webrtc::SdpVideoFormat::operator =

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/sdp_video_format.h, строка 39 · prototype

```
SdpVideoFormat & webrtc::SdpVideoFormat::operator =(const SdpVideoFormat &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985572"></a>

## webrtc::SdpVideoFormat::operator =

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/sdp_video_format.h, строка 40 · prototype

```
SdpVideoFormat & webrtc::SdpVideoFormat::operator =(SdpVideoFormat &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985573"></a>

## webrtc::SdpVideoFormat::~SdpVideoFormat

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/sdp_video_format.h, строка 42 · prototype

```
webrtc::SdpVideoFormat::~SdpVideoFormat()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985574"></a>

## webrtc::SdpVideoFormat::IsSameCodec

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/sdp_video_format.h, строка 47 · prototype

```
bool webrtc::SdpVideoFormat::IsSameCodec(const SdpVideoFormat & other) const
```

Комментарий исходника

```
Returns true if the SdpVideoFormats have the same names as well as codec
specific parameters. Please note that two SdpVideoFormats can represent the
same codec even though not all parameters are the same.
```

<a id="sym-1985575"></a>

## webrtc::SdpVideoFormat::IsCodecInList

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/sdp_video_format.h, строка 48 · prototype

```
bool webrtc::SdpVideoFormat::IsCodecInList(rtc::ArrayView<const webrtc::SdpVideoFormat> formats) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985576"></a>

## webrtc::SdpVideoFormat::ToString

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/sdp_video_format.h, строка 51 · prototype

```
std::string webrtc::SdpVideoFormat::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985577"></a>

## webrtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/sdp_video_format.h, строка 55 · function

```
RTC_EXPORT bool webrtc::operator !=(const SdpVideoFormat & a,const SdpVideoFormat & b)
```

AST · строки 55–58

```
57 Возвращает !(a == b)
```

<a id="sym-1985578"></a>

## webrtc::FuzzyMatchSdpVideoFormat

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/sdp_video_format.h, строка 69 · prototype

```
absl::optional<SdpVideoFormat> webrtc::FuzzyMatchSdpVideoFormat(rtc::ArrayView<const SdpVideoFormat> supported_formats,const SdpVideoFormat & format)
```

Комментарий исходника

```
For not so good reasons sometimes additional parameters are added to an
SdpVideoFormat, which makes instances that should compare equal to not match
anymore. Until we stop misusing SdpVideoFormats provide this convenience
function to perform fuzzy matching.
```

<a id="sym-1985579"></a>

## webrtc::SimulcastStream::GetNumberOfTemporalLayers

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/simulcast_stream.h, строка 23 · prototype

```
unsigned char webrtc::SimulcastStream::GetNumberOfTemporalLayers() const
```

Комментарий исходника

```
Temporary utility methods for transition from numberOfTemporalLayers
setting to ScalabilityMode.
```

<a id="sym-1985580"></a>

## webrtc::SimulcastStream::GetScalabilityMode

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/simulcast_stream.h, строка 24 · prototype

```
ScalabilityMode webrtc::SimulcastStream::GetScalabilityMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985581"></a>

## webrtc::SimulcastStream::SetNumberOfTemporalLayers

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/simulcast_stream.h, строка 25 · prototype

```
void webrtc::SimulcastStream::SetNumberOfTemporalLayers(unsigned char n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985582"></a>

## webrtc::SpatialLayer::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/spatial_layer.h, строка 17 · prototype

```
bool webrtc::SpatialLayer::operator ==(const SpatialLayer & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985583"></a>

## webrtc::SpatialLayer::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/spatial_layer.h, строка 18 · function

```
bool webrtc::SpatialLayer::operator !=(const SpatialLayer & other) const
```

AST · строки 18–18

```
18 Возвращает !(*this == other)
```

<a id="sym-1985584"></a>

## webrtc::VideoCodecVP8::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 43 · prototype

```
bool webrtc::VideoCodecVP8::operator ==(const VideoCodecVP8 & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985585"></a>

## webrtc::VideoCodecVP8::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 44 · function

```
bool webrtc::VideoCodecVP8::operator !=(const VideoCodecVP8 & other) const
```

AST · строки 44–46

```
45 Возвращает !(*this == other)
```

<a id="sym-1985586"></a>

## webrtc::VideoCodecVP8::SetNumberOfTemporalLayers

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 49 · function

```
void webrtc::VideoCodecVP8::SetNumberOfTemporalLayers(unsigned char n)
```

Выполняет присваивание numberOfTemporalLayers из n. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–51

```
50 Записывает в numberOfTemporalLayers значение n
```

<a id="sym-1985587"></a>

## webrtc::VideoCodecVP9::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 66 · prototype

```
bool webrtc::VideoCodecVP9::operator ==(const VideoCodecVP9 & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985588"></a>

## webrtc::VideoCodecVP9::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 67 · function

```
bool webrtc::VideoCodecVP9::operator !=(const VideoCodecVP9 & other) const
```

AST · строки 67–69

```
68 Возвращает !(*this == other)
```

<a id="sym-1985589"></a>

## webrtc::VideoCodecVP9::SetNumberOfTemporalLayers

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 72 · function

```
void webrtc::VideoCodecVP9::SetNumberOfTemporalLayers(unsigned char n)
```

Выполняет присваивание numberOfTemporalLayers из n. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–74

```
73 Записывает в numberOfTemporalLayers значение n
```

<a id="sym-1985590"></a>

## webrtc::VideoCodecH264::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 87 · prototype

```
bool webrtc::VideoCodecH264::operator ==(const VideoCodecH264 & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985591"></a>

## webrtc::VideoCodecH264::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 88 · function

```
bool webrtc::VideoCodecH264::operator !=(const VideoCodecH264 & other) const
```

AST · строки 88–90

```
89 Возвращает !(*this == other)
```

<a id="sym-1985592"></a>

## webrtc::VideoCodecH264::SetNumberOfTemporalLayers

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 93 · function

```
void webrtc::VideoCodecH264::SetNumberOfTemporalLayers(unsigned char n)
```

Выполняет присваивание numberOfTemporalLayers из n. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–95

```
94 Записывает в numberOfTemporalLayers значение n
```

<a id="sym-1985593"></a>

## webrtc::CodecTypeToPayloadString

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 101 · prototype

```
RTC_EXPORT const char * webrtc::CodecTypeToPayloadString(VideoCodecType type)
```

Комментарий исходника

```
Translates from name of codec to codec type and vice versa.
```

<a id="sym-1985594"></a>

## webrtc::PayloadStringToCodecType

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 102 · prototype

```
RTC_EXPORT VideoCodecType webrtc::PayloadStringToCodecType(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985595"></a>

## webrtc::VideoCodec::VideoCodec

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 115 · prototype

```
webrtc::VideoCodec::VideoCodec()
```

Вхождение вызова · строки 115–115

```
115 В теле другой функции вызывается VideoCodec(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1985596"></a>

## webrtc::VideoCodec::GetScalabilityMode

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 119 · function

```
absl::optional<ScalabilityMode> webrtc::VideoCodec::GetScalabilityMode() const
```

AST · строки 119–121

```
120 Возвращает scalability_mode_
```

<a id="sym-1985597"></a>

## webrtc::VideoCodec::SetScalabilityMode

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 122 · function

```
void webrtc::VideoCodec::SetScalabilityMode(ScalabilityMode scalability_mode)
```

Выполняет присваивание scalability_mode_ из scalability_mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 122–124

```
123 Записывает в scalability_mode_ значение scalability_mode
```

<a id="sym-1985598"></a>

## webrtc::VideoCodec::UnsetScalabilityMode

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 125 · function

```
void webrtc::VideoCodec::UnsetScalabilityMode()
```

Выполняет присваивание scalability_mode_ из absl::nullopt. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–125

```
125 Записывает в scalability_mode_ значение absl::nullopt
```

<a id="sym-1985599"></a>

## webrtc::VideoCodec::GetVideoEncoderComplexity

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 127 · prototype

```
VideoCodecComplexity webrtc::VideoCodec::GetVideoEncoderComplexity() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985600"></a>

## webrtc::VideoCodec::SetVideoEncoderComplexity

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 128 · prototype

```
void webrtc::VideoCodec::SetVideoEncoderComplexity(VideoCodecComplexity complexity_setting)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985601"></a>

## webrtc::VideoCodec::GetFrameDropEnabled

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 130 · prototype

```
bool webrtc::VideoCodec::GetFrameDropEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985602"></a>

## webrtc::VideoCodec::SetFrameDropEnabled

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 131 · prototype

```
void webrtc::VideoCodec::SetFrameDropEnabled(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985603"></a>

## webrtc::VideoCodec::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 174 · prototype

```
bool webrtc::VideoCodec::operator ==(const VideoCodec & other) const
```

Явное объявление · строки 174–174

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1985604"></a>

## webrtc::VideoCodec::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 175 · prototype

```
bool webrtc::VideoCodec::operator !=(const VideoCodec & other) const
```

Явное объявление · строки 175–175

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1985605"></a>

## webrtc::VideoCodec::VP8

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 181 · prototype

```
VideoCodecVP8 * webrtc::VideoCodec::VP8()
```

Комментарий исходника

```
Accessors for codec specific information.
There is a const version of each that returns a reference,
and a non-const version that returns a pointer, in order
to allow modification of the parameters.
```

<a id="sym-1985606"></a>

## webrtc::VideoCodec::VP8

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 182 · prototype

```
const VideoCodecVP8 & webrtc::VideoCodec::VP8() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985607"></a>

## webrtc::VideoCodec::VP9

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 183 · prototype

```
VideoCodecVP9 * webrtc::VideoCodec::VP9()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985608"></a>

## webrtc::VideoCodec::VP9

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 184 · prototype

```
const VideoCodecVP9 & webrtc::VideoCodec::VP9() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985609"></a>

## webrtc::VideoCodec::H264

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 185 · prototype

```
VideoCodecH264 * webrtc::VideoCodec::H264()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985610"></a>

## webrtc::VideoCodec::H264

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_codec.h, строка 186 · prototype

```
const VideoCodecH264 & webrtc::VideoCodec::H264() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985611"></a>

## webrtc::DecodedImageCallback::~DecodedImageCallback

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 29 · function

```
webrtc::DecodedImageCallback::~DecodedImageCallback()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1985612"></a>

## webrtc::DecodedImageCallback::Decoded

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 31 · prototype

```
int32_t webrtc::DecodedImageCallback::Decoded(VideoFrame & decodedImage)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985613"></a>

## webrtc::DecodedImageCallback::Decoded

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 36 · prototype

```
int32_t webrtc::DecodedImageCallback::Decoded(VideoFrame & decodedImage,int64_t decode_time_ms)
```

Комментарий исходника

```
Provides an alternative interface that allows the decoder to specify the
decode time excluding waiting time for any previous pending frame to
return. This is necessary for breaking positive feedback in the delay
estimation when the decoder has a single output buffer.
```

<a id="sym-1985614"></a>

## webrtc::DecodedImageCallback::Decoded

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 40 · prototype

```
void webrtc::DecodedImageCallback::Decoded(VideoFrame & decodedImage,absl::optional<int32_t> decode_time_ms,absl::optional<uint8_t> qp)
```

Комментарий исходника

```
TODO(sakal): Remove other implementations when upstream projects have been
updated.
```

<a id="sym-1985615"></a>

## webrtc::VideoDecoder::DecoderInfo::ToString

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 54 · prototype

```
std::string webrtc::VideoDecoder::DecoderInfo::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985616"></a>

## webrtc::VideoDecoder::DecoderInfo::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 55 · prototype

```
bool webrtc::VideoDecoder::DecoderInfo::operator ==(const DecoderInfo & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985617"></a>

## webrtc::VideoDecoder::DecoderInfo::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 56 · function

```
bool webrtc::VideoDecoder::DecoderInfo::operator !=(const DecoderInfo & rhs) const
```

AST · строки 56–56

```
56 Возвращает !(*this == rhs)
```

<a id="sym-1985618"></a>

## webrtc::VideoDecoder::Settings::Settings

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 61 · prototype

```
webrtc::VideoDecoder::Settings::Settings()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985619"></a>

## webrtc::VideoDecoder::Settings::Settings

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 62 · prototype

```
webrtc::VideoDecoder::Settings::Settings(const Settings &)
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985620"></a>

## webrtc::VideoDecoder::Settings::operator =

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 63 · prototype

```
Settings & webrtc::VideoDecoder::Settings::operator =(const Settings &)
```

Явное объявление · строки 63–63

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1985621"></a>

## webrtc::VideoDecoder::Settings::~Settings

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 64 · prototype

```
webrtc::VideoDecoder::Settings::~Settings()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985622"></a>

## webrtc::VideoDecoder::Settings::buffer_pool_size

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 70 · prototype

```
absl::optional<int> webrtc::VideoDecoder::Settings::buffer_pool_size() const
```

[Разбор связанной реализации](symbols-1986.md#sym-1985637)

Комментарий исходника

```
The size of pool which is used to store video frame buffers inside
decoder. If value isn't present some codec-default value will be used. If
value is present and decoder doesn't have buffer pool the value will be
ignored.
```

<a id="sym-1985623"></a>

## webrtc::VideoDecoder::Settings::set_buffer_pool_size

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 71 · prototype

```
void webrtc::VideoDecoder::Settings::set_buffer_pool_size(absl::optional<int> value)
```

[Разбор связанной реализации](symbols-1986.md#sym-1985638)

<a id="sym-1985624"></a>

## webrtc::VideoDecoder::Settings::max_render_resolution

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 76 · prototype

```
RenderResolution webrtc::VideoDecoder::Settings::max_render_resolution() const
```

[Разбор связанной реализации](symbols-1986.md#sym-1985639)

Комментарий исходника

```
When valid, user of the VideoDecoder interface shouldn't `Decode`
encoded images with render resolution larger than width and height
specified here.
```

<a id="sym-1985625"></a>

## webrtc::VideoDecoder::Settings::set_max_render_resolution

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 77 · prototype

```
void webrtc::VideoDecoder::Settings::set_max_render_resolution(RenderResolution value)
```

[Разбор связанной реализации](symbols-1986.md#sym-1985640)

<a id="sym-1985626"></a>

## webrtc::VideoDecoder::Settings::number_of_cores

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 81 · function

```
int webrtc::VideoDecoder::Settings::number_of_cores() const
```

AST · строки 81–81

```
81 Возвращает number_of_cores_
```

<a id="sym-1985627"></a>

## webrtc::VideoDecoder::Settings::set_number_of_cores

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 82 · prototype

```
void webrtc::VideoDecoder::Settings::set_number_of_cores(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985628"></a>

## webrtc::VideoDecoder::Settings::codec_type

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 85 · function

```
VideoCodecType webrtc::VideoDecoder::Settings::codec_type() const
```

AST · строки 85–85

```
85 Возвращает codec_type_
```

<a id="sym-1985629"></a>

## webrtc::VideoDecoder::Settings::set_codec_type

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 86 · function

```
void webrtc::VideoDecoder::Settings::set_codec_type(VideoCodecType value)
```

Выполняет присваивание codec_type_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–86

```
86 Записывает в codec_type_ значение value
```

<a id="sym-1985630"></a>

## webrtc::VideoDecoder::~VideoDecoder

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 95 · prototype

```
webrtc::VideoDecoder::~VideoDecoder()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985631"></a>

## webrtc::VideoDecoder::Configure

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 99 · prototype

```
bool webrtc::VideoDecoder::Configure(const Settings & settings)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985632"></a>

## webrtc::VideoDecoder::Decode

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 101 · prototype

```
int32_t webrtc::VideoDecoder::Decode(const EncodedImage & input_image,bool missing_frames,int64_t render_time_ms)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985633"></a>

## webrtc::VideoDecoder::RegisterDecodeCompleteCallback

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 105 · prototype

```
int32_t webrtc::VideoDecoder::RegisterDecodeCompleteCallback(DecodedImageCallback * callback)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985634"></a>

## webrtc::VideoDecoder::Release

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 108 · prototype

```
int32_t webrtc::VideoDecoder::Release()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985635"></a>

## webrtc::VideoDecoder::GetDecoderInfo

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 110 · prototype

```
DecoderInfo webrtc::VideoDecoder::GetDecoderInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985636"></a>

## webrtc::VideoDecoder::ImplementationName

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 113 · prototype

```
const char * webrtc::VideoDecoder::ImplementationName() const
```

Комментарий исходника

```
Deprecated, use GetDecoderInfo().implementation_name instead.
```

<a id="sym-1985637"></a>

## webrtc::VideoDecoder::Settings::buffer_pool_size

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 116 · function

```
absl::optional<int> webrtc::VideoDecoder::Settings::buffer_pool_size() const
```

Границы Ctags · строки 116–118

```
117 Возвращает buffer_pool_size_
```

<a id="sym-1985638"></a>

## webrtc::VideoDecoder::Settings::set_buffer_pool_size

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 120 · function

```
void webrtc::VideoDecoder::Settings::set_buffer_pool_size(absl::optional<int> value)
```

Выполняет присваивание buffer_pool_size_ из value. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 120–123

```
122 Записывает в buffer_pool_size_ значение value
```

<a id="sym-1985639"></a>

## webrtc::VideoDecoder::Settings::max_render_resolution

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 125 · function

```
RenderResolution webrtc::VideoDecoder::Settings::max_render_resolution() const
```

Границы Ctags · строки 125–127

```
126 Возвращает max_resolution_
```

<a id="sym-1985640"></a>

## webrtc::VideoDecoder::Settings::set_max_render_resolution

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder.h, строка 129 · function

```
void webrtc::VideoDecoder::Settings::set_max_render_resolution(RenderResolution value)
```

Выполняет присваивание max_resolution_ из value. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 129–132

```
131 Записывает в max_resolution_ значение value
```

<a id="sym-1985641"></a>

## webrtc::VideoDecoderFactory::GetSupportedFormats

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder_factory.h, строка 37 · prototype

```
std::vector<SdpVideoFormat> webrtc::VideoDecoderFactory::GetSupportedFormats() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985642"></a>

## webrtc::VideoDecoderFactory::QueryCodecSupport

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder_factory.h, строка 49 · function

```
CodecSupport webrtc::VideoDecoderFactory::QueryCodecSupport(const SdpVideoFormat & format,bool reference_scaling) const
```

AST · строки 49–58

```
54 Объявляет — CodecSupport codec_support;
55 Записывает в codec_support.is_supported значение !reference_scaling && format.IsCodecInList(GetSupportedFormats())
57 Возвращает codec_support
```

<a id="sym-1985643"></a>

## webrtc::VideoDecoderFactory::CreateVideoDecoder

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder_factory.h, строка 61 · prototype

```
std::unique_ptr<VideoDecoder> webrtc::VideoDecoderFactory::CreateVideoDecoder(const SdpVideoFormat & format)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985644"></a>

## webrtc::VideoDecoderFactory::~VideoDecoderFactory

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder_factory.h, строка 64 · function

```
webrtc::VideoDecoderFactory::~VideoDecoderFactory()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1985645"></a>

## webrtc::VideoDecoderFactoryTemplate::GetSupportedFormats

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder_factory_template.h, строка 41 · function

```
std::vector<SdpVideoFormat> webrtc::VideoDecoderFactoryTemplate::GetSupportedFormats() const
```

AST · строки 41–43

```
42 Возвращает GetSupportedFormatsInternal<Ts...>()
```

<a id="sym-1985646"></a>

## webrtc::VideoDecoderFactoryTemplate::CreateVideoDecoder

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder_factory_template.h, строка 45 · function

```
std::unique_ptr<VideoDecoder> webrtc::VideoDecoderFactoryTemplate::CreateVideoDecoder(const SdpVideoFormat & format)
```

AST · строки 45–48

```
47 Возвращает CreateVideoDecoderInternal<Ts...>(format)
```

<a id="sym-1985647"></a>

## webrtc::VideoDecoderFactoryTemplate::IsFormatInList

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder_factory_template.h, строка 51 · function

```
bool webrtc::VideoDecoderFactoryTemplate::IsFormatInList(const SdpVideoFormat & format,rtc::ArrayView<const SdpVideoFormat> supported_formats) const
```

AST · строки 51–59

```
54 Возвращает absl::c_any_of( supported_formats, [&](const SdpVideoFormat& supported_format) { return supported_format.name == format.name && supported_format.parameters == format.parameters; })
```

<a id="sym-1985648"></a>

## webrtc::VideoDecoderFactoryTemplate::IsFormatInList::__anon7b7366580102

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder_factory_template.h, строка 55 · function

```
webrtc::VideoDecoderFactoryTemplate::IsFormatInList::__anon7b7366580102(const SdpVideoFormat& supported_format)
```

Лямбда AST · строки 55–58

```
55 Захват лямбды — [&]
56 Возвращает supported_format.name == format.name && supported_format.parameters == format.parameters
```

<a id="sym-1985649"></a>

## webrtc::VideoDecoderFactoryTemplate::GetSupportedFormatsInternal

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder_factory_template.h, строка 62 · function

```
std::vector<SdpVideoFormat> webrtc::VideoDecoderFactoryTemplate::GetSupportedFormatsInternal() const
```

AST · строки 62–76

```
63 Объявляет — auto supported_formats = V::SupportedFormats();
65 Если (sizeof...(Vs) > 0)
68   Перебор — for (const auto& other_format : GetSupportedFormatsInternal<Vs...>())
69     Если (!IsFormatInList(other_format, supported_formats))
70       Вызывает supported_formats.push_back(other_format)
75 Возвращает supported_formats
```

<a id="sym-1985650"></a>

## webrtc::VideoDecoderFactoryTemplate::CreateVideoDecoderInternal

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder_factory_template.h, строка 79 · function

```
std::unique_ptr<VideoDecoder> webrtc::VideoDecoderFactoryTemplate::CreateVideoDecoderInternal(const SdpVideoFormat & format)
```

AST · строки 79–90

```
81 Если (IsFormatInList(format, V::SupportedFormats()))
82   Возвращает V::CreateDecoder(format)
85 Если (sizeof...(Vs) > 0)
86   Возвращает CreateVideoDecoderInternal<Vs...>(format)
89 Возвращает nullptr
```

<a id="sym-1985651"></a>

## webrtc::Dav1dDecoderTemplateAdapter::SupportedFormats

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder_factory_template_dav1d_adapter.h, строка 22 · function

```
std::vector<SdpVideoFormat> webrtc::Dav1dDecoderTemplateAdapter::SupportedFormats()
```

AST · строки 22–24

```
23 Возвращает {SdpVideoFormat("AV1")}
```

<a id="sym-1985652"></a>

## webrtc::Dav1dDecoderTemplateAdapter::CreateDecoder

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder_factory_template_dav1d_adapter.h, строка 26 · function

```
std::unique_ptr<VideoDecoder> webrtc::Dav1dDecoderTemplateAdapter::CreateDecoder(const SdpVideoFormat & format)
```

Возвращает результат CreateDav1dDecoder без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает CreateDav1dDecoder()
```

<a id="sym-1985653"></a>

## webrtc::LibvpxVp8DecoderTemplateAdapter::SupportedFormats

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder_factory_template_libvpx_vp8_adapter.h, строка 22 · function

```
std::vector<SdpVideoFormat> webrtc::LibvpxVp8DecoderTemplateAdapter::SupportedFormats()
```

AST · строки 22–24

```
23 Возвращает {SdpVideoFormat("VP8")}
```

<a id="sym-1985654"></a>

## webrtc::LibvpxVp8DecoderTemplateAdapter::CreateDecoder

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder_factory_template_libvpx_vp8_adapter.h, строка 26 · function

```
std::unique_ptr<VideoDecoder> webrtc::LibvpxVp8DecoderTemplateAdapter::CreateDecoder(const SdpVideoFormat & format)
```

Возвращает результат VP8Decoder::Create без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает VP8Decoder::Create()
```

<a id="sym-1985655"></a>

## webrtc::LibvpxVp9DecoderTemplateAdapter::SupportedFormats

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder_factory_template_libvpx_vp9_adapter.h, строка 21 · function

```
std::vector<SdpVideoFormat> webrtc::LibvpxVp9DecoderTemplateAdapter::SupportedFormats()
```

Возвращает результат SupportedVP9DecoderCodecs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–23

```
22 Возвращает SupportedVP9DecoderCodecs()
```

<a id="sym-1985656"></a>

## webrtc::LibvpxVp9DecoderTemplateAdapter::CreateDecoder

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder_factory_template_libvpx_vp9_adapter.h, строка 25 · function

```
std::unique_ptr<VideoDecoder> webrtc::LibvpxVp9DecoderTemplateAdapter::CreateDecoder(const SdpVideoFormat & format)
```

Возвращает результат VP9Decoder::Create без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает VP9Decoder::Create()
```

<a id="sym-1985657"></a>

## webrtc::OpenH264DecoderTemplateAdapter::SupportedFormats

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder_factory_template_open_h264_adapter.h, строка 23 · function

```
std::vector<SdpVideoFormat> webrtc::OpenH264DecoderTemplateAdapter::SupportedFormats()
```

AST · строки 23–30

```
24 Ветка препроцессора — #if defined(WEBRTC_USE_H264)
26   Возвращает SupportedH264DecoderCodecs()
27   Ветка препроцессора — #else
28     Возвращает {}
```

<a id="sym-1985658"></a>

## webrtc::OpenH264DecoderTemplateAdapter::CreateDecoder

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder_factory_template_open_h264_adapter.h, строка 32 · function

```
std::unique_ptr<VideoDecoder> webrtc::OpenH264DecoderTemplateAdapter::CreateDecoder(const SdpVideoFormat & format)
```

AST · строки 32–40

```
34 Ветка препроцессора — #if defined(WEBRTC_USE_H264)
36   Возвращает H264Decoder::Create()
37   Ветка препроцессора — #else
38     Возвращает nullptr
```

<a id="sym-1985659"></a>

## webrtc::CreateVideoDecoderSoftwareFallbackWrapper

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_decoder_software_fallback_wrapper.h, строка 25 · prototype

```
RTC_EXPORT std::unique_ptr<VideoDecoder> webrtc::CreateVideoDecoderSoftwareFallbackWrapper(std::unique_ptr<VideoDecoder> sw_fallback_decoder,std::unique_ptr<VideoDecoder> hw_decoder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985660"></a>

## webrtc::EncodedImageCallback::~EncodedImageCallback

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 40 · function

```
webrtc::EncodedImageCallback::~EncodedImageCallback()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1985661"></a>

## webrtc::EncodedImageCallback::Result::Result

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 50 · function

```
webrtc::EncodedImageCallback::Result::Result(Error error)
```

AST · строки 50–50

```
50 Инициализирует — : error(error)
50 Пустое тело функции.
```

<a id="sym-1985662"></a>

## webrtc::EncodedImageCallback::Result::Result

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 51 · function

```
webrtc::EncodedImageCallback::Result::Result(Error error,uint32_t frame_id)
```

AST · строки 51–51

```
51 Инициализирует — : error(error), frame_id(frame_id)
51 Пустое тело функции.
```

<a id="sym-1985663"></a>

## webrtc::EncodedImageCallback::OnEncodedImage

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 79 · prototype

```
Result webrtc::EncodedImageCallback::OnEncodedImage(const EncodedImage & encoded_image,const CodecSpecificInfo * codec_specific_info)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985664"></a>

## webrtc::EncodedImageCallback::OnDroppedFrame

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 83 · function

```
void webrtc::EncodedImageCallback::OnDroppedFrame(DropReason reason)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1985665"></a>

## webrtc::VideoEncoder::QpThresholds::QpThresholds

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 89 · function

```
webrtc::VideoEncoder::QpThresholds::QpThresholds(int l,int h)
```

AST · строки 89–89

```
89 Инициализирует — : low(l), high(h)
89 Пустое тело функции.
```

<a id="sym-1985666"></a>

## webrtc::VideoEncoder::QpThresholds::QpThresholds

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 90 · function

```
webrtc::VideoEncoder::QpThresholds::QpThresholds()
```

AST · строки 90–90

```
90 Инициализирует — : low(-1), high(-1)
90 Пустое тело функции.
```

<a id="sym-1985667"></a>

## webrtc::VideoEncoder::ScalingSettings::ScalingSettings

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 108 · prototype

```
webrtc::VideoEncoder::ScalingSettings::ScalingSettings(int low,int high)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985668"></a>

## webrtc::VideoEncoder::ScalingSettings::ScalingSettings

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 109 · prototype

```
webrtc::VideoEncoder::ScalingSettings::ScalingSettings(int low,int high,int min_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985669"></a>

## webrtc::VideoEncoder::ScalingSettings::ScalingSettings

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 110 · prototype

```
webrtc::VideoEncoder::ScalingSettings::ScalingSettings(const ScalingSettings &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985670"></a>

## webrtc::VideoEncoder::ScalingSettings::ScalingSettings

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 111 · prototype

```
webrtc::VideoEncoder::ScalingSettings::ScalingSettings(KOff)
```

Вхождение вызова · строки 111–111

```
111 В теле другой функции вызывается ScalingSettings(KOff). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1985671"></a>

## webrtc::VideoEncoder::ScalingSettings::~ScalingSettings

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 112 · prototype

```
webrtc::VideoEncoder::ScalingSettings::~ScalingSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985672"></a>

## webrtc::VideoEncoder::ScalingSettings::ScalingSettings

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 125 · prototype

```
webrtc::VideoEncoder::ScalingSettings::ScalingSettings()
```

Комментарий исходника

```
Private constructor; to get an object without thresholds, use
the magic constant ScalingSettings::kOff.
```

<a id="sym-1985673"></a>

## webrtc::VideoEncoder::ResolutionBitrateLimits::ResolutionBitrateLimits

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 130 · function

```
webrtc::VideoEncoder::ResolutionBitrateLimits::ResolutionBitrateLimits(int frame_size_pixels,int min_start_bitrate_bps,int min_bitrate_bps,int max_bitrate_bps)
```

AST · строки 130–137

```
134 Инициализирует — : frame_size_pixels(frame_size_pixels), min_start_bitrate_bps(min_start_bitrate_bps), min_bitrate_bps(min_bitrate_bps), max_bitrate_bps(max_bitrate_bps)
137 Пустое тело функции.
```

<a id="sym-1985674"></a>

## webrtc::VideoEncoder::ResolutionBitrateLimits::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 147 · prototype

```
bool webrtc::VideoEncoder::ResolutionBitrateLimits::operator ==(const ResolutionBitrateLimits & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985675"></a>

## webrtc::VideoEncoder::ResolutionBitrateLimits::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 148 · function

```
bool webrtc::VideoEncoder::ResolutionBitrateLimits::operator !=(const ResolutionBitrateLimits & rhs) const
```

AST · строки 148–150

```
149 Возвращает !(*this == rhs)
```

<a id="sym-1985676"></a>

## webrtc::VideoEncoder::EncoderInfo::EncoderInfo

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 158 · prototype

```
webrtc::VideoEncoder::EncoderInfo::EncoderInfo()
```

Вхождение вызова · строки 158–158

```
158 В теле другой функции вызывается EncoderInfo(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1985677"></a>

## webrtc::VideoEncoder::EncoderInfo::EncoderInfo

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 159 · prototype

```
webrtc::VideoEncoder::EncoderInfo::EncoderInfo(const EncoderInfo &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985678"></a>

## webrtc::VideoEncoder::EncoderInfo::~EncoderInfo

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 161 · prototype

```
webrtc::VideoEncoder::EncoderInfo::~EncoderInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985679"></a>

## webrtc::VideoEncoder::EncoderInfo::ToString

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 163 · prototype

```
std::string webrtc::VideoEncoder::EncoderInfo::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985680"></a>

## webrtc::VideoEncoder::EncoderInfo::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 164 · prototype

```
bool webrtc::VideoEncoder::EncoderInfo::operator ==(const EncoderInfo & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985681"></a>

## webrtc::VideoEncoder::EncoderInfo::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 165 · function

```
bool webrtc::VideoEncoder::EncoderInfo::operator !=(const EncoderInfo & rhs) const
```

AST · строки 165–165

```
165 Возвращает !(*this == rhs)
```

<a id="sym-1985682"></a>

## webrtc::VideoEncoder::EncoderInfo::GetEncoderBitrateLimitsForResolution

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 244 · prototype

```
absl::optional<ResolutionBitrateLimits> webrtc::VideoEncoder::EncoderInfo::GetEncoderBitrateLimitsForResolution(int frame_size_pixels) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985683"></a>

## webrtc::VideoEncoder::RateControlParameters::RateControlParameters

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 265 · prototype

```
webrtc::VideoEncoder::RateControlParameters::RateControlParameters()
```

Вхождение вызова · строки 265–265

```
265 В теле другой функции вызывается RateControlParameters(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1985684"></a>

## webrtc::VideoEncoder::RateControlParameters::RateControlParameters

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 266 · prototype

```
webrtc::VideoEncoder::RateControlParameters::RateControlParameters(const VideoBitrateAllocation & bitrate,double framerate_fps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985685"></a>

## webrtc::VideoEncoder::RateControlParameters::RateControlParameters

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 268 · prototype

```
webrtc::VideoEncoder::RateControlParameters::RateControlParameters(const VideoBitrateAllocation & bitrate,double framerate_fps,DataRate bandwidth_allocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985686"></a>

## webrtc::VideoEncoder::RateControlParameters::~RateControlParameters

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 271 · prototype

```
webrtc::VideoEncoder::RateControlParameters::~RateControlParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985687"></a>

## webrtc::VideoEncoder::RateControlParameters::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 289 · prototype

```
bool webrtc::VideoEncoder::RateControlParameters::operator ==(const RateControlParameters & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985688"></a>

## webrtc::VideoEncoder::RateControlParameters::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 290 · prototype

```
bool webrtc::VideoEncoder::RateControlParameters::operator !=(const RateControlParameters & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985689"></a>

## webrtc::VideoEncoder::Capabilities::Capabilities

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 317 · function

```
webrtc::VideoEncoder::Capabilities::Capabilities(bool loss_notification)
```

AST · строки 317–318

```
318 Инициализирует — : loss_notification(loss_notification)
318 Пустое тело функции.
```

<a id="sym-1985690"></a>

## webrtc::VideoEncoder::Settings::Settings

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 323 · function

```
webrtc::VideoEncoder::Settings::Settings(const Capabilities & capabilities,int number_of_cores,size_t max_payload_size)
```

AST · строки 323–328

```
326 Инициализирует — : capabilities(capabilities), number_of_cores(number_of_cores), max_payload_size(max_payload_size)
328 Пустое тело функции.
```

<a id="sym-1985691"></a>

## webrtc::VideoEncoder::GetDefaultVp8Settings

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 335 · prototype

```
VideoCodecVP8 webrtc::VideoEncoder::GetDefaultVp8Settings()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985692"></a>

## webrtc::VideoEncoder::GetDefaultVp9Settings

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 336 · prototype

```
VideoCodecVP9 webrtc::VideoEncoder::GetDefaultVp9Settings()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985693"></a>

## webrtc::VideoEncoder::GetDefaultH264Settings

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 337 · prototype

```
VideoCodecH264 webrtc::VideoEncoder::GetDefaultH264Settings()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985694"></a>

## webrtc::VideoEncoder::~VideoEncoder

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 339 · function

```
webrtc::VideoEncoder::~VideoEncoder()
```

AST · строки 339–339

```
339 Пустое тело функции.
```

<a id="sym-1985695"></a>

## webrtc::VideoEncoder::SetFecControllerOverride

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 344 · prototype

```
void webrtc::VideoEncoder::SetFecControllerOverride(FecControllerOverride * fec_controller_override)
```

Комментарий исходника

```
Set a FecControllerOverride, through which the encoder may override
decisions made by FecController.
TODO(bugs.webrtc.org/10769): Update downstream, then make pure-virtual.
```

<a id="sym-1985696"></a>

## webrtc::VideoEncoder::InitEncode

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 366 · prototype

```
int32_t webrtc::VideoEncoder::InitEncode(const VideoCodec * codec_settings,int32_t number_of_cores,size_t max_payload_size)
```

Комментарий исходника

```
Initialize the encoder with the information from the codecSettings

Input:
- codec_settings    : Codec settings
- settings          : Settings affecting the encoding itself.
Input for deprecated version:
- number_of_cores   : Number of cores available for the encoder
- max_payload_size  : The maximum size each payload is allowed
to have. Usually MTU - overhead.

Return value                  : Set bit rate if OK
<0 - Errors:
WEBRTC_VIDEO_CODEC_ERR_PARAMETER
WEBRTC_VIDEO_CODEC_ERR_SIZE
WEBRTC_VIDEO_CODEC_MEMORY
WEBRTC_VIDEO_CODEC_ERROR
TODO(bugs.webrtc.org/10720): After updating downstream projects and posting
an announcement to discuss-webrtc, remove the three-parameters variant
and make the two-parameters variant pure-virtual.
```

<a id="sym-1985697"></a>

## webrtc::VideoEncoder::InitEncode

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 370 · prototype

```
int webrtc::VideoEncoder::InitEncode(const VideoCodec * codec_settings,const VideoEncoder::Settings & settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985698"></a>

## webrtc::VideoEncoder::RegisterEncodeCompleteCallback

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 379 · prototype

```
int32_t webrtc::VideoEncoder::RegisterEncodeCompleteCallback(EncodedImageCallback * callback)
```

Явное объявление · строки 379–379

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985699"></a>

## webrtc::VideoEncoder::Release

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 384 · prototype

```
int32_t webrtc::VideoEncoder::Release()
```

Явное объявление · строки 384–384

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985700"></a>

## webrtc::VideoEncoder::Encode

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 398 · prototype

```
int32_t webrtc::VideoEncoder::Encode(const VideoFrame & frame,const std::vector<VideoFrameType> * frame_types)
```

Явное объявление · строки 398–398

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985701"></a>

## webrtc::VideoEncoder::SetRates

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 404 · prototype

```
void webrtc::VideoEncoder::SetRates(const RateControlParameters & parameters)
```

Явное объявление · строки 404–404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985702"></a>

## webrtc::VideoEncoder::OnPacketLossRateUpdate

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 409 · prototype

```
void webrtc::VideoEncoder::OnPacketLossRateUpdate(float packet_loss_rate)
```

Комментарий исходника

```
Inform the encoder when the packet loss rate changes.

Input:   - packet_loss_rate  : The packet loss rate (0.0 to 1.0).
```

<a id="sym-1985703"></a>

## webrtc::VideoEncoder::OnRttUpdate

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 414 · prototype

```
void webrtc::VideoEncoder::OnRttUpdate(int64_t rtt_ms)
```

Комментарий исходника

```
Inform the encoder when the round trip time changes.

Input:   - rtt_ms            : The new RTT, in milliseconds.
```

<a id="sym-1985704"></a>

## webrtc::VideoEncoder::OnLossNotification

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 417 · prototype

```
void webrtc::VideoEncoder::OnLossNotification(const LossNotification & loss_notification)
```

Комментарий исходника

```
Called when a loss notification is received.
```

<a id="sym-1985705"></a>

## webrtc::VideoEncoder::GetEncoderInfo

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder.h, строка 423 · prototype

```
EncoderInfo webrtc::VideoEncoder::GetEncoderInfo() const
```

Комментарий исходника

```
Returns meta-data about the encoder, such as implementation name.
The output of this method may change during runtime. For instance if a
hardware encoder fails, it may fall back to doing software encoding using
an implementation with different characteristics.
```

<a id="sym-1985706"></a>

## webrtc::VideoEncoderFactory::EncoderSelectorInterface::~EncoderSelectorInterface

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory.h, строка 43 · function

```
webrtc::VideoEncoderFactory::EncoderSelectorInterface::~EncoderSelectorInterface()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1985707"></a>

## webrtc::VideoEncoderFactory::EncoderSelectorInterface::OnCurrentEncoder

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory.h, строка 47 · prototype

```
void webrtc::VideoEncoderFactory::EncoderSelectorInterface::OnCurrentEncoder(const SdpVideoFormat & format)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985708"></a>

## webrtc::VideoEncoderFactory::EncoderSelectorInterface::OnAvailableBitrate

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory.h, строка 51 · prototype

```
absl::optional<SdpVideoFormat> webrtc::VideoEncoderFactory::EncoderSelectorInterface::OnAvailableBitrate(const DataRate & rate)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985709"></a>

## webrtc::VideoEncoderFactory::EncoderSelectorInterface::OnResolutionChange

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory.h, строка 56 · function

```
absl::optional<SdpVideoFormat> webrtc::VideoEncoderFactory::EncoderSelectorInterface::OnResolutionChange(const RenderResolution & resolution)
```

AST · строки 56–59

```
58 Возвращает absl::nullopt
```

<a id="sym-1985710"></a>

## webrtc::VideoEncoderFactory::EncoderSelectorInterface::OnEncoderBroken

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory.h, строка 63 · prototype

```
absl::optional<SdpVideoFormat> webrtc::VideoEncoderFactory::EncoderSelectorInterface::OnEncoderBroken()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985711"></a>

## webrtc::VideoEncoderFactory::GetSupportedFormats

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory.h, строка 68 · prototype

```
std::vector<SdpVideoFormat> webrtc::VideoEncoderFactory::GetSupportedFormats() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985712"></a>

## webrtc::VideoEncoderFactory::GetImplementations

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory.h, строка 74 · function

```
std::vector<SdpVideoFormat> webrtc::VideoEncoderFactory::GetImplementations() const
```

Возвращает результат GetSupportedFormats без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–76

```
75 Возвращает GetSupportedFormats()
```

<a id="sym-1985713"></a>

## webrtc::VideoEncoderFactory::QueryCodecSupport

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory.h, строка 85 · function

```
CodecSupport webrtc::VideoEncoderFactory::QueryCodecSupport(const SdpVideoFormat & format,absl::optional<std::string> scalability_mode) const
```

AST · строки 85–96

```
91 Объявляет — CodecSupport codec_support;
92 Если (!scalability_mode)
93   Записывает в codec_support.is_supported значение format.IsCodecInList(GetSupportedFormats())
95 Возвращает codec_support
```

<a id="sym-1985714"></a>

## webrtc::VideoEncoderFactory::CreateVideoEncoder

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory.h, строка 99 · prototype

```
std::unique_ptr<VideoEncoder> webrtc::VideoEncoderFactory::CreateVideoEncoder(const SdpVideoFormat & format)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985715"></a>

## webrtc::VideoEncoderFactory::GetEncoderSelector

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory.h, строка 118 · function

```
std::unique_ptr<EncoderSelectorInterface> webrtc::VideoEncoderFactory::GetEncoderSelector() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 118–120

```
119 Возвращает nullptr
```

<a id="sym-1985716"></a>

## webrtc::VideoEncoderFactory::~VideoEncoderFactory

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory.h, строка 122 · function

```
webrtc::VideoEncoderFactory::~VideoEncoderFactory()
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-1985717"></a>

## webrtc::VideoEncoderFactoryTemplate::GetSupportedFormats

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory_template.h, строка 48 · function

```
std::vector<SdpVideoFormat> webrtc::VideoEncoderFactoryTemplate::GetSupportedFormats() const
```

AST · строки 48–50

```
49 Возвращает GetSupportedFormatsInternal<Ts...>()
```

<a id="sym-1985718"></a>

## webrtc::VideoEncoderFactoryTemplate::CreateVideoEncoder

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory_template.h, строка 52 · function

```
std::unique_ptr<VideoEncoder> webrtc::VideoEncoderFactoryTemplate::CreateVideoEncoder(const SdpVideoFormat & format)
```

AST · строки 52–55

```
54 Возвращает CreateVideoEncoderInternal<Ts...>(format)
```

<a id="sym-1985719"></a>

## webrtc::VideoEncoderFactoryTemplate::QueryCodecSupport

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory_template.h, строка 57 · function

```
CodecSupport webrtc::VideoEncoderFactoryTemplate::QueryCodecSupport(const SdpVideoFormat & format,absl::optional<std::string> scalability_mode) const
```

AST · строки 57–61

```
60 Возвращает QueryCodecSupportInternal<Ts...>(format, scalability_mode)
```

<a id="sym-1985720"></a>

## webrtc::VideoEncoderFactoryTemplate::IsFormatInList

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory_template.h, строка 64 · function

```
bool webrtc::VideoEncoderFactoryTemplate::IsFormatInList(const SdpVideoFormat & format,rtc::ArrayView<const SdpVideoFormat> supported_formats) const
```

AST · строки 64–72

```
67 Возвращает absl::c_any_of( supported_formats, [&](const SdpVideoFormat& supported_format) { return supported_format.name == format.name && supported_format.parameters == format.parameters; })
```

<a id="sym-1985721"></a>

## webrtc::VideoEncoderFactoryTemplate::IsFormatInList::__anonb77104820102

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory_template.h, строка 68 · function

```
webrtc::VideoEncoderFactoryTemplate::IsFormatInList::__anonb77104820102(const SdpVideoFormat& supported_format)
```

Лямбда AST · строки 68–71

```
68 Захват лямбды — [&]
69 Возвращает supported_format.name == format.name && supported_format.parameters == format.parameters
```

<a id="sym-1985722"></a>

## webrtc::VideoEncoderFactoryTemplate::IsScalabilityModeSupported

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory_template.h, строка 75 · function

```
bool webrtc::VideoEncoderFactoryTemplate::IsScalabilityModeSupported(const absl::optional<std::string> & scalability_mode_string) const
```

AST · строки 75–84

```
77 Если (!scalability_mode_string.has_value())
78   Возвращает true
80 Объявляет — absl::optional<ScalabilityMode> scalability_mode = ScalabilityModeFromString(*scalability_mode_string);
82 Возвращает scalability_mode.has_value() && V::IsScalabilityModeSupported(*scalability_mode)
```

<a id="sym-1985723"></a>

## webrtc::VideoEncoderFactoryTemplate::GetSupportedFormatsInternal

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory_template.h, строка 87 · function

```
std::vector<SdpVideoFormat> webrtc::VideoEncoderFactoryTemplate::GetSupportedFormatsInternal() const
```

AST · строки 87–101

```
88 Объявляет — auto supported_formats = V::SupportedFormats();
90 Если (sizeof...(Vs) > 0)
93   Перебор — for (const auto& other_format : GetSupportedFormatsInternal<Vs...>())
94     Если (!IsFormatInList(other_format, supported_formats))
95       Вызывает supported_formats.push_back(other_format)
100 Возвращает supported_formats
```

<a id="sym-1985724"></a>

## webrtc::VideoEncoderFactoryTemplate::CreateVideoEncoderInternal

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory_template.h, строка 104 · function

```
std::unique_ptr<VideoEncoder> webrtc::VideoEncoderFactoryTemplate::CreateVideoEncoderInternal(const SdpVideoFormat & format)
```

AST · строки 104–115

```
106 Если (IsFormatInList(format, V::SupportedFormats()))
107   Возвращает V::CreateEncoder(format)
110 Если (sizeof...(Vs) > 0)
111   Возвращает CreateVideoEncoderInternal<Vs...>(format)
114 Возвращает nullptr
```

<a id="sym-1985725"></a>

## webrtc::VideoEncoderFactoryTemplate::QueryCodecSupportInternal

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory_template.h, строка 118 · function

```
CodecSupport webrtc::VideoEncoderFactoryTemplate::QueryCodecSupportInternal(const SdpVideoFormat & format,const absl::optional<std::string> & scalability_mode) const
```

AST · строки 118–130

```
121 Если (IsFormatInList(format, V::SupportedFormats()))
122   Возвращает {.is_supported = IsScalabilityModeSupported<V>(scalability_mode)}
125 Если (sizeof...(Vs) > 0)
126   Возвращает QueryCodecSupportInternal<Vs...>(format, scalability_mode)
129 Возвращает {.is_supported = false}
```

<a id="sym-1985726"></a>

## webrtc::LibaomAv1EncoderTemplateAdapter::SupportedFormats

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory_template_libaom_av1_adapter.h, строка 24 · function

```
std::vector<SdpVideoFormat> webrtc::LibaomAv1EncoderTemplateAdapter::SupportedFormats()
```

AST · строки 24–29

```
25 Объявляет — absl::InlinedVector<ScalabilityMode, kScalabilityModeCount> scalability_modes = LibaomAv1EncoderSupportedScalabilityModes();
27 Возвращает { SdpVideoFormat("AV1", SdpVideoFormat::Parameters(), scalability_modes)}
```

<a id="sym-1985727"></a>

## webrtc::LibaomAv1EncoderTemplateAdapter::CreateEncoder

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory_template_libaom_av1_adapter.h, строка 31 · function

```
std::unique_ptr<VideoEncoder> webrtc::LibaomAv1EncoderTemplateAdapter::CreateEncoder(const SdpVideoFormat & format)
```

Возвращает результат CreateLibaomAv1Encoder без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает CreateLibaomAv1Encoder()
```

<a id="sym-1985728"></a>

## webrtc::LibaomAv1EncoderTemplateAdapter::IsScalabilityModeSupported

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory_template_libaom_av1_adapter.h, строка 36 · function

```
bool webrtc::LibaomAv1EncoderTemplateAdapter::IsScalabilityModeSupported(ScalabilityMode scalability_mode)
```

Возвращает результат LibaomAv1EncoderSupportsScalabilityMode с аргументами scalability_mode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–38

```
37 Возвращает LibaomAv1EncoderSupportsScalabilityMode(scalability_mode)
```

<a id="sym-1985729"></a>

## webrtc::LibvpxVp8EncoderTemplateAdapter::SupportedFormats

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory_template_libvpx_vp8_adapter.h, строка 24 · function

```
std::vector<SdpVideoFormat> webrtc::LibvpxVp8EncoderTemplateAdapter::SupportedFormats()
```

AST · строки 24–33

```
25 Объявляет — absl::InlinedVector<ScalabilityMode, kScalabilityModeCount> scalability_modes;
27 Перебор — for (const auto scalability_mode : kVP8SupportedScalabilityModes)
28   Вызывает scalability_modes.push_back(scalability_mode)
31 Возвращает { SdpVideoFormat("VP8", SdpVideoFormat::Parameters(), scalability_modes)}
```

<a id="sym-1985730"></a>

## webrtc::LibvpxVp8EncoderTemplateAdapter::CreateEncoder

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory_template_libvpx_vp8_adapter.h, строка 35 · function

```
std::unique_ptr<VideoEncoder> webrtc::LibvpxVp8EncoderTemplateAdapter::CreateEncoder(const SdpVideoFormat & format)
```

Возвращает результат VP8Encoder::Create без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает VP8Encoder::Create()
```

<a id="sym-1985731"></a>

## webrtc::LibvpxVp8EncoderTemplateAdapter::IsScalabilityModeSupported

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory_template_libvpx_vp8_adapter.h, строка 40 · function

```
bool webrtc::LibvpxVp8EncoderTemplateAdapter::IsScalabilityModeSupported(ScalabilityMode scalability_mode)
```

Возвращает результат VP8SupportsScalabilityMode с аргументами scalability_mode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–42

```
41 Возвращает VP8SupportsScalabilityMode(scalability_mode)
```

<a id="sym-1985732"></a>

## webrtc::LibvpxVp9EncoderTemplateAdapter::SupportedFormats

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory_template_libvpx_vp9_adapter.h, строка 21 · function

```
std::vector<SdpVideoFormat> webrtc::LibvpxVp9EncoderTemplateAdapter::SupportedFormats()
```

Возвращает результат SupportedVP9Codecs с аргументами /*add_scalability_modes=*/true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–23

```
22 Возвращает SupportedVP9Codecs(/*add_scalability_modes=*/true)
```

<a id="sym-1985733"></a>

## webrtc::LibvpxVp9EncoderTemplateAdapter::CreateEncoder

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory_template_libvpx_vp9_adapter.h, строка 25 · function

```
std::unique_ptr<VideoEncoder> webrtc::LibvpxVp9EncoderTemplateAdapter::CreateEncoder(const SdpVideoFormat & format)
```

AST · строки 25–28

```
27 Возвращает VP9Encoder::Create(cricket::VideoCodec(format))
```

<a id="sym-1985734"></a>

## webrtc::LibvpxVp9EncoderTemplateAdapter::IsScalabilityModeSupported

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory_template_libvpx_vp9_adapter.h, строка 30 · function

```
bool webrtc::LibvpxVp9EncoderTemplateAdapter::IsScalabilityModeSupported(ScalabilityMode scalability_mode)
```

Возвращает результат VP9Encoder::SupportsScalabilityMode с аргументами scalability_mode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–32

```
31 Возвращает VP9Encoder::SupportsScalabilityMode(scalability_mode)
```

<a id="sym-1985735"></a>

## webrtc::OpenH264EncoderTemplateAdapter::SupportedFormats

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory_template_open_h264_adapter.h, строка 23 · function

```
std::vector<SdpVideoFormat> webrtc::OpenH264EncoderTemplateAdapter::SupportedFormats()
```

AST · строки 23–29

```
24 Ветка препроцессора — #if defined(WEBRTC_USE_H264)
25   Возвращает SupportedH264Codecs(/*add_scalability_modes=*/true)
26   Ветка препроцессора — #else
27     Возвращает {}
```

<a id="sym-1985736"></a>

## webrtc::OpenH264EncoderTemplateAdapter::CreateEncoder

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory_template_open_h264_adapter.h, строка 31 · function

```
std::unique_ptr<VideoEncoder> webrtc::OpenH264EncoderTemplateAdapter::CreateEncoder(const SdpVideoFormat & format)
```

AST · строки 31–38

```
33 Ветка препроцессора — #if defined(WEBRTC_USE_H264)
34   Возвращает H264Encoder::Create(cricket::VideoCodec(format))
35   Ветка препроцессора — #else
36     Возвращает nullptr
```

<a id="sym-1985737"></a>

## webrtc::OpenH264EncoderTemplateAdapter::IsScalabilityModeSupported

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_factory_template_open_h264_adapter.h, строка 40 · function

```
bool webrtc::OpenH264EncoderTemplateAdapter::IsScalabilityModeSupported(ScalabilityMode scalability_mode)
```

AST · строки 40–46

```
41 Ветка препроцессора — #if defined(WEBRTC_USE_H264)
42   Возвращает H264Encoder::SupportsScalabilityMode(scalability_mode)
43   Ветка препроцессора — #else
44     Возвращает false
```

<a id="sym-1985738"></a>

## webrtc::CreateVideoEncoderSoftwareFallbackWrapper

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_software_fallback_wrapper.h, строка 29 · prototype

```
RTC_EXPORT std::unique_ptr<VideoEncoder> webrtc::CreateVideoEncoderSoftwareFallbackWrapper(std::unique_ptr<VideoEncoder> sw_fallback_encoder,std::unique_ptr<VideoEncoder> hw_encoder,bool prefer_temporal_support)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985739"></a>

## webrtc::CreateVideoEncoderSoftwareFallbackWrapper

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/video_encoder_software_fallback_wrapper.h, строка 38 · function

```
RTC_EXPORT std::unique_ptr<VideoEncoder> webrtc::CreateVideoEncoderSoftwareFallbackWrapper(std::unique_ptr<VideoEncoder> sw_fallback_encoder,std::unique_ptr<VideoEncoder> hw_encoder)
```

AST · строки 38–43

```
41 Возвращает CreateVideoEncoderSoftwareFallbackWrapper( std::move(sw_fallback_encoder), std::move(hw_encoder), false)
```

<a id="sym-1985740"></a>

## webrtc::Vp8EncoderConfig::TemporalLayerConfig::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_frame_buffer_controller.h, строка 55 · function

```
bool webrtc::Vp8EncoderConfig::TemporalLayerConfig::operator !=(const TemporalLayerConfig & other) const
```

AST · строки 55–61

```
56 Возвращает ts_number_layers != other.ts_number_layers || ts_target_bitrate != other.ts_target_bitrate || ts_rate_decimator != other.ts_rate_decimator || ts_periodicity != other.ts_periodicity || ts_layer_id != other.ts_layer_id
```

<a id="sym-1985741"></a>

## webrtc::Vp8FrameBufferController::~Vp8FrameBufferController

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_frame_buffer_controller.h, строка 103 · prototype

```
webrtc::Vp8FrameBufferController::~Vp8FrameBufferController()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985742"></a>

## webrtc::Vp8FrameBufferController::SetQpLimits

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_frame_buffer_controller.h, строка 107 · prototype

```
void webrtc::Vp8FrameBufferController::SetQpLimits(size_t stream_index,int min_qp,int max_qp)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985743"></a>

## webrtc::Vp8FrameBufferController::StreamCount

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_frame_buffer_controller.h, строка 110 · prototype

```
size_t webrtc::Vp8FrameBufferController::StreamCount() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985744"></a>

## webrtc::Vp8FrameBufferController::SupportsEncoderFrameDropping

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_frame_buffer_controller.h, строка 121 · prototype

```
bool webrtc::Vp8FrameBufferController::SupportsEncoderFrameDropping(size_t stream_index) const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985745"></a>

## webrtc::Vp8FrameBufferController::OnRatesUpdated

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_frame_buffer_controller.h, строка 125 · prototype

```
void webrtc::Vp8FrameBufferController::OnRatesUpdated(size_t stream_index,const std::vector<uint32_t> & bitrates_bps,int framerate_fps)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985746"></a>

## webrtc::Vp8FrameBufferController::UpdateConfiguration

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_frame_buffer_controller.h, строка 134 · prototype

```
Vp8EncoderConfig webrtc::Vp8FrameBufferController::UpdateConfiguration(size_t stream_index)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985747"></a>

## webrtc::Vp8FrameBufferController::NextFrameConfig

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_frame_buffer_controller.h, строка 142 · prototype

```
Vp8FrameConfig webrtc::Vp8FrameBufferController::NextFrameConfig(size_t stream_index,uint32_t rtp_timestamp)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985748"></a>

## webrtc::Vp8FrameBufferController::OnEncodeDone

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_frame_buffer_controller.h, строка 153 · prototype

```
void webrtc::Vp8FrameBufferController::OnEncodeDone(size_t stream_index,uint32_t rtp_timestamp,size_t size_bytes,bool is_keyframe,int qp,CodecSpecificInfo * info)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985749"></a>

## webrtc::Vp8FrameBufferController::OnFrameDropped

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_frame_buffer_controller.h, строка 161 · prototype

```
void webrtc::Vp8FrameBufferController::OnFrameDropped(size_t stream_index,uint32_t rtp_timestamp)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985750"></a>

## webrtc::Vp8FrameBufferController::OnPacketLossRateUpdate

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_frame_buffer_controller.h, строка 165 · prototype

```
void webrtc::Vp8FrameBufferController::OnPacketLossRateUpdate(float packet_loss_rate)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985751"></a>

## webrtc::Vp8FrameBufferController::OnRttUpdate

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_frame_buffer_controller.h, строка 168 · prototype

```
void webrtc::Vp8FrameBufferController::OnRttUpdate(int64_t rtt_ms)
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985752"></a>

## webrtc::Vp8FrameBufferController::OnLossNotification

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_frame_buffer_controller.h, строка 171 · prototype

```
void webrtc::Vp8FrameBufferController::OnLossNotification(const VideoEncoder::LossNotification & loss_notification)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985753"></a>

## webrtc::Vp8FrameBufferControllerFactory::~Vp8FrameBufferControllerFactory

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_frame_buffer_controller.h, строка 178 · prototype

```
webrtc::Vp8FrameBufferControllerFactory::~Vp8FrameBufferControllerFactory()
```

Явное объявление · строки 178–178

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985754"></a>

## webrtc::Vp8FrameBufferControllerFactory::Clone

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_frame_buffer_controller.h, строка 181 · prototype

```
std::unique_ptr<Vp8FrameBufferControllerFactory> webrtc::Vp8FrameBufferControllerFactory::Clone() const
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985755"></a>

## webrtc::Vp8FrameBufferControllerFactory::Create

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_frame_buffer_controller.h, строка 184 · prototype

```
std::unique_ptr<Vp8FrameBufferController> webrtc::Vp8FrameBufferControllerFactory::Create(const VideoCodec & codec,const VideoEncoder::Settings & settings,FecControllerOverride * fec_controller_override)
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985756"></a>

## webrtc::Vp8FrameConfig::GetIntraFrameConfig

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_frame_config.h, строка 21 · function

```
Vp8FrameConfig webrtc::Vp8FrameConfig::GetIntraFrameConfig()
```

AST · строки 21–26

```
22 Объявляет — Vp8FrameConfig frame_config = Vp8FrameConfig( BufferFlags::kUpdate, BufferFlags::kUpdate, BufferFlags::kUpdate);
24 Записывает в frame_config.packetizer_temporal_idx значение 0
25 Возвращает frame_config
```

<a id="sym-1985757"></a>

## webrtc::Vp8FrameConfig::Vp8FrameConfig

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_frame_config.h, строка 45 · prototype

```
webrtc::Vp8FrameConfig::Vp8FrameConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985758"></a>

## webrtc::Vp8FrameConfig::Vp8FrameConfig

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_frame_config.h, строка 47 · prototype

```
webrtc::Vp8FrameConfig::Vp8FrameConfig(BufferFlags last,BufferFlags golden,BufferFlags arf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985759"></a>

## webrtc::Vp8FrameConfig::Vp8FrameConfig

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_frame_config.h, строка 48 · prototype

```
webrtc::Vp8FrameConfig::Vp8FrameConfig(BufferFlags last,BufferFlags golden,BufferFlags arf,FreezeEntropy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985760"></a>

## webrtc::Vp8FrameConfig::References

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_frame_config.h, строка 55 · prototype

```
bool webrtc::Vp8FrameConfig::References(Buffer buffer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985761"></a>

## webrtc::Vp8FrameConfig::Updates

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_frame_config.h, строка 57 · prototype

```
bool webrtc::Vp8FrameConfig::Updates(Buffer buffer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985762"></a>

## webrtc::Vp8FrameConfig::IntraFrame

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_frame_config.h, строка 59 · function

```
bool webrtc::Vp8FrameConfig::IntraFrame() const
```

AST · строки 59–63

```
61 Возвращает last_buffer_flags == kUpdate && golden_buffer_flags == kUpdate && arf_buffer_flags == kUpdate
```

<a id="sym-1985763"></a>

## webrtc::Vp8FrameConfig::Vp8FrameConfig

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_frame_config.h, строка 102 · prototype

```
webrtc::Vp8FrameConfig::Vp8FrameConfig(BufferFlags last,BufferFlags golden,BufferFlags arf,bool freeze_entropy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985764"></a>

## webrtc::Vp8TemporalLayers::Vp8TemporalLayers

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_temporal_layers.h, строка 35 · prototype

```
webrtc::Vp8TemporalLayers::Vp8TemporalLayers(std::vector<std::unique_ptr<Vp8FrameBufferController>> && controllers,FecControllerOverride * fec_controller_override)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985765"></a>

## webrtc::Vp8TemporalLayers::~Vp8TemporalLayers

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_temporal_layers.h, строка 38 · prototype

```
webrtc::Vp8TemporalLayers::~Vp8TemporalLayers()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985766"></a>

## webrtc::Vp8TemporalLayers::SetQpLimits

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_temporal_layers.h, строка 40 · prototype

```
void webrtc::Vp8TemporalLayers::SetQpLimits(size_t stream_index,int min_qp,int max_qp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985767"></a>

## webrtc::Vp8TemporalLayers::StreamCount

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_temporal_layers.h, строка 42 · prototype

```
size_t webrtc::Vp8TemporalLayers::StreamCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985768"></a>

## webrtc::Vp8TemporalLayers::SupportsEncoderFrameDropping

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_temporal_layers.h, строка 44 · prototype

```
bool webrtc::Vp8TemporalLayers::SupportsEncoderFrameDropping(size_t stream_index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985769"></a>

## webrtc::Vp8TemporalLayers::OnRatesUpdated

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_temporal_layers.h, строка 46 · prototype

```
void webrtc::Vp8TemporalLayers::OnRatesUpdated(size_t stream_index,const std::vector<uint32_t> & bitrates_bps,int framerate_fps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985770"></a>

## webrtc::Vp8TemporalLayers::UpdateConfiguration

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_temporal_layers.h, строка 50 · prototype

```
Vp8EncoderConfig webrtc::Vp8TemporalLayers::UpdateConfiguration(size_t stream_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985771"></a>

## webrtc::Vp8TemporalLayers::NextFrameConfig

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_temporal_layers.h, строка 52 · prototype

```
Vp8FrameConfig webrtc::Vp8TemporalLayers::NextFrameConfig(size_t stream_index,uint32_t rtp_timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985772"></a>

## webrtc::Vp8TemporalLayers::OnEncodeDone

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_temporal_layers.h, строка 55 · prototype

```
void webrtc::Vp8TemporalLayers::OnEncodeDone(size_t stream_index,uint32_t rtp_timestamp,size_t size_bytes,bool is_keyframe,int qp,CodecSpecificInfo * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985773"></a>

## webrtc::Vp8TemporalLayers::OnFrameDropped

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_temporal_layers.h, строка 62 · prototype

```
void webrtc::Vp8TemporalLayers::OnFrameDropped(size_t stream_index,uint32_t rtp_timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985774"></a>

## webrtc::Vp8TemporalLayers::OnPacketLossRateUpdate

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_temporal_layers.h, строка 64 · prototype

```
void webrtc::Vp8TemporalLayers::OnPacketLossRateUpdate(float packet_loss_rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985775"></a>

## webrtc::Vp8TemporalLayers::OnRttUpdate

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_temporal_layers.h, строка 66 · prototype

```
void webrtc::Vp8TemporalLayers::OnRttUpdate(int64_t rtt_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985776"></a>

## webrtc::Vp8TemporalLayers::OnLossNotification

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_temporal_layers.h, строка 68 · prototype

```
void webrtc::Vp8TemporalLayers::OnLossNotification(const VideoEncoder::LossNotification & loss_notification)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985777"></a>

## webrtc::Vp8TemporalLayersFactory::~Vp8TemporalLayersFactory

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_temporal_layers_factory.h, строка 22 · prototype

```
webrtc::Vp8TemporalLayersFactory::~Vp8TemporalLayersFactory()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985778"></a>

## webrtc::Vp8TemporalLayersFactory::Clone

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_temporal_layers_factory.h, строка 24 · prototype

```
std::unique_ptr<Vp8FrameBufferControllerFactory> webrtc::Vp8TemporalLayersFactory::Clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985779"></a>

## webrtc::Vp8TemporalLayersFactory::Create

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp8_temporal_layers_factory.h, строка 26 · prototype

```
std::unique_ptr<Vp8FrameBufferController> webrtc::Vp8TemporalLayersFactory::Create(const VideoCodec & codec,const VideoEncoder::Settings & settings,FecControllerOverride * fec_controller_override)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985780"></a>

## webrtc::VP9ProfileToString

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp9_profile.h, строка 34 · prototype

```
RTC_EXPORT std::string webrtc::VP9ProfileToString(VP9Profile profile)
```

Комментарий исходника

```
Helper functions to convert VP9Profile to std::string. Returns "0" by
default.
```

<a id="sym-1985781"></a>

## webrtc::StringToVP9Profile

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp9_profile.h, строка 38 · prototype

```
absl::optional<VP9Profile> webrtc::StringToVP9Profile(const std::string & str)
```

Комментарий исходника

```
Helper functions to convert std::string to VP9Profile. Returns null if given
an invalid profile string.
```

<a id="sym-1985782"></a>

## webrtc::ParseSdpForVP9Profile

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp9_profile.h, строка 44 · prototype

```
RTC_EXPORT absl::optional<VP9Profile> webrtc::ParseSdpForVP9Profile(const SdpVideoFormat::Parameters & params)
```

Комментарий исходника

```
Parse profile that is represented as a string of single digit contained in an
SDP key-value map. A default profile(kProfile0) will be returned if the
profile key is missing. Nothing will be returned if the key is present but
the string is invalid.
```

<a id="sym-1985783"></a>

## webrtc::VP9IsSameProfile

Source/ThirdParty/WebRTC/5414/Include/api/video_codecs/vp9_profile.h, строка 49 · prototype

```
bool webrtc::VP9IsSameProfile(const SdpVideoFormat::Parameters & params1,const SdpVideoFormat::Parameters & params2)
```

Комментарий исходника

```
Returns true if the parameters have the same VP9 profile, or neither contains
VP9 profile.
```

<a id="sym-1985784"></a>

## webrtc::CreateVideoTrackSourceProxy

Source/ThirdParty/WebRTC/5414/Include/api/video_track_source_proxy_factory.h, строка 23 · prototype

```
rtc::scoped_refptr<VideoTrackSourceInterface> RTC_EXPORT webrtc::CreateVideoTrackSourceProxy(rtc::Thread * signaling_thread,rtc::Thread * worker_thread,VideoTrackSourceInterface * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985785"></a>

## webrtc::MockVoipEngine::Base

Source/ThirdParty/WebRTC/5414/Include/api/voip/test/mock_voip_engine.h, строка 106 · function

```
VoipBase & webrtc::MockVoipEngine::Base()
```

Границы Ctags · строки 106–106

```
106 Возвращает base_
```

<a id="sym-1985786"></a>

## webrtc::MockVoipEngine::Network

Source/ThirdParty/WebRTC/5414/Include/api/voip/test/mock_voip_engine.h, строка 107 · function

```
VoipNetwork & webrtc::MockVoipEngine::Network()
```

Границы Ctags · строки 107–107

```
107 Возвращает network_
```

<a id="sym-1985787"></a>

## webrtc::MockVoipEngine::Codec

Source/ThirdParty/WebRTC/5414/Include/api/voip/test/mock_voip_engine.h, строка 108 · function

```
VoipCodec & webrtc::MockVoipEngine::Codec()
```

Границы Ctags · строки 108–108

```
108 Возвращает codec_
```

<a id="sym-1985788"></a>

## webrtc::MockVoipEngine::Dtmf

Source/ThirdParty/WebRTC/5414/Include/api/voip/test/mock_voip_engine.h, строка 109 · function

```
VoipDtmf & webrtc::MockVoipEngine::Dtmf()
```

Границы Ctags · строки 109–109

```
109 Возвращает dtmf_
```

<a id="sym-1985789"></a>

## webrtc::MockVoipEngine::Statistics

Source/ThirdParty/WebRTC/5414/Include/api/voip/test/mock_voip_engine.h, строка 110 · function

```
VoipStatistics & webrtc::MockVoipEngine::Statistics()
```

Границы Ctags · строки 110–110

```
110 Возвращает statistics_
```

<a id="sym-1985790"></a>

## webrtc::MockVoipEngine::VolumeControl

Source/ThirdParty/WebRTC/5414/Include/api/voip/test/mock_voip_engine.h, строка 111 · function

```
VoipVolumeControl & webrtc::MockVoipEngine::VolumeControl()
```

Границы Ctags · строки 111–111

```
111 Возвращает volume_
```

<a id="sym-1985791"></a>

## webrtc::VoipBase::CreateChannel

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_base.h, строка 67 · prototype

```
ChannelId webrtc::VoipBase::CreateChannel(Transport * transport,absl::optional<uint32_t> local_ssrc)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985792"></a>

## webrtc::VoipBase::ReleaseChannel

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_base.h, строка 75 · prototype

```
VoipResult webrtc::VoipBase::ReleaseChannel(ChannelId channel_id)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985793"></a>

## webrtc::VoipBase::StartSend

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_base.h, строка 83 · prototype

```
VoipResult webrtc::VoipBase::StartSend(ChannelId channel_id)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985794"></a>

## webrtc::VoipBase::StopSend

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_base.h, строка 91 · prototype

```
VoipResult webrtc::VoipBase::StopSend(ChannelId channel_id)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985795"></a>

## webrtc::VoipBase::StartPlayout

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_base.h, строка 100 · prototype

```
VoipResult webrtc::VoipBase::StartPlayout(ChannelId channel_id)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985796"></a>

## webrtc::VoipBase::StopPlayout

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_base.h, строка 106 · prototype

```
VoipResult webrtc::VoipBase::StopPlayout(ChannelId channel_id)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985797"></a>

## webrtc::VoipBase::~VoipBase

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_base.h, строка 109 · prototype

```
webrtc::VoipBase::~VoipBase()
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985798"></a>

## webrtc::VoipCodec::SetSendCodec

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_codec.h, строка 35 · prototype

```
VoipResult webrtc::VoipCodec::SetSendCodec(ChannelId channel_id,int payload_type,const SdpAudioFormat & encoder_spec)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985799"></a>

## webrtc::VoipCodec::SetReceiveCodecs

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_codec.h, строка 46 · prototype

```
VoipResult webrtc::VoipCodec::SetReceiveCodecs(ChannelId channel_id,const std::map<int,SdpAudioFormat> & decoder_specs)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985800"></a>

## webrtc::VoipCodec::~VoipCodec

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_codec.h, строка 51 · prototype

```
webrtc::VoipCodec::~VoipCodec()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985801"></a>

## webrtc::VoipDtmf::RegisterTelephoneEventType

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_dtmf.h, строка 49 · prototype

```
VoipResult webrtc::VoipDtmf::RegisterTelephoneEventType(ChannelId channel_id,int rtp_payload_type,int sample_rate_hz)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985802"></a>

## webrtc::VoipDtmf::SendDtmfEvent

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_dtmf.h, строка 64 · prototype

```
VoipResult webrtc::VoipDtmf::SendDtmfEvent(ChannelId channel_id,DtmfEvent dtmf_event,int duration_ms)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985803"></a>

## webrtc::VoipDtmf::~VoipDtmf

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_dtmf.h, строка 69 · prototype

```
webrtc::VoipDtmf::~VoipDtmf()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985804"></a>

## webrtc::VoipEngine::~VoipEngine

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_engine.h, строка 72 · prototype

```
webrtc::VoipEngine::~VoipEngine()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985805"></a>

## webrtc::VoipEngine::Base

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_engine.h, строка 76 · prototype

```
VoipBase & webrtc::VoipEngine::Base()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985806"></a>

## webrtc::VoipEngine::Network

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_engine.h, строка 81 · prototype

```
VoipNetwork & webrtc::VoipEngine::Network()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985807"></a>

## webrtc::VoipEngine::Codec

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_engine.h, строка 84 · prototype

```
VoipCodec & webrtc::VoipEngine::Codec()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985808"></a>

## webrtc::VoipEngine::Dtmf

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_engine.h, строка 87 · prototype

```
VoipDtmf & webrtc::VoipEngine::Dtmf()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985809"></a>

## webrtc::VoipEngine::Statistics

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_engine.h, строка 91 · prototype

```
VoipStatistics & webrtc::VoipEngine::Statistics()
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985810"></a>

## webrtc::VoipEngine::VolumeControl

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_engine.h, строка 94 · prototype

```
VoipVolumeControl & webrtc::VoipEngine::VolumeControl()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985811"></a>

## webrtc::CreateVoipEngine

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_engine_factory.h, строка 64 · prototype

```
std::unique_ptr<VoipEngine> webrtc::CreateVoipEngine(VoipEngineConfig config)
```

Комментарий исходника

```
Creates a VoipEngine instance with provided VoipEngineConfig.
```

<a id="sym-1985812"></a>

## webrtc::VoipNetwork::ReceivedRTPPacket

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_network.h, строка 28 · prototype

```
VoipResult webrtc::VoipNetwork::ReceivedRTPPacket(ChannelId channel_id,rtc::ArrayView<const uint8_t> rtp_packet)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985813"></a>

## webrtc::VoipNetwork::ReceivedRTCPPacket

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_network.h, строка 36 · prototype

```
VoipResult webrtc::VoipNetwork::ReceivedRTCPPacket(ChannelId channel_id,rtc::ArrayView<const uint8_t> rtcp_packet)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985814"></a>

## webrtc::VoipNetwork::~VoipNetwork

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_network.h, строка 41 · prototype

```
webrtc::VoipNetwork::~VoipNetwork()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985815"></a>

## webrtc::VoipStatistics::GetIngressStatistics

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_statistics.h, строка 82 · prototype

```
VoipResult webrtc::VoipStatistics::GetIngressStatistics(ChannelId channel_id,IngressStatistics & ingress_stats)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985816"></a>

## webrtc::VoipStatistics::GetChannelStatistics

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_statistics.h, строка 89 · prototype

```
VoipResult webrtc::VoipStatistics::GetChannelStatistics(ChannelId channel_id,ChannelStatistics & channel_stats)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985817"></a>

## webrtc::VoipStatistics::~VoipStatistics

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_statistics.h, строка 93 · prototype

```
webrtc::VoipStatistics::~VoipStatistics()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985818"></a>

## webrtc::VoipVolumeControl::SetInputMuted

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_volume_control.h, строка 42 · prototype

```
VoipResult webrtc::VoipVolumeControl::SetInputMuted(ChannelId channel_id,bool enable)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985819"></a>

## webrtc::VoipVolumeControl::GetInputVolumeInfo

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_volume_control.h, строка 48 · prototype

```
VoipResult webrtc::VoipVolumeControl::GetInputVolumeInfo(ChannelId channel_id,VolumeInfo & volume_info)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985820"></a>

## webrtc::VoipVolumeControl::GetOutputVolumeInfo

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_volume_control.h, строка 55 · prototype

```
VoipResult webrtc::VoipVolumeControl::GetOutputVolumeInfo(ChannelId channel_id,VolumeInfo & volume_info)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985821"></a>

## webrtc::VoipVolumeControl::~VoipVolumeControl

Source/ThirdParty/WebRTC/5414/Include/api/voip/voip_volume_control.h, строка 59 · prototype

```
webrtc::VoipVolumeControl::~VoipVolumeControl()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985822"></a>

## webrtc::WrappingAsyncDnsResolverResult::WrappingAsyncDnsResolverResult

Source/ThirdParty/WebRTC/5414/Include/api/wrapping_async_dns_resolver.h, строка 41 · function

```
webrtc::WrappingAsyncDnsResolverResult::WrappingAsyncDnsResolverResult(WrappingAsyncDnsResolver * owner)
```

AST · строки 41–42

```
42 Инициализирует — : owner_(owner)
42 Пустое тело функции.
```

<a id="sym-1985823"></a>

## webrtc::WrappingAsyncDnsResolverResult::~WrappingAsyncDnsResolverResult

Source/ThirdParty/WebRTC/5414/Include/api/wrapping_async_dns_resolver.h, строка 43 · function

```
webrtc::WrappingAsyncDnsResolverResult::~WrappingAsyncDnsResolverResult()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1985824"></a>

## webrtc::WrappingAsyncDnsResolverResult::GetResolvedAddress

Source/ThirdParty/WebRTC/5414/Include/api/wrapping_async_dns_resolver.h, строка 47 · prototype

```
bool webrtc::WrappingAsyncDnsResolverResult::GetResolvedAddress(int family,rtc::SocketAddress * addr) const
```

Комментарий исходника

```
Note: Inline declaration not possible, since it refers to
WrappingAsyncDnsResolver.
```

<a id="sym-1985825"></a>

## webrtc::WrappingAsyncDnsResolverResult::GetError

Source/ThirdParty/WebRTC/5414/Include/api/wrapping_async_dns_resolver.h, строка 48 · prototype

```
int webrtc::WrappingAsyncDnsResolverResult::GetError() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985826"></a>

## webrtc::WrappingAsyncDnsResolver::WrappingAsyncDnsResolver

Source/ThirdParty/WebRTC/5414/Include/api/wrapping_async_dns_resolver.h, строка 57 · function

```
webrtc::WrappingAsyncDnsResolver::WrappingAsyncDnsResolver(rtc::AsyncResolverInterface * wrapped)
```

AST · строки 57–58

```
58 Инициализирует — : wrapped_(absl::WrapUnique(wrapped)), result_(this)
58 Пустое тело функции.
```

<a id="sym-1985827"></a>

## webrtc::WrappingAsyncDnsResolver::~WrappingAsyncDnsResolver

Source/ThirdParty/WebRTC/5414/Include/api/wrapping_async_dns_resolver.h, строка 60 · function

```
webrtc::WrappingAsyncDnsResolver::~WrappingAsyncDnsResolver()
```

AST · строки 60–67

```
65 Вызывает RTC_CHECK(!within_resolve_result_)
66 Вызывает wrapped_.release()->Destroy(false)
```

<a id="sym-1985828"></a>

## webrtc::WrappingAsyncDnsResolver::Start

Source/ThirdParty/WebRTC/5414/Include/api/wrapping_async_dns_resolver.h, строка 69 · function

```
void webrtc::WrappingAsyncDnsResolver::Start(const rtc::SocketAddress & addr,std::function<void ()> callback)
```

AST · строки 69–74

```
71 Вызывает RTC_DCHECK_RUN_ON(&sequence_checker_)
72 Вызывает PrepareToResolve(std::move(callback))
73 Вызывает wrapped_->Start(addr)
```

<a id="sym-1985829"></a>

## webrtc::WrappingAsyncDnsResolver::Start

Source/ThirdParty/WebRTC/5414/Include/api/wrapping_async_dns_resolver.h, строка 76 · function

```
void webrtc::WrappingAsyncDnsResolver::Start(const rtc::SocketAddress & addr,int family,std::function<void ()> callback)
```

AST · строки 76–82

```
79 Вызывает RTC_DCHECK_RUN_ON(&sequence_checker_)
80 Вызывает PrepareToResolve(std::move(callback))
81 Вызывает wrapped_->Start(addr, family)
```

<a id="sym-1985830"></a>

## webrtc::WrappingAsyncDnsResolver::result

Source/ThirdParty/WebRTC/5414/Include/api/wrapping_async_dns_resolver.h, строка 84 · function

```
const AsyncDnsResolverResult & webrtc::WrappingAsyncDnsResolver::result() const
```

Границы Ctags · строки 84–88

```
85 Вызывает RTC_DCHECK_RUN_ON(&sequence_checker_)
86 Вызывает RTC_DCHECK_EQ(State::kResolved, state_)
87 Возвращает result_
```

<a id="sym-1985831"></a>

## webrtc::WrappingAsyncDnsResolver::wrapped

Source/ThirdParty/WebRTC/5414/Include/api/wrapping_async_dns_resolver.h, строка 95 · function

```
rtc::AsyncResolverInterface * webrtc::WrappingAsyncDnsResolver::wrapped() const
```

AST · строки 95–98

```
96 Вызывает RTC_DCHECK_RUN_ON(&sequence_checker_)
97 Возвращает wrapped_.get()
```

<a id="sym-1985832"></a>

## webrtc::WrappingAsyncDnsResolver::PrepareToResolve

Source/ThirdParty/WebRTC/5414/Include/api/wrapping_async_dns_resolver.h, строка 100 · function

```
void webrtc::WrappingAsyncDnsResolver::PrepareToResolve(std::function<void ()> callback)
```

AST · строки 100–107

```
101 Вызывает RTC_DCHECK_RUN_ON(&sequence_checker_)
102 Вызывает RTC_DCHECK_EQ(State::kNotStarted, state_)
103 Записывает в state_ значение State::kStarted
104 Записывает в callback_ значение std::move(callback)
105 Вызывает wrapped_->SignalDone.connect(this, &WrappingAsyncDnsResolver::OnResolveResult)
```

<a id="sym-1985833"></a>

## webrtc::WrappingAsyncDnsResolver::OnResolveResult

Source/ThirdParty/WebRTC/5414/Include/api/wrapping_async_dns_resolver.h, строка 109 · function

```
void webrtc::WrappingAsyncDnsResolver::OnResolveResult(rtc::AsyncResolverInterface * ref)
```

AST · строки 109–117

```
110 Вызывает RTC_DCHECK_RUN_ON(&sequence_checker_)
111 Вызывает RTC_DCHECK(state_ == State::kStarted)
112 Вызывает RTC_DCHECK_EQ(ref, wrapped_.get())
113 Записывает в state_ значение State::kResolved
114 Записывает в within_resolve_result_ значение true
115 Вызывает callback_()
116 Записывает в within_resolve_result_ значение false
```

<a id="sym-1985834"></a>

## webrtc::WrappingAsyncDnsResolver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/api/wrapping_async_dns_resolver.h, строка 121 · prototype

```
std::function<void ()> callback_ webrtc::WrappingAsyncDnsResolver::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1985835"></a>

## webrtc::WrappingAsyncDnsResolver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/api/wrapping_async_dns_resolver.h, строка 123 · prototype

```
std::unique_ptr<rtc::AsyncResolverInterface> wrapped_ webrtc::WrappingAsyncDnsResolver::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1985836"></a>

## webrtc::WrappingAsyncDnsResolver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/api/wrapping_async_dns_resolver.h, строка 124 · prototype

```
State state_ webrtc::WrappingAsyncDnsResolver::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1985837"></a>

## webrtc::WrappingAsyncDnsResolver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/api/wrapping_async_dns_resolver.h, строка 125 · prototype

```
WrappingAsyncDnsResolverResult result_ webrtc::WrappingAsyncDnsResolver::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1985838"></a>

## webrtc::WrappingAsyncDnsResolver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/api/wrapping_async_dns_resolver.h, строка 126 · prototype

```
bool within_resolve_result_ webrtc::WrappingAsyncDnsResolver::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1985839"></a>

## webrtc::voe::AudioLevel::AudioLevel

Source/ThirdParty/WebRTC/5414/Include/audio/audio_level.h, строка 27 · prototype

```
webrtc::voe::AudioLevel::AudioLevel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985840"></a>

## webrtc::voe::AudioLevel::~AudioLevel

Source/ThirdParty/WebRTC/5414/Include/audio/audio_level.h, строка 28 · prototype

```
webrtc::voe::AudioLevel::~AudioLevel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985841"></a>

## webrtc::voe::AudioLevel::Reset

Source/ThirdParty/WebRTC/5414/Include/audio/audio_level.h, строка 29 · prototype

```
void webrtc::voe::AudioLevel::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985842"></a>

## webrtc::voe::AudioLevel::LevelFullRange

Source/ThirdParty/WebRTC/5414/Include/audio/audio_level.h, строка 37 · prototype

```
int16_t webrtc::voe::AudioLevel::LevelFullRange() const
```

Комментарий исходника

```
Returns the current audio level linearly [0,32767], which gets updated
every "kUpdateFrequency+1" call to ComputeLevel() based on the maximum
audio level of any audio frame, decaying by a factor of 1/4 each time
LevelFullRange() gets updated.
Called on "API thread(s)" from APIs like VoEBase::CreateChannel(),
VoEBase::StopSend().
```

<a id="sym-1985843"></a>

## webrtc::voe::AudioLevel::ResetLevelFullRange

Source/ThirdParty/WebRTC/5414/Include/audio/audio_level.h, строка 38 · prototype

```
void webrtc::voe::AudioLevel::ResetLevelFullRange()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985844"></a>

## webrtc::voe::AudioLevel::TotalEnergy

Source/ThirdParty/WebRTC/5414/Include/audio/audio_level.h, строка 51 · prototype

```
double webrtc::voe::AudioLevel::TotalEnergy() const
```

Комментарий исходника

```
See the description for "totalAudioEnergy" in the WebRTC stats spec
(https://w3c.github.io/webrtc-stats/#dom-rtcaudiohandlerstats-totalaudioenergy)
In our implementation, the total audio energy increases by the
energy-equivalent of LevelFullRange() at the time of ComputeLevel(), rather
than the energy of the samples in that specific audio frame. As a result,
we may report a higher audio energy and audio level than the spec mandates.
TODO(https://crbug.com/webrtc/10784): We should either do what the spec
says or update the spec to match our implementation. If we want to have a
decaying audio level we should probably update both the spec and the
implementation to reduce the complexity of the definition. If we want to
continue to have decaying audio we should have unittests covering the
behavior of the decay.
```

<a id="sym-1985845"></a>

## webrtc::voe::AudioLevel::TotalDuration

Source/ThirdParty/WebRTC/5414/Include/audio/audio_level.h, строка 52 · prototype

```
double webrtc::voe::AudioLevel::TotalDuration() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985846"></a>

## webrtc::voe::AudioLevel::ComputeLevel

Source/ThirdParty/WebRTC/5414/Include/audio/audio_level.h, строка 57 · prototype

```
void webrtc::voe::AudioLevel::ComputeLevel(const AudioFrame & audioFrame,double duration)
```

Комментарий исходника

```
Called on a native capture audio thread (platform dependent) from the
AudioTransport::RecordedDataIsAvailable() callback.
In Chrome, this method is called on the AudioInputDevice thread.
```

<a id="sym-1985847"></a>

## webrtc::voe::AudioLevel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/audio_level.h, строка 64 · prototype

```
int16_t abs_max_ webrtc::voe::AudioLevel::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1985848"></a>

## webrtc::voe::AudioLevel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/audio_level.h, строка 65 · prototype

```
int16_t count_ webrtc::voe::AudioLevel::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1985849"></a>

## webrtc::voe::AudioLevel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/audio_level.h, строка 66 · prototype

```
int16_t current_level_full_range_ webrtc::voe::AudioLevel::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1985850"></a>

## webrtc::voe::AudioLevel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/audio_level.h, строка 68 · prototype

```
double total_energy_ webrtc::voe::AudioLevel::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1985851"></a>

## webrtc::voe::AudioLevel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/audio_level.h, строка 69 · prototype

```
double total_duration_ webrtc::voe::AudioLevel::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1985852"></a>

## webrtc::AudioReceiveStreamImpl::AudioReceiveStreamImpl

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 49 · prototype

```
webrtc::AudioReceiveStreamImpl::AudioReceiveStreamImpl(Clock * clock,PacketRouter * packet_router,NetEqFactory * neteq_factory,const webrtc::AudioReceiveStreamInterface::Config & config,const rtc::scoped_refptr<webrtc::AudioState> & audio_state,webrtc::RtcEventLog * event_log)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985853"></a>

## webrtc::AudioReceiveStreamImpl::AudioReceiveStreamImpl

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 57 · prototype

```
webrtc::AudioReceiveStreamImpl::AudioReceiveStreamImpl(Clock * clock,PacketRouter * packet_router,const webrtc::AudioReceiveStreamInterface::Config & config,const rtc::scoped_refptr<webrtc::AudioState> & audio_state,webrtc::RtcEventLog * event_log,std::unique_ptr<voe::ChannelReceiveInterface> channel_receive)
```

Комментарий исходника

```
For unit tests, which need to supply a mock channel receive.
```

<a id="sym-1985854"></a>

## webrtc::AudioReceiveStreamImpl::AudioReceiveStreamImpl

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 65 · prototype

```
webrtc::AudioReceiveStreamImpl::AudioReceiveStreamImpl()
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1985855"></a>

## webrtc::AudioReceiveStreamImpl::AudioReceiveStreamImpl

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 66 · prototype

```
webrtc::AudioReceiveStreamImpl::AudioReceiveStreamImpl(const AudioReceiveStreamImpl &)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1985856"></a>

## webrtc::AudioReceiveStreamImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 67 · prototype

```
AudioReceiveStreamImpl & webrtc::AudioReceiveStreamImpl::operator =(const AudioReceiveStreamImpl &)
```

Явное объявление · строки 67–67

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1985857"></a>

## webrtc::AudioReceiveStreamImpl::RegisterWithTransport

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 78 · prototype

```
void webrtc::AudioReceiveStreamImpl::RegisterWithTransport(RtpStreamReceiverControllerInterface * receiver_controller)
```

Комментарий исходника

```
Called on the network thread to register/unregister with the network
transport.
```

<a id="sym-1985858"></a>

## webrtc::AudioReceiveStreamImpl::UnregisterFromTransport

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 83 · prototype

```
void webrtc::AudioReceiveStreamImpl::UnregisterFromTransport()
```

Комментарий исходника

```
If registration has previously been done (via `RegisterWithTransport`) then
`UnregisterFromTransport` must be called prior to destruction, on the
network thread.
```

<a id="sym-1985859"></a>

## webrtc::AudioReceiveStreamImpl::Start

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 86 · prototype

```
void webrtc::AudioReceiveStreamImpl::Start()
```

Комментарий исходника

```
webrtc::AudioReceiveStreamInterface implementation.
```

<a id="sym-1985860"></a>

## webrtc::AudioReceiveStreamImpl::Stop

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 87 · prototype

```
void webrtc::AudioReceiveStreamImpl::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985861"></a>

## webrtc::AudioReceiveStreamImpl::transport_cc

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 88 · prototype

```
bool webrtc::AudioReceiveStreamImpl::transport_cc() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985862"></a>

## webrtc::AudioReceiveStreamImpl::SetTransportCc

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 89 · prototype

```
void webrtc::AudioReceiveStreamImpl::SetTransportCc(bool transport_cc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985863"></a>

## webrtc::AudioReceiveStreamImpl::IsRunning

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 90 · prototype

```
bool webrtc::AudioReceiveStreamImpl::IsRunning() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985864"></a>

## webrtc::AudioReceiveStreamImpl::SetDepacketizerToDecoderFrameTransformer

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 91 · prototype

```
void webrtc::AudioReceiveStreamImpl::SetDepacketizerToDecoderFrameTransformer(rtc::scoped_refptr<webrtc::FrameTransformerInterface> frame_transformer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985865"></a>

## webrtc::AudioReceiveStreamImpl::SetDecoderMap

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 94 · prototype

```
void webrtc::AudioReceiveStreamImpl::SetDecoderMap(std::map<int,SdpAudioFormat> decoder_map)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985866"></a>

## webrtc::AudioReceiveStreamImpl::SetNackHistory

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 95 · prototype

```
void webrtc::AudioReceiveStreamImpl::SetNackHistory(int history_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985867"></a>

## webrtc::AudioReceiveStreamImpl::SetNonSenderRttMeasurement

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 96 · prototype

```
void webrtc::AudioReceiveStreamImpl::SetNonSenderRttMeasurement(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985868"></a>

## webrtc::AudioReceiveStreamImpl::SetFrameDecryptor

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 97 · prototype

```
void webrtc::AudioReceiveStreamImpl::SetFrameDecryptor(rtc::scoped_refptr<webrtc::FrameDecryptorInterface> frame_decryptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985869"></a>

## webrtc::AudioReceiveStreamImpl::SetRtpExtensions

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 99 · prototype

```
void webrtc::AudioReceiveStreamImpl::SetRtpExtensions(std::vector<RtpExtension> extensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985870"></a>

## webrtc::AudioReceiveStreamImpl::GetRtpExtensions

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 100 · prototype

```
const std::vector<RtpExtension> & webrtc::AudioReceiveStreamImpl::GetRtpExtensions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985871"></a>

## webrtc::AudioReceiveStreamImpl::GetRtpExtensionMap

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 101 · prototype

```
RtpHeaderExtensionMap webrtc::AudioReceiveStreamImpl::GetRtpExtensionMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985872"></a>

## webrtc::AudioReceiveStreamImpl::GetStats

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 103 · prototype

```
webrtc::AudioReceiveStreamInterface::Stats webrtc::AudioReceiveStreamImpl::GetStats(bool get_and_clear_legacy_stats) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985873"></a>

## webrtc::AudioReceiveStreamImpl::SetSink

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 105 · prototype

```
void webrtc::AudioReceiveStreamImpl::SetSink(AudioSinkInterface * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985874"></a>

## webrtc::AudioReceiveStreamImpl::SetGain

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 106 · prototype

```
void webrtc::AudioReceiveStreamImpl::SetGain(float gain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985875"></a>

## webrtc::AudioReceiveStreamImpl::SetBaseMinimumPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 107 · prototype

```
bool webrtc::AudioReceiveStreamImpl::SetBaseMinimumPlayoutDelayMs(int delay_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985876"></a>

## webrtc::AudioReceiveStreamImpl::GetBaseMinimumPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 108 · prototype

```
int webrtc::AudioReceiveStreamImpl::GetBaseMinimumPlayoutDelayMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985877"></a>

## webrtc::AudioReceiveStreamImpl::GetSources

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 109 · prototype

```
std::vector<webrtc::RtpSource> webrtc::AudioReceiveStreamImpl::GetSources() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985878"></a>

## webrtc::AudioReceiveStreamImpl::GetAudioFrameWithInfo

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 112 · prototype

```
AudioFrameInfo webrtc::AudioReceiveStreamImpl::GetAudioFrameWithInfo(int sample_rate_hz,AudioFrame * audio_frame)
```

Комментарий исходника

```
AudioMixer::Source
```

<a id="sym-1985879"></a>

## webrtc::AudioReceiveStreamImpl::Ssrc

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 114 · prototype

```
int webrtc::AudioReceiveStreamImpl::Ssrc() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985880"></a>

## webrtc::AudioReceiveStreamImpl::PreferredSampleRate

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 115 · prototype

```
int webrtc::AudioReceiveStreamImpl::PreferredSampleRate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985881"></a>

## webrtc::AudioReceiveStreamImpl::id

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 118 · prototype

```
uint32_t webrtc::AudioReceiveStreamImpl::id() const
```

Комментарий исходника

```
Syncable
```

<a id="sym-1985882"></a>

## webrtc::AudioReceiveStreamImpl::GetInfo

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 119 · prototype

```
absl::optional<Syncable::Info> webrtc::AudioReceiveStreamImpl::GetInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985883"></a>

## webrtc::AudioReceiveStreamImpl::GetPlayoutRtpTimestamp

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 120 · prototype

```
bool webrtc::AudioReceiveStreamImpl::GetPlayoutRtpTimestamp(uint32_t * rtp_timestamp,int64_t * time_ms) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985884"></a>

## webrtc::AudioReceiveStreamImpl::SetEstimatedPlayoutNtpTimestampMs

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 122 · prototype

```
void webrtc::AudioReceiveStreamImpl::SetEstimatedPlayoutNtpTimestampMs(int64_t ntp_timestamp_ms,int64_t time_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985885"></a>

## webrtc::AudioReceiveStreamImpl::SetMinimumPlayoutDelay

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 124 · prototype

```
bool webrtc::AudioReceiveStreamImpl::SetMinimumPlayoutDelay(int delay_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985886"></a>

## webrtc::AudioReceiveStreamImpl::AssociateSendStream

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 126 · prototype

```
void webrtc::AudioReceiveStreamImpl::AssociateSendStream(internal::AudioSendStream * send_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985887"></a>

## webrtc::AudioReceiveStreamImpl::DeliverRtcp

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 127 · prototype

```
void webrtc::AudioReceiveStreamImpl::DeliverRtcp(const uint8_t * packet,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985888"></a>

## webrtc::AudioReceiveStreamImpl::SetSyncGroup

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 129 · prototype

```
void webrtc::AudioReceiveStreamImpl::SetSyncGroup(absl::string_view sync_group)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985889"></a>

## webrtc::AudioReceiveStreamImpl::SetLocalSsrc

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 131 · prototype

```
void webrtc::AudioReceiveStreamImpl::SetLocalSsrc(uint32_t local_ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985890"></a>

## webrtc::AudioReceiveStreamImpl::local_ssrc

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 133 · prototype

```
uint32_t webrtc::AudioReceiveStreamImpl::local_ssrc() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985891"></a>

## webrtc::AudioReceiveStreamImpl::remote_ssrc

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 135 · function

```
uint32_t webrtc::AudioReceiveStreamImpl::remote_ssrc() const
```

AST · строки 135–139

```
138 Возвращает config_.rtp.remote_ssrc
```

<a id="sym-1985892"></a>

## webrtc::AudioReceiveStreamImpl::sync_group

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 143 · prototype

```
const std::string & webrtc::AudioReceiveStreamImpl::sync_group() const
```

Комментарий исходника

```
Returns a reference to the currently set sync group of the stream.
Must be called on the packet delivery thread.
```

<a id="sym-1985893"></a>

## webrtc::AudioReceiveStreamImpl::GetAssociatedSendStreamForTesting

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 145 · prototype

```
const AudioSendStream * webrtc::AudioReceiveStreamImpl::GetAssociatedSendStreamForTesting() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985894"></a>

## webrtc::AudioReceiveStreamImpl::ReconfigureForTesting

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 148 · prototype

```
void webrtc::AudioReceiveStreamImpl::ReconfigureForTesting(const webrtc::AudioReceiveStreamInterface::Config & config)
```

Комментарий исходника

```
TODO(tommi): Remove this method.
```

<a id="sym-1985895"></a>

## webrtc::AudioReceiveStreamImpl::audio_state

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 152 · prototype

```
internal::AudioState * webrtc::AudioReceiveStreamImpl::audio_state() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985896"></a>

## webrtc::AudioReceiveStreamImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 168 · prototype

```
AudioSendStream * associated_send_stream_ webrtc::AudioReceiveStreamImpl::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1985897"></a>

## webrtc::AudioReceiveStreamImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 170 · prototype

```
bool playing_ webrtc::AudioReceiveStreamImpl::RTC_GUARDED_BY(worker_thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1985898"></a>

## webrtc::AudioReceiveStreamImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/audio_receive_stream.h, строка 173 · prototype

```
std::unique_ptr<RtpStreamReceiverInterface> rtp_stream_receiver_ webrtc::AudioReceiveStreamImpl::RTC_GUARDED_BY(packet_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1985899"></a>

## webrtc::AudioAllocationConfig::Parser

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 52 · prototype

```
std::unique_ptr<StructParametersParser> webrtc::AudioAllocationConfig::Parser()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985900"></a>

## webrtc::AudioAllocationConfig::AudioAllocationConfig

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 53 · prototype

```
webrtc::AudioAllocationConfig::AudioAllocationConfig(const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985901"></a>

## webrtc::internal::AudioSendStream::AudioSendStream

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 61 · prototype

```
webrtc::internal::AudioSendStream::AudioSendStream(Clock * clock,const webrtc::AudioSendStream::Config & config,const rtc::scoped_refptr<webrtc::AudioState> & audio_state,TaskQueueFactory * task_queue_factory,RtpTransportControllerSendInterface * rtp_transport,BitrateAllocatorInterface * bitrate_allocator,RtcEventLog * event_log,RtcpRttStats * rtcp_rtt_stats,const absl::optional<RtpState> & suspended_rtp_state,const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985902"></a>

## webrtc::internal::AudioSendStream::AudioSendStream

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 72 · prototype

```
webrtc::internal::AudioSendStream::AudioSendStream(Clock * clock,const webrtc::AudioSendStream::Config & config,const rtc::scoped_refptr<webrtc::AudioState> & audio_state,TaskQueueFactory * task_queue_factory,RtpTransportControllerSendInterface * rtp_transport,BitrateAllocatorInterface * bitrate_allocator,RtcEventLog * event_log,const absl::optional<RtpState> & suspended_rtp_state,std::unique_ptr<voe::ChannelSendInterface> channel_send,const FieldTrialsView & field_trials)
```

Комментарий исходника

```
For unit tests, which need to supply a mock ChannelSend.
```

<a id="sym-1985903"></a>

## webrtc::internal::AudioSendStream::AudioSendStream

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 83 · prototype

```
webrtc::internal::AudioSendStream::AudioSendStream()
```

Явное объявление · строки 83–83

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1985904"></a>

## webrtc::internal::AudioSendStream::AudioSendStream

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 84 · prototype

```
webrtc::internal::AudioSendStream::AudioSendStream(const AudioSendStream &)
```

Явное объявление · строки 84–84

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1985905"></a>

## webrtc::internal::AudioSendStream::operator =

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 85 · prototype

```
AudioSendStream & webrtc::internal::AudioSendStream::operator =(const AudioSendStream &)
```

Явное объявление · строки 85–85

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1985906"></a>

## webrtc::internal::AudioSendStream::GetConfig

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 90 · prototype

```
const webrtc::AudioSendStream::Config & webrtc::internal::AudioSendStream::GetConfig() const
```

Комментарий исходника

```
webrtc::AudioSendStream implementation.
```

<a id="sym-1985907"></a>

## webrtc::internal::AudioSendStream::Reconfigure

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 91 · prototype

```
void webrtc::internal::AudioSendStream::Reconfigure(const webrtc::AudioSendStream::Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985908"></a>

## webrtc::internal::AudioSendStream::Start

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 92 · prototype

```
void webrtc::internal::AudioSendStream::Start()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985909"></a>

## webrtc::internal::AudioSendStream::Stop

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 93 · prototype

```
void webrtc::internal::AudioSendStream::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985910"></a>

## webrtc::internal::AudioSendStream::SendAudioData

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 94 · prototype

```
void webrtc::internal::AudioSendStream::SendAudioData(std::unique_ptr<AudioFrame> audio_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985911"></a>

## webrtc::internal::AudioSendStream::SendTelephoneEvent

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 95 · prototype

```
bool webrtc::internal::AudioSendStream::SendTelephoneEvent(int payload_type,int payload_frequency,int event,int duration_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985912"></a>

## webrtc::internal::AudioSendStream::SetMuted

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 99 · prototype

```
void webrtc::internal::AudioSendStream::SetMuted(bool muted)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985913"></a>

## webrtc::internal::AudioSendStream::GetStats

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 100 · prototype

```
webrtc::AudioSendStream::Stats webrtc::internal::AudioSendStream::GetStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985914"></a>

## webrtc::internal::AudioSendStream::GetStats

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 101 · prototype

```
webrtc::AudioSendStream::Stats webrtc::internal::AudioSendStream::GetStats(bool has_remote_tracks) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985915"></a>

## webrtc::internal::AudioSendStream::DeliverRtcp

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 104 · prototype

```
void webrtc::internal::AudioSendStream::DeliverRtcp(const uint8_t * packet,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985916"></a>

## webrtc::internal::AudioSendStream::OnBitrateUpdated

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 107 · prototype

```
uint32_t webrtc::internal::AudioSendStream::OnBitrateUpdated(BitrateAllocationUpdate update)
```

Комментарий исходника

```
Implements BitrateAllocatorObserver.
```

<a id="sym-1985917"></a>

## webrtc::internal::AudioSendStream::SetTransportOverhead

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 109 · prototype

```
void webrtc::internal::AudioSendStream::SetTransportOverhead(int transport_overhead_per_packet_bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985918"></a>

## webrtc::internal::AudioSendStream::GetRtpState

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 111 · prototype

```
RtpState webrtc::internal::AudioSendStream::GetRtpState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985919"></a>

## webrtc::internal::AudioSendStream::GetChannel

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 112 · prototype

```
const voe::ChannelSendInterface * webrtc::internal::AudioSendStream::GetChannel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985920"></a>

## webrtc::internal::AudioSendStream::TestOnlyGetPerPacketOverheadBytes

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 115 · prototype

```
size_t webrtc::internal::AudioSendStream::TestOnlyGetPerPacketOverheadBytes() const
```

Комментарий исходника

```
Returns combined per-packet overhead.
```

<a id="sym-1985921"></a>

## webrtc::internal::AudioSendStream::audio_state

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 126 · prototype

```
internal::AudioState * webrtc::internal::AudioSendStream::audio_state()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985922"></a>

## webrtc::internal::AudioSendStream::audio_state

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 127 · prototype

```
const internal::AudioState * webrtc::internal::AudioSendStream::audio_state() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1985923"></a>

## webrtc::internal::AudioSendStream::StoreEncoderProperties

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 129 · prototype

```
void webrtc::internal::AudioSendStream::StoreEncoderProperties(int sample_rate_hz,size_t num_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985924"></a>

## webrtc::internal::AudioSendStream::ConfigureStream

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 132 · prototype

```
void webrtc::internal::AudioSendStream::ConfigureStream(const Config & new_config,bool first_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985925"></a>

## webrtc::internal::AudioSendStream::SetupSendCodec

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 134 · prototype

```
bool webrtc::internal::AudioSendStream::SetupSendCodec(const Config & new_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985926"></a>

## webrtc::internal::AudioSendStream::ReconfigureSendCodec

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 136 · prototype

```
bool webrtc::internal::AudioSendStream::ReconfigureSendCodec(const Config & new_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985927"></a>

## webrtc::internal::AudioSendStream::ReconfigureANA

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 138 · prototype

```
void webrtc::internal::AudioSendStream::ReconfigureANA(const Config & new_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985928"></a>

## webrtc::internal::AudioSendStream::ReconfigureCNG

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 140 · prototype

```
void webrtc::internal::AudioSendStream::ReconfigureCNG(const Config & new_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985929"></a>

## webrtc::internal::AudioSendStream::ReconfigureBitrateObserver

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 142 · prototype

```
void webrtc::internal::AudioSendStream::ReconfigureBitrateObserver(const Config & new_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985930"></a>

## webrtc::internal::AudioSendStream::ConfigureBitrateObserver

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 145 · prototype

```
void webrtc::internal::AudioSendStream::ConfigureBitrateObserver()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985931"></a>

## webrtc::internal::AudioSendStream::RemoveBitrateObserver

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 146 · prototype

```
void webrtc::internal::AudioSendStream::RemoveBitrateObserver()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985932"></a>

## webrtc::internal::AudioSendStream::GetMinMaxBitrateConstraints

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 150 · prototype

```
absl::optional<TargetAudioBitrateConstraints> webrtc::internal::AudioSendStream::GetMinMaxBitrateConstraints() const
```

Комментарий исходника

```
Returns bitrate constraints, maybe including overhead when enabled by
field trial.
```

<a id="sym-1985933"></a>

## webrtc::internal::AudioSendStream::UpdateOverheadForEncoder

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 155 · prototype

```
void webrtc::internal::AudioSendStream::UpdateOverheadForEncoder()
```

Комментарий исходника

```
Sets per-packet overhead on encoded (for ANA) based on current known values
of transport and packetization overheads.
```

<a id="sym-1985934"></a>

## webrtc::internal::AudioSendStream::GetPerPacketOverheadBytes

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 159 · prototype

```
size_t webrtc::internal::AudioSendStream::GetPerPacketOverheadBytes() const
```

Комментарий исходника

```
Returns combined per-packet overhead.
```

<a id="sym-1985935"></a>

## webrtc::internal::AudioSendStream::RegisterCngPayloadType

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 162 · prototype

```
void webrtc::internal::AudioSendStream::RegisterCngPayloadType(int payload_type,int clockrate_hz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985936"></a>

## webrtc::internal::AudioSendStream::UpdateCachedTargetAudioBitrateConstraints

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 165 · prototype

```
void webrtc::internal::AudioSendStream::UpdateCachedTargetAudioBitrateConstraints()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985937"></a>

## webrtc::internal::AudioSendStream::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 182 · prototype

```
webrtc::AudioSendStream::Config config_ webrtc::internal::AudioSendStream::RTC_GUARDED_BY(worker_thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1985938"></a>

## webrtc::internal::AudioSendStream::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 188 · prototype

```
int encoder_sample_rate_hz_ webrtc::internal::AudioSendStream::RTC_GUARDED_BY(worker_thread_checker_)
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985939"></a>

## webrtc::internal::AudioSendStream::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 189 · prototype

```
size_t encoder_num_channels_ webrtc::internal::AudioSendStream::RTC_GUARDED_BY(worker_thread_checker_)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985940"></a>

## webrtc::internal::AudioSendStream::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 190 · prototype

```
bool sending_ webrtc::internal::AudioSendStream::RTC_GUARDED_BY(worker_thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1985941"></a>

## webrtc::internal::AudioSendStream::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 194 · prototype

```
webrtc::voe::AudioLevel audio_level_ webrtc::internal::AudioSendStream::RTC_GUARDED_BY(audio_level_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Keeps track of audio level, total audio energy and total samples duration.
https://w3c.github.io/webrtc-stats/#dom-rtcaudiohandlerstats-totalaudioenergy
```

<a id="sym-1985942"></a>

## webrtc::internal::AudioSendStream::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 197 · prototype

```
BitrateAllocatorInterface * const bitrate_allocator_ webrtc::internal::AudioSendStream::RTC_GUARDED_BY(rtp_transport_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1985943"></a>

## webrtc::internal::AudioSendStream::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 200 · prototype

```
absl::optional<AudioSendStream::TargetAudioBitrateConstraints> cached_constraints_ webrtc::internal::AudioSendStream::RTC_GUARDED_BY(rtp_transport_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1985944"></a>

## webrtc::internal::AudioSendStream::FindExtensionIds

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 218 · prototype

```
ExtensionIds webrtc::internal::AudioSendStream::FindExtensionIds(const std::vector<RtpExtension> & extensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985945"></a>

## webrtc::internal::AudioSendStream::TransportSeqNumId

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 220 · prototype

```
int webrtc::internal::AudioSendStream::TransportSeqNumId(const Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985946"></a>

## webrtc::internal::AudioSendStream::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 223 · prototype

```
size_t overhead_per_packet_ webrtc::internal::AudioSendStream::RTC_GUARDED_BY(overhead_per_packet_lock_)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985947"></a>

## webrtc::internal::AudioSendStream::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 227 · prototype

```
size_t transport_overhead_per_packet_bytes_ webrtc::internal::AudioSendStream::RTC_GUARDED_BY(overhead_per_packet_lock_)
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985948"></a>

## webrtc::internal::AudioSendStream::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 229 · prototype

```
bool registered_with_allocator_ webrtc::internal::AudioSendStream::RTC_GUARDED_BY(worker_thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1985949"></a>

## webrtc::internal::AudioSendStream::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 231 · prototype

```
size_t total_packet_overhead_bytes_ webrtc::internal::AudioSendStream::RTC_GUARDED_BY(worker_thread_checker_)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985950"></a>

## webrtc::internal::AudioSendStream::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/audio_send_stream.h, строка 234 · prototype

```
absl::optional<std::pair<TimeDelta,TimeDelta>> frame_length_range_ webrtc::internal::AudioSendStream::RTC_GUARDED_BY(worker_thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1985951"></a>

## webrtc::internal::AudioState::AudioState

Source/ThirdParty/WebRTC/5414/Include/audio/audio_state.h, строка 34 · prototype

```
webrtc::internal::AudioState::AudioState(const AudioState::Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985952"></a>

## webrtc::internal::AudioState::AudioState

Source/ThirdParty/WebRTC/5414/Include/audio/audio_state.h, строка 36 · prototype

```
webrtc::internal::AudioState::AudioState()
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1985953"></a>

## webrtc::internal::AudioState::AudioState

Source/ThirdParty/WebRTC/5414/Include/audio/audio_state.h, строка 37 · prototype

```
webrtc::internal::AudioState::AudioState(const AudioState &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1985954"></a>

## webrtc::internal::AudioState::operator =

Source/ThirdParty/WebRTC/5414/Include/audio/audio_state.h, строка 38 · prototype

```
AudioState & webrtc::internal::AudioState::operator =(const AudioState &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1985955"></a>

## webrtc::internal::AudioState::audio_processing

Source/ThirdParty/WebRTC/5414/Include/audio/audio_state.h, строка 42 · prototype

```
AudioProcessing * webrtc::internal::AudioState::audio_processing()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985956"></a>

## webrtc::internal::AudioState::audio_transport

Source/ThirdParty/WebRTC/5414/Include/audio/audio_state.h, строка 43 · prototype

```
AudioTransport * webrtc::internal::AudioState::audio_transport()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985957"></a>

## webrtc::internal::AudioState::SetPlayout

Source/ThirdParty/WebRTC/5414/Include/audio/audio_state.h, строка 45 · prototype

```
void webrtc::internal::AudioState::SetPlayout(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985958"></a>

## webrtc::internal::AudioState::SetRecording

Source/ThirdParty/WebRTC/5414/Include/audio/audio_state.h, строка 46 · prototype

```
void webrtc::internal::AudioState::SetRecording(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985959"></a>

## webrtc::internal::AudioState::SetStereoChannelSwapping

Source/ThirdParty/WebRTC/5414/Include/audio/audio_state.h, строка 48 · prototype

```
void webrtc::internal::AudioState::SetStereoChannelSwapping(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985960"></a>

## webrtc::internal::AudioState::audio_device_module

Source/ThirdParty/WebRTC/5414/Include/audio/audio_state.h, строка 50 · function

```
AudioDeviceModule * webrtc::internal::AudioState::audio_device_module()
```

AST · строки 50–53

```
51 Вызывает RTC_DCHECK(config_.audio_device_module)
52 Возвращает config_.audio_device_module.get()
```

<a id="sym-1985961"></a>

## webrtc::internal::AudioState::AddReceivingStream

Source/ThirdParty/WebRTC/5414/Include/audio/audio_state.h, строка 55 · prototype

```
void webrtc::internal::AudioState::AddReceivingStream(webrtc::AudioReceiveStreamInterface * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985962"></a>

## webrtc::internal::AudioState::RemoveReceivingStream

Source/ThirdParty/WebRTC/5414/Include/audio/audio_state.h, строка 56 · prototype

```
void webrtc::internal::AudioState::RemoveReceivingStream(webrtc::AudioReceiveStreamInterface * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985963"></a>

## webrtc::internal::AudioState::AddSendingStream

Source/ThirdParty/WebRTC/5414/Include/audio/audio_state.h, строка 58 · prototype

```
void webrtc::internal::AudioState::AddSendingStream(webrtc::AudioSendStream * stream,int sample_rate_hz,size_t num_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985964"></a>

## webrtc::internal::AudioState::RemoveSendingStream

Source/ThirdParty/WebRTC/5414/Include/audio/audio_state.h, строка 61 · prototype

```
void webrtc::internal::AudioState::RemoveSendingStream(webrtc::AudioSendStream * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985965"></a>

## webrtc::internal::AudioState::UpdateAudioTransportWithSendingStreams

Source/ThirdParty/WebRTC/5414/Include/audio/audio_state.h, строка 64 · prototype

```
void webrtc::internal::AudioState::UpdateAudioTransportWithSendingStreams()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985966"></a>

## webrtc::internal::AudioState::UpdateNullAudioPollerState

Source/ThirdParty/WebRTC/5414/Include/audio/audio_state.h, строка 65 · prototype

```
void webrtc::internal::AudioState::UpdateNullAudioPollerState()
```

Реализация для этой записи пока не установлена.

<a id="sym-1985967"></a>

## webrtc::AudioTransportImpl::AudioTransportImpl

Source/ThirdParty/WebRTC/5414/Include/audio/audio_transport_impl.h, строка 32 · prototype

```
webrtc::AudioTransportImpl::AudioTransportImpl(AudioMixer * mixer,AudioProcessing * audio_processing,AsyncAudioProcessing::Factory * async_audio_processing_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985968"></a>

## webrtc::AudioTransportImpl::AudioTransportImpl

Source/ThirdParty/WebRTC/5414/Include/audio/audio_transport_impl.h, строка 37 · prototype

```
webrtc::AudioTransportImpl::AudioTransportImpl()
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1985969"></a>

## webrtc::AudioTransportImpl::AudioTransportImpl

Source/ThirdParty/WebRTC/5414/Include/audio/audio_transport_impl.h, строка 38 · prototype

```
webrtc::AudioTransportImpl::AudioTransportImpl(const AudioTransportImpl &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1985970"></a>

## webrtc::AudioTransportImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/audio/audio_transport_impl.h, строка 39 · prototype

```
AudioTransportImpl & webrtc::AudioTransportImpl::operator =(const AudioTransportImpl &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1985971"></a>

## webrtc::AudioTransportImpl::RecordedDataIsAvailable

Source/ThirdParty/WebRTC/5414/Include/audio/audio_transport_impl.h, строка 44 · prototype

```
int32_t webrtc::AudioTransportImpl::RecordedDataIsAvailable(const void * audioSamples,size_t nSamples,size_t nBytesPerSample,size_t nChannels,uint32_t samplesPerSec,uint32_t totalDelayMS,int32_t clockDrift,uint32_t currentMicLevel,bool keyPressed,uint32_t & newMicLevel)
```

Комментарий исходника

```
TODO(bugs.webrtc.org/13620) Deprecate this function
```

<a id="sym-1985972"></a>

## webrtc::AudioTransportImpl::RecordedDataIsAvailable

Source/ThirdParty/WebRTC/5414/Include/audio/audio_transport_impl.h, строка 55 · prototype

```
int32_t webrtc::AudioTransportImpl::RecordedDataIsAvailable(const void * audioSamples,size_t nSamples,size_t nBytesPerSample,size_t nChannels,uint32_t samplesPerSec,uint32_t totalDelayMS,int32_t clockDrift,uint32_t currentMicLevel,bool keyPressed,uint32_t & newMicLevel,int64_t estimated_capture_time_ns)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985973"></a>

## webrtc::AudioTransportImpl::NeedMorePlayData

Source/ThirdParty/WebRTC/5414/Include/audio/audio_transport_impl.h, строка 67 · prototype

```
int32_t webrtc::AudioTransportImpl::NeedMorePlayData(size_t nSamples,size_t nBytesPerSample,size_t nChannels,uint32_t samplesPerSec,void * audioSamples,size_t & nSamplesOut,int64_t * elapsed_time_ms,int64_t * ntp_time_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985974"></a>

## webrtc::AudioTransportImpl::PullRenderData

Source/ThirdParty/WebRTC/5414/Include/audio/audio_transport_impl.h, строка 76 · prototype

```
void webrtc::AudioTransportImpl::PullRenderData(int bits_per_sample,int sample_rate,size_t number_of_channels,size_t number_of_frames,void * audio_data,int64_t * elapsed_time_ms,int64_t * ntp_time_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985975"></a>

## webrtc::AudioTransportImpl::UpdateAudioSenders

Source/ThirdParty/WebRTC/5414/Include/audio/audio_transport_impl.h, строка 84 · prototype

```
void webrtc::AudioTransportImpl::UpdateAudioSenders(std::vector<AudioSender * > senders,int send_sample_rate_hz,size_t send_num_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985976"></a>

## webrtc::AudioTransportImpl::SetStereoChannelSwapping

Source/ThirdParty/WebRTC/5414/Include/audio/audio_transport_impl.h, строка 87 · prototype

```
void webrtc::AudioTransportImpl::SetStereoChannelSwapping(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985977"></a>

## webrtc::AudioTransportImpl::SendProcessedData

Source/ThirdParty/WebRTC/5414/Include/audio/audio_transport_impl.h, строка 90 · prototype

```
void webrtc::AudioTransportImpl::SendProcessedData(std::unique_ptr<AudioFrame> audio_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1985978"></a>

## webrtc::AudioTransportImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/audio_transport_impl.h, строка 101 · prototype

```
std::vector<AudioSender * > audio_senders_ webrtc::AudioTransportImpl::RTC_GUARDED_BY(capture_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1985979"></a>

## webrtc::AudioTransportImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/audio_transport_impl.h, строка 102 · prototype

```
int send_sample_rate_hz_ webrtc::AudioTransportImpl::RTC_GUARDED_BY(capture_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1985980"></a>

## webrtc::AudioTransportImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/audio_transport_impl.h, строка 103 · prototype

```
size_t send_num_channels_ webrtc::AudioTransportImpl::RTC_GUARDED_BY(capture_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1985981"></a>

## webrtc::AudioTransportImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/audio/audio_transport_impl.h, строка 104 · prototype

```
bool swap_stereo_channels_ webrtc::AudioTransportImpl::RTC_GUARDED_BY(capture_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1985982"></a>

## webrtc::voe::ChannelReceiveInterface::~ChannelReceiveInterface

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 90 · prototype

```
webrtc::voe::ChannelReceiveInterface::~ChannelReceiveInterface()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1985983"></a>

## webrtc::voe::ChannelReceiveInterface::SetSink

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 92 · prototype

```
void webrtc::voe::ChannelReceiveInterface::SetSink(AudioSinkInterface * sink)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985984"></a>

## webrtc::voe::ChannelReceiveInterface::SetReceiveCodecs

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 94 · prototype

```
void webrtc::voe::ChannelReceiveInterface::SetReceiveCodecs(const std::map<int,SdpAudioFormat> & codecs)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985985"></a>

## webrtc::voe::ChannelReceiveInterface::StartPlayout

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 97 · prototype

```
void webrtc::voe::ChannelReceiveInterface::StartPlayout()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985986"></a>

## webrtc::voe::ChannelReceiveInterface::StopPlayout

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 98 · prototype

```
void webrtc::voe::ChannelReceiveInterface::StopPlayout()
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985987"></a>

## webrtc::voe::ChannelReceiveInterface::GetReceiveCodec

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 101 · prototype

```
absl::optional<std::pair<int,SdpAudioFormat>> webrtc::voe::ChannelReceiveInterface::GetReceiveCodec() const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985988"></a>

## webrtc::voe::ChannelReceiveInterface::ReceivedRTCPPacket

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 104 · prototype

```
void webrtc::voe::ChannelReceiveInterface::ReceivedRTCPPacket(const uint8_t * data,size_t length)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985989"></a>

## webrtc::voe::ChannelReceiveInterface::SetChannelOutputVolumeScaling

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 106 · prototype

```
void webrtc::voe::ChannelReceiveInterface::SetChannelOutputVolumeScaling(float scaling)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985990"></a>

## webrtc::voe::ChannelReceiveInterface::GetSpeechOutputLevelFullRange

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 107 · prototype

```
int webrtc::voe::ChannelReceiveInterface::GetSpeechOutputLevelFullRange() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985991"></a>

## webrtc::voe::ChannelReceiveInterface::GetTotalOutputEnergy

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 110 · prototype

```
double webrtc::voe::ChannelReceiveInterface::GetTotalOutputEnergy() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985992"></a>

## webrtc::voe::ChannelReceiveInterface::GetTotalOutputDuration

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 111 · prototype

```
double webrtc::voe::ChannelReceiveInterface::GetTotalOutputDuration() const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985993"></a>

## webrtc::voe::ChannelReceiveInterface::GetNetworkStatistics

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 114 · prototype

```
NetworkStatistics webrtc::voe::ChannelReceiveInterface::GetNetworkStatistics(bool get_and_clear_legacy_stats) const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985994"></a>

## webrtc::voe::ChannelReceiveInterface::GetDecodingCallStatistics

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 116 · prototype

```
AudioDecodingCallStats webrtc::voe::ChannelReceiveInterface::GetDecodingCallStatistics() const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985995"></a>

## webrtc::voe::ChannelReceiveInterface::GetDelayEstimate

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 119 · prototype

```
uint32_t webrtc::voe::ChannelReceiveInterface::GetDelayEstimate() const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985996"></a>

## webrtc::voe::ChannelReceiveInterface::SetMinimumPlayoutDelay

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 120 · prototype

```
bool webrtc::voe::ChannelReceiveInterface::SetMinimumPlayoutDelay(int delay_ms)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985997"></a>

## webrtc::voe::ChannelReceiveInterface::GetPlayoutRtpTimestamp

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 121 · prototype

```
bool webrtc::voe::ChannelReceiveInterface::GetPlayoutRtpTimestamp(uint32_t * rtp_timestamp,int64_t * time_ms) const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985998"></a>

## webrtc::voe::ChannelReceiveInterface::SetEstimatedPlayoutNtpTimestampMs

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 123 · prototype

```
void webrtc::voe::ChannelReceiveInterface::SetEstimatedPlayoutNtpTimestampMs(int64_t ntp_timestamp_ms,int64_t time_ms)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1985999"></a>

## webrtc::voe::ChannelReceiveInterface::GetCurrentEstimatedPlayoutNtpTimestampMs

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 125 · prototype

```
absl::optional<int64_t> webrtc::voe::ChannelReceiveInterface::GetCurrentEstimatedPlayoutNtpTimestampMs(int64_t now_ms) const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1986000"></a>

## webrtc::voe::ChannelReceiveInterface::SetBaseMinimumPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/audio/channel_receive.h, строка 131 · prototype

```
bool webrtc::voe::ChannelReceiveInterface::SetBaseMinimumPlayoutDelayMs(int delay_ms)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

