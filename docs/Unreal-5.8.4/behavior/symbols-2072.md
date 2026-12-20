# Записи 2071001–2072000

[По модулям](README.md) · [Предыдущий том](symbols-2071.md) · [Следующий том](symbols-2073.md)

<a id="sym-2071001"></a>

## absl::AbslStringify

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 479 · function

```
void absl::AbslStringify(Sink & sink,CivilDay c)
```

AST · строки 479–481

```
480 Вызывает sink.Append(FormatCivilTime(c))
```

<a id="sym-2071002"></a>

## absl::AbslStringify

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 483 · function

```
void absl::AbslStringify(Sink & sink,CivilMonth c)
```

AST · строки 483–485

```
484 Вызывает sink.Append(FormatCivilTime(c))
```

<a id="sym-2071003"></a>

## absl::AbslStringify

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 487 · function

```
void absl::AbslStringify(Sink & sink,CivilYear c)
```

AST · строки 487–489

```
488 Вызывает sink.Append(FormatCivilTime(c))
```

<a id="sym-2071004"></a>

## absl::ParseCivilTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 515 · prototype

```
bool absl::ParseCivilTime(absl::string_view s,CivilSecond * c)
```

Комментарий исходника

```
absl::ParseCivilTime()

Parses a civil-time value from the specified `absl::string_view` into the
passed output parameter. Returns `true` upon successful parsing.

The expected form of the input string is as follows:

Type        | Format
---------------------------------
CivilSecond | YYYY-MM-DDTHH:MM:SS
CivilMinute | YYYY-MM-DDTHH:MM
CivilHour   | YYYY-MM-DDTHH
CivilDay    | YYYY-MM-DD
CivilMonth  | YYYY-MM
CivilYear   | YYYY

Example:

absl::CivilDay d;
bool ok = absl::ParseCivilTime("2018-01-02", &d); // OK

Note that parsing will fail if the string's format does not match the
expected type exactly. `ParseLenientCivilTime()` below is more lenient.
```

<a id="sym-2071005"></a>

## absl::ParseCivilTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 516 · prototype

```
bool absl::ParseCivilTime(absl::string_view s,CivilMinute * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071006"></a>

## absl::ParseCivilTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 517 · prototype

```
bool absl::ParseCivilTime(absl::string_view s,CivilHour * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071007"></a>

## absl::ParseCivilTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 518 · prototype

```
bool absl::ParseCivilTime(absl::string_view s,CivilDay * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071008"></a>

## absl::ParseCivilTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 519 · prototype

```
bool absl::ParseCivilTime(absl::string_view s,CivilMonth * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071009"></a>

## absl::ParseCivilTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 520 · prototype

```
bool absl::ParseCivilTime(absl::string_view s,CivilYear * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071010"></a>

## absl::ParseLenientCivilTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 535 · prototype

```
bool absl::ParseLenientCivilTime(absl::string_view s,CivilSecond * c)
```

Комментарий исходника

```
ParseLenientCivilTime()

Parses any of the formats accepted by `absl::ParseCivilTime()`, but is more
lenient if the format of the string does not exactly match the associated
type.

Example:

absl::CivilDay d;
bool ok = absl::ParseLenientCivilTime("1969-07-20", &d); // OK
ok = absl::ParseLenientCivilTime("1969-07-20T10", &d);   // OK: T10 floored
ok = absl::ParseLenientCivilTime("1969-07", &d);   // OK: day defaults to 1
```

<a id="sym-2071011"></a>

## absl::ParseLenientCivilTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 536 · prototype

```
bool absl::ParseLenientCivilTime(absl::string_view s,CivilMinute * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071012"></a>

## absl::ParseLenientCivilTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 537 · prototype

```
bool absl::ParseLenientCivilTime(absl::string_view s,CivilHour * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071013"></a>

## absl::ParseLenientCivilTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 538 · prototype

```
bool absl::ParseLenientCivilTime(absl::string_view s,CivilDay * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071014"></a>

## absl::ParseLenientCivilTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 539 · prototype

```
bool absl::ParseLenientCivilTime(absl::string_view s,CivilMonth * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071015"></a>

## absl::ParseLenientCivilTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 540 · prototype

```
bool absl::ParseLenientCivilTime(absl::string_view s,CivilYear * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071016"></a>

## absl::time_internal::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 554 · prototype

```
std::ostream & absl::time_internal::operator <<(std::ostream & os,CivilYear y)
```

Комментарий исходника

```
Streaming Operators

Each civil-time type may be sent to an output stream using operator<<().
The result matches the string produced by `FormatCivilTime()`.

Example:

absl::CivilDay d = absl::CivilDay(1969, 7, 20);
std::cout << "Date is: " << d << "\n";
```

<a id="sym-2071017"></a>

## absl::time_internal::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 555 · prototype

```
std::ostream & absl::time_internal::operator <<(std::ostream & os,CivilMonth m)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071018"></a>

## absl::time_internal::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 556 · prototype

```
std::ostream & absl::time_internal::operator <<(std::ostream & os,CivilDay d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071019"></a>

## absl::time_internal::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 557 · prototype

```
std::ostream & absl::time_internal::operator <<(std::ostream & os,CivilHour h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071020"></a>

## absl::time_internal::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 558 · prototype

```
std::ostream & absl::time_internal::operator <<(std::ostream & os,CivilMinute m)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071021"></a>

## absl::time_internal::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 559 · prototype

```
std::ostream & absl::time_internal::operator <<(std::ostream & os,CivilSecond s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071022"></a>

## absl::time_internal::AbslParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 566 · prototype

```
bool absl::time_internal::AbslParseFlag(absl::string_view s,CivilSecond * c,std::string * error)
```

Комментарий исходника

```
AbslParseFlag()

Parses the command-line flag string representation `s` into a civil-time
value. Flags must be specified in a format that is valid for
`absl::ParseLenientCivilTime()`.
```

<a id="sym-2071023"></a>

## absl::time_internal::AbslParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 567 · prototype

```
bool absl::time_internal::AbslParseFlag(absl::string_view s,CivilMinute * c,std::string * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071024"></a>

## absl::time_internal::AbslParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 568 · prototype

```
bool absl::time_internal::AbslParseFlag(absl::string_view s,CivilHour * c,std::string * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071025"></a>

## absl::time_internal::AbslParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 569 · prototype

```
bool absl::time_internal::AbslParseFlag(absl::string_view s,CivilDay * c,std::string * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071026"></a>

## absl::time_internal::AbslParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 570 · prototype

```
bool absl::time_internal::AbslParseFlag(absl::string_view s,CivilMonth * c,std::string * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071027"></a>

## absl::time_internal::AbslParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 571 · prototype

```
bool absl::time_internal::AbslParseFlag(absl::string_view s,CivilYear * c,std::string * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071028"></a>

## absl::time_internal::AbslUnparseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 577 · prototype

```
std::string absl::time_internal::AbslUnparseFlag(CivilSecond c)
```

Комментарий исходника

```
AbslUnparseFlag()

Unparses a civil-time value into a command-line string representation using
the format specified by `absl::ParseCivilTime()`.
```

<a id="sym-2071029"></a>

## absl::time_internal::AbslUnparseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 578 · prototype

```
std::string absl::time_internal::AbslUnparseFlag(CivilMinute c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071030"></a>

## absl::time_internal::AbslUnparseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 579 · prototype

```
std::string absl::time_internal::AbslUnparseFlag(CivilHour c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071031"></a>

## absl::time_internal::AbslUnparseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 580 · prototype

```
std::string absl::time_internal::AbslUnparseFlag(CivilDay c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071032"></a>

## absl::time_internal::AbslUnparseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 581 · prototype

```
std::string absl::time_internal::AbslUnparseFlag(CivilMonth c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071033"></a>

## absl::time_internal::AbslUnparseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 582 · prototype

```
std::string absl::time_internal::AbslUnparseFlag(CivilYear c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071034"></a>

## absl::Now

Source/ThirdParty/abseil/20240722.0/include/absl/time/clock.h, строка 37 · prototype

```
ABSL_NAMESPACE_BEGIN absl::Time absl::Now()
```

Комментарий исходника

```
Now()

Returns the current time, expressed as an `absl::Time` absolute time value.
```

<a id="sym-2071035"></a>

## absl::GetCurrentTimeNanos

Source/ThirdParty/abseil/20240722.0/include/absl/time/clock.h, строка 45 · prototype

```
int64_t absl::GetCurrentTimeNanos()
```

Комментарий исходника

```
GetCurrentTimeNanos()

Returns the current time, expressed as a count of nanoseconds since the Unix
Epoch (https://en.wikipedia.org/wiki/Unix_time). Prefer `absl::Now()` instead
for all but the most performance-sensitive cases (i.e. when you are calling
this function hundreds of thousands of times per second).
```

<a id="sym-2071036"></a>

## absl::SleepFor

Source/ThirdParty/abseil/20240722.0/include/absl/time/clock.h, строка 54 · prototype

```
void absl::SleepFor(absl::Duration duration)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071038)

Комментарий исходника

```
SleepFor()

Sleeps for the specified duration, expressed as an `absl::Duration`.

Notes:
* Signal interruptions will not reduce the sleep duration.
* Returns immediately when passed a nonpositive duration.
```

<a id="sym-2071037"></a>

## ABSL_INTERNAL_C_SYMBOL

Source/ThirdParty/abseil/20240722.0/include/absl/time/clock.h, строка 70 · prototype

```
ABSL_DLL void ABSL_INTERNAL_C_SYMBOL(AbslInternalSleepFor)
```

[Одноимённые определения макроса](macros.md#macro-9)

<a id="sym-2071038"></a>

## absl::SleepFor

Source/ThirdParty/abseil/20240722.0/include/absl/time/clock.h, строка 74 · function

```
void absl::SleepFor(absl::Duration duration)
```

AST · строки 74–76

```
75 Вызывает ABSL_INTERNAL_C_SYMBOL(AbslInternalSleepFor)(duration)
```

<a id="sym-2071039"></a>

## absl::time_internal::cctz::detail::fields::fields

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 59 · function

```
CONSTEXPR_M absl::time_internal::cctz::detail::fields::fields(year_t year,month_t month,day_t day,hour_t hour,minute_t minute,second_t second)
```

Границы Ctags · строки 59–61

```
61 Пустое тело функции.
```

<a id="sym-2071040"></a>

## absl::time_internal::cctz::detail::impl::is_leap_year

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 83 · function

```
CONSTEXPR_F bool absl::time_internal::cctz::detail::impl::is_leap_year(year_t y)
```

AST · строки 83–85

```
84 Возвращает y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
```

<a id="sym-2071041"></a>

## absl::time_internal::cctz::detail::impl::year_index

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 86 · function

```
CONSTEXPR_F int absl::time_internal::cctz::detail::impl::year_index(year_t y,month_t m)
```

AST · строки 86–89

```
87 Объявляет — const int yi = static_cast<int>((y + (m > 2)) % 400);
88 Возвращает yi < 0 ? yi + 400 : yi
```

<a id="sym-2071042"></a>

## absl::time_internal::cctz::detail::impl::days_per_century

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 90 · function

```
CONSTEXPR_F int absl::time_internal::cctz::detail::impl::days_per_century(int yi)
```

AST · строки 90–92

```
91 Возвращает 36524 + (yi == 0 || yi > 300)
```

<a id="sym-2071043"></a>

## absl::time_internal::cctz::detail::impl::days_per_4years

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 93 · function

```
CONSTEXPR_F int absl::time_internal::cctz::detail::impl::days_per_4years(int yi)
```

AST · строки 93–95

```
94 Возвращает 1460 + (yi == 0 || yi > 300 || (yi - 1) % 100 < 96)
```

<a id="sym-2071044"></a>

## absl::time_internal::cctz::detail::impl::days_per_year

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 96 · function

```
CONSTEXPR_F int absl::time_internal::cctz::detail::impl::days_per_year(year_t y,month_t m)
```

AST · строки 96–98

```
97 Возвращает is_leap_year(y + (m > 2)) ? 366 : 365
```

<a id="sym-2071045"></a>

## absl::time_internal::cctz::detail::impl::days_per_month

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 99 · function

```
CONSTEXPR_F int absl::time_internal::cctz::detail::impl::days_per_month(year_t y,month_t m)
```

AST с фрагментами · строки 99–104

```
100 Объявляет — CONSTEXPR_D int k_days_per_month[1 + 12] = { -1, 31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31 // non leap year };
103 Возвращает k_days_per_month[m] + (m == 2 && is_leap_year(y))
```

<a id="sym-2071046"></a>

## absl::time_internal::cctz::detail::impl::n_day

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 106 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::impl::n_day(year_t y,month_t m,diff_t d,diff_t cd,hour_t hh,minute_t mm,second_t ss)
```

AST · строки 106–171

```
108 Объявляет — year_t ey = y % 400;
109 Объявляет — const year_t oey = ey;
110 Обновляет ey операцией += с (cd / 146097) * 400
111 Обновляет cd операцией %= с 146097
112 Если (cd < 0)
113   Обновляет ey операцией -= с 400
114   Обновляет cd операцией += с 146097
116 Обновляет ey операцией += с (d / 146097) * 400
117 Записывает в d значение d % 146097 + cd
118 Если (d > 0)
119   Если (d > 146097)
120     Обновляет ey операцией += с 400
121     Обновляет d операцией -= с 146097
123 Иначе
124   Если (d > -365)
127     Обновляет ey операцией -= с 1
128     Обновляет d операцией += с days_per_year(ey, m)
129   Иначе
130     Обновляет ey операцией -= с 400
131     Обновляет d операцией += с 146097
134 Если (d > 365)
135   Объявляет — int yi = year_index(ey, m);
136   Цикл — for (;;)
137     Объявляет — int n = days_per_century(yi);
138     Если (d <= n)
138       Выходит из ближайшего цикла или switch — break;
139     Обновляет d операцией -= с n
140     Обновляет ey операцией += с 100
141     Обновляет yi операцией += с 100
142     Если (yi >= 400)
142       Обновляет yi операцией -= с 400
144   Цикл — for (;;)
145     Объявляет — int n = days_per_4years(yi);
146     Если (d <= n)
146       Выходит из ближайшего цикла или switch — break;
147     Обновляет d операцией -= с n
148     Обновляет ey операцией += с 4
149     Обновляет yi операцией += с 4
150     Если (yi >= 400)
150       Обновляет yi операцией -= с 400
152   Цикл — for (;;)
153     Объявляет — int n = days_per_year(ey, m);
154     Если (d <= n)
154       Выходит из ближайшего цикла или switch — break;
155     Обновляет d операцией -= с n
156     Операция — ++ey
159 Если (d > 28)
160   Цикл — for (;;)
161     Объявляет — int n = days_per_month(ey, m);
162     Если (d <= n)
162       Выходит из ближайшего цикла или switch — break;
163     Обновляет d операцией -= с n
164     Если (++m > 12)
165       Операция — ++ey
166       Записывает в m значение 1
170 Возвращает fields(y + (ey - oey), m, static_cast<day_t>(d), hh, mm, ss)
```

<a id="sym-2071047"></a>

## absl::time_internal::cctz::detail::impl::n_mon

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 172 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::impl::n_mon(year_t y,diff_t m,diff_t d,diff_t cd,hour_t hh,minute_t mm,second_t ss)
```

AST · строки 172–183

```
174 Если (m != 12)
175   Обновляет y операцией += с m / 12
176   Обновляет m операцией %= с 12
177   Если (m <= 0)
178     Обновляет y операцией -= с 1
179     Обновляет m операцией += с 12
182 Возвращает n_day(y, static_cast<month_t>(m), d, cd, hh, mm, ss)
```

<a id="sym-2071048"></a>

## absl::time_internal::cctz::detail::impl::n_hour

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 184 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::impl::n_hour(year_t y,diff_t m,diff_t d,diff_t cd,diff_t hh,minute_t mm,second_t ss)
```

AST · строки 184–193

```
186 Обновляет cd операцией += с hh / 24
187 Обновляет hh операцией %= с 24
188 Если (hh < 0)
189   Обновляет cd операцией -= с 1
190   Обновляет hh операцией += с 24
192 Возвращает n_mon(y, m, d, cd, static_cast<hour_t>(hh), mm, ss)
```

<a id="sym-2071049"></a>

## absl::time_internal::cctz::detail::impl::n_min

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 194 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::impl::n_min(year_t y,diff_t m,diff_t d,diff_t hh,diff_t ch,diff_t mm,second_t ss)
```

AST · строки 194–204

```
196 Обновляет ch операцией += с mm / 60
197 Обновляет mm операцией %= с 60
198 Если (mm < 0)
199   Обновляет ch операцией -= с 1
200   Обновляет mm операцией += с 60
202 Возвращает n_hour(y, m, d, hh / 24 + ch / 24, hh % 24 + ch % 24, static_cast<minute_t>(mm), ss)
```

<a id="sym-2071050"></a>

## absl::time_internal::cctz::detail::impl::n_sec

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 205 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::impl::n_sec(year_t y,diff_t m,diff_t d,diff_t hh,diff_t mm,diff_t ss)
```

AST · строки 205–233

```
208 Если (0 <= ss && ss < 60)
209   Объявляет — const second_t nss = static_cast<second_t>(ss);
210   Если (0 <= mm && mm < 60)
211     Объявляет — const minute_t nmm = static_cast<minute_t>(mm);
212     Если (0 <= hh && hh < 24)
213       Объявляет — const hour_t nhh = static_cast<hour_t>(hh);
214       Если (1 <= d && d <= 28 && 1 <= m && m <= 12)
215         Объявляет — const day_t nd = static_cast<day_t>(d);
216         Объявляет — const month_t nm = static_cast<month_t>(m);
217         Возвращает fields(y, nm, nd, nhh, nmm, nss)
219       Возвращает n_mon(y, m, d, 0, nhh, nmm, nss)
221     Возвращает n_hour(y, m, d, hh / 24, hh % 24, nmm, nss)
223   Возвращает n_min(y, m, d, hh, mm / 60, mm % 60, nss)
225 Объявляет — diff_t cm = ss / 60;
226 Обновляет ss операцией %= с 60
227 Если (ss < 0)
228   Обновляет cm операцией -= с 1
229   Обновляет ss операцией += с 60
231 Возвращает n_min(y, m, d, hh, mm / 60 + cm / 60, mm % 60 + cm % 60, static_cast<second_t>(ss))
```

<a id="sym-2071051"></a>

## absl::time_internal::cctz::detail::step

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 240 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::step(second_tag,fields f,diff_t n)
```

Возвращает результат impl::n_sec с аргументами f.y, f.m, f.d, f.hh, f.mm + n / 60, f.ss + n % 60. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–242

```
241 Возвращает impl::n_sec(f.y, f.m, f.d, f.hh, f.mm + n / 60, f.ss + n % 60)
```

<a id="sym-2071052"></a>

## absl::time_internal::cctz::detail::step

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 243 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::step(minute_tag,fields f,diff_t n)
```

Возвращает результат impl::n_min с аргументами f.y, f.m, f.d, f.hh + n / 60, 0, f.mm + n % 60, f.ss. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–245

```
244 Возвращает impl::n_min(f.y, f.m, f.d, f.hh + n / 60, 0, f.mm + n % 60, f.ss)
```

<a id="sym-2071053"></a>

## absl::time_internal::cctz::detail::step

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 246 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::step(hour_tag,fields f,diff_t n)
```

Возвращает результат impl::n_hour с аргументами f.y, f.m, f.d + n / 24, 0, f.hh + n % 24, f.mm, f.ss. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–248

```
247 Возвращает impl::n_hour(f.y, f.m, f.d + n / 24, 0, f.hh + n % 24, f.mm, f.ss)
```

<a id="sym-2071054"></a>

## absl::time_internal::cctz::detail::step

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 249 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::step(day_tag,fields f,diff_t n)
```

Возвращает результат impl::n_day с аргументами f.y, f.m, f.d, n, f.hh, f.mm, f.ss. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–251

```
250 Возвращает impl::n_day(f.y, f.m, f.d, n, f.hh, f.mm, f.ss)
```

<a id="sym-2071055"></a>

## absl::time_internal::cctz::detail::step

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 252 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::step(month_tag,fields f,diff_t n)
```

Возвращает результат impl::n_mon с аргументами f.y + n / 12, f.m + n % 12, f.d, 0, f.hh, f.mm, f.ss. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–254

```
253 Возвращает impl::n_mon(f.y + n / 12, f.m + n % 12, f.d, 0, f.hh, f.mm, f.ss)
```

<a id="sym-2071056"></a>

## absl::time_internal::cctz::detail::step

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 255 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::step(year_tag,fields f,diff_t n)
```

Возвращает результат fields с аргументами f.y + n, f.m, f.d, f.hh, f.mm, f.ss. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–257

```
256 Возвращает fields(f.y + n, f.m, f.d, f.hh, f.mm, f.ss)
```

<a id="sym-2071057"></a>

## absl::time_internal::cctz::detail::impl::scale_add

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 264 · function

```
CONSTEXPR_F diff_t absl::time_internal::cctz::detail::impl::scale_add(diff_t v,diff_t f,diff_t a)
```

AST · строки 264–266

```
265 Возвращает (v < 0) ? ((v + 1) * f + a) - f : ((v - 1) * f + a) + f
```

<a id="sym-2071058"></a>

## absl::time_internal::cctz::detail::impl::ymd_ord

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 270 · function

```
CONSTEXPR_F diff_t absl::time_internal::cctz::detail::impl::ymd_ord(year_t y,month_t m,day_t d)
```

AST · строки 270–277

```
271 Объявляет — const diff_t eyear = (m <= 2) ? y - 1 : y;
272 Объявляет — const diff_t era = (eyear >= 0 ? eyear : eyear - 399) / 400;
273 Объявляет — const diff_t yoe = eyear - era * 400;
274 Объявляет — const diff_t doy = (153 * (m + (m > 2 ? -3 : 9)) + 2) / 5 + d - 1;
275 Объявляет — const diff_t doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
276 Возвращает era * 146097 + doe - 719468
```

<a id="sym-2071059"></a>

## absl::time_internal::cctz::detail::impl::day_difference

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 284 · function

```
CONSTEXPR_F diff_t absl::time_internal::cctz::detail::impl::day_difference(year_t y1,month_t m1,day_t d1,year_t y2,month_t m2,day_t d2)
```

AST · строки 284–298

```
286 Объявляет — const diff_t a_c4_off = y1 % 400;
287 Объявляет — const diff_t b_c4_off = y2 % 400;
288 Объявляет — diff_t c4_diff = (y1 - a_c4_off) - (y2 - b_c4_off);
289 Объявляет — diff_t delta = ymd_ord(a_c4_off, m1, d1) - ymd_ord(b_c4_off, m2, d2);
290 Если (c4_diff > 0 && delta < 0)
291   Обновляет delta операцией += с 2 * 146097
292   Обновляет c4_diff операцией -= с 2 * 400
293 Иначе
293   Если (c4_diff < 0 && delta > 0)
294     Обновляет delta операцией -= с 2 * 146097
295     Обновляет c4_diff операцией += с 2 * 400
297 Возвращает (c4_diff / 400 * 146097) + delta
```

<a id="sym-2071060"></a>

## absl::time_internal::cctz::detail::difference

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 303 · function

```
CONSTEXPR_F diff_t absl::time_internal::cctz::detail::difference(year_tag,fields f1,fields f2)
```

AST · строки 303–305

```
304 Возвращает f1.y - f2.y
```

<a id="sym-2071061"></a>

## absl::time_internal::cctz::detail::difference

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 306 · function

```
CONSTEXPR_F diff_t absl::time_internal::cctz::detail::difference(month_tag,fields f1,fields f2)
```

AST · строки 306–308

```
307 Возвращает impl::scale_add(difference(year_tag{}, f1, f2), 12, (f1.m - f2.m))
```

<a id="sym-2071062"></a>

## absl::time_internal::cctz::detail::difference

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 309 · function

```
CONSTEXPR_F diff_t absl::time_internal::cctz::detail::difference(day_tag,fields f1,fields f2)
```

Возвращает результат impl::day_difference с аргументами f1.y, f1.m, f1.d, f2.y, f2.m, f2.d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–311

```
310 Возвращает impl::day_difference(f1.y, f1.m, f1.d, f2.y, f2.m, f2.d)
```

<a id="sym-2071063"></a>

## absl::time_internal::cctz::detail::difference

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 312 · function

```
CONSTEXPR_F diff_t absl::time_internal::cctz::detail::difference(hour_tag,fields f1,fields f2)
```

AST · строки 312–314

```
313 Возвращает impl::scale_add(difference(day_tag{}, f1, f2), 24, (f1.hh - f2.hh))
```

<a id="sym-2071064"></a>

## absl::time_internal::cctz::detail::difference

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 315 · function

```
CONSTEXPR_F diff_t absl::time_internal::cctz::detail::difference(minute_tag,fields f1,fields f2)
```

AST · строки 315–317

```
316 Возвращает impl::scale_add(difference(hour_tag{}, f1, f2), 60, (f1.mm - f2.mm))
```

<a id="sym-2071065"></a>

## absl::time_internal::cctz::detail::difference

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 318 · function

```
CONSTEXPR_F diff_t absl::time_internal::cctz::detail::difference(second_tag,fields f1,fields f2)
```

AST · строки 318–320

```
319 Возвращает impl::scale_add(difference(minute_tag{}, f1, f2), 60, f1.ss - f2.ss)
```

<a id="sym-2071066"></a>

## absl::time_internal::cctz::detail::align

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 325 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::align(second_tag,fields f)
```

AST · строки 325–325

```
325 Возвращает f
```

<a id="sym-2071067"></a>

## absl::time_internal::cctz::detail::align

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 326 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::align(minute_tag,fields f)
```

AST · строки 326–328

```
327 Возвращает fields{f.y, f.m, f.d, f.hh, f.mm, 0}
```

<a id="sym-2071068"></a>

## absl::time_internal::cctz::detail::align

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 329 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::align(hour_tag,fields f)
```

AST · строки 329–331

```
330 Возвращает fields{f.y, f.m, f.d, f.hh, 0, 0}
```

<a id="sym-2071069"></a>

## absl::time_internal::cctz::detail::align

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 332 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::align(day_tag,fields f)
```

AST · строки 332–334

```
333 Возвращает fields{f.y, f.m, f.d, 0, 0, 0}
```

<a id="sym-2071070"></a>

## absl::time_internal::cctz::detail::align

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 335 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::align(month_tag,fields f)
```

AST · строки 335–337

```
336 Возвращает fields{f.y, f.m, 1, 0, 0, 0}
```

<a id="sym-2071071"></a>

## absl::time_internal::cctz::detail::align

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 338 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::align(year_tag,fields f)
```

AST · строки 338–340

```
339 Возвращает fields{f.y, 1, 1, 0, 0, 0}
```

<a id="sym-2071072"></a>

## absl::time_internal::cctz::detail::impl::AbslHashValueImpl

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 347 · function

```
H absl::time_internal::cctz::detail::impl::AbslHashValueImpl(second_tag,H h,fields f)
```

AST · строки 347–349

```
348 Возвращает H::combine(std::move(h), f.y, f.m, f.d, f.hh, f.mm, f.ss)
```

<a id="sym-2071073"></a>

## absl::time_internal::cctz::detail::impl::AbslHashValueImpl

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 351 · function

```
H absl::time_internal::cctz::detail::impl::AbslHashValueImpl(minute_tag,H h,fields f)
```

AST · строки 351–353

```
352 Возвращает H::combine(std::move(h), f.y, f.m, f.d, f.hh, f.mm)
```

<a id="sym-2071074"></a>

## absl::time_internal::cctz::detail::impl::AbslHashValueImpl

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 355 · function

```
H absl::time_internal::cctz::detail::impl::AbslHashValueImpl(hour_tag,H h,fields f)
```

AST · строки 355–357

```
356 Возвращает H::combine(std::move(h), f.y, f.m, f.d, f.hh)
```

<a id="sym-2071075"></a>

## absl::time_internal::cctz::detail::impl::AbslHashValueImpl

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 359 · function

```
H absl::time_internal::cctz::detail::impl::AbslHashValueImpl(day_tag,H h,fields f)
```

AST · строки 359–361

```
360 Возвращает H::combine(std::move(h), f.y, f.m, f.d)
```

<a id="sym-2071076"></a>

## absl::time_internal::cctz::detail::impl::AbslHashValueImpl

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 363 · function

```
H absl::time_internal::cctz::detail::impl::AbslHashValueImpl(month_tag,H h,fields f)
```

AST · строки 363–365

```
364 Возвращает H::combine(std::move(h), f.y, f.m)
```

<a id="sym-2071077"></a>

## absl::time_internal::cctz::detail::impl::AbslHashValueImpl

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 367 · function

```
H absl::time_internal::cctz::detail::impl::AbslHashValueImpl(year_tag,H h,fields f)
```

AST · строки 367–369

```
368 Возвращает H::combine(std::move(h), f.y)
```

<a id="sym-2071078"></a>

## absl::time_internal::cctz::detail::civil_time::civil_time

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 378 · function

```
CONSTEXPR_M absl::time_internal::cctz::detail::civil_time::civil_time(year_t y,diff_t m=1,diff_t d=1,diff_t hh=0,diff_t mm=0,diff_t ss=0)
```

AST · строки 378–381

```
381 Инициализирует — : civil_time(impl::n_sec(y, m, d, hh, mm, ss))
381 Пустое тело функции.
```

<a id="sym-2071079"></a>

## absl::time_internal::cctz::detail::civil_time::civil_time

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 383 · function

```
CONSTEXPR_M absl::time_internal::cctz::detail::civil_time::civil_time()
```

Границы Ctags · строки 383–383

```
383 Пустое тело функции.
```

<a id="sym-2071080"></a>

## absl::time_internal::cctz::detail::civil_time::civil_time

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 384 · prototype

```
absl::time_internal::cctz::detail::civil_time::civil_time(const civil_time &)
```

Явное объявление · строки 384–384

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071081"></a>

## absl::time_internal::cctz::detail::civil_time::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 385 · prototype

```
civil_time & absl::time_internal::cctz::detail::civil_time::operator =(const civil_time &)
```

Явное объявление · строки 385–385

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2071082"></a>

## absl::time_internal::cctz::detail::civil_time::civil_time

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 395 · function

```
CONSTEXPR_M absl::time_internal::cctz::detail::civil_time::civil_time(const civil_time<U> & ct,preserves_data<T,U> * =nullptr)
```

Границы Ctags · строки 395–397

```
397 Пустое тело функции.
```

<a id="sym-2071083"></a>

## absl::time_internal::cctz::detail::civil_time::civil_time

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 399 · function

```
CONSTEXPR_M absl::time_internal::cctz::detail::civil_time::civil_time(const civil_time<U> & ct,preserves_data<U,T> * =nullptr)
```

AST · строки 399–401

```
401 Инициализирует — : civil_time(ct.f_)
401 Пустое тело функции.
```

<a id="sym-2071084"></a>

## absl::time_internal::cctz::detail::civil_time::year

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 414 · function

```
CONSTEXPR_M year_t absl::time_internal::cctz::detail::civil_time::year() const
```

AST · строки 414–414

```
414 Возвращает f_.y
```

<a id="sym-2071085"></a>

## absl::time_internal::cctz::detail::civil_time::month

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 415 · function

```
CONSTEXPR_M int absl::time_internal::cctz::detail::civil_time::month() const
```

AST · строки 415–415

```
415 Возвращает f_.m
```

<a id="sym-2071086"></a>

## absl::time_internal::cctz::detail::civil_time::day

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 416 · function

```
CONSTEXPR_M int absl::time_internal::cctz::detail::civil_time::day() const
```

AST · строки 416–416

```
416 Возвращает f_.d
```

<a id="sym-2071087"></a>

## absl::time_internal::cctz::detail::civil_time::hour

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 417 · function

```
CONSTEXPR_M int absl::time_internal::cctz::detail::civil_time::hour() const
```

AST · строки 417–417

```
417 Возвращает f_.hh
```

<a id="sym-2071088"></a>

## absl::time_internal::cctz::detail::civil_time::minute

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 418 · function

```
CONSTEXPR_M int absl::time_internal::cctz::detail::civil_time::minute() const
```

AST · строки 418–418

```
418 Возвращает f_.mm
```

<a id="sym-2071089"></a>

## absl::time_internal::cctz::detail::civil_time::second

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 419 · function

```
CONSTEXPR_M int absl::time_internal::cctz::detail::civil_time::second() const
```

AST · строки 419–419

```
419 Возвращает f_.ss
```

<a id="sym-2071090"></a>

## absl::time_internal::cctz::detail::civil_time::operator +=

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 422 · function

```
CONSTEXPR_M civil_time & absl::time_internal::cctz::detail::civil_time::operator +=(diff_t n)
```

Границы Ctags · строки 422–424

```
423 Возвращает *this = *this + n
```

<a id="sym-2071091"></a>

## absl::time_internal::cctz::detail::civil_time::operator -=

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 425 · function

```
CONSTEXPR_M civil_time & absl::time_internal::cctz::detail::civil_time::operator -=(diff_t n)
```

Границы Ctags · строки 425–427

```
426 Возвращает *this = *this - n
```

<a id="sym-2071092"></a>

## absl::time_internal::cctz::detail::civil_time::operator ++

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 428 · function

```
CONSTEXPR_M civil_time & absl::time_internal::cctz::detail::civil_time::operator ++()
```

Границы Ctags · строки 428–428

```
428 Возвращает *this += 1
```

<a id="sym-2071093"></a>

## absl::time_internal::cctz::detail::civil_time::operator ++

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 429 · function

```
CONSTEXPR_M civil_time absl::time_internal::cctz::detail::civil_time::operator ++(int)
```

AST · строки 429–433

```
430 Объявляет — const civil_time a = *this;
431 Операция — ++*this
432 Возвращает a
```

<a id="sym-2071094"></a>

## absl::time_internal::cctz::detail::civil_time::operator --

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 434 · function

```
CONSTEXPR_M civil_time & absl::time_internal::cctz::detail::civil_time::operator --()
```

Границы Ctags · строки 434–434

```
434 Возвращает *this -= 1
```

<a id="sym-2071095"></a>

## absl::time_internal::cctz::detail::civil_time::operator --

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 435 · function

```
CONSTEXPR_M civil_time absl::time_internal::cctz::detail::civil_time::operator --(int)
```

AST · строки 435–439

```
436 Объявляет — const civil_time a = *this;
437 Операция — --*this
438 Возвращает a
```

<a id="sym-2071096"></a>

## absl::time_internal::cctz::detail::operator +

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 442 · function

```
CONSTEXPR_F civil_time absl::time_internal::cctz::detail::operator +(civil_time a,diff_t n)
```

AST · строки 442–444

```
443 Возвращает civil_time(step(T{}, a.f_, n))
```

<a id="sym-2071097"></a>

## absl::time_internal::cctz::detail::operator +

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 445 · function

```
CONSTEXPR_F civil_time absl::time_internal::cctz::detail::operator +(diff_t n,civil_time a)
```

AST · строки 445–447

```
446 Возвращает a + n
```

<a id="sym-2071098"></a>

## absl::time_internal::cctz::detail::operator -

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 448 · function

```
CONSTEXPR_F civil_time absl::time_internal::cctz::detail::operator -(civil_time a,diff_t n)
```

AST · строки 448–452

```
449 Возвращает n != (std::numeric_limits<diff_t>::min)() ? civil_time(step(T{}, a.f_, -n)) : civil_time(step(T{}, step(T{}, a.f_, -(n + 1)), 1))
```

<a id="sym-2071099"></a>

## absl::time_internal::cctz::detail::operator -

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 453 · function

```
CONSTEXPR_F diff_t absl::time_internal::cctz::detail::operator -(civil_time lhs,civil_time rhs)
```

Возвращает результат difference с аргументами T{}, lhs.f_, rhs.f_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–455

```
454 Возвращает difference(T{}, lhs.f_, rhs.f_)
```

<a id="sym-2071100"></a>

## absl::time_internal::cctz::detail::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 458 · function

```
H absl::time_internal::cctz::detail::AbslHashValue(H h,civil_time a)
```

AST · строки 458–460

```
459 Возвращает impl::AbslHashValueImpl(T{}, std::move(h), a.f_)
```

<a id="sym-2071101"></a>

## absl::time_internal::cctz::detail::civil_time::civil_time

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 469 · function

```
CONSTEXPR_M absl::time_internal::cctz::detail::civil_time::civil_time(fields f)
```

AST · строки 469–469

```
469 Инициализирует — : f_(align(T{}, f))
469 Пустое тело функции.
```

<a id="sym-2071102"></a>

## absl::time_internal::cctz::detail::operator -

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 477 · prototype

```
CONSTEXPR_F diff_t absl::time_internal::cctz::detail::operator -(civil_time<T>,civil_time<U>)
```

Явное объявление · строки 477–477

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2071103"></a>

## absl::time_internal::cctz::detail::operator <

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 491 · function

```
CONSTEXPR_F bool absl::time_internal::cctz::detail::operator <(const civil_time<T1> & lhs,const civil_time<T2> & rhs)
```

AST · строки 491–504

```
493 Возвращает ( lhs.year() < rhs.year() || (lhs.year() == rhs.year() && (lhs.month() < rhs.month() || (lhs.month() == rhs.month() && (lhs.day() < rhs.day() || (lhs.day() == rhs.day() && (lhs.hour() < rhs.hour() || (lhs.hour() == rhs.hour() && (lhs.minute() < rhs.minute() || (lhs.minute() == rhs.minute() && (lhs.second() < rhs.second())))))))))))
```

<a id="sym-2071104"></a>

## absl::time_internal::cctz::detail::operator <=

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 506 · function

```
CONSTEXPR_F bool absl::time_internal::cctz::detail::operator <=(const civil_time<T1> & lhs,const civil_time<T2> & rhs)
```

AST · строки 506–509

```
508 Возвращает !(rhs < lhs)
```

<a id="sym-2071105"></a>

## absl::time_internal::cctz::detail::operator >=

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 511 · function

```
CONSTEXPR_F bool absl::time_internal::cctz::detail::operator >=(const civil_time<T1> & lhs,const civil_time<T2> & rhs)
```

AST · строки 511–514

```
513 Возвращает !(lhs < rhs)
```

<a id="sym-2071106"></a>

## absl::time_internal::cctz::detail::operator >

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 516 · function

```
CONSTEXPR_F bool absl::time_internal::cctz::detail::operator >(const civil_time<T1> & lhs,const civil_time<T2> & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 516–519

```
518 Возвращает rhs < lhs
```

<a id="sym-2071107"></a>

## absl::time_internal::cctz::detail::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 521 · function

```
CONSTEXPR_F bool absl::time_internal::cctz::detail::operator ==(const civil_time<T1> & lhs,const civil_time<T2> & rhs)
```

AST · строки 521–526

```
523 Возвращает lhs.year() == rhs.year() && lhs.month() == rhs.month() && lhs.day() == rhs.day() && lhs.hour() == rhs.hour() && lhs.minute() == rhs.minute() && lhs.second() == rhs.second()
```

<a id="sym-2071108"></a>

## absl::time_internal::cctz::detail::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 528 · function

```
CONSTEXPR_F bool absl::time_internal::cctz::detail::operator !=(const civil_time<T1> & lhs,const civil_time<T2> & rhs)
```

AST · строки 528–531

```
530 Возвращает !(lhs == rhs)
```

<a id="sym-2071109"></a>

## absl::time_internal::cctz::detail::get_weekday

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 545 · function

```
CONSTEXPR_F weekday absl::time_internal::cctz::detail::get_weekday(const civil_second & cs)
```

AST с фрагментами · строки 545–560

```
546 Объявляет — CONSTEXPR_D weekday k_weekday_by_mon_off[13] = { weekday::monday, weekday::tuesday, weekday::wednesday, weekday::thursday, weekday::friday, weekday::saturday, weekday::sunday, weekday::monday, weekday::tuesday, weekday::wednesday, weekday::thursday, weekday::friday, weekday::saturday, };
553 Объявляет — CONSTEXPR_D int k_weekday_offsets[1 + 12] = { -1, 0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4, };
556 Объявляет — year_t wd = 2400 + (cs.year() % 400) - (cs.month() < 3);
557 Обновляет wd операцией += с wd / 4 - wd / 100 + wd / 400
558 Обновляет wd операцией += с k_weekday_offsets[cs.month()] + cs.day()
559 Возвращает k_weekday_by_mon_off[wd % 7 + 6]
```

<a id="sym-2071110"></a>

## absl::time_internal::cctz::detail::next_weekday

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 564 · function

```
CONSTEXPR_F civil_day absl::time_internal::cctz::detail::next_weekday(civil_day cd,weekday wd)
```

AST с фрагментами · строки 564–582

```
565 Объявляет — CONSTEXPR_D weekday k_weekdays_forw[14] = { weekday::monday, weekday::tuesday, weekday::wednesday, weekday::thursday, weekday::friday, weekday::saturday, weekday::sunday, weekday::monday, weekday::tuesday, weekday::wednesday, weekday::thursday, weekday::friday, weekday::saturday, weekday::sunday, };
572 Объявляет — weekday base = get_weekday(cd);
573 Цикл — for (int i = 0;; ++i)
574   Если (base == k_weekdays_forw[i])
575     Цикл — for (int j = i + 1;; ++j)
576       Если (wd == k_weekdays_forw[j])
577         Возвращает cd + (j - i)
```

<a id="sym-2071111"></a>

## absl::time_internal::cctz::detail::prev_weekday

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 584 · function

```
CONSTEXPR_F civil_day absl::time_internal::cctz::detail::prev_weekday(civil_day cd,weekday wd)
```

AST с фрагментами · строки 584–602

```
585 Объявляет — CONSTEXPR_D weekday k_weekdays_back[14] = { weekday::sunday, weekday::saturday, weekday::friday, weekday::thursday, weekday::wednesday, weekday::tuesday, weekday::monday, weekday::sunday, weekday::saturday, weekday::friday, weekday::thursday, weekday::wednesday, weekday::tuesday, weekday::monday, };
592 Объявляет — weekday base = get_weekday(cd);
593 Цикл — for (int i = 0;; ++i)
594   Если (base == k_weekdays_back[i])
595     Цикл — for (int j = i + 1;; ++j)
596       Если (wd == k_weekdays_back[j])
597         Возвращает cd - (j - i)
```

<a id="sym-2071112"></a>

## absl::time_internal::cctz::detail::get_yearday

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 604 · function

```
CONSTEXPR_F int absl::time_internal::cctz::detail::get_yearday(const civil_second & cs)
```

AST с фрагментами · строки 604–610

```
605 Объявляет — CONSTEXPR_D int k_month_offsets[1 + 12] = { -1, 0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334, };
608 Объявляет — const int feb29 = (cs.month() > 2 && impl::is_leap_year(cs.year()));
609 Возвращает k_month_offsets[cs.month()] + feb29 + cs.day()
```

<a id="sym-2071113"></a>

## absl::time_internal::cctz::detail::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 614 · prototype

```
std::ostream & absl::time_internal::cctz::detail::operator <<(std::ostream & os,const civil_year & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071114"></a>

## absl::time_internal::cctz::detail::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 615 · prototype

```
std::ostream & absl::time_internal::cctz::detail::operator <<(std::ostream & os,const civil_month & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071115"></a>

## absl::time_internal::cctz::detail::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 616 · prototype

```
std::ostream & absl::time_internal::cctz::detail::operator <<(std::ostream & os,const civil_day & d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071116"></a>

## absl::time_internal::cctz::detail::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 617 · prototype

```
std::ostream & absl::time_internal::cctz::detail::operator <<(std::ostream & os,const civil_hour & h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071117"></a>

## absl::time_internal::cctz::detail::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 618 · prototype

```
std::ostream & absl::time_internal::cctz::detail::operator <<(std::ostream & os,const civil_minute & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071118"></a>

## absl::time_internal::cctz::detail::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 619 · prototype

```
std::ostream & absl::time_internal::cctz::detail::operator <<(std::ostream & os,const civil_second & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071119"></a>

## absl::time_internal::cctz::detail::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 620 · prototype

```
std::ostream & absl::time_internal::cctz::detail::operator <<(std::ostream & os,weekday wd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071120"></a>

## absl::time_internal::cctz::detail::split_seconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 46 · prototype

```
std::pair<time_point<seconds>,D> absl::time_internal::cctz::detail::split_seconds(const time_point<D> & tp)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071154)

<a id="sym-2071121"></a>

## absl::time_internal::cctz::detail::split_seconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 47 · prototype

```
std::pair<time_point<seconds>,seconds> absl::time_internal::cctz::detail::split_seconds(const time_point<seconds> & tp)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071155)

<a id="sym-2071122"></a>

## absl::time_internal::cctz::time_zone::time_zone

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 71 · function

```
absl::time_internal::cctz::time_zone::time_zone()
```

AST · строки 71–71

```
71 Инициализирует — : time_zone(nullptr)
71 Пустое тело функции.
```

<a id="sym-2071123"></a>

## absl::time_internal::cctz::time_zone::time_zone

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 72 · prototype

```
absl::time_internal::cctz::time_zone::time_zone(const time_zone &)
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071124"></a>

## absl::time_internal::cctz::time_zone::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 73 · prototype

```
time_zone & absl::time_internal::cctz::time_zone::operator =(const time_zone &)
```

Явное объявление · строки 73–73

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2071125"></a>

## absl::time_internal::cctz::time_zone::name

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 75 · prototype

```
std::string absl::time_internal::cctz::time_zone::name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2071126"></a>

## absl::time_internal::cctz::time_zone::lookup

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 96 · prototype

```
absolute_lookup absl::time_internal::cctz::time_zone::lookup(const time_point<seconds> & tp) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2071127"></a>

## absl::time_internal::cctz::time_zone::lookup

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 98 · function

```
absolute_lookup absl::time_internal::cctz::time_zone::lookup(const time_point<D> & tp) const
```

AST · строки 98–100

```
99 Возвращает lookup(detail::split_seconds(tp).first)
```

<a id="sym-2071128"></a>

## absl::time_internal::cctz::time_zone::lookup

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 153 · prototype

```
civil_lookup absl::time_internal::cctz::time_zone::lookup(const civil_second & cs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2071129"></a>

## absl::time_internal::cctz::time_zone::next_transition

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 187 · prototype

```
bool absl::time_internal::cctz::time_zone::next_transition(const time_point<seconds> & tp,civil_transition * trans) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2071130"></a>

## absl::time_internal::cctz::time_zone::next_transition

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 190 · function

```
bool absl::time_internal::cctz::time_zone::next_transition(const time_point<D> & tp,civil_transition * trans) const
```

AST · строки 190–192

```
191 Возвращает next_transition(detail::split_seconds(tp).first, trans)
```

<a id="sym-2071131"></a>

## absl::time_internal::cctz::time_zone::prev_transition

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 193 · prototype

```
bool absl::time_internal::cctz::time_zone::prev_transition(const time_point<seconds> & tp,civil_transition * trans) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2071132"></a>

## absl::time_internal::cctz::time_zone::prev_transition

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 196 · function

```
bool absl::time_internal::cctz::time_zone::prev_transition(const time_point<D> & tp,civil_transition * trans) const
```

AST · строки 196–198

```
197 Возвращает prev_transition(detail::split_seconds(tp).first, trans)
```

<a id="sym-2071133"></a>

## absl::time_internal::cctz::time_zone::version

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 207 · prototype

```
std::string absl::time_internal::cctz::time_zone::version() const
```

Комментарий исходника

```
version() and description() provide additional information about the
time zone. The content of each of the returned strings is unspecified,
however, when the IANA Time Zone Database is the underlying data source
the version() string will be in the familar form (e.g, "2018e") or
empty when unavailable.

Note: These functions are for informational or testing purposes only.
```

<a id="sym-2071134"></a>

## absl::time_internal::cctz::time_zone::description

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 208 · prototype

```
std::string absl::time_internal::cctz::time_zone::description() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2071135"></a>

## absl::time_internal::cctz::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 211 · function

```
bool absl::time_internal::cctz::operator ==(time_zone lhs,time_zone rhs)
```

AST · строки 211–213

```
212 Возвращает &lhs.effective_impl() == &rhs.effective_impl()
```

<a id="sym-2071136"></a>

## absl::time_internal::cctz::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 214 · function

```
bool absl::time_internal::cctz::operator !=(time_zone lhs,time_zone rhs)
```

AST · строки 214–214

```
214 Возвращает !(lhs == rhs)
```

<a id="sym-2071137"></a>

## absl::time_internal::cctz::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 217 · function

```
H absl::time_internal::cctz::AbslHashValue(H h,time_zone tz)
```

AST · строки 217–219

```
218 Возвращает H::combine(std::move(h), &tz.effective_impl())
```

<a id="sym-2071138"></a>

## absl::time_internal::cctz::time_zone::time_zone

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 224 · function

```
absl::time_internal::cctz::time_zone::time_zone(const Impl * impl)
```

AST · строки 224–224

```
224 Инициализирует — : impl_(impl)
224 Пустое тело функции.
```

<a id="sym-2071139"></a>

## absl::time_internal::cctz::time_zone::effective_impl

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 225 · prototype

```
const Impl & absl::time_internal::cctz::time_zone::effective_impl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2071140"></a>

## absl::time_internal::cctz::load_time_zone

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 232 · prototype

```
bool absl::time_internal::cctz::load_time_zone(const std::string & name,time_zone * tz)
```

Комментарий исходника

```
Loads the named time zone. May perform I/O on the initial load.
If the name is invalid, or some other kind of error occurs, returns
false and "*tz" is set to the UTC time zone.
```

<a id="sym-2071141"></a>

## absl::time_internal::cctz::utc_time_zone

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 235 · prototype

```
time_zone absl::time_internal::cctz::utc_time_zone()
```

Комментарий исходника

```
Returns a time_zone representing UTC. Cannot fail.
```

<a id="sym-2071142"></a>

## absl::time_internal::cctz::fixed_time_zone

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 240 · prototype

```
time_zone absl::time_internal::cctz::fixed_time_zone(const seconds & offset)
```

Комментарий исходника

```
Returns a time zone that is a fixed offset (seconds east) from UTC.
Note: If the absolute value of the offset is greater than 24 hours
you'll get UTC (i.e., zero offset) instead.
```

<a id="sym-2071143"></a>

## absl::time_internal::cctz::local_time_zone

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 244 · prototype

```
time_zone absl::time_internal::cctz::local_time_zone()
```

Комментарий исходника

```
Returns a time zone representing the local time zone. Falls back to UTC.
Note: local_time_zone.name() may only be something like "localtime".
```

<a id="sym-2071144"></a>

## absl::time_internal::cctz::convert

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 251 · function

```
civil_second absl::time_internal::cctz::convert(const time_point<D> & tp,const time_zone & tz)
```

AST · строки 251–253

```
252 Возвращает tz.lookup(tp).cs
```

<a id="sym-2071145"></a>

## absl::time_internal::cctz::convert

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 260 · function

```
time_point<seconds> absl::time_internal::cctz::convert(const civil_second & cs,const time_zone & tz)
```

AST · строки 260–265

```
262 Объявляет — const time_zone::civil_lookup cl = tz.lookup(cs);
263 Если (cl.kind == time_zone::civil_lookup::SKIPPED)
263   Возвращает cl.trans
264 Возвращает cl.pre
```

<a id="sym-2071146"></a>

## absl::time_internal::cctz::detail::format

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 269 · prototype

```
std::string absl::time_internal::cctz::detail::format(const std::string &,const time_point<seconds> &,const femtoseconds &,const time_zone &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071147"></a>

## absl::time_internal::cctz::detail::parse

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 271 · prototype

```
bool absl::time_internal::cctz::detail::parse(const std::string &,const std::string &,const time_zone &,time_point<seconds> *,femtoseconds *,std::string * err=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071148"></a>

## absl::time_internal::cctz::detail::join_seconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 274 · prototype

```
bool absl::time_internal::cctz::detail::join_seconds(const time_point<seconds> & sec,const femtoseconds & fs,time_point<std::chrono::duration<Rep,std::ratio<1,Denom>>> * tpp)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071156)

<a id="sym-2071149"></a>

## absl::time_internal::cctz::detail::join_seconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 278 · prototype

```
bool absl::time_internal::cctz::detail::join_seconds(const time_point<seconds> & sec,const femtoseconds & fs,time_point<std::chrono::duration<Rep,std::ratio<Num,1>>> * tpp)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071157)

<a id="sym-2071150"></a>

## absl::time_internal::cctz::detail::join_seconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 282 · prototype

```
bool absl::time_internal::cctz::detail::join_seconds(const time_point<seconds> & sec,const femtoseconds & fs,time_point<std::chrono::duration<Rep,std::ratio<1,1>>> * tpp)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071158)

<a id="sym-2071151"></a>

## absl::time_internal::cctz::detail::join_seconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 285 · prototype

```
bool absl::time_internal::cctz::detail::join_seconds(const time_point<seconds> & sec,const femtoseconds &,time_point<seconds> * tpp)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071159)

<a id="sym-2071152"></a>

## absl::time_internal::cctz::format

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 319 · function

```
std::string absl::time_internal::cctz::format(const std::string & fmt,const time_point<D> & tp,const time_zone & tz)
```

AST · строки 319–324

```
321 Объявляет — const auto p = detail::split_seconds(tp);
322 Объявляет — const auto n = std::chrono::duration_cast<detail::femtoseconds>(p.second);
323 Возвращает detail::format(fmt, p.first, n, tz)
```

<a id="sym-2071153"></a>

## absl::time_internal::cctz::parse

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 373 · function

```
bool absl::time_internal::cctz::parse(const std::string & fmt,const std::string & input,const time_zone & tz,time_point<D> * tpp)
```

AST · строки 373–379

```
375 Объявляет — time_point<seconds> sec;
376 Объявляет — detail::femtoseconds fs;
377 Возвращает detail::parse(fmt, input, tz, &sec, &fs) && detail::join_seconds(sec, fs, tpp)
```

<a id="sym-2071154"></a>

## absl::time_internal::cctz::detail::split_seconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 389 · function

```
std::pair<time_point<seconds>,D> absl::time_internal::cctz::detail::split_seconds(const time_point<D> & tp)
```

AST · строки 389–397

```
390 Объявляет — auto sec = std::chrono::time_point_cast<seconds>(tp);
391 Объявляет — auto sub = tp - sec;
392 Если (sub.count() < 0)
393   Обновляет sec операцией -= с seconds(1)
394   Обновляет sub операцией += с seconds(1)
396 Возвращает {sec, std::chrono::duration_cast<D>(sub)}
```

<a id="sym-2071155"></a>

## absl::time_internal::cctz::detail::split_seconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 399 · function

```
std::pair<time_point<seconds>,seconds> absl::time_internal::cctz::detail::split_seconds(const time_point<seconds> & tp)
```

AST · строки 399–402

```
401 Возвращает {tp, seconds::zero()}
```

<a id="sym-2071156"></a>

## absl::time_internal::cctz::detail::join_seconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 408 · function

```
bool absl::time_internal::cctz::detail::join_seconds(const time_point<seconds> & sec,const femtoseconds & fs,time_point<std::chrono::duration<Rep,std::ratio<1,Denom>>> * tpp)
```

AST · строки 408–416

```
411 Операция — using D = std::chrono::duration<Rep, std::ratio<1, Denom>>;
413 Записывает в *tpp значение std::chrono::time_point_cast<D>(sec)
414 Обновляет *tpp операцией += с std::chrono::duration_cast<D>(fs)
415 Возвращает true
```

<a id="sym-2071157"></a>

## absl::time_internal::cctz::detail::join_seconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 419 · function

```
bool absl::time_internal::cctz::detail::join_seconds(const time_point<seconds> & sec,const femtoseconds &,time_point<std::chrono::duration<Rep,std::ratio<Num,1>>> * tpp)
```

AST · строки 419–434

```
422 Операция — using D = std::chrono::duration<Rep, std::ratio<Num, 1>>;
423 Объявляет — auto count = sec.time_since_epoch().count();
424 Если (count >= 0 || count % Num == 0)
425   Обновляет count операцией /= с Num
426 Иначе
427   Обновляет count операцией /= с Num
428   Обновляет count операцией -= с 1
430 Если (count > (std::numeric_limits<Rep>::max)())
430   Возвращает false
431 Если (count < (std::numeric_limits<Rep>::min)())
431   Возвращает false
432 Записывает в *tpp значение time_point<D>() + D{static_cast<Rep>(count)}
433 Возвращает true
```

<a id="sym-2071158"></a>

## absl::time_internal::cctz::detail::join_seconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 437 · function

```
bool absl::time_internal::cctz::detail::join_seconds(const time_point<seconds> & sec,const femtoseconds &,time_point<std::chrono::duration<Rep,std::ratio<1,1>>> * tpp)
```

AST · строки 437–446

```
440 Операция — using D = std::chrono::duration<Rep, std::ratio<1, 1>>;
441 Объявляет — auto count = sec.time_since_epoch().count();
442 Если (count > (std::numeric_limits<Rep>::max)())
442   Возвращает false
443 Если (count < (std::numeric_limits<Rep>::min)())
443   Возвращает false
444 Записывает в *tpp значение time_point<D>() + D{static_cast<Rep>(count)}
445 Возвращает true
```

<a id="sym-2071159"></a>

## absl::time_internal::cctz::detail::join_seconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/time_zone.h, строка 448 · function

```
bool absl::time_internal::cctz::detail::join_seconds(const time_point<seconds> & sec,const femtoseconds &,time_point<seconds> * tpp)
```

AST · строки 448–452

```
450 Записывает в *tpp значение sec
451 Возвращает true
```

<a id="sym-2071160"></a>

## absl::time_internal::cctz::ZoneInfoSource::~ZoneInfoSource

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/zone_info_source.h, строка 33 · prototype

```
absl::time_internal::cctz::ZoneInfoSource::~ZoneInfoSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-2071161"></a>

## absl::time_internal::cctz::ZoneInfoSource::Read

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/zone_info_source.h, строка 35 · prototype

```
std::size_t absl::time_internal::cctz::ZoneInfoSource::Read(void * ptr,std::size_t size)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2071162"></a>

## absl::time_internal::cctz::ZoneInfoSource::Skip

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/zone_info_source.h, строка 36 · prototype

```
int absl::time_internal::cctz::ZoneInfoSource::Skip(std::size_t offset)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2071163"></a>

## absl::time_internal::cctz::ZoneInfoSource::Version

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/include/cctz/zone_info_source.h, строка 41 · prototype

```
std::string absl::time_internal::cctz::ZoneInfoSource::Version() const
```

Комментарий исходника

```
Until the zoneinfo data supports versioning information, we provide
a way for a ZoneInfoSource to indicate it out-of-band.  The default
implementation returns an empty string.
```

<a id="sym-2071164"></a>

## absl::time_internal::cctz::FixedOffsetFromName

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_fixed.h, строка 43 · prototype

```
bool absl::time_internal::cctz::FixedOffsetFromName(const std::string & name,seconds * offset)
```

Комментарий исходника

```
Helper functions for dealing with the names and abbreviations
of time zones that are a fixed offset (seconds east) from UTC.
FixedOffsetFromName() extracts the offset from a valid fixed-offset
name, while FixedOffsetToName() and FixedOffsetToAbbr() generate
the canonical zone name and abbreviation respectively for the given
offset.

A fixed-offset name looks like "Fixed/UTC<+-><hours>:<mins>:<secs>".
Its abbreviation is of the form "UTC(<+->H?H(MM(SS)?)?)?" where the
optional pieces are omitted when their values are zero.  (Note that
the sign is the opposite of that used in a POSIX TZ specification.)

Note: FixedOffsetFromName() fails on syntax errors or when the parsed
offset exceeds 24 hours.  FixedOffsetToName() and FixedOffsetToAbbr()
both produce "UTC" when the argument offset exceeds 24 hours.
```

<a id="sym-2071165"></a>

## absl::time_internal::cctz::FixedOffsetToName

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_fixed.h, строка 44 · prototype

```
std::string absl::time_internal::cctz::FixedOffsetToName(const seconds & offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071166"></a>

## absl::time_internal::cctz::FixedOffsetToAbbr

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_fixed.h, строка 45 · prototype

```
std::string absl::time_internal::cctz::FixedOffsetToAbbr(const seconds & offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071167"></a>

## absl::time_internal::cctz::TimeZoneIf::UTC

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_if.h, строка 37 · prototype

```
std::unique_ptr<TimeZoneIf> absl::time_internal::cctz::TimeZoneIf::UTC()
```

Комментарий исходника

```
Factory functions for TimeZoneIf implementations.
```

<a id="sym-2071168"></a>

## absl::time_internal::cctz::TimeZoneIf::Make

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_if.h, строка 38 · prototype

```
std::unique_ptr<TimeZoneIf> absl::time_internal::cctz::TimeZoneIf::Make(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071169"></a>

## absl::time_internal::cctz::TimeZoneIf::~TimeZoneIf

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_if.h, строка 40 · prototype

```
absl::time_internal::cctz::TimeZoneIf::~TimeZoneIf()
```

Реализация для этой записи пока не установлена.

<a id="sym-2071170"></a>

## absl::time_internal::cctz::TimeZoneIf::BreakTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_if.h, строка 42 · prototype

```
time_zone::absolute_lookup absl::time_internal::cctz::TimeZoneIf::BreakTime(const time_point<seconds> & tp) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2071171"></a>

## absl::time_internal::cctz::TimeZoneIf::MakeTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_if.h, строка 44 · prototype

```
time_zone::civil_lookup absl::time_internal::cctz::TimeZoneIf::MakeTime(const civil_second & cs) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2071172"></a>

## absl::time_internal::cctz::TimeZoneIf::NextTransition

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_if.h, строка 46 · prototype

```
bool absl::time_internal::cctz::TimeZoneIf::NextTransition(const time_point<seconds> & tp,time_zone::civil_transition * trans) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2071173"></a>

## absl::time_internal::cctz::TimeZoneIf::PrevTransition

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_if.h, строка 48 · prototype

```
bool absl::time_internal::cctz::TimeZoneIf::PrevTransition(const time_point<seconds> & tp,time_zone::civil_transition * trans) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2071174"></a>

## absl::time_internal::cctz::TimeZoneIf::Version

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_if.h, строка 51 · prototype

```
std::string absl::time_internal::cctz::TimeZoneIf::Version() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2071175"></a>

## absl::time_internal::cctz::TimeZoneIf::Description

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_if.h, строка 52 · prototype

```
std::string absl::time_internal::cctz::TimeZoneIf::Description() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2071176"></a>

## absl::time_internal::cctz::TimeZoneIf::TimeZoneIf

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_if.h, строка 55 · prototype

```
absl::time_internal::cctz::TimeZoneIf::TimeZoneIf()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071177"></a>

## absl::time_internal::cctz::TimeZoneIf::TimeZoneIf

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_if.h, строка 56 · prototype

```
absl::time_internal::cctz::TimeZoneIf::TimeZoneIf(const TimeZoneIf &)
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2071178"></a>

## absl::time_internal::cctz::TimeZoneIf::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_if.h, строка 57 · prototype

```
TimeZoneIf & absl::time_internal::cctz::TimeZoneIf::operator =(const TimeZoneIf &)
```

Явное объявление · строки 57–57

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2071179"></a>

## absl::time_internal::cctz::ToUnixSeconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_if.h, строка 64 · function

```
std::int_fast64_t absl::time_internal::cctz::ToUnixSeconds(const time_point<seconds> & tp)
```

AST · строки 64–68

```
65 Возвращает (tp - std::chrono::time_point_cast<seconds>( std::chrono::system_clock::from_time_t(0))) .count()
```

<a id="sym-2071180"></a>

## absl::time_internal::cctz::FromUnixSeconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_if.h, строка 69 · function

```
time_point<seconds> absl::time_internal::cctz::FromUnixSeconds(std::int_fast64_t t)
```

AST · строки 69–73

```
70 Возвращает std::chrono::time_point_cast<seconds>( std::chrono::system_clock::from_time_t(0)) + seconds(t)
```

<a id="sym-2071181"></a>

## absl::time_internal::cctz::time_zone::Impl::UTC

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_impl.h, строка 36 · prototype

```
time_zone absl::time_internal::cctz::time_zone::Impl::UTC()
```

Комментарий исходника

```
The UTC time zone. Also used for other time zones that fail to load.
```

<a id="sym-2071182"></a>

## absl::time_internal::cctz::time_zone::Impl::LoadTimeZone

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_impl.h, строка 40 · prototype

```
bool absl::time_internal::cctz::time_zone::Impl::LoadTimeZone(const std::string & name,time_zone * tz)
```

Комментарий исходника

```
Load a named time zone. Returns false if the name is invalid, or if
some other kind of error occurs. Note that loading "UTC" never fails.
```

<a id="sym-2071183"></a>

## absl::time_internal::cctz::time_zone::Impl::ClearTimeZoneMapTestOnly

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_impl.h, строка 44 · prototype

```
void absl::time_internal::cctz::time_zone::Impl::ClearTimeZoneMapTestOnly()
```

Комментарий исходника

```
Clears the map of cached time zones.  Primarily for use in benchmarks
that gauge the performance of loading/parsing the time-zone data.
```

<a id="sym-2071184"></a>

## absl::time_internal::cctz::time_zone::Impl::Name

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_impl.h, строка 47 · function

```
const std::string & absl::time_internal::cctz::time_zone::Impl::Name() const
```

Границы Ctags · строки 47–50

```
49 Возвращает name_
```

<a id="sym-2071185"></a>

## absl::time_internal::cctz::time_zone::Impl::BreakTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_impl.h, строка 53 · function

```
time_zone::absolute_lookup absl::time_internal::cctz::time_zone::Impl::BreakTime(const time_point<seconds> & tp) const
```

Возвращает результат zone_->BreakTime с аргументами tp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–55

```
54 Возвращает zone_->BreakTime(tp)
```

<a id="sym-2071186"></a>

## absl::time_internal::cctz::time_zone::Impl::MakeTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_impl.h, строка 60 · function

```
time_zone::civil_lookup absl::time_internal::cctz::time_zone::Impl::MakeTime(const civil_second & cs) const
```

Возвращает результат zone_->MakeTime с аргументами cs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–62

```
61 Возвращает zone_->MakeTime(cs)
```

<a id="sym-2071187"></a>

## absl::time_internal::cctz::time_zone::Impl::NextTransition

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_impl.h, строка 65 · function

```
bool absl::time_internal::cctz::time_zone::Impl::NextTransition(const time_point<seconds> & tp,time_zone::civil_transition * trans) const
```

Возвращает результат zone_->NextTransition с аргументами tp, trans. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает zone_->NextTransition(tp, trans)
```

<a id="sym-2071188"></a>

## absl::time_internal::cctz::time_zone::Impl::PrevTransition

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_impl.h, строка 69 · function

```
bool absl::time_internal::cctz::time_zone::Impl::PrevTransition(const time_point<seconds> & tp,time_zone::civil_transition * trans) const
```

Возвращает результат zone_->PrevTransition с аргументами tp, trans. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает zone_->PrevTransition(tp, trans)
```

<a id="sym-2071189"></a>

## absl::time_internal::cctz::time_zone::Impl::Version

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_impl.h, строка 75 · function

```
std::string absl::time_internal::cctz::time_zone::Impl::Version() const
```

Возвращает результат zone_->Version без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает zone_->Version()
```

<a id="sym-2071190"></a>

## absl::time_internal::cctz::time_zone::Impl::Description

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_impl.h, строка 78 · function

```
std::string absl::time_internal::cctz::time_zone::Impl::Description() const
```

Возвращает результат zone_->Description без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает zone_->Description()
```

<a id="sym-2071191"></a>

## absl::time_internal::cctz::time_zone::Impl::Impl

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_impl.h, строка 81 · prototype

```
absl::time_internal::cctz::time_zone::Impl::Impl()
```

Реализация для этой записи пока не установлена.

<a id="sym-2071192"></a>

## absl::time_internal::cctz::time_zone::Impl::Impl

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_impl.h, строка 82 · prototype

```
absl::time_internal::cctz::time_zone::Impl::Impl(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071193"></a>

## absl::time_internal::cctz::time_zone::Impl::Impl

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_impl.h, строка 83 · prototype

```
absl::time_internal::cctz::time_zone::Impl::Impl(const Impl &)
```

Явное объявление · строки 83–83

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2071194"></a>

## absl::time_internal::cctz::time_zone::Impl::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_impl.h, строка 84 · prototype

```
Impl & absl::time_internal::cctz::time_zone::Impl::operator =(const Impl &)
```

Явное объявление · строки 84–84

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2071195"></a>

## absl::time_internal::cctz::time_zone::Impl::UTCImpl

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_impl.h, строка 86 · prototype

```
const Impl * absl::time_internal::cctz::time_zone::Impl::UTCImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-2071196"></a>

## absl::time_internal::cctz::Transition::ByUnixTime::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_info.h, строка 45 · function

```
bool absl::time_internal::cctz::Transition::ByUnixTime::operator ()(const Transition & lhs,const Transition & rhs) const
```

Результат определяет оператор < для левого операнда lhs.unix_time и правого операнда rhs.unix_time.

AST · строки 45–47

```
46 Возвращает lhs.unix_time < rhs.unix_time
```

<a id="sym-2071197"></a>

## absl::time_internal::cctz::Transition::ByCivilTime::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_info.h, строка 50 · function

```
bool absl::time_internal::cctz::Transition::ByCivilTime::operator ()(const Transition & lhs,const Transition & rhs) const
```

Результат определяет оператор < для левого операнда lhs.civil_sec и правого операнда rhs.civil_sec.

AST · строки 50–52

```
51 Возвращает lhs.civil_sec < rhs.civil_sec
```

<a id="sym-2071198"></a>

## absl::time_internal::cctz::TimeZoneInfo::UTC

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_info.h, строка 69 · prototype

```
std::unique_ptr<TimeZoneInfo> absl::time_internal::cctz::TimeZoneInfo::UTC()
```

Комментарий исходника

```
Factories.
```

<a id="sym-2071199"></a>

## absl::time_internal::cctz::TimeZoneInfo::Make

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_info.h, строка 70 · prototype

```
std::unique_ptr<TimeZoneInfo> absl::time_internal::cctz::TimeZoneInfo::Make(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071200"></a>

## absl::time_internal::cctz::TimeZoneInfo::BreakTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_info.h, строка 73 · prototype

```
time_zone::absolute_lookup absl::time_internal::cctz::TimeZoneInfo::BreakTime(const time_point<seconds> & tp) const
```

Комментарий исходника

```
TimeZoneIf implementations.
```

<a id="sym-2071201"></a>

## absl::time_internal::cctz::TimeZoneInfo::MakeTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_info.h, строка 75 · prototype

```
time_zone::civil_lookup absl::time_internal::cctz::TimeZoneInfo::MakeTime(const civil_second & cs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2071202"></a>

## absl::time_internal::cctz::TimeZoneInfo::NextTransition

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_info.h, строка 76 · prototype

```
bool absl::time_internal::cctz::TimeZoneInfo::NextTransition(const time_point<seconds> & tp,time_zone::civil_transition * trans) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2071203"></a>

## absl::time_internal::cctz::TimeZoneInfo::PrevTransition

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_info.h, строка 78 · prototype

```
bool absl::time_internal::cctz::TimeZoneInfo::PrevTransition(const time_point<seconds> & tp,time_zone::civil_transition * trans) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2071204"></a>

## absl::time_internal::cctz::TimeZoneInfo::Version

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_info.h, строка 80 · prototype

```
std::string absl::time_internal::cctz::TimeZoneInfo::Version() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2071205"></a>

## absl::time_internal::cctz::TimeZoneInfo::Description

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_info.h, строка 81 · prototype

```
std::string absl::time_internal::cctz::TimeZoneInfo::Description() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2071206"></a>

## absl::time_internal::cctz::TimeZoneInfo::TimeZoneInfo

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_info.h, строка 84 · prototype

```
absl::time_internal::cctz::TimeZoneInfo::TimeZoneInfo()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071207"></a>

## absl::time_internal::cctz::TimeZoneInfo::TimeZoneInfo

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_info.h, строка 85 · prototype

```
absl::time_internal::cctz::TimeZoneInfo::TimeZoneInfo(const TimeZoneInfo &)
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2071208"></a>

## absl::time_internal::cctz::TimeZoneInfo::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_info.h, строка 86 · prototype

```
TimeZoneInfo & absl::time_internal::cctz::TimeZoneInfo::operator =(const TimeZoneInfo &)
```

Явное объявление · строки 86–86

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2071209"></a>

## absl::time_internal::cctz::TimeZoneInfo::GetTransitionType

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_info.h, строка 88 · prototype

```
bool absl::time_internal::cctz::TimeZoneInfo::GetTransitionType(std::int_fast32_t utc_offset,bool is_dst,const std::string & abbr,std::uint_least8_t * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071210"></a>

## absl::time_internal::cctz::TimeZoneInfo::EquivTransitions

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_info.h, строка 90 · prototype

```
bool absl::time_internal::cctz::TimeZoneInfo::EquivTransitions(std::uint_fast8_t tt1_index,std::uint_fast8_t tt2_index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2071211"></a>

## absl::time_internal::cctz::TimeZoneInfo::ExtendTransitions

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_info.h, строка 92 · prototype

```
bool absl::time_internal::cctz::TimeZoneInfo::ExtendTransitions()
```

Реализация для этой записи пока не установлена.

<a id="sym-2071212"></a>

## absl::time_internal::cctz::TimeZoneInfo::ResetToBuiltinUTC

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_info.h, строка 94 · prototype

```
bool absl::time_internal::cctz::TimeZoneInfo::ResetToBuiltinUTC(const seconds & offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071213"></a>

## absl::time_internal::cctz::TimeZoneInfo::Load

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_info.h, строка 95 · prototype

```
bool absl::time_internal::cctz::TimeZoneInfo::Load(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071214"></a>

## absl::time_internal::cctz::TimeZoneInfo::Load

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_info.h, строка 96 · prototype

```
bool absl::time_internal::cctz::TimeZoneInfo::Load(ZoneInfoSource * zip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071215"></a>

## absl::time_internal::cctz::TimeZoneInfo::LocalTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_info.h, строка 99 · prototype

```
time_zone::absolute_lookup absl::time_internal::cctz::TimeZoneInfo::LocalTime(std::int_fast64_t unix_time,const TransitionType & tt) const
```

Комментарий исходника

```
Helpers for BreakTime() and MakeTime().
```

<a id="sym-2071216"></a>

## absl::time_internal::cctz::TimeZoneInfo::LocalTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_info.h, строка 101 · prototype

```
time_zone::absolute_lookup absl::time_internal::cctz::TimeZoneInfo::LocalTime(std::int_fast64_t unix_time,const Transition & tr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2071217"></a>

## absl::time_internal::cctz::TimeZoneInfo::TimeLocal

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_info.h, строка 103 · prototype

```
time_zone::civil_lookup absl::time_internal::cctz::TimeZoneInfo::TimeLocal(const civil_second & cs,year_t c4_shift) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2071218"></a>

## absl::time_internal::cctz::TimeZoneLibC::Make

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_libc.h, строка 34 · prototype

```
std::unique_ptr<TimeZoneLibC> absl::time_internal::cctz::TimeZoneLibC::Make(const std::string & name)
```

Комментарий исходника

```
Factory.
```

<a id="sym-2071219"></a>

## absl::time_internal::cctz::TimeZoneLibC::BreakTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_libc.h, строка 37 · prototype

```
time_zone::absolute_lookup absl::time_internal::cctz::TimeZoneLibC::BreakTime(const time_point<seconds> & tp) const
```

Комментарий исходника

```
TimeZoneIf implementations.
```

<a id="sym-2071220"></a>

## absl::time_internal::cctz::TimeZoneLibC::MakeTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_libc.h, строка 39 · prototype

```
time_zone::civil_lookup absl::time_internal::cctz::TimeZoneLibC::MakeTime(const civil_second & cs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2071221"></a>

## absl::time_internal::cctz::TimeZoneLibC::NextTransition

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_libc.h, строка 40 · prototype

```
bool absl::time_internal::cctz::TimeZoneLibC::NextTransition(const time_point<seconds> & tp,time_zone::civil_transition * trans) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2071222"></a>

## absl::time_internal::cctz::TimeZoneLibC::PrevTransition

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_libc.h, строка 42 · prototype

```
bool absl::time_internal::cctz::TimeZoneLibC::PrevTransition(const time_point<seconds> & tp,time_zone::civil_transition * trans) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2071223"></a>

## absl::time_internal::cctz::TimeZoneLibC::Version

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_libc.h, строка 44 · prototype

```
std::string absl::time_internal::cctz::TimeZoneLibC::Version() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2071224"></a>

## absl::time_internal::cctz::TimeZoneLibC::Description

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_libc.h, строка 45 · prototype

```
std::string absl::time_internal::cctz::TimeZoneLibC::Description() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2071225"></a>

## absl::time_internal::cctz::TimeZoneLibC::TimeZoneLibC

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_libc.h, строка 48 · prototype

```
absl::time_internal::cctz::TimeZoneLibC::TimeZoneLibC(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071226"></a>

## absl::time_internal::cctz::TimeZoneLibC::TimeZoneLibC

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_libc.h, строка 49 · prototype

```
absl::time_internal::cctz::TimeZoneLibC::TimeZoneLibC(const TimeZoneLibC &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2071227"></a>

## absl::time_internal::cctz::TimeZoneLibC::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_libc.h, строка 50 · prototype

```
TimeZoneLibC & absl::time_internal::cctz::TimeZoneLibC::operator =(const TimeZoneLibC &)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2071228"></a>

## absl::time_internal::cctz::ParsePosixSpec

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/cctz/src/time_zone_posix.h, строка 125 · prototype

```
bool absl::time_internal::cctz::ParsePosixSpec(const std::string & spec,PosixTimeZone * res)
```

Комментарий исходника

```
Breaks down a POSIX time-zone specification into its constituent pieces,
filling in any missing values (DST offset, or start/end transition times)
with the standard-defined defaults. Returns false if the specification
could not be parsed (although some fields of *res may have been altered).
```

<a id="sym-2071229"></a>

## absl::time_internal::LoadTimeZone

Source/ThirdParty/abseil/20240722.0/include/absl/time/internal/test_util.h, строка 27 · prototype

```
absl::TimeZone absl::time_internal::LoadTimeZone(const std::string & name)
```

Комментарий исходника

```
Loads the named timezone, but dies on any failure.
```

<a id="sym-2071230"></a>

## absl::time_internal::FromUnixDuration

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 108 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION Time absl::time_internal::FromUnixDuration(Duration d)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071426)

<a id="sym-2071231"></a>

## absl::time_internal::ToUnixDuration

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 109 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::time_internal::ToUnixDuration(Time t)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071427)

<a id="sym-2071232"></a>

## absl::time_internal::GetRepHi

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 110 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION int64_t absl::time_internal::GetRepHi(Duration d)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071421)

<a id="sym-2071233"></a>

## absl::time_internal::GetRepLo

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 111 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION uint32_t absl::time_internal::GetRepLo(Duration d)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071422)

<a id="sym-2071234"></a>

## absl::time_internal::MakeDuration

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 112 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::time_internal::MakeDuration(int64_t hi,uint32_t lo)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071417)

<a id="sym-2071235"></a>

## absl::time_internal::MakeDuration

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 114 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::time_internal::MakeDuration(int64_t hi,int64_t lo)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071418)

<a id="sym-2071236"></a>

## absl::time_internal::MakePosDoubleDuration

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 116 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::time_internal::MakePosDoubleDuration(double n)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071419)

<a id="sym-2071237"></a>

## absl::time_internal::FromInt64

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 120 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::time_internal::FromInt64(int64_t v,std::ratio<1,N>)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071428)

<a id="sym-2071238"></a>

## absl::time_internal::FromInt64

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 122 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::time_internal::FromInt64(int64_t v,std::ratio<60>)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071429)

<a id="sym-2071239"></a>

## absl::time_internal::FromInt64

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 124 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::time_internal::FromInt64(int64_t v,std::ratio<3600>)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071430)

<a id="sym-2071240"></a>

## absl::Duration::Duration

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 175 · function

```
absl::Duration::Duration()
```

AST · строки 175–175

```
175 Инициализирует — : rep_hi_(0), rep_lo_(0)
175 Пустое тело функции.
```

<a id="sym-2071241"></a>

## absl::Duration::Duration

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 180 · function

```
absl::Duration::Duration(const Duration & d)
```

AST · строки 180–181

```
181 Инициализирует — : rep_hi_(d.rep_hi_), rep_lo_(d.rep_lo_)
181 Пустое тело функции.
```

<a id="sym-2071242"></a>

## absl::Duration::Duration

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 183 · prototype

```
absl::Duration::Duration(const Duration & d)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071241)

<a id="sym-2071243"></a>

## absl::Duration::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 185 · prototype

```
Duration & absl::Duration::operator =(const Duration & d)
```

Явное объявление · строки 185–185

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2071244"></a>

## absl::Duration::operator +=

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 188 · prototype

```
Duration & absl::Duration::operator +=(Duration d)
```

Комментарий исходника

```
Compound assignment operators.
```

<a id="sym-2071245"></a>

## absl::Duration::operator -=

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 189 · prototype

```
Duration & absl::Duration::operator -=(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071246"></a>

## absl::Duration::operator *=

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 190 · prototype

```
Duration & absl::Duration::operator *=(int64_t r)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071247"></a>

## absl::Duration::operator *=

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 191 · prototype

```
Duration & absl::Duration::operator *=(double r)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071248"></a>

## absl::Duration::operator /=

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 192 · prototype

```
Duration & absl::Duration::operator /=(int64_t r)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071249"></a>

## absl::Duration::operator /=

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 193 · prototype

```
Duration & absl::Duration::operator /=(double r)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071250"></a>

## absl::Duration::operator %=

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 194 · prototype

```
Duration & absl::Duration::operator %=(Duration rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071251"></a>

## absl::Duration::operator *=

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 204 · function

```
Duration & absl::Duration::operator *=(T r)
```

Границы Ctags · строки 204–207

```
205 Объявляет — int64_t x = r;
206 Возвращает *this *= x
```

<a id="sym-2071252"></a>

## absl::Duration::operator /=

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 210 · function

```
Duration & absl::Duration::operator /=(T r)
```

Границы Ctags · строки 210–213

```
211 Объявляет — int64_t x = r;
212 Возвращает *this /= x
```

<a id="sym-2071253"></a>

## absl::Duration::operator *=

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 216 · function

```
Duration & absl::Duration::operator *=(T r)
```

Границы Ctags · строки 216–219

```
217 Объявляет — double x = r;
218 Возвращает *this *= x
```

<a id="sym-2071254"></a>

## absl::Duration::operator /=

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 222 · function

```
Duration & absl::Duration::operator /=(T r)
```

Границы Ctags · строки 222–225

```
223 Объявляет — double x = r;
224 Возвращает *this /= x
```

<a id="sym-2071255"></a>

## absl::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 228 · function

```
H absl::AbslHashValue(H h,Duration d)
```

AST · строки 228–230

```
229 Возвращает H::combine(std::move(h), d.rep_hi_.Get(), d.rep_lo_)
```

<a id="sym-2071256"></a>

## absl::Duration::Duration

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 237 · function

```
absl::Duration::Duration(int64_t hi,uint32_t lo)
```

AST · строки 237–237

```
237 Инициализирует — : rep_hi_(hi), rep_lo_(lo)
237 Пустое тело функции.
```

<a id="sym-2071257"></a>

## absl::Duration::HiRep::HiRep

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 245 · prototype

```
absl::Duration::HiRep::HiRep()
```

Явное объявление · строки 245–245

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071258"></a>

## absl::Duration::HiRep::HiRep

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 247 · prototype

```
absl::Duration::HiRep::HiRep(const HiRep &)
```

Явное объявление · строки 247–247

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071259"></a>

## absl::Duration::HiRep::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 248 · prototype

```
HiRep & absl::Duration::HiRep::operator =(const HiRep &)
```

Явное объявление · строки 248–248

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2071260"></a>

## absl::Duration::HiRep::HiRep

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 250 · function

```
absl::Duration::HiRep::HiRep(const int64_t value)
```

Границы Ctags · строки 250–262

```
261 Записывает в *this значение value
```

<a id="sym-2071261"></a>

## absl::Duration::HiRep::Get

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 264 · function

```
int64_t absl::Duration::HiRep::Get() const
```

AST · строки 264–282

```
265 Объявляет — const uint64_t unsigned_value = (static_cast<uint64_t>(hi_) << 32) | static_cast<uint64_t>(lo_);
273 Операция — static_assert( (static_cast<int64_t>((std::numeric_limits<uint64_t>::max)()) == int64_t{-1}) && (static_cast<int64_t>(static_cast<uint64_t>( (std::numeric_limits<int64_t>::max)()) + 1) == (std::numeric_limits<int64_t>::min)()), "static_cast<int64_t>(uint64_t) does not have c++20 semantics");
281 Возвращает static_cast<int64_t>(unsigned_value)
```

<a id="sym-2071262"></a>

## absl::Duration::HiRep::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 284 · function

```
HiRep & absl::Duration::HiRep::operator =(const int64_t value)
```

Границы Ctags · строки 284–293

```
289 Объявляет — const auto unsigned_value = static_cast<uint64_t>(value);
290 Записывает в hi_ значение static_cast<uint32_t>(unsigned_value >> 32)
291 Записывает в lo_ значение static_cast<uint32_t>(unsigned_value)
292 Возвращает *this
```

<a id="sym-2071263"></a>

## absl::operator <=>

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 318 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION std::strong_ordering absl::operator <=>(Duration lhs,Duration rhs)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071443)

<a id="sym-2071264"></a>

## absl::operator <

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 323 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION bool absl::operator <(Duration lhs,Duration rhs)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071442)

<a id="sym-2071265"></a>

## absl::operator >

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 325 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION bool absl::operator >(Duration lhs,Duration rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 325–328

```
327 Возвращает rhs < lhs
```

<a id="sym-2071266"></a>

## absl::operator >=

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 329 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION bool absl::operator >=(Duration lhs,Duration rhs)
```

AST · строки 329–332

```
331 Возвращает !(lhs < rhs)
```

<a id="sym-2071267"></a>

## absl::operator <=

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 333 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION bool absl::operator <=(Duration lhs,Duration rhs)
```

AST · строки 333–336

```
335 Возвращает !(rhs < lhs)
```

<a id="sym-2071268"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 337 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION bool absl::operator ==(Duration lhs,Duration rhs)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071444)

<a id="sym-2071269"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 339 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION bool absl::operator !=(Duration lhs,Duration rhs)
```

AST · строки 339–342

```
341 Возвращает !(lhs == rhs)
```

<a id="sym-2071270"></a>

## absl::operator -

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 345 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::operator -(Duration d)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071445)

Комментарий исходника

```
Additive Operators
```

<a id="sym-2071271"></a>

## absl::operator +

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 346 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::operator +(Duration lhs,Duration rhs)
```

AST · строки 346–349

```
348 Возвращает lhs += rhs
```

<a id="sym-2071272"></a>

## absl::operator -

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 350 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::operator -(Duration lhs,Duration rhs)
```

AST · строки 350–353

```
352 Возвращает lhs -= rhs
```

<a id="sym-2071273"></a>

## absl::IDivDuration

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 383 · prototype

```
int64_t absl::IDivDuration(Duration num,Duration den,Duration * rem)
```

Комментарий исходника

```
IDivDuration()

Divides a numerator `Duration` by a denominator `Duration`, returning the
quotient and remainder. The remainder always has the same sign as the
numerator. The returned quotient and remainder respect the identity:

numerator = denominator * quotient + remainder

Returned quotients are capped to the range of `int64_t`, with the difference
spilling into the remainder to uphold the above identity. This means that the
remainder returned could differ from the remainder returned by
`Duration::operator%` for huge quotients.

See also the notes on `InfiniteDuration()` below regarding the behavior of
division involving zero and infinite durations.

Example:

constexpr absl::Duration a =
absl::Seconds(std::numeric_limits<int64_t>::max());  // big
constexpr absl::Duration b = absl::Nanoseconds(1);       // small

absl::Duration rem = a % b;
// rem == absl::ZeroDuration()

// Here, q would overflow int64_t, so rem accounts for the difference.
int64_t q = absl::IDivDuration(a, b, &rem);
// q == std::numeric_limits<int64_t>::max(), rem == a - b * q
```

<a id="sym-2071274"></a>

## absl::FDivDuration

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 397 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION double absl::FDivDuration(Duration num,Duration den)
```

Комментарий исходника

```
FDivDuration()

Divides a `Duration` numerator into a fractional number of units of a
`Duration` denominator.

See also the notes on `InfiniteDuration()` below regarding the behavior of
division involving zero and infinite durations.

Example:

double d = absl::FDivDuration(absl::Milliseconds(1500), absl::Seconds(1));
// d == 1.5
```

<a id="sym-2071275"></a>

## absl::operator *

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 402 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::operator *(Duration lhs,T rhs)
```

AST · строки 402–404

```
403 Возвращает lhs *= rhs
```

<a id="sym-2071276"></a>

## absl::operator *

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 406 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::operator *(T lhs,Duration rhs)
```

AST · строки 406–408

```
407 Возвращает rhs *= lhs
```

<a id="sym-2071277"></a>

## absl::operator /

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 410 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::operator /(Duration lhs,T rhs)
```

AST · строки 410–412

```
411 Возвращает lhs /= rhs
```

<a id="sym-2071278"></a>

## absl::operator /

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 413 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION int64_t absl::operator /(Duration lhs,Duration rhs)
```

Возвращает результат IDivDuration с аргументами lhs, rhs, &lhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–417

```
415 Возвращает IDivDuration(lhs, rhs, &lhs)
```

<a id="sym-2071279"></a>

## absl::operator %

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 418 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::operator %(Duration lhs,Duration rhs)
```

AST · строки 418–421

```
420 Возвращает lhs %= rhs
```

<a id="sym-2071280"></a>

## absl::ZeroDuration

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 427 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::ZeroDuration()
```

Возвращает результат Duration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–429

```
428 Возвращает Duration()
```

<a id="sym-2071281"></a>

## absl::AbsDuration

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 434 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::AbsDuration(Duration d)
```

AST · строки 434–436

```
435 Возвращает (d < ZeroDuration()) ? -d : d
```

<a id="sym-2071282"></a>

## absl::Trunc

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 446 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::Trunc(Duration d,Duration unit)
```

Комментарий исходника

```
Trunc()

Truncates a duration (toward zero) to a multiple of a non-zero unit.

Example:

absl::Duration d = absl::Nanoseconds(123456789);
absl::Duration a = absl::Trunc(d, absl::Microseconds(1));  // 123456us
```

<a id="sym-2071283"></a>

## absl::Floor

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 457 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::Floor(Duration d,Duration unit)
```

Комментарий исходника

```
Floor()

Floors a duration using the passed duration unit to its largest value not
greater than the duration.

Example:

absl::Duration d = absl::Nanoseconds(123456789);
absl::Duration b = absl::Floor(d, absl::Microseconds(1));  // 123456us
```

<a id="sym-2071284"></a>

## absl::Ceil

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 468 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::Ceil(Duration d,Duration unit)
```

Комментарий исходника

```
Ceil()

Returns the ceiling of a duration using the passed duration unit to its
smallest value not less than the duration.

Example:

absl::Duration d = absl::Nanoseconds(123456789);
absl::Duration c = absl::Ceil(d, absl::Microseconds(1));   // 123457us
```

<a id="sym-2071285"></a>

## absl::InfiniteDuration

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 504 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::InfiniteDuration()
```

[Разбор связанной реализации](symbols-2072.md#sym-2071446)

Комментарий исходника

```
InfiniteDuration()

Returns an infinite `Duration`.  To get a `Duration` representing negative
infinity, use `-InfiniteDuration()`.

Duration arithmetic overflows to +/- infinity and saturates. In general,
arithmetic with `Duration` infinities is similar to IEEE 754 infinities
except where IEEE 754 NaN would be involved, in which case +/-
`InfiniteDuration()` is used in place of a "nan" Duration.

Examples:

constexpr absl::Duration inf = absl::InfiniteDuration();
const absl::Duration d = ... any finite duration ...

inf == inf + inf
inf == inf + d
inf == inf - inf
-inf == d - inf

inf == d * 1e100
inf == inf / 2
0 == d / inf
INT64_MAX == inf / d

d < inf
-inf < d

// Division by zero returns infinity, or INT64_MIN/MAX where appropriate.
inf == d / 0
INT64_MAX == d / absl::ZeroDuration()

The examples involving the `/` operator above also apply to `IDivDuration()`
and `FDivDuration()`.
```

<a id="sym-2071286"></a>

## absl::Nanoseconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 528 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::Nanoseconds(T n)
```

Возвращает результат time_internal::FromInt64 с аргументами n, std::nano{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–530

```
529 Возвращает time_internal::FromInt64(n, std::nano{})
```

<a id="sym-2071287"></a>

## absl::Microseconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 532 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::Microseconds(T n)
```

Возвращает результат time_internal::FromInt64 с аргументами n, std::micro{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–534

```
533 Возвращает time_internal::FromInt64(n, std::micro{})
```

<a id="sym-2071288"></a>

## absl::Milliseconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 536 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::Milliseconds(T n)
```

Возвращает результат time_internal::FromInt64 с аргументами n, std::milli{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–538

```
537 Возвращает time_internal::FromInt64(n, std::milli{})
```

<a id="sym-2071289"></a>

## absl::Seconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 540 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::Seconds(T n)
```

Возвращает результат time_internal::FromInt64 с аргументами n, std::ratio<1>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 540–542

```
541 Возвращает time_internal::FromInt64(n, std::ratio<1>{})
```

<a id="sym-2071290"></a>

## absl::Minutes

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 544 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::Minutes(T n)
```

Возвращает результат time_internal::FromInt64 с аргументами n, std::ratio<60>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–546

```
545 Возвращает time_internal::FromInt64(n, std::ratio<60>{})
```

<a id="sym-2071291"></a>

## absl::Hours

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 548 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::Hours(T n)
```

Возвращает результат time_internal::FromInt64 с аргументами n, std::ratio<3600>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 548–550

```
549 Возвращает time_internal::FromInt64(n, std::ratio<3600>{})
```

<a id="sym-2071292"></a>

## absl::Nanoseconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 562 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::Nanoseconds(T n)
```

AST · строки 562–564

```
563 Возвращает n * Nanoseconds(1)
```

<a id="sym-2071293"></a>

## absl::Microseconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 566 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::Microseconds(T n)
```

AST · строки 566–568

```
567 Возвращает n * Microseconds(1)
```

<a id="sym-2071294"></a>

## absl::Milliseconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 570 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::Milliseconds(T n)
```

AST · строки 570–572

```
571 Возвращает n * Milliseconds(1)
```

<a id="sym-2071295"></a>

## absl::Seconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 574 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::Seconds(T n)
```

AST · строки 574–586

```
575 Если (n >= 0)
576   Если (n >= static_cast<T>((std::numeric_limits<int64_t>::max)()))
577     Возвращает InfiniteDuration()
579   Возвращает time_internal::MakePosDoubleDuration(n)
580 Иначе
581   Если (std::isnan(n))
582     Возвращает std::signbit(n) ? -InfiniteDuration() : InfiniteDuration()
583   Если (n <= (std::numeric_limits<int64_t>::min)())
583     Возвращает -InfiniteDuration()
584   Возвращает -time_internal::MakePosDoubleDuration(-n)
```

<a id="sym-2071296"></a>

## absl::Minutes

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 588 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::Minutes(T n)
```

AST · строки 588–590

```
589 Возвращает n * Minutes(1)
```

<a id="sym-2071297"></a>

## absl::Hours

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 592 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::Hours(T n)
```

AST · строки 592–594

```
593 Возвращает n * Hours(1)
```

<a id="sym-2071298"></a>

## absl::ToInt64Nanoseconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 612 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION int64_t absl::ToInt64Nanoseconds(Duration d)
```

Комментарий исходника

```
ToInt64Nanoseconds()
ToInt64Microseconds()
ToInt64Milliseconds()
ToInt64Seconds()
ToInt64Minutes()
ToInt64Hours()

Helper functions that convert a Duration to an integral count of the
indicated unit. These return the same results as the `IDivDuration()`
function, though they usually do so more efficiently; see the
documentation of `IDivDuration()` for details about overflow, etc.

Example:

absl::Duration d = absl::Milliseconds(1500);
int64_t isec = absl::ToInt64Seconds(d);  // isec == 1
```

<a id="sym-2071299"></a>

## absl::ToInt64Microseconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 613 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION int64_t absl::ToInt64Microseconds(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071300"></a>

## absl::ToInt64Milliseconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 614 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION int64_t absl::ToInt64Milliseconds(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071301"></a>

## absl::ToInt64Seconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 615 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION int64_t absl::ToInt64Seconds(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071302"></a>

## absl::ToInt64Minutes

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 616 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION int64_t absl::ToInt64Minutes(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071303"></a>

## absl::ToInt64Hours

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 617 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION int64_t absl::ToInt64Hours(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071304"></a>

## absl::ToDoubleNanoseconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 634 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION double absl::ToDoubleNanoseconds(Duration d)
```

Комментарий исходника

```
ToDoubleNanoseconds()
ToDoubleMicroseconds()
ToDoubleMilliseconds()
ToDoubleSeconds()
ToDoubleMinutes()
ToDoubleHours()

Helper functions that convert a Duration to a floating point count of the
indicated unit. These functions are shorthand for the `FDivDuration()`
function above; see its documentation for details about overflow, etc.

Example:

absl::Duration d = absl::Milliseconds(1500);
double dsec = absl::ToDoubleSeconds(d);  // dsec == 1.5
```

<a id="sym-2071305"></a>

## absl::ToDoubleMicroseconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 635 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION double absl::ToDoubleMicroseconds(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071306"></a>

## absl::ToDoubleMilliseconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 636 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION double absl::ToDoubleMilliseconds(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071307"></a>

## absl::ToDoubleSeconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 637 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION double absl::ToDoubleSeconds(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071308"></a>

## absl::ToDoubleMinutes

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 638 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION double absl::ToDoubleMinutes(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071309"></a>

## absl::ToDoubleHours

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 639 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION double absl::ToDoubleHours(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071310"></a>

## absl::FromChrono

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 649 · prototype

```
ABSL_ATTRIBUTE_PURE_FUNCTION Duration absl::FromChrono(const std::chrono::nanoseconds & d)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071447)

Комментарий исходника

```
FromChrono()

Converts any of the pre-defined std::chrono durations to an absl::Duration.

Example:

std::chrono::milliseconds ms(123);
absl::Duration d = absl::FromChrono(ms);
```

<a id="sym-2071311"></a>

## absl::FromChrono

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 651 · prototype

```
ABSL_ATTRIBUTE_PURE_FUNCTION Duration absl::FromChrono(const std::chrono::microseconds & d)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071448)

<a id="sym-2071312"></a>

## absl::FromChrono

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 653 · prototype

```
ABSL_ATTRIBUTE_PURE_FUNCTION Duration absl::FromChrono(const std::chrono::milliseconds & d)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071449)

<a id="sym-2071313"></a>

## absl::FromChrono

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 655 · prototype

```
ABSL_ATTRIBUTE_PURE_FUNCTION Duration absl::FromChrono(const std::chrono::seconds & d)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071450)

<a id="sym-2071314"></a>

## absl::FromChrono

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 657 · prototype

```
ABSL_ATTRIBUTE_PURE_FUNCTION Duration absl::FromChrono(const std::chrono::minutes & d)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071451)

<a id="sym-2071315"></a>

## absl::FromChrono

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 659 · prototype

```
ABSL_ATTRIBUTE_PURE_FUNCTION Duration absl::FromChrono(const std::chrono::hours & d)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071452)

<a id="sym-2071316"></a>

## absl::ToChronoNanoseconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 680 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION std::chrono::nanoseconds absl::ToChronoNanoseconds(Duration d)
```

Комментарий исходника

```
ToChronoNanoseconds()
ToChronoMicroseconds()
ToChronoMilliseconds()
ToChronoSeconds()
ToChronoMinutes()
ToChronoHours()

Converts an absl::Duration to any of the pre-defined std::chrono durations.
If overflow would occur, the returned value will saturate at the min/max
chrono duration value instead.

Example:

absl::Duration d = absl::Microseconds(123);
auto x = absl::ToChronoMicroseconds(d);
auto y = absl::ToChronoNanoseconds(d);  // x == y
auto z = absl::ToChronoSeconds(absl::InfiniteDuration());
// z == std::chrono::seconds::max()
```

<a id="sym-2071317"></a>

## absl::ToChronoMicroseconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 682 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION std::chrono::microseconds absl::ToChronoMicroseconds(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071318"></a>

## absl::ToChronoMilliseconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 684 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION std::chrono::milliseconds absl::ToChronoMilliseconds(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071319"></a>

## absl::ToChronoSeconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 686 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION std::chrono::seconds absl::ToChronoSeconds(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071320"></a>

## absl::ToChronoMinutes

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 687 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION std::chrono::minutes absl::ToChronoMinutes(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071321"></a>

## absl::ToChronoHours

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 688 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION std::chrono::hours absl::ToChronoHours(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071322"></a>

## absl::FormatDuration

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 694 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION std::string absl::FormatDuration(Duration d)
```

Комментарий исходника

```
FormatDuration()

Returns a string representing the duration in the form "72h3m0.5s".
Returns "inf" or "-inf" for +/- `InfiniteDuration()`.
```

<a id="sym-2071323"></a>

## absl::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 697 · function

```
std::ostream & absl::operator <<(std::ostream & os,Duration d)
```

Границы Ctags · строки 697–699

```
698 Возвращает os << FormatDuration(d)
```

<a id="sym-2071324"></a>

## absl::AbslStringify

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 703 · function

```
void absl::AbslStringify(Sink & sink,Duration d)
```

AST · строки 703–705

```
704 Вызывает sink.Append(FormatDuration(d))
```

<a id="sym-2071325"></a>

## absl::ParseDuration

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 714 · prototype

```
bool absl::ParseDuration(absl::string_view dur_string,Duration * d)
```

Комментарий исходника

```
ParseDuration()

Parses a duration string consisting of a possibly signed sequence of
decimal numbers, each with an optional fractional part and a unit
suffix.  The valid suffixes are "ns", "us" "ms", "s", "m", and "h".
Simple examples include "300ms", "-1.5h", and "2h45m".  Parses "0" as
`ZeroDuration()`. Parses "inf" and "-inf" as +/- `InfiniteDuration()`.
```

<a id="sym-2071326"></a>

## absl::AbslParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 721 · prototype

```
bool absl::AbslParseFlag(absl::string_view text,Duration * dst,std::string * error)
```

Комментарий исходника

```
AbslParseFlag()

Parses a command-line flag string representation `text` into a Duration
value. Duration flags must be specified in a format that is valid input for
`absl::ParseDuration()`.
```

<a id="sym-2071327"></a>

## absl::AbslUnparseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 728 · prototype

```
std::string absl::AbslUnparseFlag(Duration d)
```

Комментарий исходника

```
AbslUnparseFlag()

Unparses a Duration value into a command-line string representation using
the format specified by `absl::ParseDuration()`.
```

<a id="sym-2071328"></a>

## absl::ParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 731 · prototype

```
ABSL_DEPRECATED ("Use AbslParseFlag() instead.")bool absl::ParseFlag(const std::string & text,Duration * dst,std::string * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071329"></a>

## absl::UnparseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 733 · prototype

```
absl::UnparseFlag(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071330"></a>

## absl::Time::Time

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 791 · prototype

```
absl::Time::Time()
```

Явное объявление · строки 791–791

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071331"></a>

## absl::Time::Time

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 794 · prototype

```
absl::Time::Time(const Time & t)
```

Явное объявление · строки 794–794

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071332"></a>

## absl::Time::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 795 · prototype

```
Time & absl::Time::operator =(const Time & t)
```

Явное объявление · строки 795–795

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2071333"></a>

## absl::Time::operator +=

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 798 · function

```
Time & absl::Time::operator +=(Duration d)
```

Границы Ctags · строки 798–801

```
799 Обновляет rep_ операцией += с d
800 Возвращает *this
```

<a id="sym-2071334"></a>

## absl::Time::operator -=

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 802 · function

```
Time & absl::Time::operator -=(Duration d)
```

Границы Ctags · строки 802–805

```
803 Обновляет rep_ операцией -= с d
804 Возвращает *this
```

<a id="sym-2071335"></a>

## absl::Time::In

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 844 · prototype

```
absl::Time::In(TimeZone tz) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2071336"></a>

## absl::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 848 · function

```
ABSL_INTERNAL_RESTORE_DEPRECATED_DECLARATION_WARNING H absl::AbslHashValue(H h,Time t)
```

AST · строки 848–850

```
849 Возвращает H::combine(std::move(h), t.rep_)
```

<a id="sym-2071337"></a>

## absl::Time::Time

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 866 · function

```
absl::Time::Time(Duration rep)
```

AST · строки 866–866

```
866 Инициализирует — : rep_(rep)
866 Пустое тело функции.
```

<a id="sym-2071338"></a>

## absl::operator <=>

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 873 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION std::strong_ordering absl::operator <=>(Time lhs,Time rhs)
```

Границы Ctags · строки 873–876

```
875 Возвращает lhs.rep_ <=> rhs.rep_
```

<a id="sym-2071339"></a>

## absl::operator <

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 880 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION bool absl::operator <(Time lhs,Time rhs)
```

Результат определяет оператор < для левого операнда lhs.rep_ и правого операнда rhs.rep_.

AST · строки 880–882

```
881 Возвращает lhs.rep_ < rhs.rep_
```

<a id="sym-2071340"></a>

## absl::operator >

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 883 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION bool absl::operator >(Time lhs,Time rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 883–885

```
884 Возвращает rhs < lhs
```

<a id="sym-2071341"></a>

## absl::operator >=

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 886 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION bool absl::operator >=(Time lhs,Time rhs)
```

AST · строки 886–888

```
887 Возвращает !(lhs < rhs)
```

<a id="sym-2071342"></a>

## absl::operator <=

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 889 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION bool absl::operator <=(Time lhs,Time rhs)
```

AST · строки 889–891

```
890 Возвращает !(rhs < lhs)
```

<a id="sym-2071343"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 892 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION bool absl::operator ==(Time lhs,Time rhs)
```

Результат определяет оператор == для левого операнда lhs.rep_ и правого операнда rhs.rep_.

AST · строки 892–894

```
893 Возвращает lhs.rep_ == rhs.rep_
```

<a id="sym-2071344"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 895 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION bool absl::operator !=(Time lhs,Time rhs)
```

AST · строки 895–897

```
896 Возвращает !(lhs == rhs)
```

<a id="sym-2071345"></a>

## absl::operator +

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 900 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Time absl::operator +(Time lhs,Duration rhs)
```

AST · строки 900–902

```
901 Возвращает lhs += rhs
```

<a id="sym-2071346"></a>

## absl::operator +

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 903 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Time absl::operator +(Duration lhs,Time rhs)
```

AST · строки 903–905

```
904 Возвращает rhs += lhs
```

<a id="sym-2071347"></a>

## absl::operator -

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 906 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Time absl::operator -(Time lhs,Duration rhs)
```

AST · строки 906–908

```
907 Возвращает lhs -= rhs
```

<a id="sym-2071348"></a>

## absl::operator -

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 909 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::operator -(Time lhs,Time rhs)
```

AST · строки 909–911

```
910 Возвращает lhs.rep_ - rhs.rep_
```

<a id="sym-2071349"></a>

## absl::UnixEpoch

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 916 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Time absl::UnixEpoch()
```

Возвращает результат Time без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 916–916

```
916 Возвращает Time()
```

<a id="sym-2071350"></a>

## absl::UniversalEpoch

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 922 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Time absl::UniversalEpoch()
```

AST · строки 922–927

```
925 Возвращает Time( time_internal::MakeDuration(-24 * 719162 * int64_t{3600}, uint32_t{0}))
```

<a id="sym-2071351"></a>

## absl::InfiniteFuture

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 932 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Time absl::InfiniteFuture()
```

AST · строки 932–935

```
933 Возвращает Time(time_internal::MakeDuration((std::numeric_limits<int64_t>::max)(), ~uint32_t{0}))
```

<a id="sym-2071352"></a>

## absl::InfinitePast

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 940 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Time absl::InfinitePast()
```

AST · строки 940–943

```
941 Возвращает Time(time_internal::MakeDuration((std::numeric_limits<int64_t>::min)(), ~uint32_t{0}))
```

<a id="sym-2071353"></a>

## absl::FromUnixNanos

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 955 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION Time absl::FromUnixNanos(int64_t ns)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071453)

Комментарий исходника

```
FromUnixNanos()
FromUnixMicros()
FromUnixMillis()
FromUnixSeconds()
FromTimeT()
FromUDate()
FromUniversal()

Creates an `absl::Time` from a variety of other representations.  See
https://unicode-org.github.io/icu/userguide/datetime/universaltimescale.html
```

<a id="sym-2071354"></a>

## absl::FromUnixMicros

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 956 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION Time absl::FromUnixMicros(int64_t us)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071454)

<a id="sym-2071355"></a>

## absl::FromUnixMillis

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 957 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION Time absl::FromUnixMillis(int64_t ms)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071455)

<a id="sym-2071356"></a>

## absl::FromUnixSeconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 958 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION Time absl::FromUnixSeconds(int64_t s)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071456)

<a id="sym-2071357"></a>

## absl::FromTimeT

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 959 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION Time absl::FromTimeT(time_t t)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071457)

<a id="sym-2071358"></a>

## absl::FromUDate

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 960 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION Time absl::FromUDate(double udate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071359"></a>

## absl::FromUniversal

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 961 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION Time absl::FromUniversal(int64_t universal)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071360"></a>

## absl::ToUnixNanos

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 977 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION int64_t absl::ToUnixNanos(Time t)
```

Комментарий исходника

```
ToUnixNanos()
ToUnixMicros()
ToUnixMillis()
ToUnixSeconds()
ToTimeT()
ToUDate()
ToUniversal()

Converts an `absl::Time` to a variety of other representations.  See
https://unicode-org.github.io/icu/userguide/datetime/universaltimescale.html

Note that these operations round down toward negative infinity where
necessary to adjust to the resolution of the result type.  Beware of
possible time_t over/underflow in ToTime{T,val,spec}() on 32-bit platforms.
```

<a id="sym-2071361"></a>

## absl::ToUnixMicros

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 978 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION int64_t absl::ToUnixMicros(Time t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071362"></a>

## absl::ToUnixMillis

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 979 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION int64_t absl::ToUnixMillis(Time t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071363"></a>

## absl::ToUnixSeconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 980 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION int64_t absl::ToUnixSeconds(Time t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071364"></a>

## absl::ToTimeT

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 981 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION time_t absl::ToTimeT(Time t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071365"></a>

## absl::ToUDate

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 982 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION double absl::ToUDate(Time t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071366"></a>

## absl::ToUniversal

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 983 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION int64_t absl::ToUniversal(Time t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071367"></a>

## absl::DurationFromTimespec

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 999 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::DurationFromTimespec(timespec ts)
```

Комментарий исходника

```
DurationFromTimespec()
DurationFromTimeval()
ToTimespec()
ToTimeval()
TimeFromTimespec()
TimeFromTimeval()
ToTimespec()
ToTimeval()

Some APIs use a timespec or a timeval as a Duration (e.g., nanosleep(2)
and select(2)), while others use them as a Time (e.g. clock_gettime(2)
and gettimeofday(2)), so conversion functions are provided for both cases.
The "to timespec/val" direction is easily handled via overloading, but
for "from timespec/val" the desired type is part of the function name.
```

<a id="sym-2071368"></a>

## absl::DurationFromTimeval

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1000 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::DurationFromTimeval(timeval tv)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071369"></a>

## absl::ToTimespec

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1001 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION timespec absl::ToTimespec(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071370"></a>

## absl::ToTimeval

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1002 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION timeval absl::ToTimeval(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071371"></a>

## absl::TimeFromTimespec

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1003 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION Time absl::TimeFromTimespec(timespec ts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071372"></a>

## absl::TimeFromTimeval

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1004 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION Time absl::TimeFromTimeval(timeval tv)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071373"></a>

## absl::ToTimespec

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1005 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION timespec absl::ToTimespec(Time t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071374"></a>

## absl::ToTimeval

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1006 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION timeval absl::ToTimeval(Time t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071375"></a>

## absl::FromChrono

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1018 · prototype

```
ABSL_ATTRIBUTE_PURE_FUNCTION Time absl::FromChrono(const std::chrono::system_clock::time_point & tp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071376"></a>

## absl::ToChronoTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1032 · prototype

```
ABSL_ATTRIBUTE_CONST_FUNCTION std::chrono::system_clock::time_point absl::ToChronoTime(Time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071377"></a>

## absl::AbslParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1048 · prototype

```
bool absl::AbslParseFlag(absl::string_view text,Time * t,std::string * error)
```

Комментарий исходника

```
AbslParseFlag()

Parses the command-line flag string representation `text` into a Time value.
Time flags must be specified in a format that matches absl::RFC3339_full.

For example:

--start_time=2016-01-02T03:04:05.678+08:00

Note: A UTC offset (or 'Z' indicating a zero-offset from UTC) is required.

Additionally, if you'd like to specify a time as a count of
seconds/milliseconds/etc from the Unix epoch, use an absl::Duration flag
and add that duration to absl::UnixEpoch() to get an absl::Time.
```

<a id="sym-2071378"></a>

## absl::AbslUnparseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1054 · prototype

```
std::string absl::AbslUnparseFlag(Time t)
```

Комментарий исходника

```
AbslUnparseFlag()

Unparses a Time value into a command-line string representation using
the format specified by `absl::ParseTime()`.
```

<a id="sym-2071379"></a>

## absl::ParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1057 · prototype

```
ABSL_DEPRECATED ("Use AbslParseFlag() instead.")bool absl::ParseFlag(const std::string & text,Time * t,std::string * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071380"></a>

## absl::UnparseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1059 · prototype

```
absl::UnparseFlag(Time t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071381"></a>

## absl::TimeZone::TimeZone

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1091 · function

```
absl::TimeZone::TimeZone(time_internal::cctz::time_zone tz)
```

AST · строки 1091–1091

```
1091 Инициализирует — : cz_(tz)
1091 Пустое тело функции.
```

<a id="sym-2071382"></a>

## absl::TimeZone::TimeZone

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1092 · prototype

```
absl::TimeZone::TimeZone()
```

Явное объявление · строки 1092–1092

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071383"></a>

## absl::TimeZone::TimeZone

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1095 · prototype

```
absl::TimeZone::TimeZone(const TimeZone &)
```

Явное объявление · строки 1095–1095

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071384"></a>

## absl::TimeZone::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1096 · prototype

```
TimeZone & absl::TimeZone::operator =(const TimeZone &)
```

Явное объявление · строки 1096–1096

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2071385"></a>

## absl::TimeZone::operator time_internal::cctz::time_zone

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1098 · function

```
absl::TimeZone::operator time_internal::cctz::time_zone() const
```

Границы Ctags · строки 1098–1098

```
1098 Возвращает cz_
```

<a id="sym-2071386"></a>

## absl::TimeZone::name

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1100 · function

```
std::string absl::TimeZone::name() const
```

Возвращает результат cz_.name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1100–1100

```
1100 Возвращает cz_.name()
```

<a id="sym-2071387"></a>

## absl::TimeZone::At

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1136 · prototype

```
CivilInfo absl::TimeZone::At(Time t) const
```

Комментарий исходника

```
TimeZone::At(Time)

Returns the civil time for this TimeZone at a certain `absl::Time`.
If the input time is infinite, the output civil second will be set to
CivilSecond::max() or min(), and the subsecond will be infinite.

Example:

const auto epoch = lax.At(absl::UnixEpoch());
// epoch.cs == 1969-12-31 16:00:00
// epoch.subsecond == absl::ZeroDuration()
// epoch.offset == -28800
// epoch.is_dst == false
// epoch.abbr == "PST"
```

<a id="sym-2071388"></a>

## absl::TimeZone::At

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1192 · prototype

```
TimeInfo absl::TimeZone::At(CivilSecond ct) const
```

Комментарий исходника

```
TimeZone::At(CivilSecond)

Returns an `absl::TimeInfo` containing the absolute time(s) for this
TimeZone at an `absl::CivilSecond`. When the civil time is skipped or
repeated, returns times calculated using the pre-transition and post-
transition UTC offsets, plus the transition time itself.

Examples:

// A unique civil time
const auto jan01 = lax.At(absl::CivilSecond(2011, 1, 1, 0, 0, 0));
// jan01.kind == TimeZone::TimeInfo::UNIQUE
// jan01.pre    is 2011-01-01 00:00:00 -0800
// jan01.trans  is 2011-01-01 00:00:00 -0800
// jan01.post   is 2011-01-01 00:00:00 -0800

// A Spring DST transition, when there is a gap in civil time
const auto mar13 = lax.At(absl::CivilSecond(2011, 3, 13, 2, 15, 0));
// mar13.kind == TimeZone::TimeInfo::SKIPPED
// mar13.pre   is 2011-03-13 03:15:00 -0700
// mar13.trans is 2011-03-13 03:00:00 -0700
// mar13.post  is 2011-03-13 01:15:00 -0800

// A Fall DST transition, when civil times are repeated
const auto nov06 = lax.At(absl::CivilSecond(2011, 11, 6, 1, 15, 0));
// nov06.kind == TimeZone::TimeInfo::REPEATED
// nov06.pre   is 2011-11-06 01:15:00 -0700
// nov06.trans is 2011-11-06 01:00:00 -0800
// nov06.post  is 2011-11-06 01:15:00 -0800
```

<a id="sym-2071389"></a>

## absl::TimeZone::NextTransition

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1229 · prototype

```
bool absl::TimeZone::NextTransition(Time t,CivilTransition * trans) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2071390"></a>

## absl::TimeZone::PrevTransition

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1230 · prototype

```
bool absl::TimeZone::PrevTransition(Time t,CivilTransition * trans) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2071391"></a>

## absl::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1233 · function

```
H absl::AbslHashValue(H h,TimeZone tz)
```

AST · строки 1233–1235

```
1234 Возвращает H::combine(std::move(h), tz.cz_)
```

<a id="sym-2071392"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1238 · function

```
bool absl::operator ==(TimeZone a,TimeZone b)
```

Результат определяет оператор == для левого операнда a.cz_ и правого операнда b.cz_.

AST · строки 1238–1238

```
1238 Возвращает a.cz_ == b.cz_
```

<a id="sym-2071393"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1239 · function

```
bool absl::operator !=(TimeZone a,TimeZone b)
```

Результат определяет оператор != для левого операнда a.cz_ и правого операнда b.cz_.

AST · строки 1239–1239

```
1239 Возвращает a.cz_ != b.cz_
```

<a id="sym-2071394"></a>

## absl::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1240 · function

```
std::ostream & absl::operator <<(std::ostream & os,TimeZone tz)
```

Границы Ctags · строки 1240–1242

```
1241 Возвращает os << tz.name()
```

<a id="sym-2071395"></a>

## absl::LoadTimeZone

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1252 · function

```
bool absl::LoadTimeZone(absl::string_view name,TimeZone * tz)
```

AST · строки 1252–1261

```
1253 Если (name == "localtime")
1254   Записывает в *tz значение TimeZone(time_internal::cctz::local_time_zone())
1255   Возвращает true
1257 Объявляет — time_internal::cctz::time_zone cz;
1258 Объявляет — const bool b = time_internal::cctz::load_time_zone(std::string(name), &cz);
1259 Записывает в *tz значение TimeZone(cz)
1260 Возвращает b
```

<a id="sym-2071396"></a>

## absl::FixedTimeZone

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1268 · function

```
TimeZone absl::FixedTimeZone(int seconds)
```

AST · строки 1268–1271

```
1269 Возвращает TimeZone( time_internal::cctz::fixed_time_zone(std::chrono::seconds(seconds)))
```

<a id="sym-2071397"></a>

## absl::UTCTimeZone

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1276 · function

```
TimeZone absl::UTCTimeZone()
```

AST · строки 1276–1278

```
1277 Возвращает TimeZone(time_internal::cctz::utc_time_zone())
```

<a id="sym-2071398"></a>

## absl::LocalTimeZone

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1286 · function

```
TimeZone absl::LocalTimeZone()
```

AST · строки 1286–1288

```
1287 Возвращает TimeZone(time_internal::cctz::local_time_zone())
```

<a id="sym-2071399"></a>

## absl::ToCivilSecond

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1304 · function

```
ABSL_ATTRIBUTE_PURE_FUNCTION CivilSecond absl::ToCivilSecond(Time t,TimeZone tz)
```

AST · строки 1304–1307

```
1306 Возвращает tz.At(t).cs
```

<a id="sym-2071400"></a>

## absl::ToCivilMinute

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1308 · function

```
ABSL_ATTRIBUTE_PURE_FUNCTION CivilMinute absl::ToCivilMinute(Time t,TimeZone tz)
```

AST · строки 1308–1311

```
1310 Возвращает CivilMinute(tz.At(t).cs)
```

<a id="sym-2071401"></a>

## absl::ToCivilHour

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1312 · function

```
ABSL_ATTRIBUTE_PURE_FUNCTION CivilHour absl::ToCivilHour(Time t,TimeZone tz)
```

AST · строки 1312–1314

```
1313 Возвращает CivilHour(tz.At(t).cs)
```

<a id="sym-2071402"></a>

## absl::ToCivilDay

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1315 · function

```
ABSL_ATTRIBUTE_PURE_FUNCTION CivilDay absl::ToCivilDay(Time t,TimeZone tz)
```

AST · строки 1315–1317

```
1316 Возвращает CivilDay(tz.At(t).cs)
```

<a id="sym-2071403"></a>

## absl::ToCivilMonth

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1318 · function

```
ABSL_ATTRIBUTE_PURE_FUNCTION CivilMonth absl::ToCivilMonth(Time t,TimeZone tz)
```

AST · строки 1318–1321

```
1320 Возвращает CivilMonth(tz.At(t).cs)
```

<a id="sym-2071404"></a>

## absl::ToCivilYear

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1322 · function

```
ABSL_ATTRIBUTE_PURE_FUNCTION CivilYear absl::ToCivilYear(Time t,TimeZone tz)
```

AST · строки 1322–1324

```
1323 Возвращает CivilYear(tz.At(t).cs)
```

<a id="sym-2071405"></a>

## absl::FromCivil

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1338 · function

```
ABSL_ATTRIBUTE_PURE_FUNCTION Time absl::FromCivil(CivilSecond ct,TimeZone tz)
```

AST · строки 1338–1343

```
1340 Объявляет — const auto ti = tz.At(ct);
1341 Если (ti.kind == TimeZone::TimeInfo::SKIPPED)
1341   Возвращает ti.trans
1342 Возвращает ti.pre
```

<a id="sym-2071406"></a>

## absl::ConvertDateTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1389 · prototype

```
absl::ConvertDateTime(int64_t year,int mon,int day,int hour,int min,int sec,TimeZone tz)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071407"></a>

## absl::FromDateTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1409 · function

```
absl::FromDateTime(int64_t year,int mon,int day,int hour,int min,int sec,TimeZone tz)
```

AST с фрагментами · строки 1409–1414

```
1411 Объявляет — ABSL_INTERNAL_DISABLE_DEPRECATED_DECLARATION_WARNING return ConvertDateTime(year, mon, day, hour, min, sec, tz).pre;
1413 Операция — ABSL_INTERNAL_RESTORE_DEPRECATED_DECLARATION_WARNING
```

<a id="sym-2071408"></a>

## absl::FromTM

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1429 · prototype

```
ABSL_ATTRIBUTE_PURE_FUNCTION Time absl::FromTM(const struct tm & tm,TimeZone tz)
```

Комментарий исходника

```
FromTM()

Converts the `tm_year`, `tm_mon`, `tm_mday`, `tm_hour`, `tm_min`, and
`tm_sec` fields to an `absl::Time` using the given time zone. See ctime(3)
for a description of the expected values of the tm fields. If the civil time
is unique (see `absl::TimeZone::At(absl::CivilSecond)` above), the matching
time instant is returned.  Otherwise, the `tm_isdst` field is consulted to
choose between the possible results.  For a repeated civil time, `tm_isdst !=
0` returns the matching DST instant, while `tm_isdst == 0` returns the
matching non-DST instant.  For a skipped civil time there is no matching
instant, so `tm_isdst != 0` returns the DST instant, and `tm_isdst == 0`
returns the non-DST instant, that would have matched if the transition never
happened.
```

<a id="sym-2071409"></a>

## absl::ToTM

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1435 · prototype

```
ABSL_ATTRIBUTE_PURE_FUNCTION struct tm absl::ToTM(Time t,TimeZone tz)
```

Комментарий исходника

```
ToTM()

Converts the given `absl::Time` to a struct tm using the given time zone.
See ctime(3) for a description of the values of the tm fields.
```

<a id="sym-2071410"></a>

## absl::FormatTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1494 · prototype

```
ABSL_ATTRIBUTE_PURE_FUNCTION std::string absl::FormatTime(absl::string_view format,Time t,TimeZone tz)
```

Комментарий исходника

```
FormatTime()

Formats the given `absl::Time` in the `absl::TimeZone` according to the
provided format string. Uses strftime()-like formatting options, with
the following extensions:

- %Ez  - RFC3339-compatible numeric UTC offset (+hh:mm or -hh:mm)
- %E*z - Full-resolution numeric UTC offset (+hh:mm:ss or -hh:mm:ss)
- %E#S - Seconds with # digits of fractional precision
- %E*S - Seconds with full fractional precision (a literal '*')
- %E#f - Fractional seconds with # digits of precision
- %E*f - Fractional seconds with full precision (a literal '*')
- %E4Y - Four-character years (-999 ... -001, 0000, 0001 ... 9999)
- %ET  - The RFC3339 "date-time" separator "T"

Note that %E0S behaves like %S, and %E0f produces no characters.  In
contrast %E*f always produces at least one digit, which may be '0'.

Note that %Y produces as many characters as it takes to fully render the
year.  A year outside of [-999:9999] when formatted with %E4Y will produce
more than four characters, just like %Y.

We recommend that format strings include the UTC offset (%z, %Ez, or %E*z)
so that the result uniquely identifies a time instant.

Example:

absl::CivilSecond cs(2013, 1, 2, 3, 4, 5);
absl::Time t = absl::FromCivil(cs, lax);
std::string f = absl::FormatTime("%H:%M:%S", t, lax);  // "03:04:05"
f = absl::FormatTime("%H:%M:%E3S", t, lax);  // "03:04:05.000"

Note: If the given `absl::Time` is `absl::InfiniteFuture()`, the returned
string will be exactly "infinite-future". If the given `absl::Time` is
`absl::InfinitePast()`, the returned string will be exactly "infinite-past".
In both cases the given format string and `absl::TimeZone` are ignored.
```

<a id="sym-2071411"></a>

## absl::FormatTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1500 · prototype

```
ABSL_ATTRIBUTE_PURE_FUNCTION std::string absl::FormatTime(Time t,TimeZone tz)
```

Комментарий исходника

```
Convenience functions that format the given time using the RFC3339_full
format.  The first overload uses the provided TimeZone, while the second
uses LocalTimeZone().
```

<a id="sym-2071412"></a>

## absl::FormatTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1501 · prototype

```
ABSL_ATTRIBUTE_PURE_FUNCTION std::string absl::FormatTime(Time t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071413"></a>

## absl::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1504 · function

```
std::ostream & absl::operator <<(std::ostream & os,Time t)
```

Границы Ctags · строки 1504–1506

```
1505 Возвращает os << FormatTime(t)
```

<a id="sym-2071414"></a>

## absl::AbslStringify

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1510 · function

```
void absl::AbslStringify(Sink & sink,Time t)
```

AST · строки 1510–1512

```
1511 Вызывает sink.Append(FormatTime(t))
```

<a id="sym-2071415"></a>

## absl::ParseTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1563 · prototype

```
bool absl::ParseTime(absl::string_view format,absl::string_view input,Time * time,std::string * err)
```

Комментарий исходника

```
ParseTime()

Parses an input string according to the provided format string and
returns the corresponding `absl::Time`. Uses strftime()-like formatting
options, with the same extensions as FormatTime(), but with the
exceptions that %E#S is interpreted as %E*S, and %E#f as %E*f.  %Ez
and %E*z also accept the same inputs, which (along with %z) includes
'z' and 'Z' as synonyms for +00:00.  %ET accepts either 'T' or 't'.

%Y consumes as many numeric characters as it can, so the matching data
should always be terminated with a non-numeric.  %E4Y always consumes
exactly four characters, including any sign.

Unspecified fields are taken from the default date and time of ...

"1970-01-01 00:00:00.0 +0000"

For example, parsing a string of "15:45" (%H:%M) will return an absl::Time
that represents "1970-01-01 15:45:00.0 +0000".

Note that since ParseTime() returns time instants, it makes the most sense
to parse fully-specified date/time strings that include a UTC offset (%z,
%Ez, or %E*z).

Note also that `absl::ParseTime()` only heeds the fields year, month, day,
hour, minute, (fractional) second, and UTC offset.  Other fields, like
weekday (%a or %A), while parsed for syntactic validity, are ignored
in the conversion.

Date and time fields that are out-of-range will be treated as errors
rather than normalizing them like `absl::CivilSecond` does.  For example,
it is an error to parse the date "Oct 32, 2013" because 32 is out of range.

A leap second of ":60" is normalized to ":00" of the following minute
with fractional seconds discarded.  The following table shows how the
given seconds and subseconds will be parsed:

"59.x" -> 59.x  // exact
"60.x" -> 00.0  // normalized
"00.x" -> 00.x  // exact

Errors are indicated by returning false and assigning an error message
to the "err" out param if it is non-null.

Note: If the input string is exactly "infinite-future", the returned
`absl::Time` will be `absl::InfiniteFuture()` and `true` will be returned.
If the input string is "infinite-past", the returned `absl::Time` will be
`absl::InfinitePast()` and `true` will be returned.
```

<a id="sym-2071416"></a>

## absl::ParseTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1573 · prototype

```
bool absl::ParseTime(absl::string_view format,absl::string_view input,TimeZone tz,Time * time,std::string * err)
```

Комментарий исходника

```
Like ParseTime() above, but if the format string does not contain a UTC
offset specification (%z/%Ez/%E*z) then the input is interpreted in the
given TimeZone.  This means that the input, by itself, does not identify a
unique instant.  Being time-zone dependent, it also admits the possibility
of ambiguity or non-existence, in which case the "pre" time (as defined
by TimeZone::TimeInfo) is returned.  For these reasons we recommend that
all date/time strings include a UTC offset so they're context independent.
```

<a id="sym-2071417"></a>

## absl::time_internal::MakeDuration

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1585 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::time_internal::MakeDuration(int64_t hi,uint32_t lo=0)
```

Возвращает результат Duration с аргументами hi, lo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1585–1588

```
1587 Возвращает Duration(hi, lo)
```

<a id="sym-2071418"></a>

## absl::time_internal::MakeDuration

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1590 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::time_internal::MakeDuration(int64_t hi,int64_t lo)
```

AST · строки 1590–1593

```
1592 Возвращает MakeDuration(hi, static_cast<uint32_t>(lo))
```

<a id="sym-2071419"></a>

## absl::time_internal::MakePosDoubleDuration

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1598 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::time_internal::MakePosDoubleDuration(double n)
```

AST · строки 1598–1605

```
1599 Объявляет — const int64_t int_secs = static_cast<int64_t>(n);
1600 Объявляет — const uint32_t ticks = static_cast<uint32_t>( std::round((n - static_cast<double>(int_secs)) * kTicksPerSecond));
1602 Возвращает ticks < kTicksPerSecond ? MakeDuration(int_secs, ticks) : MakeDuration(int_secs + 1, ticks - kTicksPerSecond)
```

<a id="sym-2071420"></a>

## absl::time_internal::MakeNormalizedDuration

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1611 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::time_internal::MakeNormalizedDuration(int64_t sec,int64_t ticks)
```

AST · строки 1611–1615

```
1613 Возвращает (ticks < 0) ? MakeDuration(sec - 1, ticks + kTicksPerSecond) : MakeDuration(sec, ticks)
```

<a id="sym-2071421"></a>

## absl::time_internal::GetRepHi

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1618 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION int64_t absl::time_internal::GetRepHi(Duration d)
```

Возвращает результат d.rep_hi_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1618–1620

```
1619 Возвращает d.rep_hi_.Get()
```

<a id="sym-2071422"></a>

## absl::time_internal::GetRepLo

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1621 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION uint32_t absl::time_internal::GetRepLo(Duration d)
```

AST · строки 1621–1623

```
1622 Возвращает d.rep_lo_
```

<a id="sym-2071423"></a>

## absl::time_internal::IsInfiniteDuration

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1626 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION bool absl::time_internal::IsInfiniteDuration(Duration d)
```

AST · строки 1626–1628

```
1627 Возвращает GetRepLo(d) == ~uint32_t{0}
```

<a id="sym-2071424"></a>

## absl::time_internal::OppositeInfinity

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1632 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::time_internal::OppositeInfinity(Duration d)
```

AST · строки 1632–1637

```
1633 Возвращает GetRepHi(d) < 0 ? MakeDuration((std::numeric_limits<int64_t>::max)(), ~uint32_t{0}) : MakeDuration((std::numeric_limits<int64_t>::min)(), ~uint32_t{0})
```

<a id="sym-2071425"></a>

## absl::time_internal::NegateAndSubtractOne

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1640 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION int64_t absl::time_internal::NegateAndSubtractOne(int64_t n)
```

AST · строки 1640–1645

```
1644 Возвращает (n < 0) ? -(n + 1) : (-n) - 1
```

<a id="sym-2071426"></a>

## absl::time_internal::FromUnixDuration

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1651 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Time absl::time_internal::FromUnixDuration(Duration d)
```

Возвращает результат Time с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1651–1653

```
1652 Возвращает Time(d)
```

<a id="sym-2071427"></a>

## absl::time_internal::ToUnixDuration

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1654 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::time_internal::ToUnixDuration(Time t)
```

AST · строки 1654–1656

```
1655 Возвращает t.rep_
```

<a id="sym-2071428"></a>

## absl::time_internal::FromInt64

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1659 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::time_internal::FromInt64(int64_t v,std::ratio<1,N>)
```

AST · строки 1659–1665

```
1661 Операция — static_assert(0 < N && N <= 1000 * 1000 * 1000, "Unsupported ratio");
1663 Возвращает MakeNormalizedDuration( v / N, v % N * kTicksPerNanosecond * 1000 * 1000 * 1000 / N)
```

<a id="sym-2071429"></a>

## absl::time_internal::FromInt64

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1666 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::time_internal::FromInt64(int64_t v,std::ratio<60>)
```

AST · строки 1666–1672

```
1668 Возвращает (v <= (std::numeric_limits<int64_t>::max)() / 60 && v >= (std::numeric_limits<int64_t>::min)() / 60) ? MakeDuration(v * 60) : v > 0 ? InfiniteDuration() : -InfiniteDuration()
```

<a id="sym-2071430"></a>

## absl::time_internal::FromInt64

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1673 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::time_internal::FromInt64(int64_t v,std::ratio<3600>)
```

AST · строки 1673–1679

```
1675 Возвращает (v <= (std::numeric_limits<int64_t>::max)() / 3600 && v >= (std::numeric_limits<int64_t>::min)() / 3600) ? MakeDuration(v * 3600) : v > 0 ? InfiniteDuration() : -InfiniteDuration()
```

<a id="sym-2071431"></a>

## absl::time_internal::IsValidRep64

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1684 · function

```
decltype(int64_t{std::declval<T>()} ==0) absl::time_internal::IsValidRep64(int)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1684–1686

```
1685 Возвращает true
```

<a id="sym-2071432"></a>

## absl::time_internal::IsValidRep64

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1688 · function

```
bool absl::time_internal::IsValidRep64(char)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1688–1690

```
1689 Возвращает false
```

<a id="sym-2071433"></a>

## absl::time_internal::FromChrono

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1694 · function

```
ABSL_ATTRIBUTE_PURE_FUNCTION Duration absl::time_internal::FromChrono(const std::chrono::duration<Rep,Period> & d)
```

AST · строки 1694–1698

```
1696 Операция — static_assert(IsValidRep64<Rep>(0), "duration::rep is invalid");
1697 Возвращает FromInt64(int64_t{d.count()}, Period{})
```

<a id="sym-2071434"></a>

## absl::time_internal::ToInt64

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1701 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION int64_t absl::time_internal::ToInt64(Duration d,Ratio)
```

Возвращает результат ToInt64Seconds с аргументами d * Ratio::den / Ratio::num. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1701–1705

```
1704 Возвращает ToInt64Seconds(d * Ratio::den / Ratio::num)
```

<a id="sym-2071435"></a>

## absl::time_internal::ToInt64

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1707 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION int64_t absl::time_internal::ToInt64(Duration d,std::nano)
```

Возвращает результат ToInt64Nanoseconds с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1707–1709

```
1708 Возвращает ToInt64Nanoseconds(d)
```

<a id="sym-2071436"></a>

## absl::time_internal::ToInt64

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1710 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION int64_t absl::time_internal::ToInt64(Duration d,std::micro)
```

Возвращает результат ToInt64Microseconds с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1710–1712

```
1711 Возвращает ToInt64Microseconds(d)
```

<a id="sym-2071437"></a>

## absl::time_internal::ToInt64

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1713 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION int64_t absl::time_internal::ToInt64(Duration d,std::milli)
```

Возвращает результат ToInt64Milliseconds с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1713–1715

```
1714 Возвращает ToInt64Milliseconds(d)
```

<a id="sym-2071438"></a>

## absl::time_internal::ToInt64

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1716 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION int64_t absl::time_internal::ToInt64(Duration d,std::ratio<1>)
```

Возвращает результат ToInt64Seconds с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1716–1719

```
1718 Возвращает ToInt64Seconds(d)
```

<a id="sym-2071439"></a>

## absl::time_internal::ToInt64

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1720 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION int64_t absl::time_internal::ToInt64(Duration d,std::ratio<60>)
```

Возвращает результат ToInt64Minutes с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1720–1723

```
1722 Возвращает ToInt64Minutes(d)
```

<a id="sym-2071440"></a>

## absl::time_internal::ToInt64

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1724 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION int64_t absl::time_internal::ToInt64(Duration d,std::ratio<3600>)
```

Возвращает результат ToInt64Hours с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1724–1727

```
1726 Возвращает ToInt64Hours(d)
```

<a id="sym-2071441"></a>

## absl::time_internal::ToChronoDuration

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1731 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION T absl::time_internal::ToChronoDuration(Duration d)
```

AST · строки 1731–1741

```
1732 Операция — using Rep = typename T::rep;
1733 Операция — using Period = typename T::period;
1734 Операция — static_assert(IsValidRep64<Rep>(0), "duration::rep is invalid");
1735 Если (time_internal::IsInfiniteDuration(d))
1736   Возвращает d < ZeroDuration() ? (T::min)() : (T::max)()
1737 Объявляет — const auto v = ToInt64(d, Period{});
1738 Если (v > (std::numeric_limits<Rep>::max)())
1738   Возвращает (T::max)()
1739 Если (v < (std::numeric_limits<Rep>::min)())
1739   Возвращает (T::min)()
1740 Возвращает T{v}
```

<a id="sym-2071442"></a>

## absl::operator <

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1745 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION bool absl::operator <(Duration lhs,Duration rhs)
```

AST · строки 1745–1753

```
1747 Возвращает time_internal::GetRepHi(lhs) != time_internal::GetRepHi(rhs) ? time_internal::GetRepHi(lhs) < time_internal::GetRepHi(rhs) : time_internal::GetRepHi(lhs) == (std::numeric_limits<int64_t>::min)() ? time_internal::GetRepLo(lhs) + 1 < time_internal::GetRepLo(rhs) + 1 : time_internal::GetRepLo(lhs) < time_internal::GetRepLo(rhs)
```

<a id="sym-2071443"></a>

## absl::operator <=>

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1758 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION std::strong_ordering absl::operator <=>(Duration lhs,Duration rhs)
```

Границы Ctags · строки 1758–1770

```
1760 Объявляет — const int64_t lhs_hi = time_internal::GetRepHi(lhs);
1761 Объявляет — const int64_t rhs_hi = time_internal::GetRepHi(rhs);
1762 Если (auto c = lhs_hi <=> rhs_hi; c != std::strong_ordering::equal)
1763   Возвращает c
1765 Объявляет — const uint32_t lhs_lo = time_internal::GetRepLo(lhs);
1766 Объявляет — const uint32_t rhs_lo = time_internal::GetRepLo(rhs);
1767 Возвращает (lhs_hi == (std::numeric_limits<int64_t>::min)()) ? (lhs_lo + 1) <=> (rhs_lo + 1) : lhs_lo <=> rhs_lo
```

<a id="sym-2071444"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1774 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION bool absl::operator ==(Duration lhs,Duration rhs)
```

AST · строки 1774–1778

```
1776 Возвращает time_internal::GetRepHi(lhs) == time_internal::GetRepHi(rhs) && time_internal::GetRepLo(lhs) == time_internal::GetRepLo(rhs)
```

<a id="sym-2071445"></a>

## absl::operator -

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1780 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::operator -(Duration d)
```

AST · строки 1780–1804

```
1792 Возвращает time_internal::GetRepLo(d) == 0 ? time_internal::GetRepHi(d) == (std::numeric_limits<int64_t>::min)() ? InfiniteDuration() : time_internal::MakeDuration(-time_internal::GetRepHi(d)) : time_internal::IsInfiniteDuration(d) ? time_internal::OppositeInfinity(d) : time_internal::MakeDuration( time_internal::NegateAndSubtractOne( time_internal::GetRepHi(d)), time_internal::kTicksPerSecond - time_internal::GetRepLo(d))
```

<a id="sym-2071446"></a>

## absl::InfiniteDuration

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1806 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Duration absl::InfiniteDuration()
```

AST · строки 1806–1809

```
1807 Возвращает time_internal::MakeDuration((std::numeric_limits<int64_t>::max)(), ~uint32_t{0})
```

<a id="sym-2071447"></a>

## absl::FromChrono

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1811 · function

```
ABSL_ATTRIBUTE_PURE_FUNCTION Duration absl::FromChrono(const std::chrono::nanoseconds & d)
```

Возвращает результат time_internal::FromChrono с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1811–1814

```
1813 Возвращает time_internal::FromChrono(d)
```

<a id="sym-2071448"></a>

## absl::FromChrono

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1815 · function

```
ABSL_ATTRIBUTE_PURE_FUNCTION Duration absl::FromChrono(const std::chrono::microseconds & d)
```

Возвращает результат time_internal::FromChrono с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1815–1818

```
1817 Возвращает time_internal::FromChrono(d)
```

<a id="sym-2071449"></a>

## absl::FromChrono

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1819 · function

```
ABSL_ATTRIBUTE_PURE_FUNCTION Duration absl::FromChrono(const std::chrono::milliseconds & d)
```

Возвращает результат time_internal::FromChrono с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1819–1822

```
1821 Возвращает time_internal::FromChrono(d)
```

<a id="sym-2071450"></a>

## absl::FromChrono

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1823 · function

```
ABSL_ATTRIBUTE_PURE_FUNCTION Duration absl::FromChrono(const std::chrono::seconds & d)
```

Возвращает результат time_internal::FromChrono с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1823–1826

```
1825 Возвращает time_internal::FromChrono(d)
```

<a id="sym-2071451"></a>

## absl::FromChrono

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1827 · function

```
ABSL_ATTRIBUTE_PURE_FUNCTION Duration absl::FromChrono(const std::chrono::minutes & d)
```

Возвращает результат time_internal::FromChrono с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1827–1830

```
1829 Возвращает time_internal::FromChrono(d)
```

<a id="sym-2071452"></a>

## absl::FromChrono

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1831 · function

```
ABSL_ATTRIBUTE_PURE_FUNCTION Duration absl::FromChrono(const std::chrono::hours & d)
```

Возвращает результат time_internal::FromChrono с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1831–1834

```
1833 Возвращает time_internal::FromChrono(d)
```

<a id="sym-2071453"></a>

## absl::FromUnixNanos

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1836 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Time absl::FromUnixNanos(int64_t ns)
```

AST · строки 1836–1838

```
1837 Возвращает time_internal::FromUnixDuration(Nanoseconds(ns))
```

<a id="sym-2071454"></a>

## absl::FromUnixMicros

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1840 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Time absl::FromUnixMicros(int64_t us)
```

AST · строки 1840–1842

```
1841 Возвращает time_internal::FromUnixDuration(Microseconds(us))
```

<a id="sym-2071455"></a>

## absl::FromUnixMillis

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1844 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Time absl::FromUnixMillis(int64_t ms)
```

AST · строки 1844–1846

```
1845 Возвращает time_internal::FromUnixDuration(Milliseconds(ms))
```

<a id="sym-2071456"></a>

## absl::FromUnixSeconds

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1848 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Time absl::FromUnixSeconds(int64_t s)
```

AST · строки 1848–1850

```
1849 Возвращает time_internal::FromUnixDuration(Seconds(s))
```

<a id="sym-2071457"></a>

## absl::FromTimeT

Source/ThirdParty/abseil/20240722.0/include/absl/time/time.h, строка 1852 · function

```
ABSL_ATTRIBUTE_CONST_FUNCTION Time absl::FromTimeT(time_t t)
```

AST · строки 1852–1854

```
1853 Возвращает time_internal::FromUnixDuration(Seconds(t))
```

<a id="sym-2071458"></a>

## absl::swap

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 97 · prototype

```
void absl::swap(any & x,any & y)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071493)

Комментарий исходника

```
swap()

Swaps two `absl::any` values. Equivalent to `x.swap(y) where `x` and `y` are
`absl::any` types.
```

<a id="sym-2071459"></a>

## absl::make_any

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 103 · prototype

```
any absl::make_any(Args &&...args)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071494)

Комментарий исходника

```
make_any()

Constructs an `absl::any` of type `T` with the given arguments.
```

<a id="sym-2071460"></a>

## absl::make_any

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 108 · prototype

```
any absl::make_any(std::initializer_list<U> il,Args &&...args)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071495)

Комментарий исходника

```
Overload of `absl::make_any()` for constructing an `absl::any` type from an
initializer list.
```

<a id="sym-2071461"></a>

## absl::any_cast

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 124 · prototype

```
ValueType absl::any_cast(const any & operand)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071496)

Комментарий исходника

```
any_cast()

Statically casts the value of a `const absl::any` type to the given type.
This function will throw `absl::bad_any_cast` if the stored value type of the
`absl::any` does not match the cast.

`any_cast()` can also be used to get a reference to the internal storage iff
a reference type is passed as its `ValueType`:

Example:

absl::any my_any = std::vector<int>();
absl::any_cast<std::vector<int>&>(my_any).push_back(42);
```

<a id="sym-2071462"></a>

## absl::any_cast

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 131 · prototype

```
ValueType absl::any_cast(any & operand)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071497)

Комментарий исходника

```
Overload of `any_cast()` to statically cast the value of a non-const
`absl::any` type to the given type. This function will throw
`absl::bad_any_cast` if the stored value type of the `absl::any` does not
match the cast.
```

<a id="sym-2071463"></a>

## absl::any_cast

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 137 · prototype

```
ValueType absl::any_cast(any && operand)
```

[Разбор связанной реализации](symbols-2072.md#sym-2071498)

Комментарий исходника

```
Overload of `any_cast()` to statically cast the rvalue of an `absl::any`
type. This function will throw `absl::bad_any_cast` if the stored value type
of the `absl::any` does not match the cast.
```

<a id="sym-2071464"></a>

## absl::any_cast

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 143 · prototype

```
const ValueType * absl::any_cast(const any * operand)
```

Комментарий исходника

```
Overload of `any_cast()` to statically cast the value of a const pointer
`absl::any` type to the given pointer type, or `nullptr` if the stored value
type of the `absl::any` does not match the cast.
```

<a id="sym-2071465"></a>

## absl::any_cast

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 149 · prototype

```
ValueType * absl::any_cast(any * operand)
```

Комментарий исходника

```
Overload of `any_cast()` to statically cast the value of a pointer
`absl::any` type to the given pointer type, or `nullptr` if the stored value
type of the `absl::any` does not match the cast.
```

<a id="sym-2071466"></a>

## absl::any::any

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 200 · prototype

```
absl::any::any()
```

Комментарий исходника

```
Constructs an empty `absl::any` object (`any::has_value()` will return
`false`).
```

<a id="sym-2071467"></a>

## absl::any::any

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 205 · function

```
absl::any::any(const any & other)
```

AST · строки 205–207

```
206 Инициализирует — : obj_(other.has_value() ? other.obj_->Clone() : std::unique_ptr<ObjInterface>())
207 Пустое тело функции.
```

<a id="sym-2071468"></a>

## absl::any::any

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 212 · prototype

```
absl::any::any(any && other)
```

Явное объявление · строки 212–212

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071469"></a>

## absl::any::any

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 224 · function

```
absl::any::any(T && value)
```

AST · строки 224–224

```
224 Инициализирует — : obj_(new Obj<VT>(in_place, std::forward<T>(value)))
224 Пустое тело функции.
```

<a id="sym-2071470"></a>

## absl::any::any

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 232 · function

```
absl::any::any(in_place_type_t<T>,Args &&...args)
```

AST · строки 232–233

```
233 Инициализирует — : obj_(new Obj<VT>(in_place, std::forward<Args>(args)...))
233 Пустое тело функции.
```

<a id="sym-2071471"></a>

## absl::any::any

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 245 · function

```
absl::any::any(in_place_type_t<T>,std::initializer_list<U> ilist,Args &&...args)
```

AST · строки 245–247

```
247 Инициализирует — : obj_(new Obj<VT>(in_place, ilist, std::forward<Args>(args)...))
247 Пустое тело функции.
```

<a id="sym-2071472"></a>

## absl::any::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 253 · function

```
any & absl::any::operator =(const any & rhs)
```

Границы Ctags · строки 253–256

```
254 Вызывает any(rhs).swap(*this)
255 Возвращает *this
```

<a id="sym-2071473"></a>

## absl::any::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 260 · function

```
any & absl::any::operator =(any && rhs)
```

Границы Ctags · строки 260–263

```
261 Вызывает any(std::move(rhs)).swap(*this)
262 Возвращает *this
```

<a id="sym-2071474"></a>

## absl::any::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 270 · function

```
any & absl::any::operator =(T && rhs)
```

Границы Ctags · строки 270–274

```
271 Объявляет — any tmp(in_place_type_t<VT>(), std::forward<T>(rhs));
272 Вызывает tmp.swap(*this)
273 Возвращает *this
```

<a id="sym-2071475"></a>

## absl::any::emplace

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 292 · function

```
VT & absl::any::emplace(Args &&...args)
```

Границы Ctags · строки 292–298

```
293 Вызывает reset()
294 Объявляет — Obj<VT>* const object_ptr = new Obj<VT>(in_place, std::forward<Args>(args)...);
296 Записывает в obj_ значение std::unique_ptr<ObjInterface>(object_ptr)
297 Возвращает object_ptr->value
```

<a id="sym-2071476"></a>

## absl::any::emplace

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 316 · function

```
VT & absl::any::emplace(std::initializer_list<U> ilist,Args &&...args)
```

Границы Ctags · строки 316–323

```
318 Вызывает reset()
319 Объявляет — Obj<VT>* const object_ptr = new Obj<VT>(in_place, ilist, std::forward<Args>(args)...);
321 Записывает в obj_ значение std::unique_ptr<ObjInterface>(object_ptr)
322 Возвращает object_ptr->value
```

<a id="sym-2071477"></a>

## absl::any::reset

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 329 · function

```
void absl::any::reset()
```

Выполняет присваивание obj_ из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 329–329

```
329 Записывает в obj_ значение nullptr
```

<a id="sym-2071478"></a>

## absl::any::swap

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 334 · function

```
void absl::any::swap(any & other)
```

Передаёт управление obj_.swap с аргументами other.obj_. Сам вызов записан как отдельная инструкция.

AST · строки 334–334

```
334 Вызывает obj_.swap(other.obj_)
```

<a id="sym-2071479"></a>

## absl::any::has_value

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 342 · function

```
bool absl::any::has_value() const
```

Результат определяет оператор != для левого операнда obj_ и правого операнда nullptr.

AST · строки 342–342

```
342 Возвращает obj_ != nullptr
```

<a id="sym-2071480"></a>

## absl::any::type

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 347 · function

```
const std::type_info & absl::any::type() const
```

Границы Ctags с фрагментами · строки 347–353

```
348 Если (has_value())
349   Возвращает obj_->Type()
352 Возвращает typeid(void)
```

<a id="sym-2071481"></a>

## absl::any::ObjInterface::~ObjInterface

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 360 · prototype

```
absl::any::ObjInterface::~ObjInterface()
```

Явное объявление · строки 360–360

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071482"></a>

## absl::any::ObjInterface::Clone

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 361 · prototype

```
std::unique_ptr<ObjInterface> absl::any::ObjInterface::Clone() const
```

Явное объявление · строки 361–361

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2071483"></a>

## absl::any::ObjInterface::ObjTypeId

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 362 · prototype

```
const void * absl::any::ObjInterface::ObjTypeId() const
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2071484"></a>

## absl::any::ObjInterface::Type

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 364 · prototype

```
const std::type_info & absl::any::ObjInterface::Type() const
```

Явное объявление · строки 364–364

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2071485"></a>

## absl::any::Obj::Obj

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 373 · function

```
absl::any::Obj::Obj(in_place_t,Args &&...args)
```

AST · строки 373–374

```
374 Инициализирует — : value(std::forward<Args>(args)...)
374 Пустое тело функции.
```

<a id="sym-2071486"></a>

## absl::any::Obj::Clone

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 376 · function

```
std::unique_ptr<ObjInterface> absl::any::Obj::Clone() const
```

AST · строки 376–378

```
377 Возвращает std::unique_ptr<ObjInterface>(new Obj(in_place, value))
```

<a id="sym-2071487"></a>

## absl::any::Obj::ObjTypeId

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 380 · function

```
const void * absl::any::Obj::ObjTypeId() const
```

AST · строки 380–380

```
380 Возвращает IdForType<T>()
```

<a id="sym-2071488"></a>

## absl::any::Obj::Type

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 383 · function

```
const std::type_info & absl::any::Obj::Type() const
```

Возвращает результат typeid с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 383–383

```
383 Возвращает typeid(T)
```

<a id="sym-2071489"></a>

## absl::any::CloneObj

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 389 · function

```
std::unique_ptr<ObjInterface> absl::any::CloneObj() const
```

AST · строки 389–392

```
390 Если (!obj_)
390   Возвращает nullptr
391 Возвращает obj_->Clone()
```

<a id="sym-2071490"></a>

## absl::any::IdForType

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 395 · function

```
const void * absl::any::IdForType()
```

AST · строки 395–401

```
397 Операция — using NormalizedType = typename std::remove_cv<typename std::remove_reference<T>::type>::type;
400 Возвращает base_internal::FastTypeId<NormalizedType>()
```

<a id="sym-2071491"></a>

## absl::any::GetObjTypeId

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 403 · function

```
const void * absl::any::GetObjTypeId() const
```

AST · строки 403–405

```
404 Возвращает obj_ ? obj_->ObjTypeId() : base_internal::FastTypeId<void>()
```

<a id="sym-2071492"></a>

## absl::any::any

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 432 · prototype

```
absl::any::any()
```

Явное объявление · строки 432–432

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071493"></a>

## absl::swap

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 440 · function

```
void absl::swap(any & x,any & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 440–440

```
440 Вызывает x.swap(y)
```

<a id="sym-2071494"></a>

## absl::make_any

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 444 · function

```
any absl::make_any(Args &&...args)
```

AST · строки 444–446

```
445 Возвращает any(in_place_type_t<T>(), std::forward<Args>(args)...)
```

<a id="sym-2071495"></a>

## absl::make_any

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 450 · function

```
any absl::make_any(std::initializer_list<U> il,Args &&...args)
```

AST · строки 450–452

```
451 Возвращает any(in_place_type_t<T>(), il, std::forward<Args>(args)...)
```

<a id="sym-2071496"></a>

## absl::any_cast

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 456 · function

```
ValueType absl::any_cast(const any & operand)
```

AST · строки 456–466

```
457 Операция — using U = typename std::remove_cv< typename std::remove_reference<ValueType>::type>::type;
459 Операция — static_assert(std::is_constructible<ValueType, const U&>::value, "Invalid ValueType");
461 Объявляет — auto* const result = (any_cast<U>)(&operand);
462 Если (result == nullptr)
463   Вызывает any_internal::ThrowBadAnyCast()
465 Возвращает static_cast<ValueType>(*result)
```

<a id="sym-2071497"></a>

## absl::any_cast

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 470 · function

```
ValueType absl::any_cast(any & operand)
```

AST · строки 470–480

```
471 Операция — using U = typename std::remove_cv< typename std::remove_reference<ValueType>::type>::type;
473 Операция — static_assert(std::is_constructible<ValueType, U&>::value, "Invalid ValueType");
475 Объявляет — auto* result = (any_cast<U>)(&operand);
476 Если (result == nullptr)
477   Вызывает any_internal::ThrowBadAnyCast()
479 Возвращает static_cast<ValueType>(*result)
```

<a id="sym-2071498"></a>

## absl::any_cast

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 484 · function

```
ValueType absl::any_cast(any && operand)
```

AST · строки 484–490

```
485 Операция — using U = typename std::remove_cv< typename std::remove_reference<ValueType>::type>::type;
487 Операция — static_assert(std::is_constructible<ValueType, U>::value, "Invalid ValueType");
489 Возвращает static_cast<ValueType>(std::move((any_cast<U&>)(operand)))
```

<a id="sym-2071499"></a>

## absl::any_cast

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 494 · function

```
const T * absl::any_cast(const any * operand)
```

AST · строки 494–501

```
495 Операция — using U = typename std::remove_cv<typename std::remove_reference<T>::type>::type;
497 Возвращает operand && operand->GetObjTypeId() == any::IdForType<U>() ? std::addressof( static_cast<const any::Obj<U>*>(operand->obj_.get())->value) : nullptr
```

<a id="sym-2071500"></a>

## absl::any_cast

Source/ThirdParty/abseil/20240722.0/include/absl/types/any.h, строка 505 · function

```
T * absl::any_cast(any * operand)
```

AST · строки 505–512

```
506 Операция — using U = typename std::remove_cv<typename std::remove_reference<T>::type>::type;
508 Возвращает operand && operand->GetObjTypeId() == any::IdForType<U>() ? std::addressof( static_cast<any::Obj<U>*>(operand->obj_.get())->value) : nullptr
```

<a id="sym-2071501"></a>

## absl::bad_any_cast::what

Source/ThirdParty/abseil/20240722.0/include/absl/types/bad_any_cast.h, строка 62 · prototype

```
const char * absl::bad_any_cast::what() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2071502"></a>

## absl::any_internal::ThrowBadAnyCast

Source/ThirdParty/abseil/20240722.0/include/absl/types/bad_any_cast.h, строка 67 · prototype

```
void absl::any_internal::ThrowBadAnyCast()
```

Реализация для этой записи пока не установлена.

<a id="sym-2071503"></a>

## absl::bad_optional_access::bad_optional_access

Source/ThirdParty/abseil/20240722.0/include/absl/types/bad_optional_access.h, строка 62 · prototype

```
absl::bad_optional_access::bad_optional_access()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071504"></a>

## absl::bad_optional_access::what

Source/ThirdParty/abseil/20240722.0/include/absl/types/bad_optional_access.h, строка 64 · prototype

```
const char * absl::bad_optional_access::what() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2071505"></a>

## absl::optional_internal::throw_bad_optional_access

Source/ThirdParty/abseil/20240722.0/include/absl/types/bad_optional_access.h, строка 70 · prototype

```
ABSL_DLL void absl::optional_internal::throw_bad_optional_access()
```

Комментарий исходника

```
throw delegator
```

<a id="sym-2071506"></a>

## absl::bad_variant_access::bad_variant_access

Source/ThirdParty/abseil/20240722.0/include/absl/types/bad_variant_access.h, строка 66 · prototype

```
absl::bad_variant_access::bad_variant_access()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071507"></a>

## absl::bad_variant_access::what

Source/ThirdParty/abseil/20240722.0/include/absl/types/bad_variant_access.h, строка 68 · prototype

```
const char * absl::bad_variant_access::what() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2071508"></a>

## absl::variant_internal::ThrowBadVariantAccess

Source/ThirdParty/abseil/20240722.0/include/absl/types/bad_variant_access.h, строка 73 · prototype

```
ABSL_DLL void absl::variant_internal::ThrowBadVariantAccess()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 317](symbols-2072.md#sym-2071580) · [строка 918](symbols-2072.md#sym-2071612)

<a id="sym-2071509"></a>

## absl::variant_internal::Rethrow

Source/ThirdParty/abseil/20240722.0/include/absl/types/bad_variant_access.h, строка 74 · prototype

```
ABSL_DLL void absl::variant_internal::Rethrow()
```

Реализация для этой записи пока не установлена.

<a id="sym-2071510"></a>

## absl::compare_internal::compare_result_as_less_than

Source/ThirdParty/abseil/20240722.0/include/absl/types/compare.h, строка 454 · function

```
bool absl::compare_internal::compare_result_as_less_than(const BoolT r)
```

AST · строки 454–454

```
454 Возвращает r
```

<a id="sym-2071511"></a>

## absl::compare_internal::compare_result_as_less_than

Source/ThirdParty/abseil/20240722.0/include/absl/types/compare.h, строка 455 · function

```
bool absl::compare_internal::compare_result_as_less_than(const absl::weak_ordering r)
```

Результат определяет оператор < для левого операнда r и правого операнда 0.

AST · строки 455–457

```
456 Возвращает r < 0
```

<a id="sym-2071512"></a>

## absl::compare_internal::do_less_than_comparison

Source/ThirdParty/abseil/20240722.0/include/absl/types/compare.h, строка 460 · function

```
bool absl::compare_internal::do_less_than_comparison(const Compare & compare,const K & x,const LK & y)
```

AST · строки 460–463

```
462 Возвращает compare_result_as_less_than(compare(x, y))
```

<a id="sym-2071513"></a>

## absl::compare_internal::compare_result_as_ordering

Source/ThirdParty/abseil/20240722.0/include/absl/types/compare.h, строка 470 · function

```
absl::weak_ordering absl::compare_internal::compare_result_as_ordering(const Int c)
```

AST · строки 470–474

```
471 Возвращает c < 0 ? absl::weak_ordering::less : c == 0 ? absl::weak_ordering::equivalent : absl::weak_ordering::greater
```

<a id="sym-2071514"></a>

## absl::compare_internal::compare_result_as_ordering

Source/ThirdParty/abseil/20240722.0/include/absl/types/compare.h, строка 475 · function

```
absl::weak_ordering absl::compare_internal::compare_result_as_ordering(const absl::weak_ordering c)
```

AST · строки 475–478

```
477 Возвращает c
```

<a id="sym-2071515"></a>

## absl::compare_internal::do_three_way_comparison

Source/ThirdParty/abseil/20240722.0/include/absl/types/compare.h, строка 485 · function

```
absl::weak_ordering absl::compare_internal::do_three_way_comparison(const Compare & compare,const K & x,const LK & y)
```

AST · строки 485–488

```
487 Возвращает compare_result_as_ordering(compare(x, y))
```

<a id="sym-2071516"></a>

## absl::compare_internal::do_three_way_comparison

Source/ThirdParty/abseil/20240722.0/include/absl/types/compare.h, строка 494 · function

```
absl::weak_ordering absl::compare_internal::do_three_way_comparison(const Compare & compare,const K & x,const LK & y)
```

AST · строки 494–499

```
496 Возвращает compare(x, y) ? absl::weak_ordering::less : compare(y, x) ? absl::weak_ordering::greater : absl::weak_ordering::equivalent
```

<a id="sym-2071517"></a>

## absl::optional_internal::init_t::init_t

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 39 · prototype

```
absl::optional_internal::init_t::init_t()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071518"></a>

## absl::optional_internal::optional_data_dtor_base::destruct

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 64 · function

```
void absl::optional_internal::optional_data_dtor_base::destruct()
```

AST · строки 64–77

```
65 Если (engaged_)
67   Ветка препроцессора — #if ABSL_INTERNAL_HAVE_MIN_GNUC_VERSION(12, 0)
68     Операция — #pragma GCC diagnostic push
69     Операция — #pragma GCC diagnostic ignored "-Wmaybe-uninitialized"
71   Вызывает data_.~T()
72   Ветка препроцессора — #if ABSL_INTERNAL_HAVE_MIN_GNUC_VERSION(12, 0)
73     Операция — #pragma GCC diagnostic pop
75   Записывает в engaged_ значение false
```

<a id="sym-2071519"></a>

## absl::optional_internal::optional_data_dtor_base::optional_data_dtor_base

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 80 · function

```
absl::optional_internal::optional_data_dtor_base::optional_data_dtor_base()
```

AST · строки 80–80

```
80 Инициализирует — : engaged_(false), dummy_{{}}
80 Пустое тело функции.
```

<a id="sym-2071520"></a>

## absl::optional_internal::optional_data_dtor_base::optional_data_dtor_base

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 83 · function

```
absl::optional_internal::optional_data_dtor_base::optional_data_dtor_base(in_place_t,Args &&...args)
```

AST · строки 83–84

```
84 Инициализирует — : engaged_(true), data_(std::forward<Args>(args)...)
84 Пустое тело функции.
```

<a id="sym-2071521"></a>

## absl::optional_internal::optional_data_dtor_base::~optional_data_dtor_base

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 86 · function

```
absl::optional_internal::optional_data_dtor_base::~optional_data_dtor_base()
```

Передаёт управление destruct без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 86–86

```
86 Вызывает destruct()
```

<a id="sym-2071522"></a>

## absl::optional_internal::optional_data_dtor_base::destruct

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 106 · function

```
void absl::optional_internal::optional_data_dtor_base::destruct()
```

Выполняет присваивание engaged_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–106

```
106 Записывает в engaged_ значение false
```

<a id="sym-2071523"></a>

## absl::optional_internal::optional_data_dtor_base::optional_data_dtor_base

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 109 · function

```
absl::optional_internal::optional_data_dtor_base::optional_data_dtor_base()
```

AST · строки 109–109

```
109 Инициализирует — : engaged_(false), dummy_{{}}
109 Пустое тело функции.
```

<a id="sym-2071524"></a>

## absl::optional_internal::optional_data_dtor_base::optional_data_dtor_base

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 112 · function

```
absl::optional_internal::optional_data_dtor_base::optional_data_dtor_base(in_place_t,Args &&...args)
```

AST · строки 112–113

```
113 Инициализирует — : engaged_(true), data_(std::forward<Args>(args)...)
113 Пустое тело функции.
```

<a id="sym-2071525"></a>

## absl::optional_internal::optional_data_base::construct

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 123 · function

```
void absl::optional_internal::optional_data_base::construct(Args &&...args)
```

AST · строки 123–127

```
125 Операция — ::new (static_cast<void*>(&this->dummy_)) T(std::forward<Args>(args)...)
126 Записывает в this->engaged_ значение true
```

<a id="sym-2071526"></a>

## absl::optional_internal::optional_data_base::assign

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 130 · function

```
void absl::optional_internal::optional_data_base::assign(U && u)
```

AST · строки 130–136

```
131 Если (this->engaged_)
132   Записывает в this->data_ значение std::forward<U>(u)
133 Иначе
134   Вызывает construct(std::forward<U>(u))
```

<a id="sym-2071527"></a>

## absl::optional_internal::optional_data::optional_data

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 163 · prototype

```
absl::optional_internal::optional_data::optional_data()
```

Явное объявление · строки 163–163

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071528"></a>

## absl::optional_internal::optional_data::optional_data

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 165 · function

```
absl::optional_internal::optional_data::optional_data(const optional_data & rhs)
```

AST · строки 165–169

```
165 Инициализирует — : optional_data_base<T>()
166 Если (rhs.engaged_)
167   Вызывает this->construct(rhs.data_)
```

<a id="sym-2071529"></a>

## absl::optional_internal::optional_data::optional_data

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 171 · function

```
absl::optional_internal::optional_data::optional_data(optional_data && rhs)
```

AST · строки 171–178

```
174 Инициализирует — : optional_data_base<T>()
175 Если (rhs.engaged_)
176   Вызывает this->construct(std::move(rhs.data_))
```

<a id="sym-2071530"></a>

## absl::optional_internal::optional_data::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 180 · function

```
optional_data & absl::optional_internal::optional_data::operator =(const optional_data & rhs)
```

Границы Ctags · строки 180–187

```
181 Если (rhs.engaged_)
182   Вызывает this->assign(rhs.data_)
183 Иначе
184   Вызывает this->destruct()
186 Возвращает *this
```

<a id="sym-2071531"></a>

## absl::optional_internal::optional_data::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 189 · function

```
optional_data & absl::optional_internal::optional_data::operator =(optional_data && rhs)
```

Границы Ctags · строки 189–198

```
192 Если (rhs.engaged_)
193   Вызывает this->assign(std::move(rhs.data_))
194 Иначе
195   Вызывает this->destruct()
197 Возвращает *this
```

<a id="sym-2071532"></a>

## absl::optional_internal::optional_ctor_base::optional_ctor_base

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 212 · prototype

```
absl::optional_internal::optional_ctor_base::optional_ctor_base()
```

Явное объявление · строки 212–212

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071533"></a>

## absl::optional_internal::optional_ctor_base::optional_ctor_base

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 213 · prototype

```
absl::optional_internal::optional_ctor_base::optional_ctor_base(const optional_ctor_base &)
```

Явное объявление · строки 213–213

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071534"></a>

## absl::optional_internal::optional_ctor_base::optional_ctor_base

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 214 · prototype

```
absl::optional_internal::optional_ctor_base::optional_ctor_base(optional_ctor_base &&)
```

Явное объявление · строки 214–214

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071535"></a>

## absl::optional_internal::optional_ctor_base::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 215 · prototype

```
optional_ctor_base & absl::optional_internal::optional_ctor_base::operator =(const optional_ctor_base &)
```

Явное объявление · строки 215–215

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2071536"></a>

## absl::optional_internal::optional_ctor_base::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 216 · prototype

```
optional_ctor_base & absl::optional_internal::optional_ctor_base::operator =(optional_ctor_base &&)
```

Явное объявление · строки 216–216

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2071537"></a>

## absl::optional_internal::optional_ctor_base::optional_ctor_base

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 222 · prototype

```
absl::optional_internal::optional_ctor_base::optional_ctor_base()
```

Явное объявление · строки 222–222

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071538"></a>

## absl::optional_internal::optional_ctor_base::optional_ctor_base

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 223 · prototype

```
absl::optional_internal::optional_ctor_base::optional_ctor_base(const optional_ctor_base &)
```

Явное объявление · строки 223–223

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2071539"></a>

## absl::optional_internal::optional_ctor_base::optional_ctor_base

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 224 · prototype

```
absl::optional_internal::optional_ctor_base::optional_ctor_base(optional_ctor_base &&)
```

Явное объявление · строки 224–224

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071540"></a>

## absl::optional_internal::optional_ctor_base::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 225 · prototype

```
optional_ctor_base & absl::optional_internal::optional_ctor_base::operator =(const optional_ctor_base &)
```

Явное объявление · строки 225–225

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2071541"></a>

## absl::optional_internal::optional_ctor_base::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 226 · prototype

```
optional_ctor_base & absl::optional_internal::optional_ctor_base::operator =(optional_ctor_base &&)
```

Явное объявление · строки 226–226

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2071542"></a>

## absl::optional_internal::optional_ctor_base::optional_ctor_base

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 232 · prototype

```
absl::optional_internal::optional_ctor_base::optional_ctor_base()
```

Явное объявление · строки 232–232

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071543"></a>

## absl::optional_internal::optional_ctor_base::optional_ctor_base

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 233 · prototype

```
absl::optional_internal::optional_ctor_base::optional_ctor_base(const optional_ctor_base &)
```

Явное объявление · строки 233–233

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2071544"></a>

## absl::optional_internal::optional_ctor_base::optional_ctor_base

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 234 · prototype

```
absl::optional_internal::optional_ctor_base::optional_ctor_base(optional_ctor_base &&)
```

Явное объявление · строки 234–234

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2071545"></a>

## absl::optional_internal::optional_ctor_base::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 235 · prototype

```
optional_ctor_base & absl::optional_internal::optional_ctor_base::operator =(const optional_ctor_base &)
```

Явное объявление · строки 235–235

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2071546"></a>

## absl::optional_internal::optional_ctor_base::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 236 · prototype

```
optional_ctor_base & absl::optional_internal::optional_ctor_base::operator =(optional_ctor_base &&)
```

Явное объявление · строки 236–236

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2071547"></a>

## absl::optional_internal::optional_assign_base::optional_assign_base

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 246 · prototype

```
absl::optional_internal::optional_assign_base::optional_assign_base()
```

Явное объявление · строки 246–246

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071548"></a>

## absl::optional_internal::optional_assign_base::optional_assign_base

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 247 · prototype

```
absl::optional_internal::optional_assign_base::optional_assign_base(const optional_assign_base &)
```

Явное объявление · строки 247–247

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071549"></a>

## absl::optional_internal::optional_assign_base::optional_assign_base

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 248 · prototype

```
absl::optional_internal::optional_assign_base::optional_assign_base(optional_assign_base &&)
```

Явное объявление · строки 248–248

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071550"></a>

## absl::optional_internal::optional_assign_base::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 249 · prototype

```
optional_assign_base & absl::optional_internal::optional_assign_base::operator =(const optional_assign_base &)
```

Явное объявление · строки 249–249

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2071551"></a>

## absl::optional_internal::optional_assign_base::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 250 · prototype

```
optional_assign_base & absl::optional_internal::optional_assign_base::operator =(optional_assign_base &&)
```

Явное объявление · строки 250–250

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2071552"></a>

## absl::optional_internal::optional_assign_base::optional_assign_base

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 256 · prototype

```
absl::optional_internal::optional_assign_base::optional_assign_base()
```

Явное объявление · строки 256–256

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071553"></a>

## absl::optional_internal::optional_assign_base::optional_assign_base

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 257 · prototype

```
absl::optional_internal::optional_assign_base::optional_assign_base(const optional_assign_base &)
```

Явное объявление · строки 257–257

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071554"></a>

## absl::optional_internal::optional_assign_base::optional_assign_base

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 258 · prototype

```
absl::optional_internal::optional_assign_base::optional_assign_base(optional_assign_base &&)
```

Явное объявление · строки 258–258

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071555"></a>

## absl::optional_internal::optional_assign_base::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 259 · prototype

```
optional_assign_base & absl::optional_internal::optional_assign_base::operator =(const optional_assign_base &)
```

Явное объявление · строки 259–259

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2071556"></a>

## absl::optional_internal::optional_assign_base::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 260 · prototype

```
optional_assign_base & absl::optional_internal::optional_assign_base::operator =(optional_assign_base &&)
```

Явное объявление · строки 260–260

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2071557"></a>

## absl::optional_internal::optional_assign_base::optional_assign_base

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 266 · prototype

```
absl::optional_internal::optional_assign_base::optional_assign_base()
```

Явное объявление · строки 266–266

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071558"></a>

## absl::optional_internal::optional_assign_base::optional_assign_base

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 267 · prototype

```
absl::optional_internal::optional_assign_base::optional_assign_base(const optional_assign_base &)
```

Явное объявление · строки 267–267

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071559"></a>

## absl::optional_internal::optional_assign_base::optional_assign_base

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 268 · prototype

```
absl::optional_internal::optional_assign_base::optional_assign_base(optional_assign_base &&)
```

Явное объявление · строки 268–268

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071560"></a>

## absl::optional_internal::optional_assign_base::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 269 · prototype

```
optional_assign_base & absl::optional_internal::optional_assign_base::operator =(const optional_assign_base &)
```

Явное объявление · строки 269–269

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2071561"></a>

## absl::optional_internal::optional_assign_base::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 270 · prototype

```
optional_assign_base & absl::optional_internal::optional_assign_base::operator =(optional_assign_base &&)
```

Явное объявление · строки 270–270

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2071562"></a>

## absl::optional_internal::convertible_to_bool

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 318 · prototype

```
bool absl::optional_internal::convertible_to_bool(bool)
```

Комментарий исходника

```
Helper function used by [optional.relops], [optional.comp_with_t],
for checking whether an expression is convertible to bool.
```

<a id="sym-2071563"></a>

## absl::optional_internal::optional_hash_base::optional_hash_base

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 326 · prototype

```
absl::optional_internal::optional_hash_base::optional_hash_base()
```

Явное объявление · строки 326–326

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2071564"></a>

## absl::optional_internal::optional_hash_base::optional_hash_base

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 327 · prototype

```
absl::optional_internal::optional_hash_base::optional_hash_base(const optional_hash_base &)
```

Явное объявление · строки 327–327

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2071565"></a>

## absl::optional_internal::optional_hash_base::optional_hash_base

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 328 · prototype

```
absl::optional_internal::optional_hash_base::optional_hash_base(optional_hash_base &&)
```

Явное объявление · строки 328–328

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2071566"></a>

## absl::optional_internal::optional_hash_base::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 329 · prototype

```
optional_hash_base & absl::optional_internal::optional_hash_base::operator =(const optional_hash_base &)
```

Явное объявление · строки 329–329

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2071567"></a>

## absl::optional_internal::optional_hash_base::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 330 · prototype

```
optional_hash_base & absl::optional_internal::optional_hash_base::operator =(optional_hash_base &&)
```

Явное объявление · строки 330–330

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2071568"></a>

## absl::optional_internal::optional_hash_base::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/optional.h, строка 338 · function

```
size_t absl::optional_internal::optional_hash_base::operator ()(const absl::optional<T> & opt) const
```

AST · строки 338–345

```
339 Вызывает absl::type_traits_internal::AssertHashEnabled<absl::remove_const_t<T>>()
340 Если (opt)
341   Возвращает std::hash<absl::remove_const_t<T> >()(*opt)
342 Иначе
343   Возвращает static_cast<size_t>(0x297814aaad196e6dULL)
```

<a id="sym-2071569"></a>

## absl::span_internal::GetDataImpl

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/span.h, строка 37 · function

```
auto absl::span_internal::GetDataImpl(C & c,char)
```

Возвращает результат c.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает c.data()
```

<a id="sym-2071570"></a>

## absl::span_internal::GetDataImpl

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/span.h, строка 43 · function

```
char * absl::span_internal::GetDataImpl(std::string & s,int)
```

AST · строки 43–46

```
45 Возвращает &s[0]
```

<a id="sym-2071571"></a>

## absl::span_internal::GetData

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/span.h, строка 49 · function

```
auto absl::span_internal::GetData(C & c)
```

Возвращает результат GetDataImpl с аргументами c, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает GetDataImpl(c, 0)
```

<a id="sym-2071572"></a>

## absl::span_internal::EqualImpl

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/span.h, строка 89 · function

```
bool absl::span_internal::EqualImpl(SpanT<T> a,SpanT<T> b)
```

AST · строки 89–92

```
90 Операция — static_assert(std::is_const<T>::value, "");
91 Возвращает std::equal(a.begin(), a.end(), b.begin(), b.end())
```

<a id="sym-2071573"></a>

## absl::span_internal::LessThanImpl

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/span.h, строка 95 · function

```
bool absl::span_internal::LessThanImpl(SpanT<T> a,SpanT<T> b)
```

AST · строки 95–100

```
98 Операция — static_assert(std::is_const<T>::value, "");
99 Возвращает std::lexicographical_compare(a.begin(), a.end(), b.begin(), b.end())
```

<a id="sym-2071574"></a>

## absl::variant_internal::AccessSimpleArray

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 185 · function

```
T absl::variant_internal::AccessSimpleArray(const T & value)
```

AST · строки 185–187

```
186 Возвращает value
```

<a id="sym-2071575"></a>

## absl::variant_internal::AccessSimpleArray

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 190 · function

```
AccessedTypeT<T> absl::variant_internal::AccessSimpleArray(const SimpleArray<T,Size> & table,std::size_t head_index,SizeT...tail_indices)
```

Возвращает результат AccessSimpleArray с аргументами table.value[head_index], tail_indices.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–194

```
193 Возвращает AccessSimpleArray(table.value[head_index], tail_indices...)
```

<a id="sym-2071576"></a>

## absl::variant_internal::call_with_indices

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 213 · function

```
ReturnType absl::variant_internal::call_with_indices(FunctionObject && function)
```

AST · строки 213–219

```
214 Операция — static_assert( std::is_same<ReturnType, decltype(std::declval<FunctionObject>()( SizeT<Indices>()...))>::value, "Not all visitation overloads have the same return type.");
218 Возвращает std::forward<FunctionObject>(function)(SizeT<Indices>()...)
```

<a id="sym-2071577"></a>

## absl::variant_internal::MakeVisitationMatrixImpl::Run

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 255 · function

```
ResultType absl::variant_internal::MakeVisitationMatrixImpl::Run()
```

AST · строки 255–259

```
256 Возвращает {{MakeVisitationMatrix< ReturnType, FunctionObject, EndIndices, AppendToIndexSequenceT<BoundIndices, CurrIndices>>::Run()...}}
```

<a id="sym-2071578"></a>

## absl::variant_internal::UnreachableSwitchCase::Run

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 274 · function

```
VisitIndicesResultT<Op,std::size_t> absl::variant_internal::UnreachableSwitchCase::Run(Op &&)
```

Передаёт управление ABSL_UNREACHABLE без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 274–277

```
276 Вызывает ABSL_UNREACHABLE()
```

<a id="sym-2071579"></a>

## absl::variant_internal::ReachableSwitchCase::Run

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 282 · function

```
VisitIndicesResultT<Op,std::size_t> absl::variant_internal::ReachableSwitchCase::Run(Op && op)
```

AST · строки 282–284

```
283 Возвращает absl::base_internal::invoke(std::forward<Op>(op), SizeT<I>())
```

<a id="sym-2071580"></a>

## absl::variant_internal::TypedThrowBadVariantAccess

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 316 · function

```
ReturnType absl::variant_internal::TypedThrowBadVariantAccess()
```

Передаёт управление absl::variant_internal::ThrowBadVariantAccess без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 316–318

```
317 Вызывает absl::variant_internal::ThrowBadVariantAccess()
```

<a id="sym-2071581"></a>

## absl::variant_internal::VisitIndicesSwitch::Run

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 345 · function

```
VisitIndicesResultT<Op,std::size_t> absl::variant_internal::VisitIndicesSwitch::Run(Op && op,std::size_t i)
```

AST · строки 345–417

```
346 Выбор ветви — switch (i)
347   Ветка 0
348     Возвращает PickCase<Op, 0, EndIndex>::Run(std::forward<Op>(op))
349   Ветка 1
350     Возвращает PickCase<Op, 1, EndIndex>::Run(std::forward<Op>(op))
351   Ветка 2
352     Возвращает PickCase<Op, 2, EndIndex>::Run(std::forward<Op>(op))
353   Ветка 3
354     Возвращает PickCase<Op, 3, EndIndex>::Run(std::forward<Op>(op))
355   Ветка 4
356     Возвращает PickCase<Op, 4, EndIndex>::Run(std::forward<Op>(op))
357   Ветка 5
358     Возвращает PickCase<Op, 5, EndIndex>::Run(std::forward<Op>(op))
359   Ветка 6
360     Возвращает PickCase<Op, 6, EndIndex>::Run(std::forward<Op>(op))
361   Ветка 7
362     Возвращает PickCase<Op, 7, EndIndex>::Run(std::forward<Op>(op))
363   Ветка 8
364     Возвращает PickCase<Op, 8, EndIndex>::Run(std::forward<Op>(op))
365   Ветка 9
366     Возвращает PickCase<Op, 9, EndIndex>::Run(std::forward<Op>(op))
367   Ветка 10
368     Возвращает PickCase<Op, 10, EndIndex>::Run(std::forward<Op>(op))
369   Ветка 11
370     Возвращает PickCase<Op, 11, EndIndex>::Run(std::forward<Op>(op))
371   Ветка 12
372     Возвращает PickCase<Op, 12, EndIndex>::Run(std::forward<Op>(op))
373   Ветка 13
374     Возвращает PickCase<Op, 13, EndIndex>::Run(std::forward<Op>(op))
375   Ветка 14
376     Возвращает PickCase<Op, 14, EndIndex>::Run(std::forward<Op>(op))
377   Ветка 15
378     Возвращает PickCase<Op, 15, EndIndex>::Run(std::forward<Op>(op))
379   Ветка 16
380     Возвращает PickCase<Op, 16, EndIndex>::Run(std::forward<Op>(op))
381   Ветка 17
382     Возвращает PickCase<Op, 17, EndIndex>::Run(std::forward<Op>(op))
383   Ветка 18
384     Возвращает PickCase<Op, 18, EndIndex>::Run(std::forward<Op>(op))
385   Ветка 19
386     Возвращает PickCase<Op, 19, EndIndex>::Run(std::forward<Op>(op))
387   Ветка 20
388     Возвращает PickCase<Op, 20, EndIndex>::Run(std::forward<Op>(op))
389   Ветка 21
390     Возвращает PickCase<Op, 21, EndIndex>::Run(std::forward<Op>(op))
391   Ветка 22
392     Возвращает PickCase<Op, 22, EndIndex>::Run(std::forward<Op>(op))
393   Ветка 23
394     Возвращает PickCase<Op, 23, EndIndex>::Run(std::forward<Op>(op))
395   Ветка 24
396     Возвращает PickCase<Op, 24, EndIndex>::Run(std::forward<Op>(op))
397   Ветка 25
398     Возвращает PickCase<Op, 25, EndIndex>::Run(std::forward<Op>(op))
399   Ветка 26
400     Возвращает PickCase<Op, 26, EndIndex>::Run(std::forward<Op>(op))
401   Ветка 27
402     Возвращает PickCase<Op, 27, EndIndex>::Run(std::forward<Op>(op))
403   Ветка 28
404     Возвращает PickCase<Op, 28, EndIndex>::Run(std::forward<Op>(op))
405   Ветка 29
406     Возвращает PickCase<Op, 29, EndIndex>::Run(std::forward<Op>(op))
407   Ветка 30
408     Возвращает PickCase<Op, 30, EndIndex>::Run(std::forward<Op>(op))
409   Ветка 31
410     Возвращает PickCase<Op, 31, EndIndex>::Run(std::forward<Op>(op))
411   Ветка 32
412     Возвращает PickCase<Op, 32, EndIndex>::Run(std::forward<Op>(op))
413   Ветка default
414     Вызывает ABSL_ASSERT(i == variant_npos)
415     Возвращает absl::base_internal::invoke(std::forward<Op>(op), NPos())
```

<a id="sym-2071582"></a>

## absl::variant_internal::VisitIndicesFallback::Run

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 423 · function

```
VisitIndicesResultT<Op,SizeT...> absl::variant_internal::VisitIndicesFallback::Run(Op && op,SizeT...indices)
```

AST · строки 423–429

```
424 Возвращает AccessSimpleArray( MakeVisitationMatrix<VisitIndicesResultT<Op, SizeT...>, Op, index_sequence<(EndIndices + 1)...>, index_sequence<>>::Run(), (indices + 1)...)(std::forward<Op>(op))
```

<a id="sym-2071583"></a>

## absl::variant_internal::FlattenIndices::Run

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 441 · function

```
std::size_t absl::variant_internal::FlattenIndices::Run(std::size_t head,SizeType...tail)
```

AST · строки 441–443

```
442 Возвращает head + HeadSize * FlattenIndices<TailSize...>::Run(tail...)
```

<a id="sym-2071584"></a>

## absl::variant_internal::FlattenIndices::Run

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 448 · function

```
std::size_t absl::variant_internal::FlattenIndices::Run()
```

AST · строки 448–448

```
448 Возвращает 0
```

<a id="sym-2071585"></a>

## absl::variant_internal::VisitIndicesVariadicImpl::FlattenedOp::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 477 · function

```
VisitIndicesResultT<Op,decltype(EndIndices) ...> absl::variant_internal::VisitIndicesVariadicImpl::FlattenedOp::operator ()(SizeT<I>)
```

AST · строки 477–483

```
479 Возвращает base_internal::invoke( std::forward<Op>(op), SizeT<UnflattenIndex<I, N, (EndIndices + 1)...>::value - std::size_t{1}>()...)
```

<a id="sym-2071586"></a>

## absl::variant_internal::VisitIndicesVariadicImpl::Run

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 489 · function

```
VisitIndicesResultT<Op,decltype(EndIndices) ...> absl::variant_internal::VisitIndicesVariadicImpl::Run(Op && op,SizeType...i)
```

AST · строки 489–495

```
491 Возвращает VisitIndicesSwitch<NumCasesOfSwitch<EndIndices...>::value>::Run( FlattenedOp<Op>{std::forward<Op>(op)}, FlattenIndices<(EndIndices + std::size_t{1})...>::Run( (i + std::size_t{1})...))
```

<a id="sym-2071587"></a>

## absl::variant_internal::AccessUnion

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 536 · function

```
VariantAccessResult<I,Self> absl::variant_internal::AccessUnion(Self && self,SizeT<I>)
```

AST · строки 536–538

```
537 Возвращает reinterpret_cast<VariantAccessResult<I, Self>>(self)
```

<a id="sym-2071588"></a>

## absl::variant_internal::DeducedDestroy

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 545 · function

```
void absl::variant_internal::DeducedDestroy(T & self)
```

AST · строки 545–547

```
546 Вызывает self.~T()
```

<a id="sym-2071589"></a>

## absl::variant_internal::VariantCoreAccess::Derived

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 555 · function

```
VariantType::Variant & absl::variant_internal::VariantCoreAccess::Derived(VariantType & self)
```

Границы Ctags · строки 555–557

```
556 Возвращает static_cast<typename VariantType::Variant&>(self)
```

<a id="sym-2071590"></a>

## absl::variant_internal::VariantCoreAccess::Derived

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 560 · function

```
const typename VariantType::Variant & absl::variant_internal::VariantCoreAccess::Derived(const VariantType & self)
```

Границы Ctags · строки 560–563

```
562 Возвращает static_cast<const typename VariantType::Variant&>(self)
```

<a id="sym-2071591"></a>

## absl::variant_internal::VariantCoreAccess::Destroy

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 566 · function

```
void absl::variant_internal::VariantCoreAccess::Destroy(VariantType & self)
```

AST · строки 566–569

```
567 Вызывает Derived(self).destroy()
568 Записывает в self.index_ значение absl::variant_npos
```

<a id="sym-2071592"></a>

## absl::variant_internal::VariantCoreAccess::SetIndex

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 572 · function

```
void absl::variant_internal::VariantCoreAccess::SetIndex(Variant & self,std::size_t i)
```

Выполняет присваивание self.index_ из i. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 572–574

```
573 Записывает в self.index_ значение i
```

<a id="sym-2071593"></a>

## absl::variant_internal::VariantCoreAccess::InitFrom

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 577 · function

```
void absl::variant_internal::VariantCoreAccess::InitFrom(Variant & self,Variant && other)
```

AST · строки 577–583

```
578 Вызывает VisitIndices<absl::variant_size<Variant>::value>::Run( InitFromVisitor<Variant, Variant&&>{&self, std::forward<Variant>(other)}, other.index())
582 Записывает в self.index_ значение other.index()
```

<a id="sym-2071594"></a>

## absl::variant_internal::VariantCoreAccess::Access

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 587 · function

```
VariantAccessResult<I,Variant> absl::variant_internal::VariantCoreAccess::Access(Variant && self)
```

AST · строки 587–594

```
592 Возвращает static_cast<VariantAccessResult<I, Variant>>( variant_internal::AccessUnion(self.state_, SizeT<I>()))
```

<a id="sym-2071595"></a>

## absl::variant_internal::VariantCoreAccess::CheckedAccess

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 598 · function

```
VariantAccessResult<I,Variant> absl::variant_internal::VariantCoreAccess::CheckedAccess(Variant && self)
```

AST · строки 598–604

```
599 Если (ABSL_PREDICT_FALSE(self.index_ != I))
600   Вызывает TypedThrowBadVariantAccess<VariantAccessResult<I, Variant>>()
603 Возвращает Access<I>(std::forward<Variant>(self))
```

<a id="sym-2071596"></a>

## absl::variant_internal::VariantCoreAccess::MoveAssignVisitor::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 611 · function

```
void absl::variant_internal::VariantCoreAccess::MoveAssignVisitor::operator ()(SizeT<NewIndex>) const
```

AST · строки 611–618

```
612 Если (left->index_ == NewIndex)
613   Записывает в Access<NewIndex>(*left) значение std::move(Access<NewIndex>(*right))
614 Иначе
615   Вызывает Derived(*left).template emplace<NewIndex>( std::move(Access<NewIndex>(*right)))
```

<a id="sym-2071597"></a>

## absl::variant_internal::VariantCoreAccess::MoveAssignVisitor::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 620 · function

```
void absl::variant_internal::VariantCoreAccess::MoveAssignVisitor::operator ()(SizeT<absl::variant_npos>) const
```

Передаёт управление Destroy с аргументами *left. Сам вызов записан как отдельная инструкция.

AST · строки 620–622

```
621 Вызывает Destroy(*left)
```

<a id="sym-2071598"></a>

## absl::variant_internal::VariantCoreAccess::MakeMoveAssignVisitor

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 629 · function

```
MoveAssignVisitor<VType> absl::variant_internal::VariantCoreAccess::MakeMoveAssignVisitor(VType * left,VType * other)
```

AST · строки 629–632

```
631 Возвращает {left, other}
```

<a id="sym-2071599"></a>

## absl::variant_internal::VariantCoreAccess::CopyAssignVisitor::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 639 · function

```
void absl::variant_internal::VariantCoreAccess::CopyAssignVisitor::operator ()(SizeT<NewIndex>) const
```

AST · строки 639–651

```
640 Операция — using New = typename absl::variant_alternative<NewIndex, DerivedType>::type;
643 Если (left->index_ == NewIndex)
644   Записывает в Access<NewIndex>(*left) значение Access<NewIndex>(*right)
645 Иначе
645   Если (std::is_nothrow_copy_constructible<New>::value || !std::is_nothrow_move_constructible<New>::value)
647     Вызывает Derived(*left).template emplace<NewIndex>(Access<NewIndex>(*right))
648   Иначе
649     Записывает в Derived(*left) значение DerivedType(Derived(*right))
```

<a id="sym-2071600"></a>

## absl::variant_internal::VariantCoreAccess::CopyAssignVisitor::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 653 · function

```
void absl::variant_internal::VariantCoreAccess::CopyAssignVisitor::operator ()(SizeT<absl::variant_npos>) const
```

Передаёт управление Destroy с аргументами *left. Сам вызов записан как отдельная инструкция.

AST · строки 653–655

```
654 Вызывает Destroy(*left)
```

<a id="sym-2071601"></a>

## absl::variant_internal::VariantCoreAccess::MakeCopyAssignVisitor

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 662 · function

```
CopyAssignVisitor<VType> absl::variant_internal::VariantCoreAccess::MakeCopyAssignVisitor(VType * left,const VType & other)
```

AST · строки 662–665

```
664 Возвращает {left, &other}
```

<a id="sym-2071602"></a>

## absl::variant_internal::VariantCoreAccess::ConversionAssignVisitor::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 673 · function

```
void absl::variant_internal::VariantCoreAccess::ConversionAssignVisitor::operator ()(SizeT<NewIndex::value>) const
```

AST · строки 673–676

```
675 Записывает в Access<NewIndex::value>(*left) значение std::forward<QualifiedNew>(other)
```

<a id="sym-2071603"></a>

## absl::variant_internal::VariantCoreAccess::ConversionAssignVisitor::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 679 · function

```
void absl::variant_internal::VariantCoreAccess::ConversionAssignVisitor::operator ()(SizeT<OldIndex>) const
```

AST · строки 679–694

```
681 Операция — using New = typename absl::variant_alternative<NewIndex::value, Left>::type;
683 Если (std::is_nothrow_constructible<New, QualifiedNew>::value || !std::is_nothrow_move_constructible<New>::value)
685   Вызывает left->template emplace<NewIndex::value>( std::forward<QualifiedNew>(other))
687 Иначе
691   Вызывает left->template emplace<NewIndex::value>( New(std::forward<QualifiedNew>(other)))
```

<a id="sym-2071604"></a>

## absl::variant_internal::VariantCoreAccess::MakeConversionAssignVisitor

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 702 · function

```
ConversionAssignVisitor<Left,QualifiedNew> absl::variant_internal::VariantCoreAccess::MakeConversionAssignVisitor(Left * left,QualifiedNew && qual)
```

AST · строки 702–704

```
703 Возвращает {left, std::forward<QualifiedNew>(qual)}
```

<a id="sym-2071605"></a>

## absl::variant_internal::VariantCoreAccess::Replace

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 709 · function

```
absl::variant_alternative<NewIndex,Self>::type & absl::variant_internal::VariantCoreAccess::Replace(Self * self,Args &&...args)
```

Границы Ctags · строки 709–717

```
711 Вызывает Destroy(*self)
712 Операция — using New = typename absl::variant_alternative<NewIndex, Self>::type;
713 Объявляет — New* const result = ::new (static_cast<void*>(&self->state_)) New(std::forward<Args>(args)...);
715 Записывает в self->index_ значение NewIndex
716 Возвращает *result
```

<a id="sym-2071606"></a>

## absl::variant_internal::VariantCoreAccess::InitFromVisitor::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 722 · function

```
void absl::variant_internal::VariantCoreAccess::InitFromVisitor::operator ()(SizeT<NewIndex>) const
```

AST · строки 722–727

```
723 Операция — using Alternative = typename variant_alternative<NewIndex, LeftVariant>::type;
725 Операция — ::new (static_cast<void*>(&left->state_)) Alternative( Access<NewIndex>(std::forward<QualifiedRightVariant>(right)))
```

<a id="sym-2071607"></a>

## absl::variant_internal::VariantCoreAccess::InitFromVisitor::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 729 · function

```
void absl::variant_internal::VariantCoreAccess::InitFromVisitor::operator ()(SizeT<absl::variant_npos>) const
```

AST · строки 729–731

```
729 Пустое тело функции.
```

<a id="sym-2071608"></a>

## absl::variant_internal::ImaginaryFun::Run

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 841 · prototype

```
SizeT<I> absl::variant_internal::ImaginaryFun::Run(const H &,SizeT<I>)
```

Комментарий исходника

```
NOTE: const& and && are used instead of by-value due to lack of guaranteed
move elision of C++17. This may have other minor differences, but tests
pass.
```

<a id="sym-2071609"></a>

## absl::variant_internal::ImaginaryFun::Run

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 842 · prototype

```
SizeT<I> absl::variant_internal::ImaginaryFun::Run(H &&,SizeT<I>)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071610"></a>

## absl::variant_internal::PerformVisitation::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 896 · function

```
ReturnType absl::variant_internal::PerformVisitation::operator ()(SizeT<Is>...indices) const
```

AST с фрагментами · строки 896–899

```
897 Возвращает Run(typename ContainsVariantNPos<Is...>::type{}, absl::index_sequence_for<QualifiedVariants...>(), indices...)
```

<a id="sym-2071611"></a>

## absl::variant_internal::PerformVisitation::Run

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 902 · function

```
ReturnType absl::variant_internal::PerformVisitation::Run(std::false_type,index_sequence<TupIs...>,SizeT<Is>...) const
```

AST · строки 902–913

```
904 Операция — static_assert( std::is_same<ReturnType, absl::result_of_t<Op(VariantAccessResult< Is, QualifiedVariants>...)>>::value, "All visitation overloads must have the same return type.");
909 Возвращает absl::base_internal::invoke( std::forward<Op>(op), VariantCoreAccess::Access<Is>( std::forward<QualifiedVariants>(std::get<TupIs>(variant_tup)))...)
```

<a id="sym-2071612"></a>

## absl::variant_internal::PerformVisitation::Run

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 916 · function

```
ReturnType absl::variant_internal::PerformVisitation::Run(std::true_type,index_sequence<TupIs...>,SizeT<Is>...) const
```

Передаёт управление absl::variant_internal::ThrowBadVariantAccess без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 916–919

```
918 Вызывает absl::variant_internal::ThrowBadVariantAccess()
```

<a id="sym-2071613"></a>

## absl::variant_internal::Union::Union

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 941 · function

```
absl::variant_internal::Union::Union(NoopConstructorTag)
```

AST · строки 941–941

```
941 Пустое тело функции.
```

<a id="sym-2071614"></a>

## absl::variant_internal::Union::Union

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 955 · function

```
absl::variant_internal::Union::Union(NoopConstructorTag)
```

AST · строки 955–956

```
956 Инициализирует — : tail(NoopConstructorTag())
956 Пустое тело функции.
```

<a id="sym-2071615"></a>

## absl::variant_internal::Union::Union

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 959 · function

```
absl::variant_internal::Union::Union(EmplaceTag<0>,P &&...args)
```

AST · строки 959–960

```
960 Инициализирует — : head(std::forward<P>(args)...)
960 Пустое тело функции.
```

<a id="sym-2071616"></a>

## absl::variant_internal::Union::Union

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 963 · function

```
absl::variant_internal::Union::Union(EmplaceTag<I>,P &&...args)
```

AST · строки 963–964

```
964 Инициализирует — : tail(EmplaceTag<I - 1>{}, std::forward<P>(args)...)
964 Пустое тело функции.
```

<a id="sym-2071617"></a>

## absl::variant_internal::DestructibleUnionImpl::DestructibleUnionImpl

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 980 · function

```
absl::variant_internal::DestructibleUnionImpl::DestructibleUnionImpl(NoopConstructorTag)
```

AST · строки 980–980

```
980 Пустое тело функции.
```

<a id="sym-2071618"></a>

## absl::variant_internal::DestructibleUnionImpl::DestructibleUnionImpl

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 987 · function

```
absl::variant_internal::DestructibleUnionImpl::DestructibleUnionImpl(NoopConstructorTag)
```

AST · строки 987–988

```
988 Инициализирует — : tail(NoopConstructorTag())
988 Пустое тело функции.
```

<a id="sym-2071619"></a>

## absl::variant_internal::DestructibleUnionImpl::DestructibleUnionImpl

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 991 · function

```
absl::variant_internal::DestructibleUnionImpl::DestructibleUnionImpl(EmplaceTag<0>,P &&...args)
```

AST · строки 991–992

```
992 Инициализирует — : head(std::forward<P>(args)...)
992 Пустое тело функции.
```

<a id="sym-2071620"></a>

## absl::variant_internal::DestructibleUnionImpl::DestructibleUnionImpl

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 995 · function

```
absl::variant_internal::DestructibleUnionImpl::DestructibleUnionImpl(EmplaceTag<I>,P &&...args)
```

AST · строки 995–996

```
996 Инициализирует — : tail(EmplaceTag<I - 1>{}, std::forward<P>(args)...)
996 Пустое тело функции.
```

<a id="sym-2071621"></a>

## absl::variant_internal::DestructibleUnionImpl::~DestructibleUnionImpl

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 998 · function

```
absl::variant_internal::DestructibleUnionImpl::~DestructibleUnionImpl()
```

AST · строки 998–998

```
998 Пустое тело функции.
```

<a id="sym-2071622"></a>

## absl::variant_internal::VariantStateBase::VariantStateBase

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1021 · function

```
absl::variant_internal::VariantStateBase::VariantStateBase()
```

AST · строки 1021–1023

```
1023 Инициализирует — : state_(EmplaceTag<0>()), index_(0)
1023 Пустое тело функции.
```

<a id="sym-2071623"></a>

## absl::variant_internal::VariantStateBase::VariantStateBase

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1026 · function

```
absl::variant_internal::VariantStateBase::VariantStateBase(EmplaceTag<I> tag,P &&...args)
```

AST · строки 1026–1027

```
1027 Инициализирует — : state_(tag, std::forward<P>(args)...), index_(I)
1027 Пустое тело функции.
```

<a id="sym-2071624"></a>

## absl::variant_internal::VariantStateBase::VariantStateBase

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1029 · function

```
absl::variant_internal::VariantStateBase::VariantStateBase(NoopConstructorTag)
```

AST · строки 1029–1030

```
1030 Инициализирует — : state_(NoopConstructorTag()), index_(variant_npos)
1030 Пустое тело функции.
```

<a id="sym-2071625"></a>

## absl::variant_internal::VariantStateBase::destroy

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1032 · function

```
void absl::variant_internal::VariantStateBase::destroy()
```

AST · строки 1032–1032

```
1032 Пустое тело функции.
```

<a id="sym-2071626"></a>

## absl::variant_internal::OverloadSet::Overload

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1053 · prototype

```
type_identity<T> absl::variant_internal::OverloadSet::Overload(const T &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2071627"></a>

## absl::variant_internal::OverloadSet::Overload

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1060 · prototype

```
void absl::variant_internal::OverloadSet::Overload(...)
```

Комментарий исходника

```
For any case not handled above.
```

<a id="sym-2071628"></a>

## absl::variant_internal::TrivialMoveOnly::TrivialMoveOnly

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1155 · prototype

```
absl::variant_internal::TrivialMoveOnly::TrivialMoveOnly(TrivialMoveOnly &&)
```

Явное объявление · строки 1155–1155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071629"></a>

## absl::variant_internal::VariantStateBaseDestructorNontrivial::VariantStateBaseDestructorNontrivial

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1264 · prototype

```
absl::variant_internal::VariantStateBaseDestructorNontrivial::VariantStateBaseDestructorNontrivial()
```

Явное объявление · строки 1264–1264

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071630"></a>

## absl::variant_internal::VariantStateBaseDestructorNontrivial::VariantStateBaseDestructorNontrivial

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1265 · prototype

```
absl::variant_internal::VariantStateBaseDestructorNontrivial::VariantStateBaseDestructorNontrivial(VariantStateBaseDestructorNontrivial &&)
```

Явное объявление · строки 1265–1265

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071631"></a>

## absl::variant_internal::VariantStateBaseDestructorNontrivial::VariantStateBaseDestructorNontrivial

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1267 · prototype

```
absl::variant_internal::VariantStateBaseDestructorNontrivial::VariantStateBaseDestructorNontrivial(const VariantStateBaseDestructorNontrivial &)
```

Явное объявление · строки 1267–1267

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071632"></a>

## absl::variant_internal::VariantStateBaseDestructorNontrivial::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1269 · prototype

```
VariantStateBaseDestructorNontrivial & absl::variant_internal::VariantStateBaseDestructorNontrivial::operator =(VariantStateBaseDestructorNontrivial &&)
```

Явное объявление · строки 1269–1269

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2071633"></a>

## absl::variant_internal::VariantStateBaseDestructorNontrivial::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1271 · prototype

```
VariantStateBaseDestructorNontrivial & absl::variant_internal::VariantStateBaseDestructorNontrivial::operator =(const VariantStateBaseDestructorNontrivial &)
```

Явное объявление · строки 1271–1271

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2071634"></a>

## absl::variant_internal::VariantStateBaseDestructorNontrivial::Destroyer::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1276 · function

```
void absl::variant_internal::VariantStateBaseDestructorNontrivial::Destroyer::operator ()(SizeT<I> i) const
```

AST · строки 1276–1280

```
1277 Операция — using Alternative = typename absl::variant_alternative<I, variant<T...>>::type;
1279 Вызывает variant_internal::AccessUnion(self->state_, i).~Alternative()
```

<a id="sym-2071635"></a>

## absl::variant_internal::VariantStateBaseDestructorNontrivial::Destroyer::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1282 · function

```
void absl::variant_internal::VariantStateBaseDestructorNontrivial::Destroyer::operator ()(SizeT<absl::variant_npos>) const
```

AST · строки 1282–1284

```
1282 Пустое тело функции.
```

<a id="sym-2071636"></a>

## absl::variant_internal::VariantStateBaseDestructorNontrivial::destroy

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1289 · function

```
void absl::variant_internal::VariantStateBaseDestructorNontrivial::destroy()
```

AST · строки 1289–1289

```
1289 Вызывает VisitIndices<sizeof...(T)>::Run(Destroyer{this}, index_)
```

<a id="sym-2071637"></a>

## absl::variant_internal::VariantStateBaseDestructorNontrivial::~VariantStateBaseDestructorNontrivial

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1291 · function

```
absl::variant_internal::VariantStateBaseDestructorNontrivial::~VariantStateBaseDestructorNontrivial()
```

Передаёт управление destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1291–1291

```
1291 Вызывает destroy()
```

<a id="sym-2071638"></a>

## absl::variant_internal::VariantMoveBaseNontrivial::Construct::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1308 · function

```
void absl::variant_internal::VariantMoveBaseNontrivial::Construct::operator ()(SizeT<I> i) const
```

AST · строки 1308–1313

```
1309 Операция — using Alternative = typename absl::variant_alternative<I, variant<T...>>::type;
1311 Операция — ::new (static_cast<void*>(&self->state_)) Alternative( variant_internal::AccessUnion(std::move(other->state_), i))
```

<a id="sym-2071639"></a>

## absl::variant_internal::VariantMoveBaseNontrivial::Construct::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1315 · function

```
void absl::variant_internal::VariantMoveBaseNontrivial::Construct::operator ()(SizeT<absl::variant_npos>) const
```

AST · строки 1315–1315

```
1315 Пустое тело функции.
```

<a id="sym-2071640"></a>

## absl::variant_internal::VariantMoveBaseNontrivial::VariantMoveBaseNontrivial

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1321 · prototype

```
absl::variant_internal::VariantMoveBaseNontrivial::VariantMoveBaseNontrivial()
```

Явное объявление · строки 1321–1321

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071641"></a>

## absl::variant_internal::VariantMoveBaseNontrivial::VariantMoveBaseNontrivial

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1322 · function

```
absl::variant_internal::VariantMoveBaseNontrivial::VariantMoveBaseNontrivial(VariantMoveBaseNontrivial && other)
```

AST · строки 1322–1327

```
1324 Инициализирует — : Base(NoopConstructorTag())
1325 Вызывает VisitIndices<sizeof...(T)>::Run(Construct{this, &other}, other.index_)
1326 Записывает в index_ значение other.index_
```

<a id="sym-2071642"></a>

## absl::variant_internal::VariantMoveBaseNontrivial::VariantMoveBaseNontrivial

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1329 · prototype

```
absl::variant_internal::VariantMoveBaseNontrivial::VariantMoveBaseNontrivial(VariantMoveBaseNontrivial const &)
```

Явное объявление · строки 1329–1329

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071643"></a>

## absl::variant_internal::VariantMoveBaseNontrivial::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1331 · prototype

```
VariantMoveBaseNontrivial & absl::variant_internal::VariantMoveBaseNontrivial::operator =(VariantMoveBaseNontrivial &&)
```

Явное объявление · строки 1331–1331

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2071644"></a>

## absl::variant_internal::VariantMoveBaseNontrivial::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1332 · prototype

```
VariantMoveBaseNontrivial & absl::variant_internal::VariantMoveBaseNontrivial::operator =(VariantMoveBaseNontrivial const &)
```

Явное объявление · строки 1332–1332

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2071645"></a>

## absl::variant_internal::VariantCopyBaseNontrivial::VariantCopyBaseNontrivial

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1348 · prototype

```
absl::variant_internal::VariantCopyBaseNontrivial::VariantCopyBaseNontrivial()
```

Явное объявление · строки 1348–1348

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071646"></a>

## absl::variant_internal::VariantCopyBaseNontrivial::VariantCopyBaseNontrivial

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1349 · prototype

```
absl::variant_internal::VariantCopyBaseNontrivial::VariantCopyBaseNontrivial(VariantCopyBaseNontrivial &&)
```

Явное объявление · строки 1349–1349

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071647"></a>

## absl::variant_internal::VariantCopyBaseNontrivial::Construct::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1353 · function

```
void absl::variant_internal::VariantCopyBaseNontrivial::Construct::operator ()(SizeT<I> i) const
```

AST · строки 1353–1358

```
1354 Операция — using Alternative = typename absl::variant_alternative<I, variant<T...>>::type;
1356 Операция — ::new (static_cast<void*>(&self->state_)) Alternative(variant_internal::AccessUnion(other->state_, i))
```

<a id="sym-2071648"></a>

## absl::variant_internal::VariantCopyBaseNontrivial::Construct::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1360 · function

```
void absl::variant_internal::VariantCopyBaseNontrivial::Construct::operator ()(SizeT<absl::variant_npos>) const
```

AST · строки 1360–1360

```
1360 Пустое тело функции.
```

<a id="sym-2071649"></a>

## absl::variant_internal::VariantCopyBaseNontrivial::VariantCopyBaseNontrivial

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1366 · function

```
absl::variant_internal::VariantCopyBaseNontrivial::VariantCopyBaseNontrivial(VariantCopyBaseNontrivial const & other)
```

AST · строки 1366–1370

```
1367 Инициализирует — : Base(NoopConstructorTag())
1368 Вызывает VisitIndices<sizeof...(T)>::Run(Construct{this, &other}, other.index_)
1369 Записывает в index_ значение other.index_
```

<a id="sym-2071650"></a>

## absl::variant_internal::VariantCopyBaseNontrivial::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1372 · prototype

```
VariantCopyBaseNontrivial & absl::variant_internal::VariantCopyBaseNontrivial::operator =(VariantCopyBaseNontrivial &&)
```

Явное объявление · строки 1372–1372

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2071651"></a>

## absl::variant_internal::VariantCopyBaseNontrivial::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1373 · prototype

```
VariantCopyBaseNontrivial & absl::variant_internal::VariantCopyBaseNontrivial::operator =(VariantCopyBaseNontrivial const &)
```

Явное объявление · строки 1373–1373

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2071652"></a>

## absl::variant_internal::VariantMoveAssignBaseNontrivial::VariantMoveAssignBaseNontrivial

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1391 · prototype

```
absl::variant_internal::VariantMoveAssignBaseNontrivial::VariantMoveAssignBaseNontrivial()
```

Явное объявление · строки 1391–1391

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071653"></a>

## absl::variant_internal::VariantMoveAssignBaseNontrivial::VariantMoveAssignBaseNontrivial

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1392 · prototype

```
absl::variant_internal::VariantMoveAssignBaseNontrivial::VariantMoveAssignBaseNontrivial(VariantMoveAssignBaseNontrivial &&)
```

Явное объявление · строки 1392–1392

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071654"></a>

## absl::variant_internal::VariantMoveAssignBaseNontrivial::VariantMoveAssignBaseNontrivial

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1393 · prototype

```
absl::variant_internal::VariantMoveAssignBaseNontrivial::VariantMoveAssignBaseNontrivial(const VariantMoveAssignBaseNontrivial &)
```

Явное объявление · строки 1393–1393

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071655"></a>

## absl::variant_internal::VariantMoveAssignBaseNontrivial::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1395 · prototype

```
VariantMoveAssignBaseNontrivial & absl::variant_internal::VariantMoveAssignBaseNontrivial::operator =(VariantMoveAssignBaseNontrivial const &)
```

Явное объявление · строки 1395–1395

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2071656"></a>

## absl::variant_internal::VariantMoveAssignBaseNontrivial::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1399 · function

```
VariantMoveAssignBaseNontrivial & absl::variant_internal::VariantMoveAssignBaseNontrivial::operator =(VariantMoveAssignBaseNontrivial && other)
```

AST · строки 1399–1405

```
1402 Вызывает VisitIndices<sizeof...(T)>::Run( VariantCoreAccess::MakeMoveAssignVisitor(this, &other), other.index_)
1404 Возвращает *this
```

<a id="sym-2071657"></a>

## absl::variant_internal::VariantCopyAssignBaseNontrivial::VariantCopyAssignBaseNontrivial

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1422 · prototype

```
absl::variant_internal::VariantCopyAssignBaseNontrivial::VariantCopyAssignBaseNontrivial()
```

Явное объявление · строки 1422–1422

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071658"></a>

## absl::variant_internal::VariantCopyAssignBaseNontrivial::VariantCopyAssignBaseNontrivial

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1423 · prototype

```
absl::variant_internal::VariantCopyAssignBaseNontrivial::VariantCopyAssignBaseNontrivial(VariantCopyAssignBaseNontrivial &&)
```

Явное объявление · строки 1423–1423

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071659"></a>

## absl::variant_internal::VariantCopyAssignBaseNontrivial::VariantCopyAssignBaseNontrivial

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1424 · prototype

```
absl::variant_internal::VariantCopyAssignBaseNontrivial::VariantCopyAssignBaseNontrivial(const VariantCopyAssignBaseNontrivial &)
```

Явное объявление · строки 1424–1424

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071660"></a>

## absl::variant_internal::VariantCopyAssignBaseNontrivial::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1426 · prototype

```
VariantCopyAssignBaseNontrivial & absl::variant_internal::VariantCopyAssignBaseNontrivial::operator =(VariantCopyAssignBaseNontrivial &&)
```

Явное объявление · строки 1426–1426

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2071661"></a>

## absl::variant_internal::VariantCopyAssignBaseNontrivial::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1429 · function

```
VariantCopyAssignBaseNontrivial & absl::variant_internal::VariantCopyAssignBaseNontrivial::operator =(const VariantCopyAssignBaseNontrivial & other)
```

Границы Ctags · строки 1429–1434

```
1431 Вызывает VisitIndices<sizeof...(T)>::Run( VariantCoreAccess::MakeCopyAssignVisitor(this, other), other.index_)
1433 Возвращает *this
```

<a id="sym-2071662"></a>

## absl::variant_internal::EqualsOp::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1450 · function

```
bool absl::variant_internal::EqualsOp::operator ()(SizeT<absl::variant_npos>) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1450–1452

```
1451 Возвращает true
```

<a id="sym-2071663"></a>

## absl::variant_internal::EqualsOp::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1455 · function

```
bool absl::variant_internal::EqualsOp::operator ()(SizeT<I>) const
```

AST · строки 1455–1457

```
1456 Возвращает VariantCoreAccess::Access<I>(*v) == VariantCoreAccess::Access<I>(*w)
```

<a id="sym-2071664"></a>

## absl::variant_internal::NotEqualsOp::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1465 · function

```
bool absl::variant_internal::NotEqualsOp::operator ()(SizeT<absl::variant_npos>) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1465–1467

```
1466 Возвращает false
```

<a id="sym-2071665"></a>

## absl::variant_internal::NotEqualsOp::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1470 · function

```
bool absl::variant_internal::NotEqualsOp::operator ()(SizeT<I>) const
```

AST · строки 1470–1472

```
1471 Возвращает VariantCoreAccess::Access<I>(*v) != VariantCoreAccess::Access<I>(*w)
```

<a id="sym-2071666"></a>

## absl::variant_internal::LessThanOp::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1480 · function

```
bool absl::variant_internal::LessThanOp::operator ()(SizeT<absl::variant_npos>) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1480–1482

```
1481 Возвращает false
```

<a id="sym-2071667"></a>

## absl::variant_internal::LessThanOp::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1485 · function

```
bool absl::variant_internal::LessThanOp::operator ()(SizeT<I>) const
```

AST · строки 1485–1487

```
1486 Возвращает VariantCoreAccess::Access<I>(*v) < VariantCoreAccess::Access<I>(*w)
```

<a id="sym-2071668"></a>

## absl::variant_internal::GreaterThanOp::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1495 · function

```
bool absl::variant_internal::GreaterThanOp::operator ()(SizeT<absl::variant_npos>) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1495–1497

```
1496 Возвращает false
```

<a id="sym-2071669"></a>

## absl::variant_internal::GreaterThanOp::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1500 · function

```
bool absl::variant_internal::GreaterThanOp::operator ()(SizeT<I>) const
```

AST · строки 1500–1502

```
1501 Возвращает VariantCoreAccess::Access<I>(*v) > VariantCoreAccess::Access<I>(*w)
```

<a id="sym-2071670"></a>

## absl::variant_internal::LessThanOrEqualsOp::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1510 · function

```
bool absl::variant_internal::LessThanOrEqualsOp::operator ()(SizeT<absl::variant_npos>) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1510–1512

```
1511 Возвращает true
```

<a id="sym-2071671"></a>

## absl::variant_internal::LessThanOrEqualsOp::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1515 · function

```
bool absl::variant_internal::LessThanOrEqualsOp::operator ()(SizeT<I>) const
```

AST · строки 1515–1517

```
1516 Возвращает VariantCoreAccess::Access<I>(*v) <= VariantCoreAccess::Access<I>(*w)
```

<a id="sym-2071672"></a>

## absl::variant_internal::GreaterThanOrEqualsOp::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1525 · function

```
bool absl::variant_internal::GreaterThanOrEqualsOp::operator ()(SizeT<absl::variant_npos>) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1525–1527

```
1526 Возвращает true
```

<a id="sym-2071673"></a>

## absl::variant_internal::GreaterThanOrEqualsOp::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1530 · function

```
bool absl::variant_internal::GreaterThanOrEqualsOp::operator ()(SizeT<I>) const
```

AST · строки 1530–1532

```
1531 Возвращает VariantCoreAccess::Access<I>(*v) >= VariantCoreAccess::Access<I>(*w)
```

<a id="sym-2071674"></a>

## absl::variant_internal::SwapSameIndex::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1541 · function

```
void absl::variant_internal::SwapSameIndex::operator ()(SizeT<I>) const
```

AST · строки 1541–1544

```
1542 Вызывает type_traits_internal::Swap(VariantCoreAccess::Access<I>(*v), VariantCoreAccess::Access<I>(*w))
```

<a id="sym-2071675"></a>

## absl::variant_internal::SwapSameIndex::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1546 · function

```
void absl::variant_internal::SwapSameIndex::operator ()(SizeT<variant_npos>) const
```

AST · строки 1546–1546

```
1546 Пустое тело функции.
```

<a id="sym-2071676"></a>

## absl::variant_internal::Swap::generic_swap

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1555 · function

```
void absl::variant_internal::Swap::generic_swap() const
```

AST · строки 1555–1561

```
1556 Объявляет — variant<Types...> tmp(std::move(*w));
1557 Вызывает VariantCoreAccess::Destroy(*w)
1558 Вызывает VariantCoreAccess::InitFrom(*w, std::move(*v))
1559 Вызывает VariantCoreAccess::Destroy(*v)
1560 Вызывает VariantCoreAccess::InitFrom(*v, std::move(tmp))
```

<a id="sym-2071677"></a>

## absl::variant_internal::Swap::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1563 · function

```
void absl::variant_internal::Swap::operator ()(SizeT<absl::variant_npos>) const
```

AST · строки 1563–1567

```
1564 Если (!v->valueless_by_exception())
1565   Вызывает generic_swap()
```

<a id="sym-2071678"></a>

## absl::variant_internal::Swap::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1570 · function

```
void absl::variant_internal::Swap::operator ()(SizeT<Wi>)
```

AST · строки 1570–1576

```
1571 Если (v->index() == Wi)
1572   Вызывает VisitIndices<sizeof...(Types)>::Run(SwapSameIndex<Types...>{v, w}, Wi)
1573 Иначе
1574   Вызывает generic_swap()
```

<a id="sym-2071679"></a>

## absl::variant_internal::VariantHashBase::VariantHashBase

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1581 · prototype

```
absl::variant_internal::VariantHashBase::VariantHashBase()
```

Явное объявление · строки 1581–1581

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2071680"></a>

## absl::variant_internal::VariantHashBase::VariantHashBase

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1582 · prototype

```
absl::variant_internal::VariantHashBase::VariantHashBase(const VariantHashBase &)
```

Явное объявление · строки 1582–1582

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2071681"></a>

## absl::variant_internal::VariantHashBase::VariantHashBase

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1583 · prototype

```
absl::variant_internal::VariantHashBase::VariantHashBase(VariantHashBase &&)
```

Явное объявление · строки 1583–1583

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2071682"></a>

## absl::variant_internal::VariantHashBase::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1584 · prototype

```
VariantHashBase & absl::variant_internal::VariantHashBase::operator =(const VariantHashBase &)
```

Явное объявление · строки 1584–1584

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2071683"></a>

## absl::variant_internal::VariantHashBase::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1585 · prototype

```
VariantHashBase & absl::variant_internal::VariantHashBase::operator =(VariantHashBase &&)
```

Явное объявление · строки 1585–1585

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2071684"></a>

## absl::variant_internal::VariantHashVisitor::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1590 · function

```
size_t absl::variant_internal::VariantHashVisitor::operator ()(const T & t)
```

AST · строки 1590–1592

```
1591 Возвращает std::hash<T>{}(t)
```

<a id="sym-2071685"></a>

## absl::variant_internal::VariantHashBase::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/internal/variant.h, строка 1602 · function

```
size_t absl::variant_internal::VariantHashBase::operator ()(const Variant & var) const
```

AST · строки 1602–1614

```
1603 Вызывает type_traits_internal::AssertHashEnabled<Ts...>()
1604 Если (var.valueless_by_exception())
1605   Возвращает 239799884
1607 Объявляет — size_t result = VisitIndices<variant_size<Variant>::value>::Run( PerformVisitation<VariantHashVisitor, const Variant&>{ std::forward_as_tuple(var), VariantHashVisitor{}}, var.index());
1613 Возвращает result ^ var.index()
```

<a id="sym-2071686"></a>

## absl::nullopt_t::nullopt_t

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 79 · function

```
absl::nullopt_t::nullopt_t(optional_internal::init_t)
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-2071687"></a>

## absl::ABSL_INTERNAL_INLINE_CONSTEXPR

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 86 · prototype

```
absl::ABSL_INTERNAL_INLINE_CONSTEXPR(nullopt_t,nullopt,nullopt_t (optional_internal::init_t ()))
```

[Одноимённые определения макроса](macros.md#macro-11)

Комментарий исходника

```
nullopt

A tag constant of type `absl::nullopt_t` used to indicate an empty
`absl::optional` in certain functions, such as construction or assignment.
```

<a id="sym-2071688"></a>

## absl::optional::optional

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 134 · prototype

```
absl::optional::optional()
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071689"></a>

## absl::optional::optional

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 137 · function

```
absl::optional::optional(nullopt_t)
```

AST · строки 137–137

```
137 Пустое тело функции.
```

<a id="sym-2071690"></a>

## absl::optional::optional

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 140 · prototype

```
absl::optional::optional(const optional &)
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071691"></a>

## absl::optional::optional

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 143 · prototype

```
absl::optional::optional(optional &&)
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071692"></a>

## absl::optional::optional

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 153 · function

```
absl::optional::optional(InPlaceT,Args &&...args)
```

AST · строки 153–154

```
154 Инициализирует — : data_base(in_place_t(), std::forward<Args>(args)...)
154 Пустое тело функции.
```

<a id="sym-2071693"></a>

## absl::optional::optional

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 163 · function

```
absl::optional::optional(in_place_t,std::initializer_list<U> il,Args &&...args)
```

AST · строки 163–165

```
165 Инициализирует — : data_base(in_place_t(), il, std::forward<Args>(args)...)
165 Пустое тело функции.
```

<a id="sym-2071694"></a>

## absl::optional::optional

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 178 · function

```
absl::optional::optional(U && v)
```

AST · строки 178–178

```
178 Инициализирует — : data_base(in_place_t(), std::forward<U>(v))
178 Пустое тело функции.
```

<a id="sym-2071695"></a>

## absl::optional::optional

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 191 · function

```
absl::optional::optional(U && v)
```

AST · строки 191–192

```
192 Инициализирует — : data_base(in_place_t(), std::forward<U>(v))
192 Пустое тело функции.
```

<a id="sym-2071696"></a>

## absl::optional::optional

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 205 · function

```
absl::optional::optional(const optional<U> & rhs)
```

AST · строки 205–209

```
206 Если (rhs)
207   Вызывает this->construct(*rhs)
```

<a id="sym-2071697"></a>

## absl::optional::optional

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 222 · function

```
absl::optional::optional(const optional<U> & rhs)
```

AST · строки 222–226

```
223 Если (rhs)
224   Вызывает this->construct(*rhs)
```

<a id="sym-2071698"></a>

## absl::optional::optional

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 239 · function

```
absl::optional::optional(optional<U> && rhs)
```

AST · строки 239–243

```
240 Если (rhs)
241   Вызывает this->construct(std::move(*rhs))
```

<a id="sym-2071699"></a>

## absl::optional::optional

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 256 · function

```
absl::optional::optional(optional<U> && rhs)
```

AST · строки 256–260

```
257 Если (rhs)
258   Вызывает this->construct(std::move(*rhs))
```

<a id="sym-2071700"></a>

## absl::optional::~optional

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 263 · prototype

```
absl::optional::~optional()
```

Явное объявление · строки 263–263

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071701"></a>

## absl::optional::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 273 · function

```
optional & absl::optional::operator =(nullopt_t)
```

Границы Ctags · строки 273–276

```
274 Вызывает this->destruct()
275 Возвращает *this
```

<a id="sym-2071702"></a>

## absl::optional::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 279 · prototype

```
optional & absl::optional::operator =(const optional & src)
```

Явное объявление · строки 279–279

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2071703"></a>

## absl::optional::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 282 · prototype

```
optional & absl::optional::operator =(optional && src)
```

Явное объявление · строки 282–282

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2071704"></a>

## absl::optional::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 295 · function

```
optional & absl::optional::operator =(U && v)
```

Границы Ctags · строки 295–298

```
296 Вызывает this->assign(std::forward<U>(v))
297 Возвращает *this
```

<a id="sym-2071705"></a>

## absl::optional::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 310 · function

```
optional & absl::optional::operator =(const optional<U> & rhs)
```

Границы Ctags · строки 310–317

```
311 Если (rhs)
312   Вызывает this->assign(*rhs)
313 Иначе
314   Вызывает this->destruct()
316 Возвращает *this
```

<a id="sym-2071706"></a>

## absl::optional::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 328 · function

```
optional & absl::optional::operator =(optional<U> && rhs)
```

Границы Ctags · строки 328–335

```
329 Если (rhs)
330   Вызывает this->assign(std::move(*rhs))
331 Иначе
332   Вызывает this->destruct()
334 Возвращает *this
```

<a id="sym-2071707"></a>

## absl::optional::reset

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 342 · function

```
ABSL_ATTRIBUTE_REINITIALIZES void absl::optional::reset()
```

Передаёт управление this->destruct без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 342–342

```
342 Вызывает this->destruct()
```

<a id="sym-2071708"></a>

## absl::optional::emplace

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 360 · function

```
T & absl::optional::emplace(Args &&...args)
```

Границы Ctags · строки 360–364

```
361 Вызывает this->destruct()
362 Вызывает this->construct(std::forward<Args>(args)...)
363 Возвращает reference()
```

<a id="sym-2071709"></a>

## absl::optional::emplace

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 380 · function

```
T & absl::optional::emplace(std::initializer_list<U> il,Args &&...args)
```

Границы Ctags · строки 380–385

```
382 Вызывает this->destruct()
383 Вызывает this->construct(il, std::forward<Args>(args)...)
384 Возвращает reference()
```

<a id="sym-2071710"></a>

## absl::optional::swap

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 390 · function

```
void absl::optional::swap(optional & rhs)
```

AST · строки 390–408

```
393 Если (*this)
394   Если (rhs)
395     Вызывает type_traits_internal::Swap(**this, *rhs)
396   Иначе
397     Вызывает rhs.construct(std::move(**this))
398     Вызывает this->destruct()
400 Иначе
401   Если (rhs)
402     Вызывает this->construct(std::move(*rhs))
403     Вызывает rhs.destruct()
404   Иначе
```

<a id="sym-2071711"></a>

## absl::optional::operator ->

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 418 · function

```
absl::Nonnull<const T * > absl::optional::operator ->() const
```

Границы Ctags · строки 418–421

```
419 Вызывает ABSL_HARDENING_ASSERT(this->engaged_)
420 Возвращает std::addressof(this->data_)
```

<a id="sym-2071712"></a>

## absl::optional::operator ->

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 422 · function

```
absl::Nonnull<T * > absl::optional::operator ->()
```

Границы Ctags · строки 422–425

```
423 Вызывает ABSL_HARDENING_ASSERT(this->engaged_)
424 Возвращает std::addressof(this->data_)
```

<a id="sym-2071713"></a>

## absl::optional::operator *

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 431 · function

```
const T & absl::optional::operator *() const
```

Границы Ctags · строки 431–433

```
432 Возвращает ABSL_HARDENING_ASSERT(this->engaged_), reference()
```

<a id="sym-2071714"></a>

## absl::optional::operator *

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 434 · function

```
T & absl::optional::operator *()
```

Границы Ctags · строки 434–437

```
435 Вызывает ABSL_HARDENING_ASSERT(this->engaged_)
436 Возвращает reference()
```

<a id="sym-2071715"></a>

## absl::optional::operator *

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 438 · function

```
const T && absl::optional::operator *() const
```

Границы Ctags · строки 438–440

```
439 Возвращает ABSL_HARDENING_ASSERT(this->engaged_), std::move(reference())
```

<a id="sym-2071716"></a>

## absl::optional::operator *

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 441 · function

```
T && absl::optional::operator *()
```

Границы Ctags · строки 441–444

```
442 Вызывает ABSL_HARDENING_ASSERT(this->engaged_)
443 Возвращает std::move(reference())
```

<a id="sym-2071717"></a>

## absl::optional::operator bool

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 456 · function

```
absl::optional::operator bool() const
```

Границы Ctags · строки 456–456

```
456 Возвращает this->engaged_
```

<a id="sym-2071718"></a>

## absl::optional::has_value

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 462 · function

```
bool absl::optional::has_value() const
```

AST · строки 462–462

```
462 Возвращает this->engaged_
```

<a id="sym-2071719"></a>

## absl::optional::value

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 476 · function

```
const T & absl::optional::value() const
```

Границы Ctags · строки 476–480

```
477 Возвращает static_cast<bool>(*this) ? reference() : (optional_internal::throw_bad_optional_access(), reference())
```

<a id="sym-2071720"></a>

## absl::optional::value

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 481 · function

```
T & absl::optional::value()
```

Границы Ctags · строки 481–485

```
482 Возвращает static_cast<bool>(*this) ? reference() : (optional_internal::throw_bad_optional_access(), reference())
```

<a id="sym-2071721"></a>

## absl::optional::value

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 486 · function

```
T && absl::optional::value()
```

Границы Ctags · строки 486–491

```
487 Возвращает std::move( static_cast<bool>(*this) ? reference() : (optional_internal::throw_bad_optional_access(), reference()))
```

<a id="sym-2071722"></a>

## absl::optional::value

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 492 · function

```
const T && absl::optional::value() const
```

Границы Ctags · строки 492–498

```
494 Возвращает std::move( static_cast<bool>(*this) ? reference() : (optional_internal::throw_bad_optional_access(), reference()))
```

<a id="sym-2071723"></a>

## absl::optional::value_or

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 508 · function

```
T absl::optional::value_or(U && v) const
```

AST · строки 508–515

```
509 Операция — static_assert(std::is_copy_constructible<value_type>::value, "optional<T>::value_or: T must be copy constructible");
511 Операция — static_assert(std::is_convertible<U&&, value_type>::value, "optional<T>::value_or: U must be convertible to T");
513 Возвращает static_cast<bool>(*this) ? **this : static_cast<T>(std::forward<U>(v))
```

<a id="sym-2071724"></a>

## absl::optional::value_or

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 517 · function

```
T absl::optional::value_or(U && v)
```

AST · строки 517–524

```
518 Операция — static_assert(std::is_move_constructible<value_type>::value, "optional<T>::value_or: T must be move constructible");
520 Операция — static_assert(std::is_convertible<U&&, value_type>::value, "optional<T>::value_or: U must be convertible to T");
522 Возвращает static_cast<bool>(*this) ? std::move(**this) : static_cast<T>(std::forward<U>(v))
```

<a id="sym-2071725"></a>

## absl::optional::reference

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 528 · function

```
const T & absl::optional::reference() const
```

Границы Ctags · строки 528–528

```
528 Возвращает this->data_
```

<a id="sym-2071726"></a>

## absl::optional::reference

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 529 · function

```
T & absl::optional::reference()
```

Границы Ctags · строки 529–529

```
529 Возвращает this->data_
```

<a id="sym-2071727"></a>

## absl::swap

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 553 · function

```
void absl::swap(optional<T> & a,optional<T> & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 553–555

```
554 Вызывает a.swap(b)
```

<a id="sym-2071728"></a>

## absl::make_optional

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 573 · function

```
optional<typename std::decay<T>::type> absl::make_optional(T && v)
```

AST · строки 573–575

```
574 Возвращает optional<typename std::decay<T>::type>(std::forward<T>(v))
```

<a id="sym-2071729"></a>

## absl::make_optional

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 578 · function

```
optional<T> absl::make_optional(Args &&...args)
```

AST · строки 578–580

```
579 Возвращает optional<T>(in_place_t(), std::forward<Args>(args)...)
```

<a id="sym-2071730"></a>

## absl::make_optional

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 583 · function

```
optional<T> absl::make_optional(std::initializer_list<U> il,Args &&...args)
```

AST · строки 583–586

```
585 Возвращает optional<T>(in_place_t(), il, std::forward<Args>(args)...)
```

<a id="sym-2071731"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 603 · function

```
decltype(optional_internal::convertible_to_bool (* x==* y)) absl::operator ==(const optional<T> & x,const optional<U> & y)
```

AST · строки 603–609

```
605 Возвращает static_cast<bool>(x) != static_cast<bool>(y) ? false : static_cast<bool>(x) == false ? true : static_cast<bool>(*x == *y)
```

<a id="sym-2071732"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 614 · function

```
decltype(optional_internal::convertible_to_bool (* x!=* y)) absl::operator !=(const optional<T> & x,const optional<U> & y)
```

AST · строки 614–620

```
616 Возвращает static_cast<bool>(x) != static_cast<bool>(y) ? true : static_cast<bool>(x) == false ? false : static_cast<bool>(*x != *y)
```

<a id="sym-2071733"></a>

## absl::operator <

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 623 · function

```
decltype(optional_internal::convertible_to_bool (* x<* y)) absl::operator <(const optional<T> & x,const optional<U> & y)
```

AST · строки 623–626

```
625 Возвращает !y ? false : !x ? true : static_cast<bool>(*x < *y)
```

<a id="sym-2071734"></a>

## absl::operator >

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 629 · function

```
decltype(optional_internal::convertible_to_bool (* x> * y)) absl::operator >(const optional<T> & x,const optional<U> & y)
```

AST · строки 629–632

```
631 Возвращает !x ? false : !y ? true : static_cast<bool>(*x > *y)
```

<a id="sym-2071735"></a>

## absl::operator <=

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 635 · function

```
decltype(optional_internal::convertible_to_bool (* x<=* y)) absl::operator <=(const optional<T> & x,const optional<U> & y)
```

AST · строки 635–638

```
637 Возвращает !x ? true : !y ? false : static_cast<bool>(*x <= *y)
```

<a id="sym-2071736"></a>

## absl::operator >=

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 641 · function

```
decltype(optional_internal::convertible_to_bool (* x>=* y)) absl::operator >=(const optional<T> & x,const optional<U> & y)
```

AST · строки 641–644

```
643 Возвращает !y ? true : !x ? false : static_cast<bool>(*x >= *y)
```

<a id="sym-2071737"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 649 · function

```
bool absl::operator ==(const optional<T> & x,nullopt_t)
```

Возвращает результат применения оператора ! к x.

AST · строки 649–651

```
650 Возвращает !x
```

<a id="sym-2071738"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 653 · function

```
bool absl::operator ==(nullopt_t,const optional<T> & x)
```

Возвращает результат применения оператора ! к x.

AST · строки 653–655

```
654 Возвращает !x
```

<a id="sym-2071739"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 657 · function

```
bool absl::operator !=(const optional<T> & x,nullopt_t)
```

AST · строки 657–659

```
658 Возвращает static_cast<bool>(x)
```

<a id="sym-2071740"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 661 · function

```
bool absl::operator !=(nullopt_t,const optional<T> & x)
```

AST · строки 661–663

```
662 Возвращает static_cast<bool>(x)
```

<a id="sym-2071741"></a>

## absl::operator <

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 665 · function

```
bool absl::operator <(const optional<T> &,nullopt_t)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 665–667

```
666 Возвращает false
```

<a id="sym-2071742"></a>

## absl::operator <

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 669 · function

```
bool absl::operator <(nullopt_t,const optional<T> & x)
```

AST · строки 669–671

```
670 Возвращает static_cast<bool>(x)
```

<a id="sym-2071743"></a>

## absl::operator <=

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 673 · function

```
bool absl::operator <=(const optional<T> & x,nullopt_t)
```

Возвращает результат применения оператора ! к x.

AST · строки 673–675

```
674 Возвращает !x
```

<a id="sym-2071744"></a>

## absl::operator <=

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 677 · function

```
bool absl::operator <=(nullopt_t,const optional<T> &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 677–679

```
678 Возвращает true
```

<a id="sym-2071745"></a>

## absl::operator >

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 681 · function

```
bool absl::operator >(const optional<T> & x,nullopt_t)
```

AST · строки 681–683

```
682 Возвращает static_cast<bool>(x)
```

<a id="sym-2071746"></a>

## absl::operator >

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 685 · function

```
bool absl::operator >(nullopt_t,const optional<T> &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 685–687

```
686 Возвращает false
```

<a id="sym-2071747"></a>

## absl::operator >=

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 689 · function

```
bool absl::operator >=(const optional<T> &,nullopt_t)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 689–691

```
690 Возвращает true
```

<a id="sym-2071748"></a>

## absl::operator >=

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 693 · function

```
bool absl::operator >=(nullopt_t,const optional<T> & x)
```

Возвращает результат применения оператора ! к x.

AST · строки 693–695

```
694 Возвращает !x
```

<a id="sym-2071749"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 703 · function

```
decltype(optional_internal::convertible_to_bool (* x==v)) absl::operator ==(const optional<T> & x,const U & v)
```

AST · строки 703–706

```
705 Возвращает static_cast<bool>(x) ? static_cast<bool>(*x == v) : false
```

<a id="sym-2071750"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 708 · function

```
decltype(optional_internal::convertible_to_bool (v==* x)) absl::operator ==(const U & v,const optional<T> & x)
```

AST · строки 708–711

```
710 Возвращает static_cast<bool>(x) ? static_cast<bool>(v == *x) : false
```

<a id="sym-2071751"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 713 · function

```
decltype(optional_internal::convertible_to_bool (* x!=v)) absl::operator !=(const optional<T> & x,const U & v)
```

AST · строки 713–716

```
715 Возвращает static_cast<bool>(x) ? static_cast<bool>(*x != v) : true
```

<a id="sym-2071752"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 718 · function

```
decltype(optional_internal::convertible_to_bool (v!=* x)) absl::operator !=(const U & v,const optional<T> & x)
```

AST · строки 718–721

```
720 Возвращает static_cast<bool>(x) ? static_cast<bool>(v != *x) : true
```

<a id="sym-2071753"></a>

## absl::operator <

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 723 · function

```
decltype(optional_internal::convertible_to_bool (* x<v)) absl::operator <(const optional<T> & x,const U & v)
```

AST · строки 723–726

```
725 Возвращает static_cast<bool>(x) ? static_cast<bool>(*x < v) : true
```

<a id="sym-2071754"></a>

## absl::operator <

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 728 · function

```
decltype(optional_internal::convertible_to_bool (v<* x)) absl::operator <(const U & v,const optional<T> & x)
```

AST · строки 728–731

```
730 Возвращает static_cast<bool>(x) ? static_cast<bool>(v < *x) : false
```

<a id="sym-2071755"></a>

## absl::operator <=

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 733 · function

```
decltype(optional_internal::convertible_to_bool (* x<=v)) absl::operator <=(const optional<T> & x,const U & v)
```

AST · строки 733–736

```
735 Возвращает static_cast<bool>(x) ? static_cast<bool>(*x <= v) : true
```

<a id="sym-2071756"></a>

## absl::operator <=

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 738 · function

```
decltype(optional_internal::convertible_to_bool (v<=* x)) absl::operator <=(const U & v,const optional<T> & x)
```

AST · строки 738–741

```
740 Возвращает static_cast<bool>(x) ? static_cast<bool>(v <= *x) : false
```

<a id="sym-2071757"></a>

## absl::operator >

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 743 · function

```
decltype(optional_internal::convertible_to_bool (* x> v)) absl::operator >(const optional<T> & x,const U & v)
```

AST · строки 743–746

```
745 Возвращает static_cast<bool>(x) ? static_cast<bool>(*x > v) : false
```

<a id="sym-2071758"></a>

## absl::operator >

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 748 · function

```
decltype(optional_internal::convertible_to_bool (v> * x)) absl::operator >(const U & v,const optional<T> & x)
```

AST · строки 748–751

```
750 Возвращает static_cast<bool>(x) ? static_cast<bool>(v > *x) : true
```

<a id="sym-2071759"></a>

## absl::operator >=

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 753 · function

```
decltype(optional_internal::convertible_to_bool (* x>=v)) absl::operator >=(const optional<T> & x,const U & v)
```

AST · строки 753–756

```
755 Возвращает static_cast<bool>(x) ? static_cast<bool>(*x >= v) : false
```

<a id="sym-2071760"></a>

## absl::operator >=

Source/ThirdParty/abseil/20240722.0/include/absl/types/optional.h, строка 758 · function

```
decltype(optional_internal::convertible_to_bool (v>=* x)) absl::operator >=(const U & v,const optional<T> & x)
```

AST · строки 758–761

```
760 Возвращает static_cast<bool>(x) ? static_cast<bool>(v >= *x) : true
```

<a id="sym-2071761"></a>

## absl::Span::Span

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 192 · function

```
absl::Span::Span()
```

AST · строки 192–192

```
192 Инициализирует — : Span(nullptr, 0)
192 Пустое тело функции.
```

<a id="sym-2071762"></a>

## absl::Span::Span

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 193 · function

```
absl::Span::Span(pointer array,size_type length)
```

AST · строки 193–194

```
194 Инициализирует — : ptr_(array), len_(length)
194 Пустое тело функции.
```

<a id="sym-2071763"></a>

## absl::Span::Span

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 198 · function

```
absl::Span::Span(T (& a)[N])
```

AST · строки 198–199

```
199 Инициализирует — : Span(a, N)
199 Пустое тело функции.
```

<a id="sym-2071764"></a>

## absl::Span::Span

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 206 · function

```
absl::Span::Span(V & v ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

AST · строки 206–209

```
209 Инициализирует — : Span(span_internal::GetData(v), v.size())
209 Пустое тело функции.
```

<a id="sym-2071765"></a>

## absl::Span::Span

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 215 · function

```
absl::Span::Span(const V & v ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

AST · строки 215–218

```
218 Инициализирует — : Span(span_internal::GetData(v), v.size())
218 Пустое тело функции.
```

<a id="sym-2071766"></a>

## absl::Span::Span

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 227 · function

```
absl::Span::Span(V & v)
```

AST · строки 227–228

```
228 Инициализирует — : Span(span_internal::GetData(v), v.size())
228 Пустое тело функции.
```

<a id="sym-2071767"></a>

## absl::Span::Span

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 232 · function

```
absl::Span::Span(const V & v)
```

AST · строки 232–233

```
233 Инициализирует — : Span(span_internal::GetData(v), v.size())
233 Пустое тело функции.
```

<a id="sym-2071768"></a>

## absl::Span::Span

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 272 · function

```
absl::Span::Span(std::initializer_list<value_type> v ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

AST · строки 272–274

```
274 Инициализирует — : Span(v.begin(), v.size())
274 Пустое тело функции.
```

<a id="sym-2071769"></a>

## absl::Span::data

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 282 · function

```
pointer absl::Span::data() const
```

AST · строки 282–282

```
282 Возвращает ptr_
```

<a id="sym-2071770"></a>

## absl::Span::size

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 287 · function

```
size_type absl::Span::size() const
```

AST · строки 287–287

```
287 Возвращает len_
```

<a id="sym-2071771"></a>

## absl::Span::length

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 292 · function

```
size_type absl::Span::length() const
```

Возвращает результат size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–292

```
292 Возвращает size()
```

<a id="sym-2071772"></a>

## absl::Span::empty

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 297 · function

```
bool absl::Span::empty() const
```

AST · строки 297–297

```
297 Возвращает size() == 0
```

<a id="sym-2071773"></a>

## absl::Span::operator []

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 302 · function

```
reference absl::Span::operator [](size_type i) const
```

AST · строки 302–304

```
303 Возвращает ABSL_HARDENING_ASSERT(i < size()), ptr_[i]
```

<a id="sym-2071774"></a>

## absl::Span::at

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 309 · function

```
reference absl::Span::at(size_type i) const
```

AST · строки 309–315

```
310 Возвращает ABSL_PREDICT_TRUE(i < size()) // ? *(data() + i) : (base_internal::ThrowStdOutOfRange( "Span::at failed bounds check"), *(data() + i))
```

<a id="sym-2071775"></a>

## absl::Span::front

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 321 · function

```
reference absl::Span::front() const
```

AST · строки 321–323

```
322 Возвращает ABSL_HARDENING_ASSERT(size() > 0), *data()
```

<a id="sym-2071776"></a>

## absl::Span::back

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 329 · function

```
reference absl::Span::back() const
```

AST · строки 329–331

```
330 Возвращает ABSL_HARDENING_ASSERT(size() > 0), *(data() + size() - 1)
```

<a id="sym-2071777"></a>

## absl::Span::begin

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 337 · function

```
iterator absl::Span::begin() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–337

```
337 Возвращает data()
```

<a id="sym-2071778"></a>

## absl::Span::cbegin

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 343 · function

```
const_iterator absl::Span::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–343

```
343 Возвращает begin()
```

<a id="sym-2071779"></a>

## absl::Span::end

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 350 · function

```
iterator absl::Span::end() const
```

AST · строки 350–350

```
350 Возвращает data() + size()
```

<a id="sym-2071780"></a>

## absl::Span::cend

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 357 · function

```
const_iterator absl::Span::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–357

```
357 Возвращает end()
```

<a id="sym-2071781"></a>

## absl::Span::rbegin

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 363 · function

```
reverse_iterator absl::Span::rbegin() const
```

AST · строки 363–365

```
364 Возвращает reverse_iterator(end())
```

<a id="sym-2071782"></a>

## absl::Span::crbegin

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 371 · function

```
const_reverse_iterator absl::Span::crbegin() const
```

Возвращает результат rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–371

```
371 Возвращает rbegin()
```

<a id="sym-2071783"></a>

## absl::Span::rend

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 378 · function

```
reverse_iterator absl::Span::rend() const
```

AST · строки 378–380

```
379 Возвращает reverse_iterator(begin())
```

<a id="sym-2071784"></a>

## absl::Span::crend

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 387 · function

```
const_reverse_iterator absl::Span::crend() const
```

Возвращает результат rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–387

```
387 Возвращает rend()
```

<a id="sym-2071785"></a>

## absl::Span::remove_prefix

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 394 · function

```
void absl::Span::remove_prefix(size_type n)
```

AST · строки 394–398

```
395 Вызывает ABSL_HARDENING_ASSERT(size() >= n)
396 Обновляет ptr_ операцией += с n
397 Обновляет len_ операцией -= с n
```

<a id="sym-2071786"></a>

## absl::Span::remove_suffix

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 403 · function

```
void absl::Span::remove_suffix(size_type n)
```

AST · строки 403–406

```
404 Вызывает ABSL_HARDENING_ASSERT(size() >= n)
405 Обновляет len_ операцией -= с n
```

<a id="sym-2071787"></a>

## absl::Span::subspan

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 424 · function

```
Span absl::Span::subspan(size_type pos=0,size_type len=npos) const
```

AST · строки 424–428

```
425 Возвращает (pos <= size()) ? Span(data() + pos, (std::min)(size() - pos, len)) : (base_internal::ThrowStdOutOfRange("pos > size()"), Span())
```

<a id="sym-2071788"></a>

## absl::Span::first

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 441 · function

```
Span absl::Span::first(size_type len) const
```

AST · строки 441–445

```
442 Возвращает (len <= size()) ? Span(data(), len) : (base_internal::ThrowStdOutOfRange("len > size()"), Span())
```

<a id="sym-2071789"></a>

## absl::Span::last

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 458 · function

```
Span absl::Span::last(size_type len) const
```

AST · строки 458–462

```
459 Возвращает (len <= size()) ? Span(size() - len + data(), len) : (base_internal::ThrowStdOutOfRange("len > size()"), Span())
```

<a id="sym-2071790"></a>

## absl::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 466 · function

```
H absl::AbslHashValue(H h,Span v)
```

AST · строки 466–469

```
467 Возвращает H::combine(H::combine_contiguous(std::move(h), v.data(), v.size()), v.size())
```

<a id="sym-2071791"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 495 · function

```
bool absl::operator ==(Span<T> a,Span<T> b)
```

AST · строки 495–497

```
496 Возвращает span_internal::EqualImpl<Span, const T>(a, b)
```

<a id="sym-2071792"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 499 · function

```
bool absl::operator ==(Span<const T> a,Span<T> b)
```

AST · строки 499–501

```
500 Возвращает span_internal::EqualImpl<Span, const T>(a, b)
```

<a id="sym-2071793"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 503 · function

```
bool absl::operator ==(Span<T> a,Span<const T> b)
```

AST · строки 503–505

```
504 Возвращает span_internal::EqualImpl<Span, const T>(a, b)
```

<a id="sym-2071794"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 509 · function

```
bool absl::operator ==(const U & a,Span<T> b)
```

AST · строки 509–511

```
510 Возвращает span_internal::EqualImpl<Span, const T>(a, b)
```

<a id="sym-2071795"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 515 · function

```
bool absl::operator ==(Span<T> a,const U & b)
```

AST · строки 515–517

```
516 Возвращает span_internal::EqualImpl<Span, const T>(a, b)
```

<a id="sym-2071796"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 521 · function

```
bool absl::operator !=(Span<T> a,Span<T> b)
```

AST · строки 521–523

```
522 Возвращает !(a == b)
```

<a id="sym-2071797"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 525 · function

```
bool absl::operator !=(Span<const T> a,Span<T> b)
```

AST · строки 525–527

```
526 Возвращает !(a == b)
```

<a id="sym-2071798"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 529 · function

```
bool absl::operator !=(Span<T> a,Span<const T> b)
```

AST · строки 529–531

```
530 Возвращает !(a == b)
```

<a id="sym-2071799"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 535 · function

```
bool absl::operator !=(const U & a,Span<T> b)
```

AST · строки 535–537

```
536 Возвращает !(a == b)
```

<a id="sym-2071800"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 541 · function

```
bool absl::operator !=(Span<T> a,const U & b)
```

AST · строки 541–543

```
542 Возвращает !(a == b)
```

<a id="sym-2071801"></a>

## absl::operator <

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 547 · function

```
bool absl::operator <(Span<T> a,Span<T> b)
```

AST · строки 547–549

```
548 Возвращает span_internal::LessThanImpl<Span, const T>(a, b)
```

<a id="sym-2071802"></a>

## absl::operator <

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 551 · function

```
bool absl::operator <(Span<const T> a,Span<T> b)
```

AST · строки 551–553

```
552 Возвращает span_internal::LessThanImpl<Span, const T>(a, b)
```

<a id="sym-2071803"></a>

## absl::operator <

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 555 · function

```
bool absl::operator <(Span<T> a,Span<const T> b)
```

AST · строки 555–557

```
556 Возвращает span_internal::LessThanImpl<Span, const T>(a, b)
```

<a id="sym-2071804"></a>

## absl::operator <

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 561 · function

```
bool absl::operator <(const U & a,Span<T> b)
```

AST · строки 561–563

```
562 Возвращает span_internal::LessThanImpl<Span, const T>(a, b)
```

<a id="sym-2071805"></a>

## absl::operator <

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 567 · function

```
bool absl::operator <(Span<T> a,const U & b)
```

AST · строки 567–569

```
568 Возвращает span_internal::LessThanImpl<Span, const T>(a, b)
```

<a id="sym-2071806"></a>

## absl::operator >

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 573 · function

```
bool absl::operator >(Span<T> a,Span<T> b)
```

Результат определяет оператор < для левого операнда b и правого операнда a.

AST · строки 573–575

```
574 Возвращает b < a
```

<a id="sym-2071807"></a>

## absl::operator >

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 577 · function

```
bool absl::operator >(Span<const T> a,Span<T> b)
```

Результат определяет оператор < для левого операнда b и правого операнда a.

AST · строки 577–579

```
578 Возвращает b < a
```

<a id="sym-2071808"></a>

## absl::operator >

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 581 · function

```
bool absl::operator >(Span<T> a,Span<const T> b)
```

Результат определяет оператор < для левого операнда b и правого операнда a.

AST · строки 581–583

```
582 Возвращает b < a
```

<a id="sym-2071809"></a>

## absl::operator >

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 587 · function

```
bool absl::operator >(const U & a,Span<T> b)
```

Результат определяет оператор < для левого операнда b и правого операнда a.

AST · строки 587–589

```
588 Возвращает b < a
```

<a id="sym-2071810"></a>

## absl::operator >

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 593 · function

```
bool absl::operator >(Span<T> a,const U & b)
```

Результат определяет оператор < для левого операнда b и правого операнда a.

AST · строки 593–595

```
594 Возвращает b < a
```

<a id="sym-2071811"></a>

## absl::operator <=

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 599 · function

```
bool absl::operator <=(Span<T> a,Span<T> b)
```

AST · строки 599–601

```
600 Возвращает !(b < a)
```

<a id="sym-2071812"></a>

## absl::operator <=

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 603 · function

```
bool absl::operator <=(Span<const T> a,Span<T> b)
```

AST · строки 603–605

```
604 Возвращает !(b < a)
```

<a id="sym-2071813"></a>

## absl::operator <=

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 607 · function

```
bool absl::operator <=(Span<T> a,Span<const T> b)
```

AST · строки 607–609

```
608 Возвращает !(b < a)
```

<a id="sym-2071814"></a>

## absl::operator <=

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 613 · function

```
bool absl::operator <=(const U & a,Span<T> b)
```

AST · строки 613–615

```
614 Возвращает !(b < a)
```

<a id="sym-2071815"></a>

## absl::operator <=

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 619 · function

```
bool absl::operator <=(Span<T> a,const U & b)
```

AST · строки 619–621

```
620 Возвращает !(b < a)
```

<a id="sym-2071816"></a>

## absl::operator >=

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 625 · function

```
bool absl::operator >=(Span<T> a,Span<T> b)
```

AST · строки 625–627

```
626 Возвращает !(a < b)
```

<a id="sym-2071817"></a>

## absl::operator >=

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 629 · function

```
bool absl::operator >=(Span<const T> a,Span<T> b)
```

AST · строки 629–631

```
630 Возвращает !(a < b)
```

<a id="sym-2071818"></a>

## absl::operator >=

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 633 · function

```
bool absl::operator >=(Span<T> a,Span<const T> b)
```

AST · строки 633–635

```
634 Возвращает !(a < b)
```

<a id="sym-2071819"></a>

## absl::operator >=

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 639 · function

```
bool absl::operator >=(const U & a,Span<T> b)
```

AST · строки 639–641

```
640 Возвращает !(a < b)
```

<a id="sym-2071820"></a>

## absl::operator >=

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 645 · function

```
bool absl::operator >=(Span<T> a,const U & b)
```

AST · строки 645–647

```
646 Возвращает !(a < b)
```

<a id="sym-2071821"></a>

## absl::MakeSpan

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 686 · function

```
Span<T> absl::MakeSpan(absl::Nullable<T * > ptr,size_t size)
```

AST · строки 686–688

```
687 Возвращает Span<T>(ptr, size)
```

<a id="sym-2071822"></a>

## absl::MakeSpan

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 691 · function

```
Span<T> absl::MakeSpan(absl::Nullable<T * > begin,absl::Nullable<T * > end)
```

AST · строки 691–694

```
692 Возвращает ABSL_HARDENING_ASSERT(begin <= end), Span<T>(begin, static_cast<size_t>(end - begin))
```

<a id="sym-2071823"></a>

## absl::MakeSpan

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 697 · function

```
auto absl::MakeSpan(C & c)
```

AST · строки 697–700

```
699 Возвращает MakeSpan(span_internal::GetData(c), c.size())
```

<a id="sym-2071824"></a>

## absl::MakeSpan

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 703 · function

```
Span<T> absl::MakeSpan(T (& array)[N])
```

AST · строки 703–705

```
704 Возвращает Span<T>(array, N)
```

<a id="sym-2071825"></a>

## absl::MakeConstSpan

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 732 · function

```
Span<const T> absl::MakeConstSpan(absl::Nullable<T * > ptr,size_t size)
```

AST · строки 732–735

```
734 Возвращает Span<const T>(ptr, size)
```

<a id="sym-2071826"></a>

## absl::MakeConstSpan

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 738 · function

```
Span<const T> absl::MakeConstSpan(absl::Nullable<T * > begin,absl::Nullable<T * > end)
```

AST · строки 738–741

```
740 Возвращает ABSL_HARDENING_ASSERT(begin <= end), Span<const T>(begin, end - begin)
```

<a id="sym-2071827"></a>

## absl::MakeConstSpan

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 744 · function

```
auto absl::MakeConstSpan(const C & c)
```

Возвращает результат MakeSpan с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 744–746

```
745 Возвращает MakeSpan(c)
```

<a id="sym-2071828"></a>

## absl::MakeConstSpan

Source/ThirdParty/abseil/20240722.0/include/absl/types/span.h, строка 749 · function

```
Span<const T> absl::MakeConstSpan(const T (& array)[N])
```

AST · строки 749–751

```
750 Возвращает Span<const T>(array, N)
```

<a id="sym-2071829"></a>

## absl::swap

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 141 · function

```
void absl::swap(variant<Ts...> & v,variant<Ts...> & w)
```

Передаёт управление v.swap с аргументами w. Сам вызов записан как отдельная инструкция.

AST · строки 141–143

```
142 Вызывает v.swap(w)
```

<a id="sym-2071830"></a>

## absl::holds_alternative

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 264 · function

```
bool absl::holds_alternative(const variant<Types...> & v)
```

AST · строки 264–271

```
265 Операция — static_assert( variant_internal::UnambiguousIndexOfImpl<variant<Types...>, T, 0>::value != sizeof...(Types), "The type T must occur exactly once in Types...");
269 Возвращает v.index() == variant_internal::UnambiguousIndexOf<variant<Types...>, T>::value
```

<a id="sym-2071831"></a>

## absl::get

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 300 · function

```
T & absl::get(variant<Types...> & v)
```

Границы Ctags · строки 300–303

```
301 Возвращает variant_internal::VariantCoreAccess::CheckedAccess< variant_internal::IndexOf<T, Types...>::value>(v)
```

<a id="sym-2071832"></a>

## absl::get

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 307 · function

```
T && absl::get(variant<Types...> && v)
```

Границы Ctags · строки 307–310

```
308 Возвращает variant_internal::VariantCoreAccess::CheckedAccess< variant_internal::IndexOf<T, Types...>::value>(std::move(v))
```

<a id="sym-2071833"></a>

## absl::get

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 314 · function

```
const T & absl::get(const variant<Types...> & v)
```

Границы Ctags · строки 314–317

```
315 Возвращает variant_internal::VariantCoreAccess::CheckedAccess< variant_internal::IndexOf<T, Types...>::value>(v)
```

<a id="sym-2071834"></a>

## absl::get

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 321 · function

```
const T && absl::get(const variant<Types...> && v)
```

Границы Ctags · строки 321–324

```
322 Возвращает variant_internal::VariantCoreAccess::CheckedAccess< variant_internal::IndexOf<T, Types...>::value>(std::move(v))
```

<a id="sym-2071835"></a>

## absl::get

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 328 · function

```
variant_alternative_t<I,variant<Types...>> & absl::get(variant<Types...> & v)
```

Границы Ctags · строки 328–331

```
330 Возвращает variant_internal::VariantCoreAccess::CheckedAccess<I>(v)
```

<a id="sym-2071836"></a>

## absl::get

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 335 · function

```
variant_alternative_t<I,variant<Types...>> && absl::get(variant<Types...> && v)
```

Границы Ctags · строки 335–338

```
337 Возвращает variant_internal::VariantCoreAccess::CheckedAccess<I>(std::move(v))
```

<a id="sym-2071837"></a>

## absl::get

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 342 · function

```
const variant_alternative_t<I,variant<Types...>> & absl::get(const variant<Types...> & v)
```

Границы Ctags · строки 342–345

```
344 Возвращает variant_internal::VariantCoreAccess::CheckedAccess<I>(v)
```

<a id="sym-2071838"></a>

## absl::get

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 349 · function

```
const variant_alternative_t<I,variant<Types...>> && absl::get(const variant<Types...> && v)
```

Границы Ctags · строки 349–352

```
351 Возвращает variant_internal::VariantCoreAccess::CheckedAccess<I>(std::move(v))
```

<a id="sym-2071839"></a>

## absl::get_if

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 368 · function

```
absl::add_pointer_t<variant_alternative_t<I,variant<Types...>>> absl::get_if(variant<Types...> * v)
```

AST · строки 368–373

```
369 Возвращает (v != nullptr && v->index() == I) ? std::addressof( variant_internal::VariantCoreAccess::Access<I>(*v)) : nullptr
```

<a id="sym-2071840"></a>

## absl::get_if

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 379 · function

```
absl::add_pointer_t<const variant_alternative_t<I,variant<Types...>>> absl::get_if(const variant<Types...> * v)
```

AST · строки 379–384

```
380 Возвращает (v != nullptr && v->index() == I) ? std::addressof( variant_internal::VariantCoreAccess::Access<I>(*v)) : nullptr
```

<a id="sym-2071841"></a>

## absl::get_if

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 389 · function

```
absl::add_pointer_t<T> absl::get_if(variant<Types...> * v)
```

AST · строки 389–391

```
390 Возвращает absl::get_if<variant_internal::IndexOf<T, Types...>::value>(v)
```

<a id="sym-2071842"></a>

## absl::get_if

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 396 · function

```
absl::add_pointer_t<const T> absl::get_if(const variant<Types...> * v)
```

AST · строки 396–399

```
398 Возвращает absl::get_if<variant_internal::IndexOf<T, Types...>::value>(v)
```

<a id="sym-2071843"></a>

## absl::visit

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 426 · function

```
variant_internal::VisitResult<Visitor,Variants...> absl::visit(Visitor && vis,Variants &&...vars)
```

AST · строки 426–434

```
428 Возвращает variant_internal:: VisitIndices<variant_size<absl::decay_t<Variants> >::value...>::Run( variant_internal::PerformVisitation<Visitor, Variants...>{ std::forward_as_tuple(std::forward<Variants>(vars)...), std::forward<Visitor>(vis)}, vars.index()...)
```

<a id="sym-2071844"></a>

## absl::operator <

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 444 · function

```
bool absl::operator <(monostate,monostate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 444–444

```
444 Возвращает false
```

<a id="sym-2071845"></a>

## absl::operator >

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 445 · function

```
bool absl::operator >(monostate,monostate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 445–445

```
445 Возвращает false
```

<a id="sym-2071846"></a>

## absl::operator <=

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 446 · function

```
bool absl::operator <=(monostate,monostate)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 446–446

```
446 Возвращает true
```

<a id="sym-2071847"></a>

## absl::operator >=

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 447 · function

```
bool absl::operator >=(monostate,monostate)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 447–447

```
447 Возвращает true
```

<a id="sym-2071848"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 448 · function

```
bool absl::operator ==(monostate,monostate)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 448–448

```
448 Возвращает true
```

<a id="sym-2071849"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 449 · function

```
bool absl::operator !=(monostate,monostate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 449–449

```
449 Возвращает false
```

<a id="sym-2071850"></a>

## absl::variant::variant

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 481 · prototype

```
absl::variant::variant()
```

Комментарий исходника

```
Constructs a variant holding a default-initialized value of the first
alternative type.
```

<a id="sym-2071851"></a>

## absl::variant::variant

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 484 · prototype

```
absl::variant::variant(const variant & other)
```

Явное объявление · строки 484–484

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071852"></a>

## absl::variant::variant

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 487 · prototype

```
absl::variant::variant(variant && other)
```

Комментарий исходника

```
Move constructor, standard semantics
```

<a id="sym-2071853"></a>

## absl::variant::variant

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 507 · function

```
absl::variant::variant(T && t)
```

AST · строки 507–508

```
508 Инициализирует — : Base(variant_internal::EmplaceTag<I>(), std::forward<T>(t))
508 Пустое тело функции.
```

<a id="sym-2071854"></a>

## absl::variant::variant

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 519 · function

```
absl::variant::variant(in_place_type_t<T>,Args &&...args)
```

AST · строки 519–522

```
520 Инициализирует — : Base(variant_internal::EmplaceTag< variant_internal::UnambiguousIndexOf<variant, T>::value>(), std::forward<Args>(args)...)
522 Пустое тело функции.
```

<a id="sym-2071855"></a>

## absl::variant::variant

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 533 · function

```
absl::variant::variant(in_place_type_t<T>,std::initializer_list<U> il,Args &&...args)
```

AST · строки 533–537

```
535 Инициализирует — : Base(variant_internal::EmplaceTag< variant_internal::UnambiguousIndexOf<variant, T>::value>(), il, std::forward<Args>(args)...)
537 Пустое тело функции.
```

<a id="sym-2071856"></a>

## absl::variant::variant

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 545 · function

```
absl::variant::variant(in_place_index_t<I>,Args &&...args)
```

AST · строки 545–546

```
546 Инициализирует — : Base(variant_internal::EmplaceTag<I>(), std::forward<Args>(args)...)
546 Пустое тело функции.
```

<a id="sym-2071857"></a>

## absl::variant::variant

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 555 · function

```
absl::variant::variant(in_place_index_t<I>,std::initializer_list<U> il,Args &&...args)
```

AST · строки 555–558

```
557 Инициализирует — : Base(variant_internal::EmplaceTag<I>(), il, std::forward<Args>(args)...)
558 Пустое тело функции.
```

<a id="sym-2071858"></a>

## absl::variant::~variant

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 564 · prototype

```
absl::variant::~variant()
```

Явное объявление · строки 564–564

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2071859"></a>

## absl::variant::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 569 · prototype

```
variant & absl::variant::operator =(const variant & other)
```

Явное объявление · строки 569–569

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2071860"></a>

## absl::variant::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 572 · prototype

```
variant & absl::variant::operator =(variant && other)
```

Комментарий исходника

```
Move assignment operator
```

<a id="sym-2071861"></a>

## absl::variant::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 588 · function

```
variant & absl::variant::operator =(T && t)
```

Границы Ctags · строки 588–597

```
591 Вызывает variant_internal::VisitIndices<sizeof...(Tn) + 1>::Run( variant_internal::VariantCoreAccess::MakeConversionAssignVisitor( this, std::forward<T>(t)), index())
596 Возвращает *this
```

<a id="sym-2071862"></a>

## absl::variant::emplace

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 618 · function

```
T & absl::variant::emplace(Args &&...args)
```

Границы Ctags · строки 618–622

```
619 Возвращает variant_internal::VariantCoreAccess::Replace< variant_internal::UnambiguousIndexOf<variant, T>::value>( this, std::forward<Args>(args)...)
```

<a id="sym-2071863"></a>

## absl::variant::emplace

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 639 · function

```
T & absl::variant::emplace(std::initializer_list<U> il,Args &&...args)
```

Границы Ctags · строки 639–643

```
640 Возвращает variant_internal::VariantCoreAccess::Replace< variant_internal::UnambiguousIndexOf<variant, T>::value>( this, il, std::forward<Args>(args)...)
```

<a id="sym-2071864"></a>

## absl::variant::emplace

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 659 · function

```
absl::variant_alternative_t<I,variant> & absl::variant::emplace(Args &&...args)
```

Границы Ctags · строки 659–662

```
660 Возвращает variant_internal::VariantCoreAccess::Replace<I>( this, std::forward<Args>(args)...)
```

<a id="sym-2071865"></a>

## absl::variant::emplace

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 676 · function

```
absl::variant_alternative_t<I,variant> & absl::variant::emplace(std::initializer_list<U> il,Args &&...args)
```

Границы Ctags · строки 676–680

```
678 Возвращает variant_internal::VariantCoreAccess::Replace<I>( this, il, std::forward<Args>(args)...)
```

<a id="sym-2071866"></a>

## absl::variant::valueless_by_exception

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 685 · function

```
bool absl::variant::valueless_by_exception() const
```

Результат определяет оператор == для левого операнда this->index_ и правого операнда absl::variant_npos.

AST · строки 685–687

```
686 Возвращает this->index_ == absl::variant_npos
```

<a id="sym-2071867"></a>

## absl::variant::index

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 693 · function

```
std::size_t absl::variant::index() const
```

AST · строки 693–693

```
693 Возвращает this->index_
```

<a id="sym-2071868"></a>

## absl::variant::swap

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 699 · function

```
void absl::variant::swap(variant & rhs)
```

AST · строки 699–707

```
705 Возвращает variant_internal::VisitIndices<sizeof...(Tn) + 1>::Run( variant_internal::Swap<T0, Tn...>{this, &rhs}, rhs.index())
```

<a id="sym-2071869"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 742 · function

```
variant_internal::RequireAllHaveEqualT<Types...> absl::operator ==(const variant<Types...> & a,const variant<Types...> & b)
```

AST · строки 742–747

```
744 Возвращает (a.index() == b.index()) && variant_internal::VisitIndices<sizeof...(Types)>::Run( variant_internal::EqualsOp<Types...>{&a, &b}, a.index())
```

<a id="sym-2071870"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 751 · function

```
variant_internal::RequireAllHaveNotEqualT<Types...> absl::operator !=(const variant<Types...> & a,const variant<Types...> & b)
```

AST · строки 751–756

```
753 Возвращает (a.index() != b.index()) || variant_internal::VisitIndices<sizeof...(Types)>::Run( variant_internal::NotEqualsOp<Types...>{&a, &b}, a.index())
```

<a id="sym-2071871"></a>

## absl::operator <

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 760 · function

```
variant_internal::RequireAllHaveLessThanT<Types...> absl::operator <(const variant<Types...> & a,const variant<Types...> & b)
```

AST · строки 760–766

```
762 Возвращает (a.index() != b.index()) ? (a.index() + 1) < (b.index() + 1) : variant_internal::VisitIndices<sizeof...(Types)>::Run( variant_internal::LessThanOp<Types...>{&a, &b}, a.index())
```

<a id="sym-2071872"></a>

## absl::operator >

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 770 · function

```
variant_internal::RequireAllHaveGreaterThanT<Types...> absl::operator >(const variant<Types...> & a,const variant<Types...> & b)
```

AST · строки 770–777

```
772 Возвращает (a.index() != b.index()) ? (a.index() + 1) > (b.index() + 1) : variant_internal::VisitIndices<sizeof...(Types)>::Run( variant_internal::GreaterThanOp<Types...>{&a, &b}, a.index())
```

<a id="sym-2071873"></a>

## absl::operator <=

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 781 · function

```
variant_internal::RequireAllHaveLessThanOrEqualT<Types...> absl::operator <=(const variant<Types...> & a,const variant<Types...> & b)
```

AST · строки 781–788

```
783 Возвращает (a.index() != b.index()) ? (a.index() + 1) < (b.index() + 1) : variant_internal::VisitIndices<sizeof...(Types)>::Run( variant_internal::LessThanOrEqualsOp<Types...>{&a, &b}, a.index())
```

<a id="sym-2071874"></a>

## absl::operator >=

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 793 · function

```
variant_internal::RequireAllHaveGreaterThanOrEqualT<Types...> absl::operator >=(const variant<Types...> & a,const variant<Types...> & b)
```

AST · строки 793–799

```
794 Возвращает (a.index() != b.index()) ? (a.index() + 1) > (b.index() + 1) : variant_internal::VisitIndices<sizeof...(Types)>::Run( variant_internal::GreaterThanOrEqualsOp<Types...>{&a, &b}, a.index())
```

<a id="sym-2071875"></a>

## std::hash::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 809 · function

```
std::size_t std::hash::operator ()(absl::monostate) const
```

AST · строки 809–809

```
809 Возвращает 0
```

<a id="sym-2071876"></a>

## absl::variant_internal::ConversionVisitor::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 830 · function

```
To absl::variant_internal::ConversionVisitor::operator ()(T && v) const
```

AST · строки 830–832

```
831 Возвращает To(std::forward<T>(v))
```

<a id="sym-2071877"></a>

## absl::ConvertVariantTo

Source/ThirdParty/abseil/20240722.0/include/absl/types/variant.h, строка 853 · function

```
To absl::ConvertVariantTo(Variant && variant)
```

AST · строки 853–856

```
854 Возвращает absl::visit(variant_internal::ConversionVisitor<To>{}, std::forward<Variant>(variant))
```

<a id="sym-2071878"></a>

## absl::utility_internal::IfConstexprElse

Source/ThirdParty/abseil/20240722.0/include/absl/utility/internal/if_constexpr.h, строка 52 · function

```
auto absl::utility_internal::IfConstexprElse(TrueFunc && true_func,FalseFunc && false_func,Args &&...args)
```

AST · строки 52–57

```
54 Возвращает std::get<condition>(std::forward_as_tuple( std::forward<FalseFunc>(false_func), std::forward<TrueFunc>(true_func)))( std::forward<Args>(args)...)
```

<a id="sym-2071879"></a>

## absl::utility_internal::IfConstexpr

Source/ThirdParty/abseil/20240722.0/include/absl/utility/internal/if_constexpr.h, строка 60 · function

```
void absl::utility_internal::IfConstexpr(Func && func,Args &&...args)
```

AST · строки 60–63

```
61 Вызывает IfConstexprElse<condition>(std::forward<Func>(func), [](auto&&...){}, std::forward<Args>(args)...)
```

<a id="sym-2071880"></a>

## absl::utility_internal::IfConstexpr::__anon6bc630bb0102

Source/ThirdParty/abseil/20240722.0/include/absl/utility/internal/if_constexpr.h, строка 61 · function

```
absl::utility_internal::IfConstexpr::__anon6bc630bb0102(auto&&...)
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — []
61 Пустое тело функции.
```

<a id="sym-2071881"></a>

## absl::utility_internal::InPlaceTypeTag::InPlaceTypeTag

Source/ThirdParty/abseil/20240722.0/include/absl/utility/utility.h, строка 67 · prototype

```
absl::utility_internal::InPlaceTypeTag::InPlaceTypeTag()
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2071882"></a>

## absl::utility_internal::InPlaceTypeTag::InPlaceTypeTag

Source/ThirdParty/abseil/20240722.0/include/absl/utility/utility.h, строка 68 · prototype

```
absl::utility_internal::InPlaceTypeTag::InPlaceTypeTag(const InPlaceTypeTag &)
```

Явное объявление · строки 68–68

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2071883"></a>

## absl::utility_internal::InPlaceTypeTag::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/utility/utility.h, строка 69 · prototype

```
InPlaceTypeTag & absl::utility_internal::InPlaceTypeTag::operator =(const InPlaceTypeTag &)
```

Явное объявление · строки 69–69

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2071884"></a>

## absl::utility_internal::InPlaceIndexTag::InPlaceIndexTag

Source/ThirdParty/abseil/20240722.0/include/absl/utility/utility.h, строка 74 · prototype

```
absl::utility_internal::InPlaceIndexTag::InPlaceIndexTag()
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2071885"></a>

## absl::utility_internal::InPlaceIndexTag::InPlaceIndexTag

Source/ThirdParty/abseil/20240722.0/include/absl/utility/utility.h, строка 75 · prototype

```
absl::utility_internal::InPlaceIndexTag::InPlaceIndexTag(const InPlaceIndexTag &)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2071886"></a>

## absl::utility_internal::InPlaceIndexTag::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/utility/utility.h, строка 76 · prototype

```
InPlaceIndexTag & absl::utility_internal::InPlaceIndexTag::operator =(const InPlaceIndexTag &)
```

Явное объявление · строки 76–76

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2071887"></a>

## absl::in_place_type

Source/ThirdParty/abseil/20240722.0/include/absl/utility/utility.h, строка 115 · function

```
void absl::in_place_type(utility_internal::InPlaceTypeTag<T>)
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-2071888"></a>

## absl::in_place_index

Source/ThirdParty/abseil/20240722.0/include/absl/utility/utility.h, строка 132 · function

```
void absl::in_place_index(utility_internal::InPlaceIndexTag<I>)
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-2071889"></a>

## absl::utility_internal::apply_helper

Source/ThirdParty/abseil/20240722.0/include/absl/utility/utility.h, строка 138 · function

```
decltype(absl::base_internal::invoke (absl::forward<Functor> (functor),std::get<Indexes> (absl::forward<Tuple> (t))...)) absl::utility_internal::apply_helper(Functor && functor,Tuple && t,index_sequence<Indexes...>)
```

AST · строки 138–145

```
142 Возвращает absl::base_internal::invoke( absl::forward<Functor>(functor), std::get<Indexes>(absl::forward<Tuple>(t))...)
```

<a id="sym-2071890"></a>

## absl::apply

Source/ThirdParty/abseil/20240722.0/include/absl/utility/utility.h, строка 189 · function

```
decltype(utility_internal::apply_helper (absl::forward<Functor> (functor),absl::forward<Tuple> (t),absl::make_index_sequence<std::tuple_size<typename std::remove_reference<Tuple>::type>::value>{})) absl::apply(Functor && functor,Tuple && t)
```

AST · строки 189–198

```
194 Возвращает utility_internal::apply_helper( absl::forward<Functor>(functor), absl::forward<Tuple>(t), absl::make_index_sequence<std::tuple_size< typename std::remove_reference<Tuple>::type>::value>{})
```

<a id="sym-2071891"></a>

## absl::utility_internal::make_from_tuple_impl

Source/ThirdParty/abseil/20240722.0/include/absl/utility/utility.h, строка 202 · function

```
T absl::utility_internal::make_from_tuple_impl(Tuple && tup,absl::index_sequence<I...>)
```

AST · строки 202–204

```
203 Возвращает T(std::get<I>(std::forward<Tuple>(tup))...)
```

<a id="sym-2071892"></a>

## absl::make_from_tuple

Source/ThirdParty/abseil/20240722.0/include/absl/utility/utility.h, строка 220 · function

```
T absl::make_from_tuple(Tuple && tup)
```

AST · строки 220–225

```
221 Возвращает utility_internal::make_from_tuple_impl<T>( std::forward<Tuple>(tup), absl::make_index_sequence< std::tuple_size<absl::decay_t<Tuple>>::value>{})
```

<a id="sym-2071893"></a>

## asio::detail::any_completion_handler_impl_base::any_completion_handler_impl_base

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 37 · function

```
asio::detail::any_completion_handler_impl_base::any_completion_handler_impl_base(S && slot)
```

AST · строки 37–40

```
38 Инициализирует — : cancel_state_(static_cast<S&&>(slot), enable_total_cancellation())
39 Пустое тело функции.
```

<a id="sym-2071894"></a>

## asio::detail::any_completion_handler_impl_base::get_cancellation_slot

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 42 · function

```
cancellation_slot asio::detail::any_completion_handler_impl_base::get_cancellation_slot() const
```

Возвращает результат cancel_state_.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает cancel_state_.slot()
```

<a id="sym-2071895"></a>

## asio::detail::any_completion_handler_impl::any_completion_handler_impl

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 57 · function

```
asio::detail::any_completion_handler_impl::any_completion_handler_impl(S && slot,H && h)
```

AST · строки 57–61

```
58 Инициализирует — : any_completion_handler_impl_base(static_cast<S&&>(slot)), handler_(static_cast<H&&>(h))
60 Пустое тело функции.
```

<a id="sym-2071896"></a>

## asio::detail::any_completion_handler_impl::uninit_deleter::operator ()

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 70 · function

```
void asio::detail::any_completion_handler_impl::uninit_deleter::operator ()(any_completion_handler_impl * ptr)
```

AST · строки 70–73

```
72 Вызывает std::allocator_traits<decltype(alloc)>::deallocate(alloc, ptr, 1)
```

<a id="sym-2071897"></a>

## asio::detail::any_completion_handler_impl::deleter::operator ()

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 83 · function

```
void asio::detail::any_completion_handler_impl::deleter::operator ()(any_completion_handler_impl * ptr)
```

AST · строки 83–87

```
85 Вызывает std::allocator_traits<decltype(alloc)>::destroy(alloc, ptr)
86 Вызывает std::allocator_traits<decltype(alloc)>::deallocate(alloc, ptr, 1)
```

<a id="sym-2071898"></a>

## asio::detail::any_completion_handler_impl::create

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 91 · function

```
any_completion_handler_impl * asio::detail::any_completion_handler_impl::create(S && slot,H && h)
```

AST · строки 91–106

```
93 Объявляет — uninit_deleter d{ (get_associated_allocator)(h, asio::recycling_allocator<void>())};
97 Объявляет — std::unique_ptr<any_completion_handler_impl, uninit_deleter> uninit_ptr( std::allocator_traits<decltype(d.alloc)>::allocate(d.alloc, 1), d);
100 Объявляет — any_completion_handler_impl* ptr = new (uninit_ptr.get()) any_completion_handler_impl( static_cast<S&&>(slot), static_cast<H&&>(h));
104 Вызывает uninit_ptr.release()
105 Возвращает ptr
```

<a id="sym-2071899"></a>

## asio::detail::any_completion_handler_impl::destroy

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 108 · function

```
void asio::detail::any_completion_handler_impl::destroy()
```

AST · строки 108–115

```
110 Объявляет — deleter d{ (get_associated_allocator)(handler_, asio::recycling_allocator<void>())};
114 Вызывает d(this)
```

<a id="sym-2071900"></a>

## asio::detail::any_completion_handler_impl::executor

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 117 · function

```
any_completion_executor asio::detail::any_completion_handler_impl::executor(const any_completion_executor & candidate) const
```

AST · строки 117–122

```
120 Возвращает any_completion_executor(std::nothrow, (get_associated_executor)(handler_, candidate))
```

<a id="sym-2071901"></a>

## asio::detail::any_completion_handler_impl::immediate_executor

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 124 · function

```
any_completion_executor asio::detail::any_completion_handler_impl::immediate_executor(const any_io_executor & candidate) const
```

AST · строки 124–129

```
127 Возвращает any_completion_executor(std::nothrow, (get_associated_immediate_executor)(handler_, candidate))
```

<a id="sym-2071902"></a>

## asio::detail::any_completion_handler_impl::allocate

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 131 · function

```
void * asio::detail::any_completion_handler_impl::allocate(std::size_t size,std::size_t align) const
```

AST · строки 131–156

```
133 Объявляет — typename std::allocator_traits< associated_allocator_t<Handler, asio::recycling_allocator<void>>>::template rebind_alloc<unsigned char> alloc( (get_associated_allocator)(handler_, asio::recycling_allocator<void>()));
140 Объявляет — std::size_t space = size + align - 1;
141 Объявляет — unsigned char* base = std::allocator_traits<decltype(alloc)>::allocate( alloc, space + sizeof(std::ptrdiff_t));
145 Объявляет — void* p = base;
146 Если (detail::align(align, size, p, space))
148   Объявляет — std::ptrdiff_t off = static_cast<unsigned char*>(p) - base;
149   Вызывает std::memcpy(static_cast<unsigned char*>(p) + size, &off, sizeof(off))
150   Возвращает p
153 Объявляет — std::bad_alloc ex;
154 Вызывает asio::detail::throw_exception(ex)
155 Возвращает nullptr
```

<a id="sym-2071903"></a>

## asio::detail::any_completion_handler_impl::deallocate

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 158 · function

```
void asio::detail::any_completion_handler_impl::deallocate(void * p,std::size_t size,std::size_t align) const
```

AST · строки 158–176

```
160 Если (p)
162   Объявляет — typename std::allocator_traits< associated_allocator_t<Handler, asio::recycling_allocator<void>>>::template rebind_alloc<unsigned char> alloc( (get_associated_allocator)(handler_, asio::recycling_allocator<void>()));
169   Объявляет — std::ptrdiff_t off;
170   Вызывает std::memcpy(&off, static_cast<unsigned char*>(p) + size, sizeof(off))
171   Объявляет — unsigned char* base = static_cast<unsigned char*>(p) - off;
173   Вызывает std::allocator_traits<decltype(alloc)>::deallocate( alloc, base, size + align -1 + sizeof(std::ptrdiff_t))
```

<a id="sym-2071904"></a>

## asio::detail::any_completion_handler_impl::call

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 179 · function

```
void asio::detail::any_completion_handler_impl::call(Args &&...args)
```

AST · строки 179–191

```
181 Объявляет — deleter d{ (get_associated_allocator)(handler_, asio::recycling_allocator<void>())};
185 Объявляет — std::unique_ptr<any_completion_handler_impl, deleter> ptr(this, d);
186 Объявляет — Handler handler(static_cast<Handler&&>(handler_));
187 Вызывает ptr.reset()
189 Вызывает static_cast<Handler&&>(handler)( static_cast<Args&&>(args)...)
```

<a id="sym-2071905"></a>

## asio::detail::any_completion_handler_call_fn::any_completion_handler_call_fn

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 206 · function

```
asio::detail::any_completion_handler_call_fn::any_completion_handler_call_fn(type fn)
```

AST · строки 206–209

```
207 Инициализирует — : call_fn_(fn)
208 Пустое тело функции.
```

<a id="sym-2071906"></a>

## asio::detail::any_completion_handler_call_fn::call

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 211 · function

```
void asio::detail::any_completion_handler_call_fn::call(any_completion_handler_impl_base * impl,Args...args) const
```

AST · строки 211–214

```
213 Вызывает call_fn_(impl, static_cast<Args&&>(args)...)
```

<a id="sym-2071907"></a>

## asio::detail::any_completion_handler_call_fn::impl

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 217 · function

```
void asio::detail::any_completion_handler_call_fn::impl(any_completion_handler_impl_base * impl,Args...args)
```

AST · строки 217–221

```
219 Вызывает static_cast<any_completion_handler_impl<Handler>*>(impl)->call( static_cast<Args&&>(args)...)
```

<a id="sym-2071908"></a>

## asio::detail::any_completion_handler_call_fns::any_completion_handler_call_fns

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 247 · function

```
asio::detail::any_completion_handler_call_fns::any_completion_handler_call_fns(CallFn fn,CallFns...fns)
```

AST · строки 247–251

```
248 Инициализирует — : any_completion_handler_call_fn<Signature>(fn), any_completion_handler_call_fns<Signatures...>(fns...)
250 Пустое тело функции.
```

<a id="sym-2071909"></a>

## asio::detail::any_completion_handler_destroy_fn::any_completion_handler_destroy_fn

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 262 · function

```
asio::detail::any_completion_handler_destroy_fn::any_completion_handler_destroy_fn(type fn)
```

AST · строки 262–265

```
263 Инициализирует — : destroy_fn_(fn)
264 Пустое тело функции.
```

<a id="sym-2071910"></a>

## asio::detail::any_completion_handler_destroy_fn::destroy

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 267 · function

```
void asio::detail::any_completion_handler_destroy_fn::destroy(any_completion_handler_impl_base * impl) const
```

Передаёт управление destroy_fn_ с аргументами impl. Сам вызов записан как отдельная инструкция.

AST · строки 267–270

```
269 Вызывает destroy_fn_(impl)
```

<a id="sym-2071911"></a>

## asio::detail::any_completion_handler_destroy_fn::impl

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 273 · function

```
void asio::detail::any_completion_handler_destroy_fn::impl(any_completion_handler_impl_base * impl)
```

AST · строки 273–276

```
275 Вызывает static_cast<any_completion_handler_impl<Handler>*>(impl)->destroy()
```

<a id="sym-2071912"></a>

## asio::detail::any_completion_handler_executor_fn::any_completion_handler_executor_fn

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 288 · function

```
asio::detail::any_completion_handler_executor_fn::any_completion_handler_executor_fn(type fn)
```

AST · строки 288–291

```
289 Инициализирует — : executor_fn_(fn)
290 Пустое тело функции.
```

<a id="sym-2071913"></a>

## asio::detail::any_completion_handler_executor_fn::executor

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 293 · function

```
any_completion_executor asio::detail::any_completion_handler_executor_fn::executor(any_completion_handler_impl_base * impl,const any_completion_executor & candidate) const
```

Возвращает результат executor_fn_ с аргументами impl, candidate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–297

```
296 Возвращает executor_fn_(impl, candidate)
```

<a id="sym-2071914"></a>

## asio::detail::any_completion_handler_executor_fn::impl

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 300 · function

```
any_completion_executor asio::detail::any_completion_handler_executor_fn::impl(any_completion_handler_impl_base * impl,const any_completion_executor & candidate)
```

AST · строки 300–305

```
303 Возвращает static_cast<any_completion_handler_impl<Handler>*>(impl)->executor( candidate)
```

<a id="sym-2071915"></a>

## asio::detail::any_completion_handler_immediate_executor_fn::any_completion_handler_immediate_executor_fn

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 317 · function

```
asio::detail::any_completion_handler_immediate_executor_fn::any_completion_handler_immediate_executor_fn(type fn)
```

AST · строки 317–320

```
318 Инициализирует — : immediate_executor_fn_(fn)
319 Пустое тело функции.
```

<a id="sym-2071916"></a>

## asio::detail::any_completion_handler_immediate_executor_fn::immediate_executor

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 322 · function

```
any_completion_executor asio::detail::any_completion_handler_immediate_executor_fn::immediate_executor(any_completion_handler_impl_base * impl,const any_io_executor & candidate) const
```

Возвращает результат immediate_executor_fn_ с аргументами impl, candidate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–327

```
326 Возвращает immediate_executor_fn_(impl, candidate)
```

<a id="sym-2071917"></a>

## asio::detail::any_completion_handler_immediate_executor_fn::impl

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 330 · function

```
any_completion_executor asio::detail::any_completion_handler_immediate_executor_fn::impl(any_completion_handler_impl_base * impl,const any_io_executor & candidate)
```

AST · строки 330–335

```
333 Возвращает static_cast<any_completion_handler_impl<Handler>*>( impl)->immediate_executor(candidate)
```

<a id="sym-2071918"></a>

## asio::detail::any_completion_handler_allocate_fn::any_completion_handler_allocate_fn

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 347 · function

```
asio::detail::any_completion_handler_allocate_fn::any_completion_handler_allocate_fn(type fn)
```

AST · строки 347–350

```
348 Инициализирует — : allocate_fn_(fn)
349 Пустое тело функции.
```

<a id="sym-2071919"></a>

## asio::detail::any_completion_handler_allocate_fn::allocate

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 352 · function

```
void * asio::detail::any_completion_handler_allocate_fn::allocate(any_completion_handler_impl_base * impl,std::size_t size,std::size_t align) const
```

Возвращает результат allocate_fn_ с аргументами impl, size, align. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–356

```
355 Возвращает allocate_fn_(impl, size, align)
```

<a id="sym-2071920"></a>

## asio::detail::any_completion_handler_allocate_fn::impl

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 359 · function

```
void * asio::detail::any_completion_handler_allocate_fn::impl(any_completion_handler_impl_base * impl,std::size_t size,std::size_t align)
```

AST · строки 359–364

```
362 Возвращает static_cast<any_completion_handler_impl<Handler>*>(impl)->allocate( size, align)
```

<a id="sym-2071921"></a>

## asio::detail::any_completion_handler_deallocate_fn::any_completion_handler_deallocate_fn

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 376 · function

```
asio::detail::any_completion_handler_deallocate_fn::any_completion_handler_deallocate_fn(type fn)
```

AST · строки 376–379

```
377 Инициализирует — : deallocate_fn_(fn)
378 Пустое тело функции.
```

<a id="sym-2071922"></a>

## asio::detail::any_completion_handler_deallocate_fn::deallocate

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 381 · function

```
void asio::detail::any_completion_handler_deallocate_fn::deallocate(any_completion_handler_impl_base * impl,void * p,std::size_t size,std::size_t align) const
```

Передаёт управление deallocate_fn_ с аргументами impl, p, size, align. Сам вызов записан как отдельная инструкция.

AST · строки 381–385

```
384 Вызывает deallocate_fn_(impl, p, size, align)
```

<a id="sym-2071923"></a>

## asio::detail::any_completion_handler_deallocate_fn::impl

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 388 · function

```
void asio::detail::any_completion_handler_deallocate_fn::impl(any_completion_handler_impl_base * impl,void * p,std::size_t size,std::size_t align)
```

AST · строки 388–393

```
391 Вызывает static_cast<any_completion_handler_impl<Handler>*>(impl)->deallocate( p, size, align)
```

<a id="sym-2071924"></a>

## asio::detail::any_completion_handler_fn_table::any_completion_handler_fn_table

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 410 · function

```
asio::detail::any_completion_handler_fn_table::any_completion_handler_fn_table(any_completion_handler_destroy_fn::type destroy_fn,any_completion_handler_executor_fn::type executor_fn,any_completion_handler_immediate_executor_fn::type immediate_executor_fn,any_completion_handler_allocate_fn::type allocate_fn,any_completion_handler_deallocate_fn::type deallocate_fn,CallFns...call_fns)
```

AST · строки 410–424

```
417 Инициализирует — : any_completion_handler_destroy_fn(destroy_fn), any_completion_handler_executor_fn(executor_fn), any_completion_handler_immediate_executor_fn(immediate_executor_fn), any_completion_handler_allocate_fn(allocate_fn), any_completion_handler_deallocate_fn(deallocate_fn), any_completion_handler_call_fns<Signatures...>(call_fns...)
423 Пустое тело функции.
```

<a id="sym-2071925"></a>

## asio::any_completion_handler_allocator::any_completion_handler_allocator

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 471 · function

```
asio::any_completion_handler_allocator::any_completion_handler_allocator(int,const any_completion_handler<Signatures...> & h)
```

AST · строки 471–476

```
473 Инициализирует — : fn_table_(h.fn_table_), impl_(h.impl_)
475 Пустое тело функции.
```

<a id="sym-2071926"></a>

## asio::any_completion_handler_allocator::any_completion_handler_allocator

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 492 · function

```
asio::any_completion_handler_allocator::any_completion_handler_allocator(const any_completion_handler_allocator<U,Signatures...> & a)
```

AST · строки 492–498

```
495 Инициализирует — : fn_table_(a.fn_table_), impl_(a.impl_)
497 Пустое тело функции.
```

<a id="sym-2071927"></a>

## asio::any_completion_handler_allocator::operator ==

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 501 · function

```
bool asio::any_completion_handler_allocator::operator ==(const any_completion_handler_allocator & other) const
```

AST · строки 501–505

```
504 Возвращает fn_table_ == other.fn_table_ && impl_ == other.impl_
```

<a id="sym-2071928"></a>

## asio::any_completion_handler_allocator::operator !=

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 508 · function

```
bool asio::any_completion_handler_allocator::operator !=(const any_completion_handler_allocator & other) const
```

AST · строки 508–512

```
511 Возвращает fn_table_ != other.fn_table_ || impl_ != other.impl_
```

<a id="sym-2071929"></a>

## asio::any_completion_handler_allocator::allocate

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 515 · function

```
T * asio::any_completion_handler_allocator::allocate(std::size_t n) const
```

AST · строки 515–526

```
517 Если (fn_table_)
519   Возвращает static_cast<T*>( fn_table_->allocate( impl_, sizeof(T) * n, alignof(T)))
523 Объявляет — std::bad_alloc ex;
524 Вызывает asio::detail::throw_exception(ex)
525 Возвращает nullptr
```

<a id="sym-2071930"></a>

## asio::any_completion_handler_allocator::deallocate

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 529 · function

```
void asio::any_completion_handler_allocator::deallocate(T * p,std::size_t n) const
```

AST · строки 529–532

```
531 Вызывает fn_table_->deallocate(impl_, p, sizeof(T) * n, alignof(T))
```

<a id="sym-2071931"></a>

## asio::any_completion_handler_allocator::any_completion_handler_allocator

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 551 · function

```
asio::any_completion_handler_allocator::any_completion_handler_allocator(int,const any_completion_handler<Signatures...> & h)
```

AST · строки 551–556

```
553 Инициализирует — : fn_table_(h.fn_table_), impl_(h.impl_)
555 Пустое тело функции.
```

<a id="sym-2071932"></a>

## asio::any_completion_handler_allocator::any_completion_handler_allocator

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 572 · function

```
asio::any_completion_handler_allocator::any_completion_handler_allocator(const any_completion_handler_allocator<U,Signatures...> & a)
```

AST · строки 572–578

```
575 Инициализирует — : fn_table_(a.fn_table_), impl_(a.impl_)
577 Пустое тело функции.
```

<a id="sym-2071933"></a>

## asio::any_completion_handler_allocator::operator ==

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 581 · function

```
bool asio::any_completion_handler_allocator::operator ==(const any_completion_handler_allocator & other) const
```

AST · строки 581–585

```
584 Возвращает fn_table_ == other.fn_table_ && impl_ == other.impl_
```

<a id="sym-2071934"></a>

## asio::any_completion_handler_allocator::operator !=

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 588 · function

```
bool asio::any_completion_handler_allocator::operator !=(const any_completion_handler_allocator & other) const
```

AST · строки 588–592

```
591 Возвращает fn_table_ != other.fn_table_ || impl_ != other.impl_
```

<a id="sym-2071935"></a>

## asio::any_completion_handler::any_completion_handler

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 639 · function

```
asio::any_completion_handler::any_completion_handler()
```

AST · строки 639–643

```
640 Инициализирует — : fn_table_(nullptr), impl_(nullptr)
642 Пустое тело функции.
```

<a id="sym-2071936"></a>

## asio::any_completion_handler::any_completion_handler

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 647 · function

```
asio::any_completion_handler::any_completion_handler(nullptr_t)
```

AST · строки 647–651

```
648 Инициализирует — : fn_table_(nullptr), impl_(nullptr)
650 Пустое тело функции.
```

<a id="sym-2071937"></a>

## asio::any_completion_handler::any_completion_handler

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 655 · function

```
asio::any_completion_handler::any_completion_handler(H && h,constraint_t<!is_same<decay_t<H>,any_completion_handler>::value>=0)
```

AST · строки 655–665

```
659 Инициализирует — : fn_table_( &detail::any_completion_handler_fn_table_instance< Handler, Signatures...>::value), impl_(detail::any_completion_handler_impl<Handler>::create( (get_associated_cancellation_slot)(h), static_cast<H&&>(h)))
664 Пустое тело функции.
```

<a id="sym-2071938"></a>

## asio::any_completion_handler::any_completion_handler

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 671 · function

```
asio::any_completion_handler::any_completion_handler(any_completion_handler && other)
```

AST · строки 671–677

```
672 Инициализирует — : fn_table_(other.fn_table_), impl_(other.impl_)
675 Записывает в other.fn_table_ значение nullptr
676 Записывает в other.impl_ значение nullptr
```

<a id="sym-2071939"></a>

## asio::any_completion_handler::operator =

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 683 · function

```
any_completion_handler & asio::any_completion_handler::operator =(any_completion_handler && other)
```

Границы Ctags · строки 683–689

```
686 Вызывает any_completion_handler( static_cast<any_completion_handler&&>(other)).swap(*this)
688 Возвращает *this
```

<a id="sym-2071940"></a>

## asio::any_completion_handler::operator =

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 692 · function

```
any_completion_handler & asio::any_completion_handler::operator =(nullptr_t)
```

Границы Ctags · строки 692–696

```
694 Вызывает any_completion_handler().swap(*this)
695 Возвращает *this
```

<a id="sym-2071941"></a>

## asio::any_completion_handler::~any_completion_handler

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 699 · function

```
asio::any_completion_handler::~any_completion_handler()
```

AST · строки 699–703

```
701 Если (impl_)
702   Вызывает fn_table_->destroy(impl_)
```

<a id="sym-2071942"></a>

## asio::any_completion_handler::operator bool

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 706 · function

```
asio::any_completion_handler::operator bool() const
```

Результат определяет оператор != для левого операнда impl_ и правого операнда nullptr.

Границы Ctags · строки 706–709

```
708 Возвращает impl_ != nullptr
```

<a id="sym-2071943"></a>

## asio::any_completion_handler::operator !

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 712 · function

```
bool asio::any_completion_handler::operator !() const
```

Результат определяет оператор == для левого операнда impl_ и правого операнда nullptr.

AST · строки 712–715

```
714 Возвращает impl_ == nullptr
```

<a id="sym-2071944"></a>

## asio::any_completion_handler::swap

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 718 · function

```
void asio::any_completion_handler::swap(any_completion_handler & other)
```

AST · строки 718–722

```
720 Вызывает std::swap(fn_table_, other.fn_table_)
721 Вызывает std::swap(impl_, other.impl_)
```

<a id="sym-2071945"></a>

## asio::any_completion_handler::get_allocator

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 725 · function

```
allocator_type asio::any_completion_handler::get_allocator() const
```

Возвращает результат allocator_type с аргументами 0, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 725–728

```
727 Возвращает allocator_type(0, *this)
```

<a id="sym-2071946"></a>

## asio::any_completion_handler::get_cancellation_slot

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 731 · function

```
cancellation_slot_type asio::any_completion_handler::get_cancellation_slot() const
```

AST · строки 731–734

```
733 Возвращает impl_ ? impl_->get_cancellation_slot() : cancellation_slot_type()
```

<a id="sym-2071947"></a>

## asio::any_completion_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 746 · function

```
decltype(fn_table_->call (impl_,static_cast<Args &&> (args)...)) asio::any_completion_handler::operator ()(Args &&...args)
```

AST · строки 746–756

```
749 Если (detail::any_completion_handler_impl_base* impl = impl_)
751   Записывает в impl_ значение nullptr
752   Возвращает fn_table_->call(impl, static_cast<Args&&>(args)...)
754 Объявляет — std::bad_function_call ex;
755 Вызывает asio::detail::throw_exception(ex)
```

<a id="sym-2071948"></a>

## asio::operator ==

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 759 · function

```
bool asio::operator ==(const any_completion_handler & a,nullptr_t)
```

Результат определяет оператор == для левого операнда a.impl_ и правого операнда nullptr.

AST · строки 759–763

```
762 Возвращает a.impl_ == nullptr
```

<a id="sym-2071949"></a>

## asio::operator ==

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 766 · function

```
bool asio::operator ==(nullptr_t,const any_completion_handler & b)
```

Результат определяет оператор == для левого операнда nullptr и правого операнда b.impl_.

AST · строки 766–770

```
769 Возвращает nullptr == b.impl_
```

<a id="sym-2071950"></a>

## asio::operator !=

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 773 · function

```
bool asio::operator !=(const any_completion_handler & a,nullptr_t)
```

Результат определяет оператор != для левого операнда a.impl_ и правого операнда nullptr.

AST · строки 773–777

```
776 Возвращает a.impl_ != nullptr
```

<a id="sym-2071951"></a>

## asio::operator !=

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 780 · function

```
bool asio::operator !=(nullptr_t,const any_completion_handler & b)
```

Результат определяет оператор != для левого операнда nullptr и правого операнда b.impl_.

AST · строки 780–784

```
783 Возвращает nullptr != b.impl_
```

<a id="sym-2071952"></a>

## asio::associated_executor::get

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 792 · function

```
type asio::associated_executor::get(const any_completion_handler<Signatures...> & handler,const Candidate & candidate=Candidate ())
```

AST · строки 792–799

```
795 Объявляет — any_completion_executor any_candidate(std::nothrow, candidate);
796 Возвращает handler.fn_table_ ? handler.fn_table_->executor(handler.impl_, any_candidate) : any_candidate
```

<a id="sym-2071953"></a>

## asio::associated_immediate_executor::get

Source/ThirdParty/asio/1.30.2/asio/any_completion_handler.hpp, строка 808 · function

```
type asio::associated_immediate_executor::get(const any_completion_handler<Signatures...> & handler,const Candidate & candidate=Candidate ())
```

AST · строки 808–815

```
811 Объявляет — any_io_executor any_candidate(std::nothrow, candidate);
812 Возвращает handler.fn_table_ ? handler.fn_table_->immediate_executor(handler.impl_, any_candidate) : any_candidate
```

<a id="sym-2071954"></a>

## asio::append_t::append_t

Source/ThirdParty/asio/1.30.2/asio/append.hpp, строка 35 · function

```
asio::append_t::append_t(T && completion_token,V &&...values)
```

AST · строки 35–39

```
36 Инициализирует — : token_(static_cast<T&&>(completion_token)), values_(static_cast<V&&>(values)...)
38 Пустое тело функции.
```

<a id="sym-2071955"></a>

## asio::append

Source/ThirdParty/asio/1.30.2/asio/append.hpp, строка 52 · function

```
ASIO_NODISCARD append_t<decay_t<CompletionToken>,decay_t<Values>...> asio::append(CompletionToken && completion_token,Values &&...values)
```

AST · строки 52–57

```
54 Возвращает append_t<decay_t<CompletionToken>, decay_t<Values>...>( static_cast<CompletionToken&&>(completion_token), static_cast<Values&&>(values)...)
```

<a id="sym-2071956"></a>

## asio::as_tuple_t::as_tuple_t

Source/ThirdParty/asio/1.30.2/asio/as_tuple.hpp, строка 48 · function

```
asio::as_tuple_t::as_tuple_t(default_constructor_tag=default_constructor_tag (),CompletionToken token=CompletionToken ())
```

AST · строки 48–53

```
51 Инициализирует — : token_(static_cast<CompletionToken&&>(token))
52 Пустое тело функции.
```

<a id="sym-2071957"></a>

## asio::as_tuple_t::as_tuple_t

Source/ThirdParty/asio/1.30.2/asio/as_tuple.hpp, строка 57 · function

```
asio::as_tuple_t::as_tuple_t(T && completion_token)
```

AST · строки 57–61

```
59 Инициализирует — : token_(static_cast<T&&>(completion_token))
60 Пустое тело функции.
```

<a id="sym-2071958"></a>

## asio::as_tuple_t::executor_with_default::executor_with_default

Source/ThirdParty/asio/1.30.2/asio/as_tuple.hpp, строка 73 · function

```
asio::as_tuple_t::executor_with_default::executor_with_default(const InnerExecutor1 & ex,constraint_t<conditional_t<!is_same<InnerExecutor1,executor_with_default>::value,is_convertible<InnerExecutor1,InnerExecutor>,false_type>::value>=0)
```

AST · строки 73–83

```
81 Инициализирует — : InnerExecutor(ex)
82 Пустое тело функции.
```

<a id="sym-2071959"></a>

## asio::as_tuple_t::as_default_on

Source/ThirdParty/asio/1.30.2/asio/as_tuple.hpp, строка 98 · function

```
decay_t<T>::rebind_executor::other asio::as_tuple_t::as_default_on(T && object)
```

AST с фрагментами · строки 98–103

```
100 Возвращает typename decay_t<T>::template rebind_executor< executor_with_default<typename decay_t<T>::executor_type> >::other(static_cast<T&&>(object))
```

<a id="sym-2071960"></a>

## asio::as_tuple

Source/ThirdParty/asio/1.30.2/asio/as_tuple.hpp, строка 114 · function

```
ASIO_NODISCARD as_tuple_t<decay_t<CompletionToken>> asio::as_tuple(CompletionToken && completion_token)
```

AST · строки 114–118

```
116 Возвращает as_tuple_t<decay_t<CompletionToken>>( static_cast<CompletionToken&&>(completion_token))
```

<a id="sym-2071961"></a>

## asio::detail::associated_allocator_impl::get

Source/ThirdParty/asio/1.30.2/asio/associated_allocator.hpp, строка 50 · function

```
type asio::detail::associated_allocator_impl::get(const T &)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает type()
```

<a id="sym-2071962"></a>

## asio::detail::associated_allocator_impl::get

Source/ThirdParty/asio/1.30.2/asio/associated_allocator.hpp, строка 55 · function

```
const type & asio::detail::associated_allocator_impl::get(const T &,const A & a)
```

Границы Ctags · строки 55–58

```
57 Возвращает a
```

<a id="sym-2071963"></a>

## asio::detail::associated_allocator_impl::get

Source/ThirdParty/asio/1.30.2/asio/associated_allocator.hpp, строка 66 · function

```
auto asio::detail::associated_allocator_impl::get(const T & t)
```

Возвращает результат t.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–70

```
69 Возвращает t.get_allocator()
```

<a id="sym-2071964"></a>

## asio::detail::associated_allocator_impl::get

Source/ThirdParty/asio/1.30.2/asio/associated_allocator.hpp, строка 72 · function

```
auto asio::detail::associated_allocator_impl::get(const T & t,const A &)
```

Возвращает результат t.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–76

```
75 Возвращает t.get_allocator()
```

<a id="sym-2071965"></a>

## asio::associated_allocator::get

Source/ThirdParty/asio/1.30.2/asio/associated_allocator.hpp, строка 126 · prototype

```
decltype(auto) asio::associated_allocator::get(const T & t)
```

Комментарий исходника

```
If @c T has a nested type @c allocator_type, returns
<tt>t.get_allocator()</tt>. Otherwise returns @c type().
```

<a id="sym-2071966"></a>

## asio::associated_allocator::get

Source/ThirdParty/asio/1.30.2/asio/associated_allocator.hpp, строка 130 · prototype

```
decltype(auto) asio::associated_allocator::get(const T & t,const Allocator & a)
```

Комментарий исходника

```
If @c T has a nested type @c allocator_type, returns
<tt>t.get_allocator()</tt>. Otherwise returns @c a.
```

<a id="sym-2071967"></a>

## asio::get_associated_allocator

Source/ThirdParty/asio/1.30.2/asio/associated_allocator.hpp, строка 140 · function

```
ASIO_NODISCARD typename associated_allocator<T>::type asio::get_associated_allocator(const T & t)
```

AST · строки 140–143

```
142 Возвращает associated_allocator<T>::get(t)
```

<a id="sym-2071968"></a>

## asio::get_associated_allocator

Source/ThirdParty/asio/1.30.2/asio/associated_allocator.hpp, строка 150 · function

```
ASIO_NODISCARD auto asio::get_associated_allocator(const T & t,const Allocator & a)
```

AST · строки 150–155

```
154 Возвращает associated_allocator<T, Allocator>::get(t, a)
```

<a id="sym-2071969"></a>

## asio::associated_allocator::get

Source/ThirdParty/asio/1.30.2/asio/associated_allocator.hpp, строка 196 · function

```
type asio::associated_allocator::get(reference_wrapper<T> t)
```

AST · строки 196–199

```
198 Возвращает associated_allocator<T, Allocator>::get(t.get())
```

<a id="sym-2071970"></a>

## asio::associated_allocator::get

Source/ThirdParty/asio/1.30.2/asio/associated_allocator.hpp, строка 203 · function

```
auto asio::associated_allocator::get(reference_wrapper<T> t,const Allocator & a)
```

AST · строки 203–207

```
206 Возвращает associated_allocator<T, Allocator>::get(t.get(), a)
```

<a id="sym-2071971"></a>

## asio::detail::associated_cancellation_slot_impl::get

Source/ThirdParty/asio/1.30.2/asio/associated_cancellation_slot.hpp, строка 51 · function

```
type asio::detail::associated_cancellation_slot_impl::get(const T &)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает type()
```

<a id="sym-2071972"></a>

## asio::detail::associated_cancellation_slot_impl::get

Source/ThirdParty/asio/1.30.2/asio/associated_cancellation_slot.hpp, строка 56 · function

```
const type & asio::detail::associated_cancellation_slot_impl::get(const T &,const S & s)
```

Границы Ctags · строки 56–59

```
58 Возвращает s
```

<a id="sym-2071973"></a>

## asio::detail::associated_cancellation_slot_impl::get

Source/ThirdParty/asio/1.30.2/asio/associated_cancellation_slot.hpp, строка 68 · function

```
auto asio::detail::associated_cancellation_slot_impl::get(const T & t)
```

Возвращает результат t.get_cancellation_slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–72

```
71 Возвращает t.get_cancellation_slot()
```

<a id="sym-2071974"></a>

## asio::detail::associated_cancellation_slot_impl::get

Source/ThirdParty/asio/1.30.2/asio/associated_cancellation_slot.hpp, строка 74 · function

```
auto asio::detail::associated_cancellation_slot_impl::get(const T & t,const S &)
```

Возвращает результат t.get_cancellation_slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–78

```
77 Возвращает t.get_cancellation_slot()
```

<a id="sym-2071975"></a>

## asio::associated_cancellation_slot::get

Source/ThirdParty/asio/1.30.2/asio/associated_cancellation_slot.hpp, строка 129 · prototype

```
decltype(auto) asio::associated_cancellation_slot::get(const T & t)
```

Комментарий исходника

```
If @c T has a nested type @c cancellation_slot_type, returns
<tt>t.get_cancellation_slot()</tt>. Otherwise returns @c type().
```

<a id="sym-2071976"></a>

## asio::associated_cancellation_slot::get

Source/ThirdParty/asio/1.30.2/asio/associated_cancellation_slot.hpp, строка 133 · prototype

```
decltype(auto) asio::associated_cancellation_slot::get(const T & t,const CancellationSlot & s)
```

Комментарий исходника

```
If @c T has a nested type @c cancellation_slot_type, returns
<tt>t.get_cancellation_slot()</tt>. Otherwise returns @c s.
```

<a id="sym-2071977"></a>

## asio::get_associated_cancellation_slot

Source/ThirdParty/asio/1.30.2/asio/associated_cancellation_slot.hpp, строка 144 · function

```
ASIO_NODISCARD typename associated_cancellation_slot<T>::type asio::get_associated_cancellation_slot(const T & t)
```

AST · строки 144–147

```
146 Возвращает associated_cancellation_slot<T>::get(t)
```

<a id="sym-2071978"></a>

## asio::get_associated_cancellation_slot

Source/ThirdParty/asio/1.30.2/asio/associated_cancellation_slot.hpp, строка 155 · function

```
ASIO_NODISCARD auto asio::get_associated_cancellation_slot(const T & t,const CancellationSlot & st)
```

AST · строки 155–160

```
159 Возвращает associated_cancellation_slot<T, CancellationSlot>::get(t, st)
```

<a id="sym-2071979"></a>

## asio::associated_cancellation_slot::get

Source/ThirdParty/asio/1.30.2/asio/associated_cancellation_slot.hpp, строка 202 · function

```
type asio::associated_cancellation_slot::get(reference_wrapper<T> t)
```

AST · строки 202–205

```
204 Возвращает associated_cancellation_slot<T, CancellationSlot>::get(t.get())
```

<a id="sym-2071980"></a>

## asio::associated_cancellation_slot::get

Source/ThirdParty/asio/1.30.2/asio/associated_cancellation_slot.hpp, строка 209 · function

```
auto asio::associated_cancellation_slot::get(reference_wrapper<T> t,const CancellationSlot & s)
```

AST · строки 209–214

```
213 Возвращает associated_cancellation_slot<T, CancellationSlot>::get(t.get(), s)
```

<a id="sym-2071981"></a>

## asio::detail::associated_executor_impl::get

Source/ThirdParty/asio/1.30.2/asio/associated_executor.hpp, строка 53 · function

```
type asio::detail::associated_executor_impl::get(const T &)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает type()
```

<a id="sym-2071982"></a>

## asio::detail::associated_executor_impl::get

Source/ThirdParty/asio/1.30.2/asio/associated_executor.hpp, строка 58 · function

```
const type & asio::detail::associated_executor_impl::get(const T &,const E & e)
```

Границы Ctags · строки 58–61

```
60 Возвращает e
```

<a id="sym-2071983"></a>

## asio::detail::associated_executor_impl::get

Source/ThirdParty/asio/1.30.2/asio/associated_executor.hpp, строка 69 · function

```
auto asio::detail::associated_executor_impl::get(const T & t)
```

Возвращает результат t.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–73

```
72 Возвращает t.get_executor()
```

<a id="sym-2071984"></a>

## asio::detail::associated_executor_impl::get

Source/ThirdParty/asio/1.30.2/asio/associated_executor.hpp, строка 75 · function

```
auto asio::detail::associated_executor_impl::get(const T & t,const E &)
```

Возвращает результат t.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–79

```
78 Возвращает t.get_executor()
```

<a id="sym-2071985"></a>

## asio::associated_executor::get

Source/ThirdParty/asio/1.30.2/asio/associated_executor.hpp, строка 129 · prototype

```
decltype(auto) asio::associated_executor::get(const T & t)
```

Комментарий исходника

```
If @c T has a nested type @c executor_type, returns
<tt>t.get_executor()</tt>. Otherwise returns @c type().
```

<a id="sym-2071986"></a>

## asio::associated_executor::get

Source/ThirdParty/asio/1.30.2/asio/associated_executor.hpp, строка 133 · prototype

```
decltype(auto) asio::associated_executor::get(const T & t,const Executor & ex)
```

Комментарий исходника

```
If @c T has a nested type @c executor_type, returns
<tt>t.get_executor()</tt>. Otherwise returns @c ex.
```

<a id="sym-2071987"></a>

## asio::get_associated_executor

Source/ThirdParty/asio/1.30.2/asio/associated_executor.hpp, строка 143 · function

```
ASIO_NODISCARD typename associated_executor<T>::type asio::get_associated_executor(const T & t)
```

AST · строки 143–146

```
145 Возвращает associated_executor<T>::get(t)
```

<a id="sym-2071988"></a>

## asio::get_associated_executor

Source/ThirdParty/asio/1.30.2/asio/associated_executor.hpp, строка 153 · function

```
ASIO_NODISCARD auto asio::get_associated_executor(const T & t,const Executor & ex,constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>=0)
```

AST · строки 153–161

```
160 Возвращает associated_executor<T, Executor>::get(t, ex)
```

<a id="sym-2071989"></a>

## asio::get_associated_executor

Source/ThirdParty/asio/1.30.2/asio/associated_executor.hpp, строка 171 · function

```
ASIO_NODISCARD typename associated_executor<T,typename ExecutionContext::executor_type>::type asio::get_associated_executor(const T & t,ExecutionContext & ctx,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 171–177

```
175 Возвращает associated_executor<T, typename ExecutionContext::executor_type>::get(t, ctx.get_executor())
```

<a id="sym-2071990"></a>

## asio::associated_executor::get

Source/ThirdParty/asio/1.30.2/asio/associated_executor.hpp, строка 217 · function

```
type asio::associated_executor::get(reference_wrapper<T> t)
```

AST · строки 217–220

```
219 Возвращает associated_executor<T, Executor>::get(t.get())
```

<a id="sym-2071991"></a>

## asio::associated_executor::get

Source/ThirdParty/asio/1.30.2/asio/associated_executor.hpp, строка 224 · function

```
auto asio::associated_executor::get(reference_wrapper<T> t,const Executor & ex)
```

AST · строки 224–228

```
227 Возвращает associated_executor<T, Executor>::get(t.get(), ex)
```

<a id="sym-2071992"></a>

## asio::detail::default_immediate_executor::get

Source/ThirdParty/asio/1.30.2/asio/associated_immediate_executor.hpp, строка 54 · function

```
type asio::detail::default_immediate_executor::get(const E & e)
```

Возвращает результат asio::require с аргументами e, execution::blocking.never. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает asio::require(e, execution::blocking.never)
```

<a id="sym-2071993"></a>

## asio::detail::default_immediate_executor::type::type

Source/ThirdParty/asio/1.30.2/asio/associated_immediate_executor.hpp, строка 73 · function

```
asio::detail::default_immediate_executor::type::type(const Executor1 & e,constraint_t<conditional_t<!is_same<Executor1,type>::value,is_convertible<Executor1,E>,false_type>::value>=0)
```

AST · строки 73–83

```
81 Инициализирует — : E(e)
82 Пустое тело функции.
```

<a id="sym-2071994"></a>

## asio::detail::default_immediate_executor::type::type

Source/ThirdParty/asio/1.30.2/asio/associated_immediate_executor.hpp, строка 85 · function

```
asio::detail::default_immediate_executor::type::type(const type & other)
```

AST · строки 85–88

```
86 Инициализирует — : E(static_cast<const E&>(other))
87 Пустое тело функции.
```

<a id="sym-2071995"></a>

## asio::detail::default_immediate_executor::type::type

Source/ThirdParty/asio/1.30.2/asio/associated_immediate_executor.hpp, строка 90 · function

```
asio::detail::default_immediate_executor::type::type(type && other)
```

AST · строки 90–93

```
91 Инициализирует — : E(static_cast<E&&>(other))
92 Пустое тело функции.
```

<a id="sym-2071996"></a>

## asio::detail::default_immediate_executor::type::dispatch

Source/ThirdParty/asio/1.30.2/asio/associated_immediate_executor.hpp, строка 96 · function

```
void asio::detail::default_immediate_executor::type::dispatch(Function && f,const Allocator & a) const
```

AST · строки 96–99

```
98 Вызывает this->post(static_cast<Function&&>(f), a)
```

<a id="sym-2071997"></a>

## asio::detail::default_immediate_executor::operator ==

Source/ThirdParty/asio/1.30.2/asio/associated_immediate_executor.hpp, строка 101 · function

```
bool asio::detail::default_immediate_executor::operator ==(const type & a,const type & b)
```

AST · строки 101–104

```
103 Возвращает static_cast<const E&>(a) == static_cast<const E&>(b)
```

<a id="sym-2071998"></a>

## asio::detail::default_immediate_executor::operator !=

Source/ThirdParty/asio/1.30.2/asio/associated_immediate_executor.hpp, строка 106 · function

```
bool asio::detail::default_immediate_executor::operator !=(const type & a,const type & b)
```

AST · строки 106–109

```
108 Возвращает static_cast<const E&>(a) != static_cast<const E&>(b)
```

<a id="sym-2071999"></a>

## asio::detail::default_immediate_executor::get

Source/ThirdParty/asio/1.30.2/asio/associated_immediate_executor.hpp, строка 112 · function

```
type asio::detail::default_immediate_executor::get(const E & e)
```

Возвращает результат type с аргументами e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает type(e)
```

<a id="sym-2072000"></a>

## asio::detail::associated_immediate_executor_impl::get

Source/ThirdParty/asio/1.30.2/asio/associated_immediate_executor.hpp, строка 125 · function

```
auto asio::detail::associated_immediate_executor_impl::get(const T &,const E & e)
```

AST · строки 125–129

```
128 Возвращает default_immediate_executor<E>::get(e)
```

