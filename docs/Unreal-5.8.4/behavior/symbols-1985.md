# Записи 1984001–1985000

[По модулям](README.md) · [Предыдущий том](symbols-1984.md) · [Следующий том](symbols-1986.md)

<a id="sym-1984001"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 474 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1984002"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 477 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1984003"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 480 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1984004"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 483 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1984005"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 486 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1984006"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 489 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1984007"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 492 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1984008"></a>

## webrtc::RTCNonStandardStatsMember::RTCNonStandardStatsMember

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 501 · function

```
webrtc::RTCNonStandardStatsMember::RTCNonStandardStatsMember(const char * name)
```

AST · строки 501–502

```
502 Инициализирует — : RTCStatsMember<T>(name)
502 Пустое тело функции.
```

<a id="sym-1984009"></a>

## webrtc::RTCNonStandardStatsMember::RTCNonStandardStatsMember

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 503 · function

```
webrtc::RTCNonStandardStatsMember::RTCNonStandardStatsMember(const char * name,std::initializer_list<NonStandardGroupId> group_ids)
```

AST · строки 503–505

```
505 Инициализирует — : RTCStatsMember<T>(name), group_ids_(group_ids)
505 Пустое тело функции.
```

<a id="sym-1984010"></a>

## webrtc::RTCNonStandardStatsMember::RTCNonStandardStatsMember

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 506 · function

```
webrtc::RTCNonStandardStatsMember::RTCNonStandardStatsMember(const char * name,const T & value)
```

AST · строки 506–507

```
507 Инициализирует — : RTCStatsMember<T>(name, value)
507 Пустое тело функции.
```

<a id="sym-1984011"></a>

## webrtc::RTCNonStandardStatsMember::RTCNonStandardStatsMember

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 508 · function

```
webrtc::RTCNonStandardStatsMember::RTCNonStandardStatsMember(const char * name,T && value)
```

AST · строки 508–509

```
509 Инициализирует — : RTCStatsMember<T>(name, std::move(value))
509 Пустое тело функции.
```

<a id="sym-1984012"></a>

## webrtc::RTCNonStandardStatsMember::RTCNonStandardStatsMember

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 510 · function

```
webrtc::RTCNonStandardStatsMember::RTCNonStandardStatsMember(const RTCNonStandardStatsMember<T> & other)
```

AST · строки 510–511

```
511 Инициализирует — : RTCStatsMember<T>(other), group_ids_(other.group_ids_)
511 Пустое тело функции.
```

<a id="sym-1984013"></a>

## webrtc::RTCNonStandardStatsMember::RTCNonStandardStatsMember

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 512 · function

```
webrtc::RTCNonStandardStatsMember::RTCNonStandardStatsMember(RTCNonStandardStatsMember<T> && other)
```

AST · строки 512–514

```
513 Инициализирует — : RTCStatsMember<T>(std::move(other)), group_ids_(std::move(other.group_ids_))
514 Пустое тело функции.
```

<a id="sym-1984014"></a>

## webrtc::RTCNonStandardStatsMember::is_standardized

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 516 · function

```
bool webrtc::RTCNonStandardStatsMember::is_standardized() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 516–516

```
516 Возвращает false
```

<a id="sym-1984015"></a>

## webrtc::RTCNonStandardStatsMember::group_ids

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 518 · function

```
std::vector<NonStandardGroupId> webrtc::RTCNonStandardStatsMember::group_ids() const
```

AST · строки 518–520

```
519 Возвращает group_ids_
```

<a id="sym-1984016"></a>

## webrtc::RTCNonStandardStatsMember::operator =

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 522 · function

```
T & webrtc::RTCNonStandardStatsMember::operator =(const T & value)
```

Границы Ctags · строки 522–522

```
522 Возвращает RTCStatsMember<T>::operator=(value)
```

<a id="sym-1984017"></a>

## webrtc::RTCNonStandardStatsMember::operator =

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 523 · function

```
T & webrtc::RTCNonStandardStatsMember::operator =(const T && value)
```

Границы Ctags · строки 523–525

```
524 Возвращает RTCStatsMember<T>::operator=(std::move(value))
```

<a id="sym-1984018"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 531 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1984019"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 533 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1984020"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 535 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1984021"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 537 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1984022"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 539 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1984023"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 541 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1984024"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 543 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1984025"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 545 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1984026"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 547 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1984027"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 549 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1984028"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 551 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1984029"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 553 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1984030"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 555 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1984031"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 557 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1984032"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 559 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1984033"></a>

## webrtc::RTC_EXPORT_TEMPLATE_DECLARE

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats.h, строка 561 · prototype

```
meta:class webrtc::RTC_EXPORT_TEMPLATE_DECLARE(RTC_EXPORT)
```

[Одноимённые определения макроса](macros.md#macro-1750)

<a id="sym-1984034"></a>

## webrtc::RTCStatsCollectorCallback::~RTCStatsCollectorCallback

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_collector_callback.h, строка 22 · prototype

```
webrtc::RTCStatsCollectorCallback::~RTCStatsCollectorCallback()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984035"></a>

## webrtc::RTCStatsCollectorCallback::OnStatsDelivered

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_collector_callback.h, строка 24 · prototype

```
void webrtc::RTCStatsCollectorCallback::OnStatsDelivered(const rtc::scoped_refptr<const RTCStatsReport> & report)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984036"></a>

## webrtc::RTCStatsReport::ConstIterator::ConstIterator

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 43 · prototype

```
webrtc::RTCStatsReport::ConstIterator::ConstIterator(ConstIterator && other)
```

Вхождение вызова · строки 43–43

```
43 В теле другой функции вызывается ConstIterator(ConstIterator&& other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1984037"></a>

## webrtc::RTCStatsReport::ConstIterator::~ConstIterator

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 44 · prototype

```
webrtc::RTCStatsReport::ConstIterator::~ConstIterator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984038"></a>

## webrtc::RTCStatsReport::ConstIterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 46 · prototype

```
ConstIterator & webrtc::RTCStatsReport::ConstIterator::operator ++()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984039"></a>

## webrtc::RTCStatsReport::ConstIterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 47 · prototype

```
ConstIterator & webrtc::RTCStatsReport::ConstIterator::operator ++(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984040"></a>

## webrtc::RTCStatsReport::ConstIterator::operator *

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 48 · prototype

```
const RTCStats & webrtc::RTCStatsReport::ConstIterator::operator *() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984041"></a>

## webrtc::RTCStatsReport::ConstIterator::operator ->

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 49 · prototype

```
const RTCStats * webrtc::RTCStatsReport::ConstIterator::operator ->() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984042"></a>

## webrtc::RTCStatsReport::ConstIterator::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 50 · prototype

```
bool webrtc::RTCStatsReport::ConstIterator::operator ==(const ConstIterator & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984043"></a>

## webrtc::RTCStatsReport::ConstIterator::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 51 · prototype

```
bool webrtc::RTCStatsReport::ConstIterator::operator !=(const ConstIterator & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984044"></a>

## webrtc::RTCStatsReport::ConstIterator::ConstIterator

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 55 · prototype

```
webrtc::RTCStatsReport::ConstIterator::ConstIterator(const rtc::scoped_refptr<const RTCStatsReport> & report,StatsMap::const_iterator it)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984045"></a>

## webrtc::RTCStatsReport::Create

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 66 · prototype

```
rtc::scoped_refptr<RTCStatsReport> webrtc::RTCStatsReport::Create(int64_t timestamp_us=0)
```

Комментарий исходника

```
TODO(bugs.webrtc.org/13756): deprecate this in favor of Timestamp.
TODO(hbos): Remove "= 0" once downstream has been updated to call with a
parameter.
```

<a id="sym-1984046"></a>

## webrtc::RTCStatsReport::Create

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 67 · prototype

```
rtc::scoped_refptr<RTCStatsReport> webrtc::RTCStatsReport::Create(Timestamp timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984047"></a>

## webrtc::RTCStatsReport::RTCStatsReport

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 70 · prototype

```
webrtc::RTCStatsReport::RTCStatsReport(int64_t timestamp_us)
```

Комментарий исходника

```
TODO(bugs.webrtc.org/13756): deprecate this in favor of Timestamp.
```

<a id="sym-1984048"></a>

## webrtc::RTCStatsReport::RTCStatsReport

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 71 · prototype

```
webrtc::RTCStatsReport::RTCStatsReport(Timestamp timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984049"></a>

## webrtc::RTCStatsReport::RTCStatsReport

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 73 · prototype

```
webrtc::RTCStatsReport::RTCStatsReport(const RTCStatsReport & other)
```

Явное объявление · строки 73–73

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1984050"></a>

## webrtc::RTCStatsReport::Copy

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 74 · prototype

```
rtc::scoped_refptr<RTCStatsReport> webrtc::RTCStatsReport::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984051"></a>

## webrtc::RTCStatsReport::timestamp_us

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 76 · function

```
int64_t webrtc::RTCStatsReport::timestamp_us() const
```

Возвращает результат timestamp_.us_or с аргументами -1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает timestamp_.us_or(-1)
```

<a id="sym-1984052"></a>

## webrtc::RTCStatsReport::timestamp

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 77 · function

```
Timestamp webrtc::RTCStatsReport::timestamp() const
```

AST · строки 77–77

```
77 Возвращает timestamp_
```

<a id="sym-1984053"></a>

## webrtc::RTCStatsReport::AddStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 78 · prototype

```
void webrtc::RTCStatsReport::AddStats(std::unique_ptr<const RTCStats> stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984054"></a>

## webrtc::RTCStatsReport::TryAddStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 82 · function

```
T * webrtc::RTCStatsReport::TryAddStats(std::unique_ptr<T> stats)
```

AST · строки 82–90

```
83 Объявляет — T* stats_ptr = stats.get();
84 Если (!stats_ .insert(std::make_pair(std::string(stats->id()), std::move(stats))) .second)
87   Возвращает nullptr
89 Возвращает stats_ptr
```

<a id="sym-1984055"></a>

## webrtc::RTCStatsReport::Get

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 91 · prototype

```
const RTCStats * webrtc::RTCStatsReport::Get(const std::string & id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984056"></a>

## webrtc::RTCStatsReport::size

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 92 · function

```
size_t webrtc::RTCStatsReport::size() const
```

Возвращает результат stats_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает stats_.size()
```

<a id="sym-1984057"></a>

## webrtc::RTCStatsReport::GetAs

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 99 · function

```
const T * webrtc::RTCStatsReport::GetAs(const std::string & id) const
```

AST · строки 99–105

```
100 Объявляет — const RTCStats* stats = Get(id);
101 Если (!stats || stats->type() != T::kType)
102   Возвращает nullptr
104 Возвращает &stats->cast_to<const T>()
```

<a id="sym-1984058"></a>

## webrtc::RTCStatsReport::Take

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 109 · prototype

```
std::unique_ptr<const RTCStats> webrtc::RTCStatsReport::Take(const std::string & id)
```

Комментарий исходника

```
Removes the stats object from the report, returning ownership of it or null
if there is no object with `id`.
```

<a id="sym-1984059"></a>

## webrtc::RTCStatsReport::TakeMembersFrom

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 111 · prototype

```
void webrtc::RTCStatsReport::TakeMembersFrom(rtc::scoped_refptr<RTCStatsReport> other)
```

Комментарий исходника

```
Takes ownership of all the stats in `other`, leaving it empty.
```

<a id="sym-1984060"></a>

## webrtc::RTCStatsReport::begin

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 114 · prototype

```
ConstIterator webrtc::RTCStatsReport::begin() const
```

Комментарий исходника

```
Stats iterators. Stats are ordered lexicographically on `RTCStats::id`.
```

<a id="sym-1984061"></a>

## webrtc::RTCStatsReport::end

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 115 · prototype

```
ConstIterator webrtc::RTCStatsReport::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984062"></a>

## webrtc::RTCStatsReport::GetStatsOfType

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 120 · function

```
std::vector<const T * > webrtc::RTCStatsReport::GetStatsOfType() const
```

AST · строки 120–127

```
121 Объявляет — std::vector<const T*> stats_of_type;
122 Перебор — for (const RTCStats& stats : *this)
123   Если (stats.type() == T::kType)
124     Вызывает stats_of_type.push_back(&stats.cast_to<const T>())
126 Возвращает stats_of_type
```

<a id="sym-1984063"></a>

## webrtc::RTCStatsReport::ToJson

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 131 · prototype

```
std::string webrtc::RTCStatsReport::ToJson() const
```

Комментарий исходника

```
Creates a JSON readable string representation of the report,
listing all of its stats objects.
```

<a id="sym-1984064"></a>

## webrtc::RTCStatsReport::~RTCStatsReport

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtc_stats_report.h, строка 135 · prototype

```
webrtc::RTCStatsReport::~RTCStatsReport()
```

Явное объявление · строки 135–135

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984065"></a>

## webrtc::RTCCertificateStats::WEBRTC_RTCSTATS_DECL

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 121 · prototype

```
webrtc::RTCCertificateStats::WEBRTC_RTCSTATS_DECL()
```

[Одноимённые определения макроса](macros.md#macro-2034)

<a id="sym-1984066"></a>

## webrtc::RTCCertificateStats::RTCCertificateStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 123 · prototype

```
webrtc::RTCCertificateStats::RTCCertificateStats(const std::string & id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984067"></a>

## webrtc::RTCCertificateStats::RTCCertificateStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 124 · prototype

```
webrtc::RTCCertificateStats::RTCCertificateStats(std::string && id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984068"></a>

## webrtc::RTCCertificateStats::RTCCertificateStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 125 · prototype

```
webrtc::RTCCertificateStats::RTCCertificateStats(const RTCCertificateStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984069"></a>

## webrtc::RTCCodecStats::WEBRTC_RTCSTATS_DECL

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 151 · prototype

```
webrtc::RTCCodecStats::WEBRTC_RTCSTATS_DECL()
```

[Одноимённые определения макроса](macros.md#macro-2034)

<a id="sym-1984070"></a>

## webrtc::RTCCodecStats::RTCCodecStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 153 · prototype

```
webrtc::RTCCodecStats::RTCCodecStats(const std::string & id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984071"></a>

## webrtc::RTCCodecStats::RTCCodecStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 154 · prototype

```
webrtc::RTCCodecStats::RTCCodecStats(std::string && id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984072"></a>

## webrtc::RTCCodecStats::RTCCodecStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 155 · prototype

```
webrtc::RTCCodecStats::RTCCodecStats(const RTCCodecStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984073"></a>

## webrtc::RTCDataChannelStats::WEBRTC_RTCSTATS_DECL

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 169 · prototype

```
webrtc::RTCDataChannelStats::WEBRTC_RTCSTATS_DECL()
```

[Одноимённые определения макроса](macros.md#macro-2034)

<a id="sym-1984074"></a>

## webrtc::RTCDataChannelStats::RTCDataChannelStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 171 · prototype

```
webrtc::RTCDataChannelStats::RTCDataChannelStats(const std::string & id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984075"></a>

## webrtc::RTCDataChannelStats::RTCDataChannelStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 172 · prototype

```
webrtc::RTCDataChannelStats::RTCDataChannelStats(std::string && id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984076"></a>

## webrtc::RTCDataChannelStats::RTCDataChannelStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 173 · prototype

```
webrtc::RTCDataChannelStats::RTCDataChannelStats(const RTCDataChannelStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984077"></a>

## webrtc::RTCIceCandidatePairStats::WEBRTC_RTCSTATS_DECL

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 190 · prototype

```
webrtc::RTCIceCandidatePairStats::WEBRTC_RTCSTATS_DECL()
```

[Одноимённые определения макроса](macros.md#macro-2034)

<a id="sym-1984078"></a>

## webrtc::RTCIceCandidatePairStats::RTCIceCandidatePairStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 192 · prototype

```
webrtc::RTCIceCandidatePairStats::RTCIceCandidatePairStats(const std::string & id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984079"></a>

## webrtc::RTCIceCandidatePairStats::RTCIceCandidatePairStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 193 · prototype

```
webrtc::RTCIceCandidatePairStats::RTCIceCandidatePairStats(std::string && id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984080"></a>

## webrtc::RTCIceCandidatePairStats::RTCIceCandidatePairStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 194 · prototype

```
webrtc::RTCIceCandidatePairStats::RTCIceCandidatePairStats(const RTCIceCandidatePairStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984081"></a>

## webrtc::RTCIceCandidateStats::WEBRTC_RTCSTATS_DECL

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 232 · prototype

```
webrtc::RTCIceCandidateStats::WEBRTC_RTCSTATS_DECL()
```

[Одноимённые определения макроса](macros.md#macro-2034)

<a id="sym-1984082"></a>

## webrtc::RTCIceCandidateStats::RTCIceCandidateStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 234 · prototype

```
webrtc::RTCIceCandidateStats::RTCIceCandidateStats(const RTCIceCandidateStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984083"></a>

## webrtc::RTCIceCandidateStats::RTCIceCandidateStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 261 · prototype

```
webrtc::RTCIceCandidateStats::RTCIceCandidateStats(const std::string & id,int64_t timestamp_us,bool is_remote)
```

Вхождение вызова · строки 261–263

```
261 В теле другой функции вызывается RTCIceCandidateStats(const std::string& id, int64_t timestamp_us, bool is_remote). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1984084"></a>

## webrtc::RTCIceCandidateStats::RTCIceCandidateStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 264 · prototype

```
webrtc::RTCIceCandidateStats::RTCIceCandidateStats(std::string && id,int64_t timestamp_us,bool is_remote)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984085"></a>

## webrtc::RTCLocalIceCandidateStats::RTCLocalIceCandidateStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 275 · prototype

```
webrtc::RTCLocalIceCandidateStats::RTCLocalIceCandidateStats(const std::string & id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984086"></a>

## webrtc::RTCLocalIceCandidateStats::RTCLocalIceCandidateStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 276 · prototype

```
webrtc::RTCLocalIceCandidateStats::RTCLocalIceCandidateStats(std::string && id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984087"></a>

## webrtc::RTCLocalIceCandidateStats::copy

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 277 · prototype

```
std::unique_ptr<RTCStats> webrtc::RTCLocalIceCandidateStats::copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984088"></a>

## webrtc::RTCLocalIceCandidateStats::type

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 278 · prototype

```
const char * webrtc::RTCLocalIceCandidateStats::type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984089"></a>

## webrtc::RTCRemoteIceCandidateStats::RTCRemoteIceCandidateStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 285 · prototype

```
webrtc::RTCRemoteIceCandidateStats::RTCRemoteIceCandidateStats(const std::string & id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984090"></a>

## webrtc::RTCRemoteIceCandidateStats::RTCRemoteIceCandidateStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 286 · prototype

```
webrtc::RTCRemoteIceCandidateStats::RTCRemoteIceCandidateStats(std::string && id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984091"></a>

## webrtc::RTCRemoteIceCandidateStats::copy

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 287 · prototype

```
std::unique_ptr<RTCStats> webrtc::RTCRemoteIceCandidateStats::copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984092"></a>

## webrtc::RTCRemoteIceCandidateStats::type

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 288 · prototype

```
const char * webrtc::RTCRemoteIceCandidateStats::type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984093"></a>

## webrtc::DEPRECATED_RTCMediaStreamStats::WEBRTC_RTCSTATS_DECL

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 294 · prototype

```
webrtc::DEPRECATED_RTCMediaStreamStats::WEBRTC_RTCSTATS_DECL()
```

[Одноимённые определения макроса](macros.md#macro-2034)

<a id="sym-1984094"></a>

## webrtc::DEPRECATED_RTCMediaStreamStats::DEPRECATED_RTCMediaStreamStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 296 · prototype

```
webrtc::DEPRECATED_RTCMediaStreamStats::DEPRECATED_RTCMediaStreamStats(const std::string & id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984095"></a>

## webrtc::DEPRECATED_RTCMediaStreamStats::DEPRECATED_RTCMediaStreamStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 297 · prototype

```
webrtc::DEPRECATED_RTCMediaStreamStats::DEPRECATED_RTCMediaStreamStats(std::string && id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984096"></a>

## webrtc::DEPRECATED_RTCMediaStreamStats::DEPRECATED_RTCMediaStreamStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 298 · prototype

```
webrtc::DEPRECATED_RTCMediaStreamStats::DEPRECATED_RTCMediaStreamStats(const DEPRECATED_RTCMediaStreamStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984097"></a>

## webrtc::DEPRECATED_RTCMediaStreamTrackStats::WEBRTC_RTCSTATS_DECL

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 310 · prototype

```
webrtc::DEPRECATED_RTCMediaStreamTrackStats::WEBRTC_RTCSTATS_DECL()
```

[Одноимённые определения макроса](macros.md#macro-2034)

<a id="sym-1984098"></a>

## webrtc::DEPRECATED_RTCMediaStreamTrackStats::DEPRECATED_RTCMediaStreamTrackStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 312 · prototype

```
webrtc::DEPRECATED_RTCMediaStreamTrackStats::DEPRECATED_RTCMediaStreamTrackStats(const std::string & id,int64_t timestamp_us,const char * kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984099"></a>

## webrtc::DEPRECATED_RTCMediaStreamTrackStats::DEPRECATED_RTCMediaStreamTrackStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 315 · prototype

```
webrtc::DEPRECATED_RTCMediaStreamTrackStats::DEPRECATED_RTCMediaStreamTrackStats(std::string && id,int64_t timestamp_us,const char * kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984100"></a>

## webrtc::DEPRECATED_RTCMediaStreamTrackStats::DEPRECATED_RTCMediaStreamTrackStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 318 · prototype

```
webrtc::DEPRECATED_RTCMediaStreamTrackStats::DEPRECATED_RTCMediaStreamTrackStats(const DEPRECATED_RTCMediaStreamTrackStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984101"></a>

## webrtc::RTCPeerConnectionStats::WEBRTC_RTCSTATS_DECL

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 359 · prototype

```
webrtc::RTCPeerConnectionStats::WEBRTC_RTCSTATS_DECL()
```

[Одноимённые определения макроса](macros.md#macro-2034)

<a id="sym-1984102"></a>

## webrtc::RTCPeerConnectionStats::RTCPeerConnectionStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 361 · prototype

```
webrtc::RTCPeerConnectionStats::RTCPeerConnectionStats(const std::string & id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984103"></a>

## webrtc::RTCPeerConnectionStats::RTCPeerConnectionStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 362 · prototype

```
webrtc::RTCPeerConnectionStats::RTCPeerConnectionStats(std::string && id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984104"></a>

## webrtc::RTCPeerConnectionStats::RTCPeerConnectionStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 363 · prototype

```
webrtc::RTCPeerConnectionStats::RTCPeerConnectionStats(const RTCPeerConnectionStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984105"></a>

## webrtc::RTCRTPStreamStats::WEBRTC_RTCSTATS_DECL

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 373 · prototype

```
webrtc::RTCRTPStreamStats::WEBRTC_RTCSTATS_DECL()
```

[Одноимённые определения макроса](macros.md#macro-2034)

<a id="sym-1984106"></a>

## webrtc::RTCRTPStreamStats::RTCRTPStreamStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 375 · prototype

```
webrtc::RTCRTPStreamStats::RTCRTPStreamStats(const RTCRTPStreamStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984107"></a>

## webrtc::RTCRTPStreamStats::RTCRTPStreamStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 389 · prototype

```
webrtc::RTCRTPStreamStats::RTCRTPStreamStats(const std::string & id,int64_t timestamp_us)
```

Вхождение вызова · строки 389–389

```
389 В теле другой функции вызывается RTCRTPStreamStats(const std::string& id, int64_t timestamp_us). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1984108"></a>

## webrtc::RTCRTPStreamStats::RTCRTPStreamStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 390 · prototype

```
webrtc::RTCRTPStreamStats::RTCRTPStreamStats(std::string && id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984109"></a>

## webrtc::RTCReceivedRtpStreamStats::WEBRTC_RTCSTATS_DECL

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 396 · prototype

```
webrtc::RTCReceivedRtpStreamStats::WEBRTC_RTCSTATS_DECL()
```

[Одноимённые определения макроса](macros.md#macro-2034)

<a id="sym-1984110"></a>

## webrtc::RTCReceivedRtpStreamStats::RTCReceivedRtpStreamStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 398 · prototype

```
webrtc::RTCReceivedRtpStreamStats::RTCReceivedRtpStreamStats(const RTCReceivedRtpStreamStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984111"></a>

## webrtc::RTCReceivedRtpStreamStats::RTCReceivedRtpStreamStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 405 · prototype

```
webrtc::RTCReceivedRtpStreamStats::RTCReceivedRtpStreamStats(const std::string && id,int64_t timestamp_us)
```

Вхождение вызова · строки 405–405

```
405 В теле другой функции вызывается RTCReceivedRtpStreamStats(const std::string&& id, int64_t timestamp_us). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1984112"></a>

## webrtc::RTCReceivedRtpStreamStats::RTCReceivedRtpStreamStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 406 · prototype

```
webrtc::RTCReceivedRtpStreamStats::RTCReceivedRtpStreamStats(std::string && id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984113"></a>

## webrtc::RTCSentRtpStreamStats::WEBRTC_RTCSTATS_DECL

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 412 · prototype

```
webrtc::RTCSentRtpStreamStats::WEBRTC_RTCSTATS_DECL()
```

[Одноимённые определения макроса](macros.md#macro-2034)

<a id="sym-1984114"></a>

## webrtc::RTCSentRtpStreamStats::RTCSentRtpStreamStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 414 · prototype

```
webrtc::RTCSentRtpStreamStats::RTCSentRtpStreamStats(const RTCSentRtpStreamStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984115"></a>

## webrtc::RTCSentRtpStreamStats::RTCSentRtpStreamStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 421 · prototype

```
webrtc::RTCSentRtpStreamStats::RTCSentRtpStreamStats(const std::string && id,int64_t timestamp_us)
```

Вхождение вызова · строки 421–421

```
421 В теле другой функции вызывается RTCSentRtpStreamStats(const std::string&& id, int64_t timestamp_us). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1984116"></a>

## webrtc::RTCSentRtpStreamStats::RTCSentRtpStreamStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 422 · prototype

```
webrtc::RTCSentRtpStreamStats::RTCSentRtpStreamStats(std::string && id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984117"></a>

## webrtc::RTCInboundRTPStreamStats::WEBRTC_RTCSTATS_DECL

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 429 · prototype

```
webrtc::RTCInboundRTPStreamStats::WEBRTC_RTCSTATS_DECL()
```

[Одноимённые определения макроса](macros.md#macro-2034)

<a id="sym-1984118"></a>

## webrtc::RTCInboundRTPStreamStats::RTCInboundRTPStreamStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 431 · prototype

```
webrtc::RTCInboundRTPStreamStats::RTCInboundRTPStreamStats(const std::string & id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984119"></a>

## webrtc::RTCInboundRTPStreamStats::RTCInboundRTPStreamStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 432 · prototype

```
webrtc::RTCInboundRTPStreamStats::RTCInboundRTPStreamStats(std::string && id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984120"></a>

## webrtc::RTCInboundRTPStreamStats::RTCInboundRTPStreamStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 433 · prototype

```
webrtc::RTCInboundRTPStreamStats::RTCInboundRTPStreamStats(const RTCInboundRTPStreamStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984121"></a>

## webrtc::RTCOutboundRTPStreamStats::WEBRTC_RTCSTATS_DECL

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 517 · prototype

```
webrtc::RTCOutboundRTPStreamStats::WEBRTC_RTCSTATS_DECL()
```

[Одноимённые определения макроса](macros.md#macro-2034)

<a id="sym-1984122"></a>

## webrtc::RTCOutboundRTPStreamStats::RTCOutboundRTPStreamStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 519 · prototype

```
webrtc::RTCOutboundRTPStreamStats::RTCOutboundRTPStreamStats(const std::string & id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984123"></a>

## webrtc::RTCOutboundRTPStreamStats::RTCOutboundRTPStreamStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 520 · prototype

```
webrtc::RTCOutboundRTPStreamStats::RTCOutboundRTPStreamStats(std::string && id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984124"></a>

## webrtc::RTCOutboundRTPStreamStats::RTCOutboundRTPStreamStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 521 · prototype

```
webrtc::RTCOutboundRTPStreamStats::RTCOutboundRTPStreamStats(const RTCOutboundRTPStreamStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984125"></a>

## webrtc::RTCRemoteInboundRtpStreamStats::WEBRTC_RTCSTATS_DECL

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 571 · prototype

```
webrtc::RTCRemoteInboundRtpStreamStats::WEBRTC_RTCSTATS_DECL()
```

[Одноимённые определения макроса](macros.md#macro-2034)

<a id="sym-1984126"></a>

## webrtc::RTCRemoteInboundRtpStreamStats::RTCRemoteInboundRtpStreamStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 573 · prototype

```
webrtc::RTCRemoteInboundRtpStreamStats::RTCRemoteInboundRtpStreamStats(const std::string & id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984127"></a>

## webrtc::RTCRemoteInboundRtpStreamStats::RTCRemoteInboundRtpStreamStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 574 · prototype

```
webrtc::RTCRemoteInboundRtpStreamStats::RTCRemoteInboundRtpStreamStats(std::string && id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984128"></a>

## webrtc::RTCRemoteInboundRtpStreamStats::RTCRemoteInboundRtpStreamStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 575 · prototype

```
webrtc::RTCRemoteInboundRtpStreamStats::RTCRemoteInboundRtpStreamStats(const RTCRemoteInboundRtpStreamStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984129"></a>

## webrtc::RTCRemoteOutboundRtpStreamStats::WEBRTC_RTCSTATS_DECL

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 589 · prototype

```
webrtc::RTCRemoteOutboundRtpStreamStats::WEBRTC_RTCSTATS_DECL()
```

[Одноимённые определения макроса](macros.md#macro-2034)

<a id="sym-1984130"></a>

## webrtc::RTCRemoteOutboundRtpStreamStats::RTCRemoteOutboundRtpStreamStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 591 · prototype

```
webrtc::RTCRemoteOutboundRtpStreamStats::RTCRemoteOutboundRtpStreamStats(const std::string & id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984131"></a>

## webrtc::RTCRemoteOutboundRtpStreamStats::RTCRemoteOutboundRtpStreamStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 592 · prototype

```
webrtc::RTCRemoteOutboundRtpStreamStats::RTCRemoteOutboundRtpStreamStats(std::string && id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984132"></a>

## webrtc::RTCRemoteOutboundRtpStreamStats::RTCRemoteOutboundRtpStreamStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 593 · prototype

```
webrtc::RTCRemoteOutboundRtpStreamStats::RTCRemoteOutboundRtpStreamStats(const RTCRemoteOutboundRtpStreamStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984133"></a>

## webrtc::RTCMediaSourceStats::WEBRTC_RTCSTATS_DECL

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 607 · prototype

```
webrtc::RTCMediaSourceStats::WEBRTC_RTCSTATS_DECL()
```

[Одноимённые определения макроса](macros.md#macro-2034)

<a id="sym-1984134"></a>

## webrtc::RTCMediaSourceStats::RTCMediaSourceStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 609 · prototype

```
webrtc::RTCMediaSourceStats::RTCMediaSourceStats(const RTCMediaSourceStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984135"></a>

## webrtc::RTCMediaSourceStats::RTCMediaSourceStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 616 · prototype

```
webrtc::RTCMediaSourceStats::RTCMediaSourceStats(const std::string & id,int64_t timestamp_us)
```

Вхождение вызова · строки 616–616

```
616 В теле другой функции вызывается RTCMediaSourceStats(const std::string& id, int64_t timestamp_us). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1984136"></a>

## webrtc::RTCMediaSourceStats::RTCMediaSourceStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 617 · prototype

```
webrtc::RTCMediaSourceStats::RTCMediaSourceStats(std::string && id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984137"></a>

## webrtc::RTCAudioSourceStats::WEBRTC_RTCSTATS_DECL

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 623 · prototype

```
webrtc::RTCAudioSourceStats::WEBRTC_RTCSTATS_DECL()
```

[Одноимённые определения макроса](macros.md#macro-2034)

<a id="sym-1984138"></a>

## webrtc::RTCAudioSourceStats::RTCAudioSourceStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 625 · prototype

```
webrtc::RTCAudioSourceStats::RTCAudioSourceStats(const std::string & id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984139"></a>

## webrtc::RTCAudioSourceStats::RTCAudioSourceStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 626 · prototype

```
webrtc::RTCAudioSourceStats::RTCAudioSourceStats(std::string && id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984140"></a>

## webrtc::RTCAudioSourceStats::RTCAudioSourceStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 627 · prototype

```
webrtc::RTCAudioSourceStats::RTCAudioSourceStats(const RTCAudioSourceStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984141"></a>

## webrtc::RTCVideoSourceStats::WEBRTC_RTCSTATS_DECL

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 640 · prototype

```
webrtc::RTCVideoSourceStats::WEBRTC_RTCSTATS_DECL()
```

[Одноимённые определения макроса](macros.md#macro-2034)

<a id="sym-1984142"></a>

## webrtc::RTCVideoSourceStats::RTCVideoSourceStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 642 · prototype

```
webrtc::RTCVideoSourceStats::RTCVideoSourceStats(const std::string & id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984143"></a>

## webrtc::RTCVideoSourceStats::RTCVideoSourceStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 643 · prototype

```
webrtc::RTCVideoSourceStats::RTCVideoSourceStats(std::string && id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984144"></a>

## webrtc::RTCVideoSourceStats::RTCVideoSourceStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 644 · prototype

```
webrtc::RTCVideoSourceStats::RTCVideoSourceStats(const RTCVideoSourceStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984145"></a>

## webrtc::RTCTransportStats::WEBRTC_RTCSTATS_DECL

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 656 · prototype

```
webrtc::RTCTransportStats::WEBRTC_RTCSTATS_DECL()
```

[Одноимённые определения макроса](macros.md#macro-2034)

<a id="sym-1984146"></a>

## webrtc::RTCTransportStats::RTCTransportStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 658 · prototype

```
webrtc::RTCTransportStats::RTCTransportStats(const std::string & id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984147"></a>

## webrtc::RTCTransportStats::RTCTransportStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 659 · prototype

```
webrtc::RTCTransportStats::RTCTransportStats(std::string && id,int64_t timestamp_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984148"></a>

## webrtc::RTCTransportStats::RTCTransportStats

Source/ThirdParty/WebRTC/5414/Include/api/stats/rtcstats_objects.h, строка 660 · prototype

```
webrtc::RTCTransportStats::RTCTransportStats(const RTCTransportStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984149"></a>

## webrtc::StatsReport::IdBase::type

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 246 · prototype

```
StatsType webrtc::StatsReport::IdBase::type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984150"></a>

## webrtc::StatsReport::IdBase::Equals

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 251 · function

```
bool webrtc::StatsReport::IdBase::Equals(const rtc::scoped_refptr<IdBase> & other) const
```

AST · строки 251–253

```
252 Возвращает Equals(*other.get())
```

<a id="sym-1984151"></a>

## webrtc::StatsReport::IdBase::ToString

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 255 · prototype

```
std::string webrtc::StatsReport::IdBase::ToString() const
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984152"></a>

## webrtc::StatsReport::IdBase::Equals

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 259 · prototype

```
bool webrtc::StatsReport::IdBase::Equals(const IdBase & other) const
```

Комментарий исходника

```
Protected since users of the IdBase type will be using the Id typedef.
```

<a id="sym-1984153"></a>

## webrtc::StatsReport::IdBase::IdBase

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 261 · prototype

```
webrtc::StatsReport::IdBase::IdBase(StatsType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984154"></a>

## webrtc::StatsReport::Value::Value

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 280 · prototype

```
webrtc::StatsReport::Value::Value(StatsValueName name,int64_t value,Type int_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984155"></a>

## webrtc::StatsReport::Value::Value

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 281 · prototype

```
webrtc::StatsReport::Value::Value(StatsValueName name,float f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984156"></a>

## webrtc::StatsReport::Value::Value

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 282 · prototype

```
webrtc::StatsReport::Value::Value(StatsValueName name,const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984157"></a>

## webrtc::StatsReport::Value::Value

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 283 · prototype

```
webrtc::StatsReport::Value::Value(StatsValueName name,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984158"></a>

## webrtc::StatsReport::Value::Value

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 284 · prototype

```
webrtc::StatsReport::Value::Value(StatsValueName name,bool b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984159"></a>

## webrtc::StatsReport::Value::Value

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 285 · prototype

```
webrtc::StatsReport::Value::Value(StatsValueName name,const Id & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984160"></a>

## webrtc::StatsReport::Value::~Value

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 287 · prototype

```
webrtc::StatsReport::Value::~Value()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984161"></a>

## webrtc::StatsReport::Value::Value

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 289 · prototype

```
webrtc::StatsReport::Value::Value(const Value &)
```

Явное объявление · строки 289–289

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1984162"></a>

## webrtc::StatsReport::Value::operator =

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 290 · prototype

```
Value & webrtc::StatsReport::Value::operator =(const Value &)
```

Явное объявление · строки 290–290

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1984163"></a>

## webrtc::StatsReport::Value::AddRef

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 296 · function

```
int webrtc::StatsReport::Value::AddRef() const
```

AST · строки 296–299

```
297 Вызывает RTC_DCHECK_RUN_ON(&thread_checker_)
298 Возвращает ++ref_count_
```

<a id="sym-1984164"></a>

## webrtc::StatsReport::Value::Release

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 300 · function

```
int webrtc::StatsReport::Value::Release() const
```

AST · строки 300–306

```
301 Вызывает RTC_DCHECK_RUN_ON(&thread_checker_)
302 Объявляет — int count = --ref_count_;
303 Если (!count)
304   Операция — delete this
305 Возвращает count
```

<a id="sym-1984165"></a>

## webrtc::StatsReport::Value::Equals

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 311 · prototype

```
bool webrtc::StatsReport::Value::Equals(const Value & other) const
```

Комментарий исходника

```
TODO(tommi): This compares name as well as value...
I think we should only need to compare the value part and
move the name part into a hash map.
```

<a id="sym-1984166"></a>

## webrtc::StatsReport::Value::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 319 · prototype

```
bool webrtc::StatsReport::Value::operator ==(const std::string & value) const
```

Комментарий исходника

```
Comparison operators. Return true iff the current instance is of the
correct type and holds the same value.  No conversion is performed so
a string value of "123" is not equal to an int value of 123 and an int
value of 123 is not equal to a float value of 123.0f.
One exception to this is that types kInt and kInt64 can be compared and
kString and kStaticString too.
```

<a id="sym-1984167"></a>

## webrtc::StatsReport::Value::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 320 · prototype

```
bool webrtc::StatsReport::Value::operator ==(const char * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984168"></a>

## webrtc::StatsReport::Value::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 321 · prototype

```
bool webrtc::StatsReport::Value::operator ==(int64_t value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984169"></a>

## webrtc::StatsReport::Value::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 322 · prototype

```
bool webrtc::StatsReport::Value::operator ==(bool value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984170"></a>

## webrtc::StatsReport::Value::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 323 · prototype

```
bool webrtc::StatsReport::Value::operator ==(float value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984171"></a>

## webrtc::StatsReport::Value::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 324 · prototype

```
bool webrtc::StatsReport::Value::operator ==(const Id & value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984172"></a>

## webrtc::StatsReport::Value::int_val

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 328 · prototype

```
int webrtc::StatsReport::Value::int_val() const
```

Комментарий исходника

```
Getters that allow getting the native value directly.
The caller must know the type beforehand or else hit a check.
```

<a id="sym-1984173"></a>

## webrtc::StatsReport::Value::int64_val

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 329 · prototype

```
int64_t webrtc::StatsReport::Value::int64_val() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984174"></a>

## webrtc::StatsReport::Value::float_val

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 330 · prototype

```
float webrtc::StatsReport::Value::float_val() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984175"></a>

## webrtc::StatsReport::Value::static_string_val

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 331 · prototype

```
const char * webrtc::StatsReport::Value::static_string_val() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984176"></a>

## webrtc::StatsReport::Value::string_val

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 332 · prototype

```
const std::string & webrtc::StatsReport::Value::string_val() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984177"></a>

## webrtc::StatsReport::Value::bool_val

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 333 · prototype

```
bool webrtc::StatsReport::Value::bool_val() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984178"></a>

## webrtc::StatsReport::Value::id_val

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 334 · prototype

```
const Id & webrtc::StatsReport::Value::id_val() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984179"></a>

## webrtc::StatsReport::Value::display_name

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 337 · prototype

```
const char * webrtc::StatsReport::Value::display_name() const
```

Комментарий исходника

```
Returns the string representation of `name`.
```

<a id="sym-1984180"></a>

## webrtc::StatsReport::Value::ToString

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 340 · prototype

```
std::string webrtc::StatsReport::Value::ToString() const
```

Комментарий исходника

```
Converts the native value to a string representation of the value.
```

<a id="sym-1984181"></a>

## webrtc::StatsReport::Value::type

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 342 · function

```
Type webrtc::StatsReport::Value::type() const
```

AST · строки 342–342

```
342 Возвращает type_
```

<a id="sym-1984182"></a>

## webrtc::StatsReport::Value::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 349 · prototype

```
int ref_count_ webrtc::StatsReport::Value::RTC_GUARDED_BY(thread_checker_)
```

Явное объявление · строки 349–349

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984183"></a>

## webrtc::StatsReport::StatsReport

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 368 · prototype

```
webrtc::StatsReport::StatsReport(const Id & id)
```

Комментарий исходника

```
Ownership of `id` is passed to `this`.
```

<a id="sym-1984184"></a>

## webrtc::StatsReport::~StatsReport

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 369 · prototype

```
webrtc::StatsReport::~StatsReport()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984185"></a>

## webrtc::StatsReport::StatsReport

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 371 · prototype

```
webrtc::StatsReport::StatsReport(const StatsReport &)
```

Явное объявление · строки 371–371

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1984186"></a>

## webrtc::StatsReport::operator =

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 372 · prototype

```
StatsReport & webrtc::StatsReport::operator =(const StatsReport &)
```

Явное объявление · строки 372–372

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1984187"></a>

## webrtc::StatsReport::NewBandwidthEstimationId

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 375 · prototype

```
Id webrtc::StatsReport::NewBandwidthEstimationId()
```

Комментарий исходника

```
Factory functions for various types of stats IDs.
```

<a id="sym-1984188"></a>

## webrtc::StatsReport::NewTypedId

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 376 · prototype

```
Id webrtc::StatsReport::NewTypedId(StatsType type,const std::string & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984189"></a>

## webrtc::StatsReport::NewTypedIntId

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 377 · prototype

```
Id webrtc::StatsReport::NewTypedIntId(StatsType type,int id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984190"></a>

## webrtc::StatsReport::NewIdWithDirection

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 378 · prototype

```
Id webrtc::StatsReport::NewIdWithDirection(StatsType type,const std::string & id,Direction direction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984191"></a>

## webrtc::StatsReport::NewCandidateId

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 381 · prototype

```
Id webrtc::StatsReport::NewCandidateId(bool local,const std::string & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984192"></a>

## webrtc::StatsReport::NewComponentId

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 382 · prototype

```
Id webrtc::StatsReport::NewComponentId(const std::string & content_name,int component)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984193"></a>

## webrtc::StatsReport::NewCandidatePairId

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 383 · prototype

```
Id webrtc::StatsReport::NewCandidatePairId(const std::string & content_name,int component,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984194"></a>

## webrtc::StatsReport::id

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 387 · function

```
const Id & webrtc::StatsReport::id() const
```

Границы Ctags · строки 387–387

```
387 Возвращает id_
```

<a id="sym-1984195"></a>

## webrtc::StatsReport::type

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 388 · function

```
StatsType webrtc::StatsReport::type() const
```

Возвращает результат id_->type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–388

```
388 Возвращает id_->type()
```

<a id="sym-1984196"></a>

## webrtc::StatsReport::timestamp

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 389 · function

```
double webrtc::StatsReport::timestamp() const
```

AST · строки 389–389

```
389 Возвращает timestamp_
```

<a id="sym-1984197"></a>

## webrtc::StatsReport::set_timestamp

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 390 · function

```
void webrtc::StatsReport::set_timestamp(double t)
```

Выполняет присваивание timestamp_ из t. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 390–390

```
390 Записывает в timestamp_ значение t
```

<a id="sym-1984198"></a>

## webrtc::StatsReport::empty

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 391 · function

```
bool webrtc::StatsReport::empty() const
```

Возвращает результат values_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–391

```
391 Возвращает values_.empty()
```

<a id="sym-1984199"></a>

## webrtc::StatsReport::values

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 392 · function

```
const Values & webrtc::StatsReport::values() const
```

Границы Ctags · строки 392–392

```
392 Возвращает values_
```

<a id="sym-1984200"></a>

## webrtc::StatsReport::TypeToString

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 394 · prototype

```
const char * webrtc::StatsReport::TypeToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984201"></a>

## webrtc::StatsReport::AddString

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 396 · prototype

```
void webrtc::StatsReport::AddString(StatsValueName name,const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984202"></a>

## webrtc::StatsReport::AddString

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 397 · prototype

```
void webrtc::StatsReport::AddString(StatsValueName name,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984203"></a>

## webrtc::StatsReport::AddInt64

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 398 · prototype

```
void webrtc::StatsReport::AddInt64(StatsValueName name,int64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984204"></a>

## webrtc::StatsReport::AddInt

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 399 · prototype

```
void webrtc::StatsReport::AddInt(StatsValueName name,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984205"></a>

## webrtc::StatsReport::AddFloat

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 400 · prototype

```
void webrtc::StatsReport::AddFloat(StatsValueName name,float value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984206"></a>

## webrtc::StatsReport::AddBoolean

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 401 · prototype

```
void webrtc::StatsReport::AddBoolean(StatsValueName name,bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984207"></a>

## webrtc::StatsReport::AddId

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 402 · prototype

```
void webrtc::StatsReport::AddId(StatsValueName name,const Id & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984208"></a>

## webrtc::StatsReport::FindValue

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 404 · prototype

```
const Value * webrtc::StatsReport::FindValue(StatsValueName name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984209"></a>

## webrtc::StatsCollection::StatsCollection

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 427 · prototype

```
webrtc::StatsCollection::StatsCollection()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984210"></a>

## webrtc::StatsCollection::~StatsCollection

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 428 · prototype

```
webrtc::StatsCollection::~StatsCollection()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984211"></a>

## webrtc::StatsCollection::begin

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 434 · prototype

```
const_iterator webrtc::StatsCollection::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984212"></a>

## webrtc::StatsCollection::end

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 435 · prototype

```
const_iterator webrtc::StatsCollection::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984213"></a>

## webrtc::StatsCollection::size

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 436 · prototype

```
size_t webrtc::StatsCollection::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984214"></a>

## webrtc::StatsCollection::InsertNew

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 440 · prototype

```
StatsReport * webrtc::StatsCollection::InsertNew(const StatsReport::Id & id)
```

Комментарий исходника

```
Creates a new report object with `id` that does not already
exist in the list of reports.
```

<a id="sym-1984215"></a>

## webrtc::StatsCollection::FindOrAddNew

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 441 · prototype

```
StatsReport * webrtc::StatsCollection::FindOrAddNew(const StatsReport::Id & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984216"></a>

## webrtc::StatsCollection::ReplaceOrAddNew

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 442 · prototype

```
StatsReport * webrtc::StatsCollection::ReplaceOrAddNew(const StatsReport::Id & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984217"></a>

## webrtc::StatsCollection::Find

Source/ThirdParty/WebRTC/5414/Include/api/stats_types.h, строка 446 · prototype

```
StatsReport * webrtc::StatsCollection::Find(const StatsReport::Id & id)
```

Комментарий исходника

```
Looks for a report with the given `id`.  If one is not found, null
will be returned.
```

<a id="sym-1984218"></a>

## webrtc::CreateDefaultTaskQueueFactory

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/default_task_queue_factory.h, строка 20 · prototype

```
std::unique_ptr<TaskQueueFactory> webrtc::CreateDefaultTaskQueueFactory(const FieldTrialsView * field_trials=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984219"></a>

## webrtc::PendingTaskSafetyFlag::Create

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/pending_task_safety_flag.h, строка 64 · prototype

```
rtc::scoped_refptr<PendingTaskSafetyFlag> webrtc::PendingTaskSafetyFlag::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984220"></a>

## webrtc::PendingTaskSafetyFlag::CreateDetached

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/pending_task_safety_flag.h, строка 68 · prototype

```
rtc::scoped_refptr<PendingTaskSafetyFlag> webrtc::PendingTaskSafetyFlag::CreateDetached()
```

Комментарий исходника

```
Creates a flag, but with its SequenceChecker initially detached. Hence, it
may be created on a different thread than the flag will be used on.
```

<a id="sym-1984221"></a>

## webrtc::PendingTaskSafetyFlag::CreateDetachedInactive

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/pending_task_safety_flag.h, строка 72 · prototype

```
rtc::scoped_refptr<PendingTaskSafetyFlag> webrtc::PendingTaskSafetyFlag::CreateDetachedInactive()
```

Комментарий исходника

```
Same as `CreateDetached()` except the initial state of the returned flag
will be `!alive()`.
```

<a id="sym-1984222"></a>

## webrtc::PendingTaskSafetyFlag::~PendingTaskSafetyFlag

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/pending_task_safety_flag.h, строка 74 · prototype

```
webrtc::PendingTaskSafetyFlag::~PendingTaskSafetyFlag()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984223"></a>

## webrtc::PendingTaskSafetyFlag::SetNotAlive

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/pending_task_safety_flag.h, строка 76 · prototype

```
void webrtc::PendingTaskSafetyFlag::SetNotAlive()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984224"></a>

## webrtc::PendingTaskSafetyFlag::SetAlive

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/pending_task_safety_flag.h, строка 92 · prototype

```
void webrtc::PendingTaskSafetyFlag::SetAlive()
```

Комментарий исходника

```
The SetAlive method is intended to support Start/Stop/Restart usecases.
When a class has called SetNotAlive on a flag used for posted tasks, and
decides it wants to post new tasks and have them run, there are two
reasonable ways to do that:

(i) Use the below SetAlive method. One subtlety is that any task posted
prior to SetNotAlive, and still in the queue, is resurrected and will
run.

(ii) Create a fresh flag, and just drop the reference to the old one. This
avoids the above problem, and ensures that tasks poster prior to
SetNotAlive stay cancelled. Instead, there's a potential data race on
the flag pointer itself. Some synchronization is required between the
thread overwriting the flag pointer, and the threads that want to post
tasks and therefore read that same pointer.
```

<a id="sym-1984225"></a>

## webrtc::PendingTaskSafetyFlag::alive

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/pending_task_safety_flag.h, строка 93 · prototype

```
bool webrtc::PendingTaskSafetyFlag::alive() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984226"></a>

## webrtc::PendingTaskSafetyFlag::PendingTaskSafetyFlag

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/pending_task_safety_flag.h, строка 96 · function

```
webrtc::PendingTaskSafetyFlag::PendingTaskSafetyFlag(bool alive)
```

AST · строки 96–96

```
96 Инициализирует — : alive_(alive)
96 Пустое тело функции.
```

<a id="sym-1984227"></a>

## webrtc::PendingTaskSafetyFlag::CreateInternal

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/pending_task_safety_flag.h, строка 99 · prototype

```
rtc::scoped_refptr<PendingTaskSafetyFlag> webrtc::PendingTaskSafetyFlag::CreateInternal(bool alive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984228"></a>

## webrtc::ScopedTaskSafety::ScopedTaskSafety

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/pending_task_safety_flag.h, строка 121 · prototype

```
webrtc::ScopedTaskSafety::ScopedTaskSafety()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984229"></a>

## webrtc::ScopedTaskSafety::ScopedTaskSafety

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/pending_task_safety_flag.h, строка 122 · function

```
webrtc::ScopedTaskSafety::ScopedTaskSafety(rtc::scoped_refptr<PendingTaskSafetyFlag> flag)
```

AST · строки 122–123

```
123 Инициализирует — : flag_(std::move(flag))
123 Пустое тело функции.
```

<a id="sym-1984230"></a>

## webrtc::ScopedTaskSafety::~ScopedTaskSafety

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/pending_task_safety_flag.h, строка 124 · function

```
webrtc::ScopedTaskSafety::~ScopedTaskSafety()
```

Передаёт управление flag_->SetNotAlive без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 124–124

```
124 Вызывает flag_->SetNotAlive()
```

<a id="sym-1984231"></a>

## webrtc::ScopedTaskSafety::flag

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/pending_task_safety_flag.h, строка 127 · function

```
rtc::scoped_refptr<PendingTaskSafetyFlag> webrtc::ScopedTaskSafety::flag() const
```

AST · строки 127–127

```
127 Возвращает flag_
```

<a id="sym-1984232"></a>

## webrtc::ScopedTaskSafety::reset

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/pending_task_safety_flag.h, строка 130 · function

```
void webrtc::ScopedTaskSafety::reset(rtc::scoped_refptr<PendingTaskSafetyFlag> new_flag=PendingTaskSafetyFlag::Create ())
```

AST · строки 130–134

```
132 Вызывает flag_->SetNotAlive()
133 Записывает в flag_ значение std::move(new_flag)
```

<a id="sym-1984233"></a>

## webrtc::ScopedTaskSafetyDetached::ScopedTaskSafetyDetached

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/pending_task_safety_flag.h, строка 145 · prototype

```
webrtc::ScopedTaskSafetyDetached::ScopedTaskSafetyDetached()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984234"></a>

## webrtc::ScopedTaskSafetyDetached::~ScopedTaskSafetyDetached

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/pending_task_safety_flag.h, строка 146 · function

```
webrtc::ScopedTaskSafetyDetached::~ScopedTaskSafetyDetached()
```

Передаёт управление flag_->SetNotAlive без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 146–146

```
146 Вызывает flag_->SetNotAlive()
```

<a id="sym-1984235"></a>

## webrtc::ScopedTaskSafetyDetached::flag

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/pending_task_safety_flag.h, строка 149 · function

```
rtc::scoped_refptr<PendingTaskSafetyFlag> webrtc::ScopedTaskSafetyDetached::flag() const
```

AST · строки 149–149

```
149 Возвращает flag_
```

<a id="sym-1984236"></a>

## webrtc::SafeTask

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/pending_task_safety_flag.h, строка 156 · function

```
absl::AnyInvocable<void ()&&> webrtc::SafeTask(rtc::scoped_refptr<PendingTaskSafetyFlag> flag,absl::AnyInvocable<void ()&&> task)
```

AST · строки 156–164

```
159 Возвращает [flag = std::move(flag), task = std::move(task)]() mutable { if (flag->alive()) { std::move(task)(); } }
```

<a id="sym-1984237"></a>

## webrtc::SafeTask::__anon81c53b050102

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/pending_task_safety_flag.h, строка 159 · function

```
webrtc::SafeTask::__anon81c53b050102()
```

Лямбда AST · строки 159–163

```
159 Захват лямбды — [flag = std::move(flag), task = std::move(task)]
160 Если (flag->alive())
161   Вызывает std::move(task)()
```

<a id="sym-1984238"></a>

## webrtc::TaskQueueBase::Delete

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/task_queue_base.h, строка 50 · prototype

```
void webrtc::TaskQueueBase::Delete()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984239"></a>

## webrtc::TaskQueueBase::PostTask

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/task_queue_base.h, строка 59 · prototype

```
void webrtc::TaskQueueBase::PostTask(absl::AnyInvocable<void ()&&> task)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984240"></a>

## webrtc::TaskQueueBase::PostDelayedTask

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/task_queue_base.h, строка 84 · prototype

```
void webrtc::TaskQueueBase::PostDelayedTask(absl::AnyInvocable<void ()&&> task,TimeDelta delay)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984241"></a>

## webrtc::TaskQueueBase::PostDelayedHighPrecisionTask

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/task_queue_base.h, строка 103 · prototype

```
void webrtc::TaskQueueBase::PostDelayedHighPrecisionTask(absl::AnyInvocable<void ()&&> task,TimeDelta delay)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984242"></a>

## webrtc::TaskQueueBase::PostDelayedTaskWithPrecision

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/task_queue_base.h, строка 108 · function

```
void webrtc::TaskQueueBase::PostDelayedTaskWithPrecision(DelayPrecision precision,absl::AnyInvocable<void ()&&> task,TimeDelta delay)
```

AST · строки 108–119

```
111 Выбор ветви — switch (precision)
112   Ветка DelayPrecision::kLow
113     Вызывает PostDelayedTask(std::move(task), delay)
114     Выходит из ближайшего цикла или switch — break;
115   Ветка DelayPrecision::kHigh
116     Вызывает PostDelayedHighPrecisionTask(std::move(task), delay)
117     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1984243"></a>

## webrtc::TaskQueueBase::Current

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/task_queue_base.h, строка 124 · prototype

```
TaskQueueBase * webrtc::TaskQueueBase::Current()
```

Комментарий исходника

```
Returns the task queue that is running the current thread.
Returns nullptr if this thread is not associated with any task queue.
May be called on any thread or task queue, including this task queue.
```

<a id="sym-1984244"></a>

## webrtc::TaskQueueBase::IsCurrent

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/task_queue_base.h, строка 125 · function

```
bool webrtc::TaskQueueBase::IsCurrent() const
```

AST · строки 125–125

```
125 Возвращает Current() == this
```

<a id="sym-1984245"></a>

## webrtc::TaskQueueBase::CurrentTaskQueueSetter::CurrentTaskQueueSetter

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/task_queue_base.h, строка 130 · prototype

```
webrtc::TaskQueueBase::CurrentTaskQueueSetter::CurrentTaskQueueSetter(TaskQueueBase * task_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984246"></a>

## webrtc::TaskQueueBase::CurrentTaskQueueSetter::CurrentTaskQueueSetter

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/task_queue_base.h, строка 131 · prototype

```
webrtc::TaskQueueBase::CurrentTaskQueueSetter::CurrentTaskQueueSetter(const CurrentTaskQueueSetter &)
```

Явное объявление · строки 131–131

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1984247"></a>

## webrtc::TaskQueueBase::CurrentTaskQueueSetter::operator =

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/task_queue_base.h, строка 132 · prototype

```
CurrentTaskQueueSetter & webrtc::TaskQueueBase::CurrentTaskQueueSetter::operator =(const CurrentTaskQueueSetter &)
```

Явное объявление · строки 132–132

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1984248"></a>

## webrtc::TaskQueueBase::CurrentTaskQueueSetter::~CurrentTaskQueueSetter

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/task_queue_base.h, строка 133 · prototype

```
webrtc::TaskQueueBase::CurrentTaskQueueSetter::~CurrentTaskQueueSetter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984249"></a>

## webrtc::TaskQueueBase::~TaskQueueBase

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/task_queue_base.h, строка 141 · prototype

```
webrtc::TaskQueueBase::~TaskQueueBase()
```

Явное объявление · строки 141–141

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984250"></a>

## webrtc::TaskQueueDeleter::operator ()

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/task_queue_base.h, строка 145 · function

```
void webrtc::TaskQueueDeleter::operator ()(TaskQueueBase * task_queue) const
```

Передаёт управление task_queue->Delete без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 145–145

```
145 Вызывает task_queue->Delete()
```

<a id="sym-1984251"></a>

## webrtc::TaskQueueFactory::~TaskQueueFactory

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/task_queue_factory.h, строка 27 · prototype

```
webrtc::TaskQueueFactory::~TaskQueueFactory()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984252"></a>

## webrtc::TaskQueueFactory::CreateTaskQueue

Source/ThirdParty/WebRTC/5414/Include/api/task_queue/task_queue_factory.h, строка 28 · prototype

```
std::unique_ptr<TaskQueueBase,TaskQueueDeleter> webrtc::TaskQueueFactory::CreateTaskQueue(absl::string_view name,Priority priority) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984253"></a>

## webrtc::webrtc_pc_e2e::AudioQualityAnalyzerInterface::~AudioQualityAnalyzerInterface

Source/ThirdParty/WebRTC/5414/Include/api/test/audio_quality_analyzer_interface.h, строка 25 · prototype

```
webrtc::webrtc_pc_e2e::AudioQualityAnalyzerInterface::~AudioQualityAnalyzerInterface()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984254"></a>

## webrtc::webrtc_pc_e2e::AudioQualityAnalyzerInterface::Start

Source/ThirdParty/WebRTC/5414/Include/api/test/audio_quality_analyzer_interface.h, строка 33 · prototype

```
void webrtc::webrtc_pc_e2e::AudioQualityAnalyzerInterface::Start(std::string test_case_name,TrackIdStreamInfoMap * analyzer_helper)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984255"></a>

## webrtc::webrtc_pc_e2e::AudioQualityAnalyzerInterface::Stop

Source/ThirdParty/WebRTC/5414/Include/api/test/audio_quality_analyzer_interface.h, строка 38 · prototype

```
void webrtc::webrtc_pc_e2e::AudioQualityAnalyzerInterface::Stop()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984256"></a>

## webrtc::test::AudioprocFloat

Source/ThirdParty/WebRTC/5414/Include/api/test/audioproc_float.h, строка 34 · prototype

```
int webrtc::test::AudioprocFloat(rtc::scoped_refptr<AudioProcessing> audio_processing,int argc,char * argv[])
```

Комментарий исходника

```
This is an interface for the audio processing simulation utility. This
utility can be used to simulate the audioprocessing module using a recording
(either an AEC dump or wav files), and generate the output as a wav file.
Any audio_processing object specified in the input is used for the
simulation. The optional `audio_processing` object provides the
AudioProcessing instance that is used during the simulation. Note that when
the audio_processing object is specified all functionality that relies on
using the AudioProcessingBuilder is deactivated, since the AudioProcessing
object is already created and the builder is not used in the simulation. It
is needed to pass the command line flags as `argc` and `argv`, so these can
be interpreted properly by the utility. To see a list of all supported
command line flags, run the executable with the '--help' flag.
```

<a id="sym-1984257"></a>

## webrtc::test::AudioprocFloat

Source/ThirdParty/WebRTC/5414/Include/api/test/audioproc_float.h, строка 52 · prototype

```
int webrtc::test::AudioprocFloat(std::unique_ptr<AudioProcessingBuilder> ap_builder,int argc,char * argv[])
```

Комментарий исходника

```
This is an interface for the audio processing simulation utility. This
utility can be used to simulate the audioprocessing module using a recording
(either an AEC dump or wav files), and generate the output as a wav file.
The `ap_builder` object will be used to create the AudioProcessing instance
that is used during the simulation. The `ap_builder` supports setting of
injectable components, which will be passed on to the created AudioProcessing
instance. It is needed to pass the command line flags as `argc` and `argv`,
so these can be interpreted properly by the utility.
To get a fully-working audioproc_f utility, all that is needed is to write a
main function, create an AudioProcessingBuilder, optionally set custom
processing components on it, and pass the builder together with the command
line arguments into this function.
To see a list of all supported command line flags, run the executable with
the '--help' flag.
```

<a id="sym-1984258"></a>

## webrtc::test::AudioprocFloat

Source/ThirdParty/WebRTC/5414/Include/api/test/audioproc_float.h, строка 63 · prototype

```
int webrtc::test::AudioprocFloat(std::unique_ptr<AudioProcessingBuilder> ap_builder,int argc,char * argv[],absl::string_view input_aecdump,std::vector<float> * processed_capture_samples)
```

Комментарий исходника

```
Interface for the audio processing simulation utility, which is similar to
the one above, but which adds the option of receiving the input as a string
and returning the output as an array. The first three arguments fulfill the
same purpose as above. Pass the `input_aecdump` to provide the content of an
AEC dump file as a string. After the simulation is completed,
`processed_capture_samples` will contain the the samples processed on the
capture side.
```

<a id="sym-1984259"></a>

## webrtc::test::CreateSquareFrameGenerator

Source/ThirdParty/WebRTC/5414/Include/api/test/create_frame_generator.h, строка 29 · prototype

```
std::unique_ptr<FrameGeneratorInterface> webrtc::test::CreateSquareFrameGenerator(int width,int height,absl::optional<FrameGeneratorInterface::OutputType> type,absl::optional<int> num_squares)
```

Комментарий исходника

```
Creates a frame generator that produces frames with small squares that
move randomly towards the lower right corner.
`type` has the default value FrameGeneratorInterface::OutputType::I420.
`num_squares` has the default value 10.
```

<a id="sym-1984260"></a>

## webrtc::test::CreateFromYuvFileFrameGenerator

Source/ThirdParty/WebRTC/5414/Include/api/test/create_frame_generator.h, строка 38 · prototype

```
std::unique_ptr<FrameGeneratorInterface> webrtc::test::CreateFromYuvFileFrameGenerator(std::vector<std::string> filenames,size_t width,size_t height,int frame_repeat_count)
```

Комментарий исходника

```
Creates a frame generator that repeatedly plays a set of yuv files.
The frame_repeat_count determines how many times each frame is shown,
with 1 = show each frame once, etc.
```

<a id="sym-1984261"></a>

## webrtc::test::CreateFromNV12FileFrameGenerator

Source/ThirdParty/WebRTC/5414/Include/api/test/create_frame_generator.h, строка 47 · prototype

```
std::unique_ptr<FrameGeneratorInterface> webrtc::test::CreateFromNV12FileFrameGenerator(std::vector<std::string> filenames,size_t width,size_t height,int frame_repeat_count=1)
```

Комментарий исходника

```
Creates a frame generator that repeatedly plays a set of nv12 files.
The frame_repeat_count determines how many times each frame is shown,
with 1 = show each frame once, etc.
```

<a id="sym-1984262"></a>

## webrtc::test::CreateFromIvfFileFrameGenerator

Source/ThirdParty/WebRTC/5414/Include/api/test/create_frame_generator.h, строка 54 · prototype

```
std::unique_ptr<FrameGeneratorInterface> webrtc::test::CreateFromIvfFileFrameGenerator(std::string filename)
```

Комментарий исходника

```
Creates a frame generator that repeatedly plays an ivf file.
```

<a id="sym-1984263"></a>

## webrtc::test::CreateScrollingInputFromYuvFilesFrameGenerator

Source/ThirdParty/WebRTC/5414/Include/api/test/create_frame_generator.h, строка 66 · prototype

```
std::unique_ptr<FrameGeneratorInterface> webrtc::test::CreateScrollingInputFromYuvFilesFrameGenerator(Clock * clock,std::vector<std::string> filenames,size_t source_width,size_t source_height,size_t target_width,size_t target_height,int64_t scroll_time_ms,int64_t pause_time_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984264"></a>

## webrtc::test::CreateSlideFrameGenerator

Source/ThirdParty/WebRTC/5414/Include/api/test/create_frame_generator.h, строка 80 · prototype

```
std::unique_ptr<FrameGeneratorInterface> webrtc::test::CreateSlideFrameGenerator(int width,int height,int frame_repeat_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984265"></a>

## webrtc::CreateNetworkEmulationManager

Source/ThirdParty/WebRTC/5414/Include/api/test/create_network_emulation_manager.h, строка 21 · prototype

```
std::unique_ptr<NetworkEmulationManager> webrtc::CreateNetworkEmulationManager(TimeMode mode=TimeMode::kRealTime)
```

Комментарий исходника

```
Returns a non-null NetworkEmulationManager instance.
```

<a id="sym-1984266"></a>

## webrtc::webrtc_pc_e2e::CreateSquareFrameGenerator

Source/ThirdParty/WebRTC/5414/Include/api/test/create_peer_connection_quality_test_frame_generator.h, строка 27 · prototype

```
std::unique_ptr<test::FrameGeneratorInterface> webrtc::webrtc_pc_e2e::CreateSquareFrameGenerator(const VideoConfig & video_config,absl::optional<test::FrameGeneratorInterface::OutputType> type)
```

Комментарий исходника

```
Creates a frame generator that produces frames with small squares that move
randomly towards the lower right corner. `type` has the default value
FrameGeneratorInterface::OutputType::I420. video_config specifies frame
weight and height.
```

<a id="sym-1984267"></a>

## webrtc::webrtc_pc_e2e::CreateFromYuvFileFrameGenerator

Source/ThirdParty/WebRTC/5414/Include/api/test/create_peer_connection_quality_test_frame_generator.h, строка 32 · prototype

```
std::unique_ptr<test::FrameGeneratorInterface> webrtc::webrtc_pc_e2e::CreateFromYuvFileFrameGenerator(const VideoConfig & video_config,std::string filename)
```

Комментарий исходника

```
Creates a frame generator that plays frames from the yuv file.
```

<a id="sym-1984268"></a>

## webrtc::webrtc_pc_e2e::CreateScreenShareFrameGenerator

Source/ThirdParty/WebRTC/5414/Include/api/test/create_peer_connection_quality_test_frame_generator.h, строка 37 · prototype

```
std::unique_ptr<test::FrameGeneratorInterface> webrtc::webrtc_pc_e2e::CreateScreenShareFrameGenerator(const VideoConfig & video_config,const ScreenShareConfig & screen_share_config)
```

Комментарий исходника

```
Creates a proper frame generator for testing screen sharing.
```

<a id="sym-1984269"></a>

## webrtc::webrtc_pc_e2e::CreatePeerConnectionE2EQualityTestFixture

Source/ThirdParty/WebRTC/5414/Include/api/test/create_peerconnection_quality_test_fixture.h, строка 34 · prototype

```
std::unique_ptr<PeerConnectionE2EQualityTestFixture> webrtc::webrtc_pc_e2e::CreatePeerConnectionE2EQualityTestFixture(std::string test_case_name,TimeController & time_controller,std::unique_ptr<AudioQualityAnalyzerInterface> audio_quality_analyzer,std::unique_ptr<VideoQualityAnalyzerInterface> video_quality_analyzer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984270"></a>

## webrtc::test::CreateSimulcastTestFixture

Source/ThirdParty/WebRTC/5414/Include/api/test/create_simulcast_test_fixture.h, строка 24 · prototype

```
std::unique_ptr<SimulcastTestFixture> webrtc::test::CreateSimulcastTestFixture(std::unique_ptr<VideoEncoderFactory> encoder_factory,std::unique_ptr<VideoDecoderFactory> decoder_factory,SdpVideoFormat video_format)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984271"></a>

## webrtc::CreateTimeController

Source/ThirdParty/WebRTC/5414/Include/api/test/create_time_controller.h, строка 21 · prototype

```
std::unique_ptr<TimeController> webrtc::CreateTimeController(ControlledAlarmClock * alarm)
```

Комментарий исходника

```
Creates a time coltroller that wraps `alarm`.
```

<a id="sym-1984272"></a>

## webrtc::CreateSimulatedTimeController

Source/ThirdParty/WebRTC/5414/Include/api/test/create_time_controller.h, строка 25 · prototype

```
std::unique_ptr<TimeController> webrtc::CreateSimulatedTimeController()
```

Комментарий исходника

```
Creates a time controller that runs in simulated time.
```

<a id="sym-1984273"></a>

## webrtc::CreateTimeControllerBasedCallFactory

Source/ThirdParty/WebRTC/5414/Include/api/test/create_time_controller.h, строка 29 · prototype

```
std::unique_ptr<CallFactoryInterface> webrtc::CreateTimeControllerBasedCallFactory(TimeController * time_controller)
```

Комментарий исходника

```
This is creates a call factory that creates Call instances that are backed by
a time controller.
```

<a id="sym-1984274"></a>

## webrtc::CreateVideoQualityTestFixture

Source/ThirdParty/WebRTC/5414/Include/api/test/create_video_quality_test_fixture.h, строка 21 · prototype

```
std::unique_ptr<VideoQualityTestFixtureInterface> webrtc::CreateVideoQualityTestFixture()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984275"></a>

## webrtc::CreateVideoQualityTestFixture

Source/ThirdParty/WebRTC/5414/Include/api/test/create_video_quality_test_fixture.h, строка 23 · prototype

```
std::unique_ptr<VideoQualityTestFixtureInterface> webrtc::CreateVideoQualityTestFixture(std::unique_ptr<FecControllerFactoryInterface> fec_controller_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984276"></a>

## webrtc::CreateVideoQualityTestFixture

Source/ThirdParty/WebRTC/5414/Include/api/test/create_video_quality_test_fixture.h, строка 26 · prototype

```
std::unique_ptr<VideoQualityTestFixtureInterface> webrtc::CreateVideoQualityTestFixture(std::unique_ptr<VideoQualityTestFixtureInterface::InjectionComponents> components)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984277"></a>

## webrtc::test::CreateVideoCodecTestFixture

Source/ThirdParty/WebRTC/5414/Include/api/test/create_videocodec_test_fixture.h, строка 23 · prototype

```
std::unique_ptr<VideoCodecTestFixture> webrtc::test::CreateVideoCodecTestFixture(const VideoCodecTestFixture::Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984278"></a>

## webrtc::test::CreateVideoCodecTestFixture

Source/ThirdParty/WebRTC/5414/Include/api/test/create_videocodec_test_fixture.h, строка 26 · prototype

```
std::unique_ptr<VideoCodecTestFixture> webrtc::test::CreateVideoCodecTestFixture(const VideoCodecTestFixture::Config & config,std::unique_ptr<VideoDecoderFactory> decoder_factory,std::unique_ptr<VideoEncoderFactory> encoder_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984279"></a>

## webrtc::FakeFrameDecryptor::FakeFrameDecryptor

Source/ThirdParty/WebRTC/5414/Include/api/test/fake_frame_decryptor.h, строка 33 · prototype

```
webrtc::FakeFrameDecryptor::FakeFrameDecryptor(uint8_t fake_key=0xAA,uint8_t expected_postfix_byte=255)
```

Комментарий исходника

```
Provide a key (0,255) and some postfix byte (0,255) this should match the
byte you expect from the FakeFrameEncryptor.
```

<a id="sym-1984280"></a>

## webrtc::FakeFrameDecryptor::Decrypt

Source/ThirdParty/WebRTC/5414/Include/api/test/fake_frame_decryptor.h, строка 37 · prototype

```
Result webrtc::FakeFrameDecryptor::Decrypt(cricket::MediaType media_type,const std::vector<uint32_t> & csrcs,rtc::ArrayView<const uint8_t> additional_data,rtc::ArrayView<const uint8_t> encrypted_frame,rtc::ArrayView<uint8_t> frame)
```

Комментарий исходника

```
Fake decryption that just xors the payload with the 1 byte key and checks
the postfix byte. This will always fail if fail_decryption_ is set to true.
```

<a id="sym-1984281"></a>

## webrtc::FakeFrameDecryptor::GetMaxPlaintextByteSize

Source/ThirdParty/WebRTC/5414/Include/api/test/fake_frame_decryptor.h, строка 43 · prototype

```
size_t webrtc::FakeFrameDecryptor::GetMaxPlaintextByteSize(cricket::MediaType media_type,size_t encrypted_frame_size)
```

Комментарий исходника

```
Always returns 1 less than the size of the encrypted frame.
```

<a id="sym-1984282"></a>

## webrtc::FakeFrameDecryptor::SetFakeKey

Source/ThirdParty/WebRTC/5414/Include/api/test/fake_frame_decryptor.h, строка 46 · prototype

```
void webrtc::FakeFrameDecryptor::SetFakeKey(uint8_t fake_key)
```

Комментарий исходника

```
Sets the fake key to use for encryption.
```

<a id="sym-1984283"></a>

## webrtc::FakeFrameDecryptor::GetFakeKey

Source/ThirdParty/WebRTC/5414/Include/api/test/fake_frame_decryptor.h, строка 48 · prototype

```
uint8_t webrtc::FakeFrameDecryptor::GetFakeKey() const
```

Комментарий исходника

```
Returns the fake key used for encryption.
```

<a id="sym-1984284"></a>

## webrtc::FakeFrameDecryptor::SetExpectedPostfixByte

Source/ThirdParty/WebRTC/5414/Include/api/test/fake_frame_decryptor.h, строка 50 · prototype

```
void webrtc::FakeFrameDecryptor::SetExpectedPostfixByte(uint8_t expected_postfix_byte)
```

Комментарий исходника

```
Set the Postfix byte that is expected in the encrypted payload.
```

<a id="sym-1984285"></a>

## webrtc::FakeFrameDecryptor::GetExpectedPostfixByte

Source/ThirdParty/WebRTC/5414/Include/api/test/fake_frame_decryptor.h, строка 52 · prototype

```
uint8_t webrtc::FakeFrameDecryptor::GetExpectedPostfixByte() const
```

Комментарий исходника

```
Returns the postfix byte that will be checked for in the encrypted payload.
```

<a id="sym-1984286"></a>

## webrtc::FakeFrameDecryptor::SetFailDecryption

Source/ThirdParty/WebRTC/5414/Include/api/test/fake_frame_decryptor.h, строка 54 · prototype

```
void webrtc::FakeFrameDecryptor::SetFailDecryption(bool fail_decryption)
```

Комментарий исходника

```
If set to true will force all encryption to fail.
```

<a id="sym-1984287"></a>

## webrtc::FakeFrameEncryptor::FakeFrameEncryptor

Source/ThirdParty/WebRTC/5414/Include/api/test/fake_frame_encryptor.h, строка 32 · prototype

```
webrtc::FakeFrameEncryptor::FakeFrameEncryptor(uint8_t fake_key=0xAA,uint8_t postfix_byte=255)
```

Комментарий исходника

```
Provide a key (0,255) and some postfix byte (0,255).
```

<a id="sym-1984288"></a>

## webrtc::FakeFrameEncryptor::Encrypt

Source/ThirdParty/WebRTC/5414/Include/api/test/fake_frame_encryptor.h, строка 36 · prototype

```
int webrtc::FakeFrameEncryptor::Encrypt(cricket::MediaType media_type,uint32_t ssrc,rtc::ArrayView<const uint8_t> additional_data,rtc::ArrayView<const uint8_t> frame,rtc::ArrayView<uint8_t> encrypted_frame,size_t * bytes_written)
```

Комментарий исходника

```
Simply xors each payload with the provided fake key and adds the postfix
bit to the end. This will always fail if fail_encryption_ is set to true.
```

<a id="sym-1984289"></a>

## webrtc::FakeFrameEncryptor::GetMaxCiphertextByteSize

Source/ThirdParty/WebRTC/5414/Include/api/test/fake_frame_encryptor.h, строка 43 · prototype

```
size_t webrtc::FakeFrameEncryptor::GetMaxCiphertextByteSize(cricket::MediaType media_type,size_t frame_size)
```

Комментарий исходника

```
Always returns 1 more than the size of the frame.
```

<a id="sym-1984290"></a>

## webrtc::FakeFrameEncryptor::SetFakeKey

Source/ThirdParty/WebRTC/5414/Include/api/test/fake_frame_encryptor.h, строка 46 · prototype

```
void webrtc::FakeFrameEncryptor::SetFakeKey(uint8_t fake_key)
```

Комментарий исходника

```
Sets the fake key to use during encryption.
```

<a id="sym-1984291"></a>

## webrtc::FakeFrameEncryptor::GetFakeKey

Source/ThirdParty/WebRTC/5414/Include/api/test/fake_frame_encryptor.h, строка 48 · prototype

```
uint8_t webrtc::FakeFrameEncryptor::GetFakeKey() const
```

Комментарий исходника

```
Returns the fake key used during encryption.
```

<a id="sym-1984292"></a>

## webrtc::FakeFrameEncryptor::SetPostfixByte

Source/ThirdParty/WebRTC/5414/Include/api/test/fake_frame_encryptor.h, строка 50 · prototype

```
void webrtc::FakeFrameEncryptor::SetPostfixByte(uint8_t expected_postfix_byte)
```

Комментарий исходника

```
Set the postfix byte to use.
```

<a id="sym-1984293"></a>

## webrtc::FakeFrameEncryptor::GetPostfixByte

Source/ThirdParty/WebRTC/5414/Include/api/test/fake_frame_encryptor.h, строка 52 · prototype

```
uint8_t webrtc::FakeFrameEncryptor::GetPostfixByte() const
```

Комментарий исходника

```
Return a postfix byte added to each outgoing payload.
```

<a id="sym-1984294"></a>

## webrtc::FakeFrameEncryptor::SetFailEncryption

Source/ThirdParty/WebRTC/5414/Include/api/test/fake_frame_encryptor.h, строка 54 · prototype

```
void webrtc::FakeFrameEncryptor::SetFailEncryption(bool fail_encryption)
```

Комментарий исходника

```
Force all encryptions to fail.
```

<a id="sym-1984295"></a>

## webrtc::test::FrameGeneratorInterface::VideoFrameData::VideoFrameData

Source/ThirdParty/WebRTC/5414/Include/api/test/frame_generator_interface.h, строка 27 · function

```
webrtc::test::FrameGeneratorInterface::VideoFrameData::VideoFrameData(rtc::scoped_refptr<VideoFrameBuffer> buffer,absl::optional<VideoFrame::UpdateRect> update_rect)
```

AST · строки 27–29

```
29 Инициализирует — : buffer(std::move(buffer)), update_rect(update_rect)
29 Пустое тело функции.
```

<a id="sym-1984296"></a>

## webrtc::test::FrameGeneratorInterface::OutputTypeToString

Source/ThirdParty/WebRTC/5414/Include/api/test/frame_generator_interface.h, строка 36 · prototype

```
const char * webrtc::test::FrameGeneratorInterface::OutputTypeToString(OutputType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984297"></a>

## webrtc::test::FrameGeneratorInterface::~FrameGeneratorInterface

Source/ThirdParty/WebRTC/5414/Include/api/test/frame_generator_interface.h, строка 38 · prototype

```
webrtc::test::FrameGeneratorInterface::~FrameGeneratorInterface()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984298"></a>

## webrtc::test::FrameGeneratorInterface::NextFrame

Source/ThirdParty/WebRTC/5414/Include/api/test/frame_generator_interface.h, строка 42 · prototype

```
VideoFrameData webrtc::test::FrameGeneratorInterface::NextFrame()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984299"></a>

## webrtc::test::FrameGeneratorInterface::ChangeResolution

Source/ThirdParty/WebRTC/5414/Include/api/test/frame_generator_interface.h, строка 45 · prototype

```
void webrtc::test::FrameGeneratorInterface::ChangeResolution(size_t width,size_t height)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984300"></a>

## webrtc::test::ChromePerfDashboardMetricsExporter::ChromePerfDashboardMetricsExporter

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/chrome_perf_dashboard_metrics_exporter.h, строка 28 · prototype

```
webrtc::test::ChromePerfDashboardMetricsExporter::ChromePerfDashboardMetricsExporter(absl::string_view export_file_path)
```

Комментарий исходника

```
`export_file_path` - path where the proto file will be written.
```

<a id="sym-1984301"></a>

## webrtc::test::ChromePerfDashboardMetricsExporter::~ChromePerfDashboardMetricsExporter

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/chrome_perf_dashboard_metrics_exporter.h, строка 30 · prototype

```
webrtc::test::ChromePerfDashboardMetricsExporter::~ChromePerfDashboardMetricsExporter()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984302"></a>

## webrtc::test::ChromePerfDashboardMetricsExporter::Export

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/chrome_perf_dashboard_metrics_exporter.h, строка 32 · prototype

```
bool webrtc::test::ChromePerfDashboardMetricsExporter::Export(rtc::ArrayView<const Metric> metrics)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984303"></a>

## webrtc::test::GetGlobalMetricsLogger

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/global_metrics_logger_and_exporter.h, строка 24 · prototype

```
DefaultMetricsLogger * webrtc::test::GetGlobalMetricsLogger()
```

Комментарий исходника

```
Returns non-null global `MetricsLogger` to log metrics.
```

<a id="sym-1984304"></a>

## webrtc::test::ExportPerfMetric

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/global_metrics_logger_and_exporter.h, строка 26 · prototype

```
bool webrtc::test::ExportPerfMetric(MetricsLogger & logger,std::vector<std::unique_ptr<MetricsExporter>> exporters)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984305"></a>

## webrtc::test::ToString

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metric.h, строка 37 · prototype

```
absl::string_view webrtc::test::ToString(Unit unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984306"></a>

## webrtc::test::ToString

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metric.h, строка 45 · prototype

```
absl::string_view webrtc::test::ToString(ImprovementDirection direction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984307"></a>

## webrtc::test::MetricsAccumulator::MetricsAccumulator

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_accumulator.h, строка 34 · prototype

```
webrtc::test::MetricsAccumulator::MetricsAccumulator()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984308"></a>

## webrtc::test::MetricsAccumulator::AddSample

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_accumulator.h, строка 48 · prototype

```
bool webrtc::test::MetricsAccumulator::AddSample(absl::string_view metric_name,absl::string_view test_case_name,double value,Timestamp timestamp,std::map<std::string,std::string> point_metadata={})
```

Комментарий исходника

```
Adds sample for the specified `metric_name` within specified
`test_case_name`. If it is the first time when this combination of
`metric_name` and `test_case_name` is used, creates a new Metric to collect
samples, otherwise adds a sample to the previously created Metric.

By default metric will use `Unit::kUnitless` and
`ImprovementDirection::kNeitherIsBetter`.

`point_metadata` - the metadata to be added to the single data point that
this method adds to the Metric (it is not a metric global metadata).

Returns true if a new metric was created and false otherwise.
```

<a id="sym-1984309"></a>

## webrtc::test::MetricsAccumulator::AddMetricMetadata

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_accumulator.h, строка 59 · prototype

```
bool webrtc::test::MetricsAccumulator::AddMetricMetadata(absl::string_view metric_name,absl::string_view test_case_name,Unit unit,ImprovementDirection improvement_direction,std::map<std::string,std::string> metric_metadata={})
```

Комментарий исходника

```
Adds metadata to the metric specified by `metric_name` within specified
`test_case_name`. If such a metric doesn't exist, creates a new one,
otherwise overrides previously recorded values.

Returns true if a new metric was created and false otherwise.
```

<a id="sym-1984310"></a>

## webrtc::test::MetricsAccumulator::GetCollectedMetrics

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_accumulator.h, строка 68 · prototype

```
std::vector<Metric> webrtc::test::MetricsAccumulator::GetCollectedMetrics() const
```

Комментарий исходника

```
Returns all metrics collected by this accumulator. No order guarantees
provided.
```

<a id="sym-1984311"></a>

## webrtc::test::MetricsAccumulator::MetricKey::MetricKey

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_accumulator.h, строка 72 · function

```
webrtc::test::MetricsAccumulator::MetricKey::MetricKey(absl::string_view metric_name,absl::string_view test_case_name)
```

AST · строки 72–73

```
73 Инициализирует — : metric_name(metric_name), test_case_name(test_case_name)
73 Пустое тело функции.
```

<a id="sym-1984312"></a>

## webrtc::test::MetricsAccumulator::GetOrCreateMetric

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_accumulator.h, строка 87 · prototype

```
MetricValue * webrtc::test::MetricsAccumulator::GetOrCreateMetric(absl::string_view metric_name,absl::string_view test_case_name,bool * created)
```

Комментарий исходника

```
Gets existing metrics or creates a new one. If metric was created `created`
will be set to true.
```

<a id="sym-1984313"></a>

## webrtc::test::MetricsAccumulator::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_accumulator.h, строка 93 · prototype

```
std::map<MetricKey,MetricValue> metrics_ webrtc::test::MetricsAccumulator::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1984314"></a>

## webrtc::test::MetricsExporter::~MetricsExporter

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_exporter.h, строка 23 · prototype

```
webrtc::test::MetricsExporter::~MetricsExporter()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984315"></a>

## webrtc::test::MetricsExporter::Export

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_exporter.h, строка 27 · prototype

```
bool webrtc::test::MetricsExporter::Export(rtc::ArrayView<const Metric> metrics)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984316"></a>

## webrtc::test::MetricsLogger::~MetricsLogger

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_logger.h, строка 32 · prototype

```
webrtc::test::MetricsLogger::~MetricsLogger()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984317"></a>

## webrtc::test::MetricsLogger::LogSingleValueMetric

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_logger.h, строка 36 · prototype

```
void webrtc::test::MetricsLogger::LogSingleValueMetric(absl::string_view name,absl::string_view test_case_name,double value,Unit unit,ImprovementDirection improvement_direction,std::map<std::string,std::string> metadata={})
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984318"></a>

## webrtc::test::MetricsLogger::LogMetric

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_logger.h, строка 46 · prototype

```
void webrtc::test::MetricsLogger::LogMetric(absl::string_view name,absl::string_view test_case_name,const SamplesStatsCounter & values,Unit unit,ImprovementDirection improvement_direction,std::map<std::string,std::string> metadata={})
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984319"></a>

## webrtc::test::MetricsLogger::LogMetric

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_logger.h, строка 56 · prototype

```
void webrtc::test::MetricsLogger::LogMetric(absl::string_view name,absl::string_view test_case_name,const Metric::Stats & metric_stats,Unit unit,ImprovementDirection improvement_direction,std::map<std::string,std::string> metadata={})
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984320"></a>

## webrtc::test::MetricsLogger::GetCollectedMetrics

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_logger.h, строка 64 · prototype

```
std::vector<Metric> webrtc::test::MetricsLogger::GetCollectedMetrics() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984321"></a>

## webrtc::test::DefaultMetricsLogger::DefaultMetricsLogger

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_logger.h, строка 69 · function

```
webrtc::test::DefaultMetricsLogger::DefaultMetricsLogger(webrtc::Clock * clock)
```

AST · строки 69–69

```
69 Инициализирует — : clock_(clock)
69 Пустое тело функции.
```

<a id="sym-1984322"></a>

## webrtc::test::DefaultMetricsLogger::~DefaultMetricsLogger

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_logger.h, строка 70 · prototype

```
webrtc::test::DefaultMetricsLogger::~DefaultMetricsLogger()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984323"></a>

## webrtc::test::DefaultMetricsLogger::LogSingleValueMetric

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_logger.h, строка 72 · prototype

```
void webrtc::test::DefaultMetricsLogger::LogSingleValueMetric(absl::string_view name,absl::string_view test_case_name,double value,Unit unit,ImprovementDirection improvement_direction,std::map<std::string,std::string> metadata={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1984324"></a>

## webrtc::test::DefaultMetricsLogger::LogMetric

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_logger.h, строка 80 · prototype

```
void webrtc::test::DefaultMetricsLogger::LogMetric(absl::string_view name,absl::string_view test_case_name,const SamplesStatsCounter & values,Unit unit,ImprovementDirection improvement_direction,std::map<std::string,std::string> metadata={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1984325"></a>

## webrtc::test::DefaultMetricsLogger::LogMetric

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_logger.h, строка 87 · prototype

```
void webrtc::test::DefaultMetricsLogger::LogMetric(absl::string_view name,absl::string_view test_case_name,const Metric::Stats & metric_stats,Unit unit,ImprovementDirection improvement_direction,std::map<std::string,std::string> metadata={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1984326"></a>

## webrtc::test::DefaultMetricsLogger::GetCollectedMetrics

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_logger.h, строка 95 · prototype

```
std::vector<Metric> webrtc::test::DefaultMetricsLogger::GetCollectedMetrics() const
```

Комментарий исходника

```
Returns all metrics collected by this logger and its `MetricsAccumulator`.
```

<a id="sym-1984327"></a>

## webrtc::test::DefaultMetricsLogger::GetMetricsAccumulator

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_logger.h, строка 97 · function

```
MetricsAccumulator * webrtc::test::DefaultMetricsLogger::GetMetricsAccumulator()
```

Применяет унарный оператор & к metrics_accumulator_ и возвращает результат.

AST · строки 97–97

```
97 Возвращает &metrics_accumulator_
```

<a id="sym-1984328"></a>

## webrtc::test::DefaultMetricsLogger::Now

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_logger.h, строка 100 · prototype

```
webrtc::Timestamp webrtc::test::DefaultMetricsLogger::Now()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984329"></a>

## webrtc::test::DefaultMetricsLogger::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_logger.h, строка 106 · prototype

```
std::vector<Metric> metrics_ webrtc::test::DefaultMetricsLogger::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-1984330"></a>

## webrtc::test::MetricsSetProtoFileExporter::Options::Options

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_set_proto_file_exporter.h, строка 28 · prototype

```
webrtc::test::MetricsSetProtoFileExporter::Options::Options(absl::string_view export_file_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984331"></a>

## webrtc::test::MetricsSetProtoFileExporter::Options::Options

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_set_proto_file_exporter.h, строка 29 · prototype

```
webrtc::test::MetricsSetProtoFileExporter::Options::Options(absl::string_view export_file_path,bool export_whole_time_series)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984332"></a>

## webrtc::test::MetricsSetProtoFileExporter::MetricsSetProtoFileExporter

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_set_proto_file_exporter.h, строка 38 · function

```
webrtc::test::MetricsSetProtoFileExporter::MetricsSetProtoFileExporter(const Options & options)
```

AST · строки 38–39

```
39 Инициализирует — : options_(options)
39 Пустое тело функции.
```

<a id="sym-1984333"></a>

## webrtc::test::MetricsSetProtoFileExporter::MetricsSetProtoFileExporter

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_set_proto_file_exporter.h, строка 41 · prototype

```
webrtc::test::MetricsSetProtoFileExporter::MetricsSetProtoFileExporter(const MetricsSetProtoFileExporter &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1984334"></a>

## webrtc::test::MetricsSetProtoFileExporter::operator =

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_set_proto_file_exporter.h, строка 42 · prototype

```
MetricsSetProtoFileExporter & webrtc::test::MetricsSetProtoFileExporter::operator =(const MetricsSetProtoFileExporter &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1984335"></a>

## webrtc::test::MetricsSetProtoFileExporter::Export

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/metrics_set_proto_file_exporter.h, строка 45 · prototype

```
bool webrtc::test::MetricsSetProtoFileExporter::Export(rtc::ArrayView<const Metric> metrics)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984336"></a>

## webrtc::test::PrintResultProxyMetricsExporter::~PrintResultProxyMetricsExporter

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/print_result_proxy_metrics_exporter.h, строка 24 · prototype

```
webrtc::test::PrintResultProxyMetricsExporter::~PrintResultProxyMetricsExporter()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984337"></a>

## webrtc::test::PrintResultProxyMetricsExporter::Export

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/print_result_proxy_metrics_exporter.h, строка 26 · prototype

```
bool webrtc::test::PrintResultProxyMetricsExporter::Export(rtc::ArrayView<const Metric> metrics)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984338"></a>

## webrtc::test::StdoutMetricsExporter::StdoutMetricsExporter

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/stdout_metrics_exporter.h, строка 24 · prototype

```
webrtc::test::StdoutMetricsExporter::StdoutMetricsExporter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984339"></a>

## webrtc::test::StdoutMetricsExporter::~StdoutMetricsExporter

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/stdout_metrics_exporter.h, строка 25 · prototype

```
webrtc::test::StdoutMetricsExporter::~StdoutMetricsExporter()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984340"></a>

## webrtc::test::StdoutMetricsExporter::StdoutMetricsExporter

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/stdout_metrics_exporter.h, строка 27 · prototype

```
webrtc::test::StdoutMetricsExporter::StdoutMetricsExporter(const StdoutMetricsExporter &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1984341"></a>

## webrtc::test::StdoutMetricsExporter::operator =

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/stdout_metrics_exporter.h, строка 28 · prototype

```
StdoutMetricsExporter & webrtc::test::StdoutMetricsExporter::operator =(const StdoutMetricsExporter &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1984342"></a>

## webrtc::test::StdoutMetricsExporter::Export

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/stdout_metrics_exporter.h, строка 30 · prototype

```
bool webrtc::test::StdoutMetricsExporter::Export(rtc::ArrayView<const Metric> metrics)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984343"></a>

## webrtc::test::StdoutMetricsExporter::PrintMetric

Source/ThirdParty/WebRTC/5414/Include/api/test/metrics/stdout_metrics_exporter.h, строка 33 · prototype

```
void webrtc::test::StdoutMetricsExporter::PrintMetric(const Metric & metric)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984344"></a>

## webrtc::MockDataChannelInterface::Create

Source/ThirdParty/WebRTC/5414/Include/api/test/mock_data_channel.h, строка 24 · function

```
rtc::scoped_refptr<MockDataChannelInterface> webrtc::MockDataChannelInterface::Create()
```

AST · строки 24–27

```
25 Возвращает rtc::scoped_refptr<MockDataChannelInterface>( new MockDataChannelInterface())
```

<a id="sym-1984345"></a>

## webrtc::MockDataChannelInterface::MockDataChannelInterface

Source/ThirdParty/WebRTC/5414/Include/api/test/mock_data_channel.h, строка 56 · prototype

```
webrtc::MockDataChannelInterface::MockDataChannelInterface()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984346"></a>

## webrtc::MockDtmfSender::Create

Source/ThirdParty/WebRTC/5414/Include/api/test/mock_dtmf_sender.h, строка 34 · function

```
rtc::scoped_refptr<MockDtmfSender> webrtc::MockDtmfSender::Create()
```

AST · строки 34–36

```
35 Возвращает rtc::make_ref_counted<MockDtmfSender>()
```

<a id="sym-1984347"></a>

## webrtc::MockDtmfSender::MockDtmfSender

Source/ThirdParty/WebRTC/5414/Include/api/test/mock_dtmf_sender.h, строка 49 · prototype

```
webrtc::MockDtmfSender::MockDtmfSender()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984348"></a>

## webrtc::MockAudioSource::Create

Source/ThirdParty/WebRTC/5414/Include/api/test/mock_media_stream_interface.h, строка 24 · function

```
rtc::scoped_refptr<MockAudioSource> webrtc::MockAudioSource::Create()
```

AST · строки 24–26

```
25 Возвращает rtc::scoped_refptr<MockAudioSource>(new MockAudioSource())
```

<a id="sym-1984349"></a>

## webrtc::MockAudioSource::MockAudioSource

Source/ThirdParty/WebRTC/5414/Include/api/test/mock_media_stream_interface.h, строка 52 · prototype

```
webrtc::MockAudioSource::MockAudioSource()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984350"></a>

## webrtc::MockAudioTrack::Create

Source/ThirdParty/WebRTC/5414/Include/api/test/mock_media_stream_interface.h, строка 57 · function

```
rtc::scoped_refptr<MockAudioTrack> webrtc::MockAudioTrack::Create()
```

AST · строки 57–59

```
58 Возвращает rtc::scoped_refptr<MockAudioTrack>(new MockAudioTrack())
```

<a id="sym-1984351"></a>

## webrtc::MockAudioTrack::MockAudioTrack

Source/ThirdParty/WebRTC/5414/Include/api/test/mock_media_stream_interface.h, строка 84 · prototype

```
webrtc::MockAudioTrack::MockAudioTrack()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984352"></a>

## webrtc::MockPeerConnectionFactoryInterface::Create

Source/ThirdParty/WebRTC/5414/Include/api/test/mock_peer_connection_factory_interface.h, строка 25 · function

```
rtc::scoped_refptr<MockPeerConnectionFactoryInterface> webrtc::MockPeerConnectionFactoryInterface::Create()
```

AST · строки 25–28

```
26 Возвращает rtc::scoped_refptr<MockPeerConnectionFactoryInterface>( new MockPeerConnectionFactoryInterface())
```

<a id="sym-1984353"></a>

## webrtc::MockPeerConnectionFactoryInterface::MockPeerConnectionFactoryInterface

Source/ThirdParty/WebRTC/5414/Include/api/test/mock_peer_connection_factory_interface.h, строка 76 · prototype

```
webrtc::MockPeerConnectionFactoryInterface::MockPeerConnectionFactoryInterface()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984354"></a>

## webrtc::MockPeerConnectionInterface::Create

Source/ThirdParty/WebRTC/5414/Include/api/test/mock_peerconnectioninterface.h, строка 30 · function

```
rtc::scoped_refptr<MockPeerConnectionInterface> webrtc::MockPeerConnectionInterface::Create()
```

AST · строки 30–32

```
31 Возвращает rtc::make_ref_counted<MockPeerConnectionInterface>()
```

<a id="sym-1984355"></a>

## webrtc::MockRtpTransceiver::MockRtpTransceiver

Source/ThirdParty/WebRTC/5414/Include/api/test/mock_rtp_transceiver.h, строка 24 · prototype

```
webrtc::MockRtpTransceiver::MockRtpTransceiver()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984356"></a>

## webrtc::MockRtpTransceiver::Create

Source/ThirdParty/WebRTC/5414/Include/api/test/mock_rtp_transceiver.h, строка 26 · function

```
rtc::scoped_refptr<MockRtpTransceiver> webrtc::MockRtpTransceiver::Create()
```

AST · строки 26–28

```
27 Возвращает rtc::make_ref_counted<MockRtpTransceiver>()
```

<a id="sym-1984357"></a>

## webrtc::MockRtpSender::Create

Source/ThirdParty/WebRTC/5414/Include/api/test/mock_rtpsender.h, строка 25 · function

```
rtc::scoped_refptr<MockRtpSender> webrtc::MockRtpSender::Create()
```

AST · строки 25–27

```
26 Возвращает rtc::make_ref_counted<MockRtpSender>()
```

<a id="sym-1984358"></a>

## webrtc::MockVideoBitrateAllocatorFactory::~MockVideoBitrateAllocatorFactory

Source/ThirdParty/WebRTC/5414/Include/api/test/mock_video_bitrate_allocator_factory.h, строка 24 · function

```
webrtc::MockVideoBitrateAllocatorFactory::~MockVideoBitrateAllocatorFactory()
```

Передаёт управление Die без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–24

```
24 Вызывает Die()
```

<a id="sym-1984359"></a>

## webrtc::MockVideoDecoder::MockVideoDecoder

Source/ThirdParty/WebRTC/5414/Include/api/test/mock_video_decoder.h, строка 42 · function

```
webrtc::MockVideoDecoder::MockVideoDecoder()
```

AST · строки 42–46

```
45 Вызывает ON_CALL(*this, Configure).WillByDefault(testing::Return(true))
```

<a id="sym-1984360"></a>

## webrtc::MockVideoDecoder::~MockVideoDecoder

Source/ThirdParty/WebRTC/5414/Include/api/test/mock_video_decoder.h, строка 48 · function

```
webrtc::MockVideoDecoder::~MockVideoDecoder()
```

Передаёт управление Destruct без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–48

```
48 Вызывает Destruct()
```

<a id="sym-1984361"></a>

## webrtc::MockVideoDecoderFactory::~MockVideoDecoderFactory

Source/ThirdParty/WebRTC/5414/Include/api/test/mock_video_decoder_factory.h, строка 26 · function

```
webrtc::MockVideoDecoderFactory::~MockVideoDecoderFactory()
```

Передаёт управление Die без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–26

```
26 Вызывает Die()
```

<a id="sym-1984362"></a>

## webrtc::MockVideoEncoderFactory::~MockVideoEncoderFactory

Source/ThirdParty/WebRTC/5414/Include/api/test/mock_video_encoder_factory.h, строка 26 · function

```
webrtc::MockVideoEncoderFactory::~MockVideoEncoderFactory()
```

Передаёт управление Die без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–26

```
26 Вызывает Die()
```

<a id="sym-1984363"></a>

## webrtc::MockVideoTrack::Create

Source/ThirdParty/WebRTC/5414/Include/api/test/mock_video_track.h, строка 26 · function

```
rtc::scoped_refptr<MockVideoTrack> webrtc::MockVideoTrack::Create()
```

AST · строки 26–28

```
27 Возвращает rtc::scoped_refptr<MockVideoTrack>(new MockVideoTrack())
```

<a id="sym-1984364"></a>

## webrtc::test::NetEqSimulator::~NetEqSimulator

Source/ThirdParty/WebRTC/5414/Include/api/test/neteq_simulator.h, строка 24 · prototype

```
webrtc::test::NetEqSimulator::~NetEqSimulator()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984365"></a>

## webrtc::test::NetEqSimulator::SimulationStepResult::SimulationStepResult

Source/ThirdParty/WebRTC/5414/Include/api/test/neteq_simulator.h, строка 30 · prototype

```
webrtc::test::NetEqSimulator::SimulationStepResult::SimulationStepResult()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984366"></a>

## webrtc::test::NetEqSimulator::SimulationStepResult::SimulationStepResult

Source/ThirdParty/WebRTC/5414/Include/api/test/neteq_simulator.h, строка 31 · prototype

```
webrtc::test::NetEqSimulator::SimulationStepResult::SimulationStepResult(const SimulationStepResult & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984367"></a>

## webrtc::test::NetEqSimulator::SimulationStepResult::~SimulationStepResult

Source/ThirdParty/WebRTC/5414/Include/api/test/neteq_simulator.h, строка 32 · prototype

```
webrtc::test::NetEqSimulator::SimulationStepResult::~SimulationStepResult()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984368"></a>

## webrtc::test::NetEqSimulator::NetEqState::NetEqState

Source/ThirdParty/WebRTC/5414/Include/api/test/neteq_simulator.h, строка 44 · prototype

```
webrtc::test::NetEqSimulator::NetEqState::NetEqState()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984369"></a>

## webrtc::test::NetEqSimulator::NetEqState::NetEqState

Source/ThirdParty/WebRTC/5414/Include/api/test/neteq_simulator.h, строка 45 · prototype

```
webrtc::test::NetEqSimulator::NetEqState::NetEqState(const NetEqState & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984370"></a>

## webrtc::test::NetEqSimulator::NetEqState::~NetEqState

Source/ThirdParty/WebRTC/5414/Include/api/test/neteq_simulator.h, строка 46 · prototype

```
webrtc::test::NetEqSimulator::NetEqState::~NetEqState()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984371"></a>

## webrtc::test::NetEqSimulator::Run

Source/ThirdParty/WebRTC/5414/Include/api/test/neteq_simulator.h, строка 65 · prototype

```
int64_t webrtc::test::NetEqSimulator::Run()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984372"></a>

## webrtc::test::NetEqSimulator::RunToNextGetAudio

Source/ThirdParty/WebRTC/5414/Include/api/test/neteq_simulator.h, строка 69 · prototype

```
SimulationStepResult webrtc::test::NetEqSimulator::RunToNextGetAudio()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984373"></a>

## webrtc::test::NetEqSimulator::SetNextAction

Source/ThirdParty/WebRTC/5414/Include/api/test/neteq_simulator.h, строка 73 · prototype

```
void webrtc::test::NetEqSimulator::SetNextAction(Action next_operation)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984374"></a>

## webrtc::test::NetEqSimulator::GetNetEqState

Source/ThirdParty/WebRTC/5414/Include/api/test/neteq_simulator.h, строка 76 · prototype

```
NetEqState webrtc::test::NetEqSimulator::GetNetEqState()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984375"></a>

## webrtc::test::NetEqSimulatorFactory::NetEqSimulatorFactory

Source/ThirdParty/WebRTC/5414/Include/api/test/neteq_simulator_factory.h, строка 29 · prototype

```
webrtc::test::NetEqSimulatorFactory::NetEqSimulatorFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984376"></a>

## webrtc::test::NetEqSimulatorFactory::~NetEqSimulatorFactory

Source/ThirdParty/WebRTC/5414/Include/api/test/neteq_simulator_factory.h, строка 30 · prototype

```
webrtc::test::NetEqSimulatorFactory::~NetEqSimulatorFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984377"></a>

## webrtc::test::NetEqSimulatorFactory::CreateSimulatorFromFile

Source/ThirdParty/WebRTC/5414/Include/api/test/neteq_simulator_factory.h, строка 54 · prototype

```
std::unique_ptr<NetEqSimulator> webrtc::test::NetEqSimulatorFactory::CreateSimulatorFromFile(absl::string_view event_log_filename,absl::string_view replacement_audio_filename,Config simulation_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984378"></a>

## webrtc::test::NetEqSimulatorFactory::CreateSimulatorFromString

Source/ThirdParty/WebRTC/5414/Include/api/test/neteq_simulator_factory.h, строка 59 · prototype

```
std::unique_ptr<NetEqSimulator> webrtc::test::NetEqSimulatorFactory::CreateSimulatorFromString(absl::string_view event_log_file_contents,absl::string_view replacement_audio_file,Config simulation_config)
```

Комментарий исходника

```
The same as above, but pass the file contents as a string.
```

<a id="sym-1984379"></a>

## webrtc::CreateRandomWalkCrossTraffic

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/create_cross_traffic.h, строка 22 · prototype

```
std::unique_ptr<CrossTrafficGenerator> webrtc::CreateRandomWalkCrossTraffic(CrossTrafficRoute * traffic_route,RandomWalkConfig config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984380"></a>

## webrtc::CreatePulsedPeaksCrossTraffic

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/create_cross_traffic.h, строка 26 · prototype

```
std::unique_ptr<CrossTrafficGenerator> webrtc::CreatePulsedPeaksCrossTraffic(CrossTrafficRoute * traffic_route,PulsedPeaksConfig config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984381"></a>

## webrtc::CreateFakeTcpCrossTraffic

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/create_cross_traffic.h, строка 30 · prototype

```
std::unique_ptr<CrossTrafficGenerator> webrtc::CreateFakeTcpCrossTraffic(EmulatedRoute * send_route,EmulatedRoute * ret_route,FakeTcpConfig config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984382"></a>

## webrtc::CrossTrafficRoute::~CrossTrafficRoute

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/cross_traffic.h, строка 28 · prototype

```
webrtc::CrossTrafficRoute::~CrossTrafficRoute()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984383"></a>

## webrtc::CrossTrafficRoute::TriggerPacketBurst

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/cross_traffic.h, строка 31 · prototype

```
void webrtc::CrossTrafficRoute::TriggerPacketBurst(size_t num_packets,size_t packet_size)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984384"></a>

## webrtc::CrossTrafficRoute::SendPacket

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/cross_traffic.h, строка 34 · prototype

```
void webrtc::CrossTrafficRoute::SendPacket(size_t packet_size)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984385"></a>

## webrtc::CrossTrafficRoute::NetworkDelayedAction

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/cross_traffic.h, строка 36 · prototype

```
void webrtc::CrossTrafficRoute::NetworkDelayedAction(size_t packet_size,std::function<void ()> action)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984386"></a>

## webrtc::CrossTrafficGenerator::~CrossTrafficGenerator

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/cross_traffic.h, строка 44 · prototype

```
webrtc::CrossTrafficGenerator::~CrossTrafficGenerator()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984387"></a>

## webrtc::CrossTrafficGenerator::GetProcessInterval

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/cross_traffic.h, строка 47 · prototype

```
TimeDelta webrtc::CrossTrafficGenerator::GetProcessInterval() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984388"></a>

## webrtc::CrossTrafficGenerator::Process

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/cross_traffic.h, строка 51 · prototype

```
void webrtc::CrossTrafficGenerator::Process(Timestamp at_time)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984389"></a>

## webrtc::EmulatedIpPacket::EmulatedIpPacket

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 31 · prototype

```
webrtc::EmulatedIpPacket::EmulatedIpPacket(const rtc::SocketAddress & from,const rtc::SocketAddress & to,rtc::CopyOnWriteBuffer data,Timestamp arrival_time,uint16_t application_overhead=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984390"></a>

## webrtc::EmulatedIpPacket::~EmulatedIpPacket

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 36 · prototype

```
webrtc::EmulatedIpPacket::~EmulatedIpPacket()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984391"></a>

## webrtc::EmulatedIpPacket::EmulatedIpPacket

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 38 · prototype

```
webrtc::EmulatedIpPacket::EmulatedIpPacket(const EmulatedIpPacket &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1984392"></a>

## webrtc::EmulatedIpPacket::operator =

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 39 · prototype

```
EmulatedIpPacket & webrtc::EmulatedIpPacket::operator =(const EmulatedIpPacket &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1984393"></a>

## webrtc::EmulatedIpPacket::EmulatedIpPacket

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 41 · prototype

```
webrtc::EmulatedIpPacket::EmulatedIpPacket(EmulatedIpPacket &&)
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984394"></a>

## webrtc::EmulatedIpPacket::operator =

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 42 · prototype

```
EmulatedIpPacket & webrtc::EmulatedIpPacket::operator =(EmulatedIpPacket &&)
```

Явное объявление · строки 42–42

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1984395"></a>

## webrtc::EmulatedIpPacket::size

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 44 · function

```
size_t webrtc::EmulatedIpPacket::size() const
```

Возвращает результат data.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает data.size()
```

<a id="sym-1984396"></a>

## webrtc::EmulatedIpPacket::cdata

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 45 · function

```
const uint8_t * webrtc::EmulatedIpPacket::cdata() const
```

Возвращает результат data.cdata без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает data.cdata()
```

<a id="sym-1984397"></a>

## webrtc::EmulatedIpPacket::ip_packet_size

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 47 · function

```
size_t webrtc::EmulatedIpPacket::ip_packet_size() const
```

AST · строки 47–47

```
47 Возвращает size() + headers_size
```

<a id="sym-1984398"></a>

## webrtc::EmulatedNetworkReceiverInterface::~EmulatedNetworkReceiverInterface

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 60 · prototype

```
webrtc::EmulatedNetworkReceiverInterface::~EmulatedNetworkReceiverInterface()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984399"></a>

## webrtc::EmulatedNetworkReceiverInterface::OnPacketReceived

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 62 · prototype

```
void webrtc::EmulatedNetworkReceiverInterface::OnPacketReceived(EmulatedIpPacket packet)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984400"></a>

## webrtc::EmulatedNetworkOutgoingStats::AverageSendRate

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 83 · prototype

```
DataRate webrtc::EmulatedNetworkOutgoingStats::AverageSendRate() const
```

Комментарий исходника

```
Returns average send rate. Requires that at least 2 packets were sent.
```

<a id="sym-1984401"></a>

## webrtc::EmulatedNetworkIncomingStats::AverageReceiveRate

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 119 · prototype

```
DataRate webrtc::EmulatedNetworkIncomingStats::AverageReceiveRate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984402"></a>

## webrtc::EmulatedNetworkStats::PacketsSent

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 123 · function

```
int64_t webrtc::EmulatedNetworkStats::PacketsSent() const
```

AST · строки 123–123

```
123 Возвращает overall_outgoing_stats.packets_sent
```

<a id="sym-1984403"></a>

## webrtc::EmulatedNetworkStats::BytesSent

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 125 · function

```
DataSize webrtc::EmulatedNetworkStats::BytesSent() const
```

AST · строки 125–125

```
125 Возвращает overall_outgoing_stats.bytes_sent
```

<a id="sym-1984404"></a>

## webrtc::EmulatedNetworkStats::SentPacketsSizeCounter

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 131 · function

```
const SamplesStatsCounter & webrtc::EmulatedNetworkStats::SentPacketsSizeCounter() const
```

Границы Ctags · строки 131–133

```
132 Возвращает overall_outgoing_stats.sent_packets_size
```

<a id="sym-1984405"></a>

## webrtc::EmulatedNetworkStats::FirstSentPacketSize

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 135 · function

```
DataSize webrtc::EmulatedNetworkStats::FirstSentPacketSize() const
```

AST · строки 135–137

```
136 Возвращает overall_outgoing_stats.first_sent_packet_size
```

<a id="sym-1984406"></a>

## webrtc::EmulatedNetworkStats::FirstPacketSentTime

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 141 · function

```
Timestamp webrtc::EmulatedNetworkStats::FirstPacketSentTime() const
```

AST · строки 141–143

```
142 Возвращает overall_outgoing_stats.first_packet_sent_time
```

<a id="sym-1984407"></a>

## webrtc::EmulatedNetworkStats::LastPacketSentTime

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 147 · function

```
Timestamp webrtc::EmulatedNetworkStats::LastPacketSentTime() const
```

AST · строки 147–149

```
148 Возвращает overall_outgoing_stats.last_packet_sent_time
```

<a id="sym-1984408"></a>

## webrtc::EmulatedNetworkStats::AverageSendRate

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 151 · function

```
DataRate webrtc::EmulatedNetworkStats::AverageSendRate() const
```

Возвращает результат overall_outgoing_stats.AverageSendRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–153

```
152 Возвращает overall_outgoing_stats.AverageSendRate()
```

<a id="sym-1984409"></a>

## webrtc::EmulatedNetworkStats::PacketsReceived

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 156 · function

```
int64_t webrtc::EmulatedNetworkStats::PacketsReceived() const
```

AST · строки 156–158

```
157 Возвращает overall_incoming_stats.packets_received
```

<a id="sym-1984410"></a>

## webrtc::EmulatedNetworkStats::BytesReceived

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 161 · function

```
DataSize webrtc::EmulatedNetworkStats::BytesReceived() const
```

AST · строки 161–163

```
162 Возвращает overall_incoming_stats.bytes_received
```

<a id="sym-1984411"></a>

## webrtc::EmulatedNetworkStats::ReceivedPacketsSizeCounter

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 169 · function

```
const SamplesStatsCounter & webrtc::EmulatedNetworkStats::ReceivedPacketsSizeCounter() const
```

Границы Ctags · строки 169–171

```
170 Возвращает overall_incoming_stats.received_packets_size
```

<a id="sym-1984412"></a>

## webrtc::EmulatedNetworkStats::PacketsDiscardedNoReceiver

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 174 · function

```
int64_t webrtc::EmulatedNetworkStats::PacketsDiscardedNoReceiver() const
```

AST · строки 174–176

```
175 Возвращает overall_incoming_stats.packets_discarded_no_receiver
```

<a id="sym-1984413"></a>

## webrtc::EmulatedNetworkStats::BytesDiscardedNoReceiver

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 179 · function

```
DataSize webrtc::EmulatedNetworkStats::BytesDiscardedNoReceiver() const
```

AST · строки 179–181

```
180 Возвращает overall_incoming_stats.bytes_discarded_no_receiver
```

<a id="sym-1984414"></a>

## webrtc::EmulatedNetworkStats::PacketsDiscardedNoReceiverSizeCounter

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 188 · function

```
const SamplesStatsCounter & webrtc::EmulatedNetworkStats::PacketsDiscardedNoReceiverSizeCounter() const
```

Границы Ctags · строки 188–190

```
189 Возвращает overall_incoming_stats.packets_discarded_no_receiver_size
```

<a id="sym-1984415"></a>

## webrtc::EmulatedNetworkStats::FirstReceivedPacketSize

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 192 · function

```
DataSize webrtc::EmulatedNetworkStats::FirstReceivedPacketSize() const
```

AST · строки 192–194

```
193 Возвращает overall_incoming_stats.first_received_packet_size
```

<a id="sym-1984416"></a>

## webrtc::EmulatedNetworkStats::FirstPacketReceivedTime

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 198 · function

```
Timestamp webrtc::EmulatedNetworkStats::FirstPacketReceivedTime() const
```

AST · строки 198–200

```
199 Возвращает overall_incoming_stats.first_packet_received_time
```

<a id="sym-1984417"></a>

## webrtc::EmulatedNetworkStats::LastPacketReceivedTime

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 204 · function

```
Timestamp webrtc::EmulatedNetworkStats::LastPacketReceivedTime() const
```

AST · строки 204–206

```
205 Возвращает overall_incoming_stats.last_packet_received_time
```

<a id="sym-1984418"></a>

## webrtc::EmulatedNetworkStats::AverageReceiveRate

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 208 · function

```
DataRate webrtc::EmulatedNetworkStats::AverageReceiveRate() const
```

Возвращает результат overall_incoming_stats.AverageReceiveRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–210

```
209 Возвращает overall_incoming_stats.AverageReceiveRate()
```

<a id="sym-1984419"></a>

## webrtc::EmulatedEndpoint::SendPacket

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 245 · prototype

```
void webrtc::EmulatedEndpoint::SendPacket(const rtc::SocketAddress & from,const rtc::SocketAddress & to,rtc::CopyOnWriteBuffer packet_data,uint16_t application_overhead=0)
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984420"></a>

## webrtc::EmulatedEndpoint::BindReceiver

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 262 · prototype

```
absl::optional<uint16_t> webrtc::EmulatedEndpoint::BindReceiver(uint16_t desired_port,EmulatedNetworkReceiverInterface * receiver)
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984421"></a>

## webrtc::EmulatedEndpoint::UnbindReceiver

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 268 · prototype

```
void webrtc::EmulatedEndpoint::UnbindReceiver(uint16_t port)
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984422"></a>

## webrtc::EmulatedEndpoint::BindDefaultReceiver

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 271 · prototype

```
void webrtc::EmulatedEndpoint::BindDefaultReceiver(EmulatedNetworkReceiverInterface * receiver)
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984423"></a>

## webrtc::EmulatedEndpoint::UnbindDefaultReceiver

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 275 · prototype

```
void webrtc::EmulatedEndpoint::UnbindDefaultReceiver()
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984424"></a>

## webrtc::EmulatedEndpoint::GetPeerLocalAddress

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 276 · prototype

```
rtc::IPAddress webrtc::EmulatedEndpoint::GetPeerLocalAddress() const
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984425"></a>

## webrtc::EmulatedEndpoint::EmulatedEndpoint

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 283 · prototype

```
webrtc::EmulatedEndpoint::EmulatedEndpoint()
```

Явное объявление · строки 283–283

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984426"></a>

## webrtc::TcpMessageRoute::SendMessage

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 296 · prototype

```
void webrtc::TcpMessageRoute::SendMessage(size_t size,std::function<void ()> on_received)
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984427"></a>

## webrtc::TcpMessageRoute::~TcpMessageRoute

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation/network_emulation_interfaces.h, строка 299 · prototype

```
webrtc::TcpMessageRoute::~TcpMessageRoute()
```

Явное объявление · строки 299–299

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984428"></a>

## webrtc::EmulatedTURNServerInterface::~EmulatedTURNServerInterface

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 98 · function

```
webrtc::EmulatedTURNServerInterface::~EmulatedTURNServerInterface()
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-1984429"></a>

## webrtc::EmulatedTURNServerInterface::GetIceServerConfig

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 101 · prototype

```
IceServerConfig webrtc::EmulatedTURNServerInterface::GetIceServerConfig() const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984430"></a>

## webrtc::EmulatedTURNServerInterface::GetClientEndpoint

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 105 · prototype

```
EmulatedEndpoint * webrtc::EmulatedTURNServerInterface::GetClientEndpoint() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984431"></a>

## webrtc::EmulatedTURNServerInterface::GetClientEndpointAddress

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 109 · prototype

```
rtc::SocketAddress webrtc::EmulatedTURNServerInterface::GetClientEndpointAddress() const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984432"></a>

## webrtc::EmulatedTURNServerInterface::GetPeerEndpoint

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 113 · prototype

```
EmulatedEndpoint * webrtc::EmulatedTURNServerInterface::GetPeerEndpoint() const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984433"></a>

## webrtc::EmulatedNetworkManagerInterface::~EmulatedNetworkManagerInterface

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 121 · prototype

```
webrtc::EmulatedNetworkManagerInterface::~EmulatedNetworkManagerInterface()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984434"></a>

## webrtc::EmulatedNetworkManagerInterface::network_thread

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 126 · prototype

```
rtc::Thread * webrtc::EmulatedNetworkManagerInterface::network_thread()
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984435"></a>

## webrtc::EmulatedNetworkManagerInterface::network_manager

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 130 · prototype

```
rtc::NetworkManager * webrtc::EmulatedNetworkManagerInterface::network_manager()
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984436"></a>

## webrtc::EmulatedNetworkManagerInterface::packet_socket_factory

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 134 · prototype

```
rtc::PacketSocketFactory * webrtc::EmulatedNetworkManagerInterface::packet_socket_factory()
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984437"></a>

## webrtc::EmulatedNetworkManagerInterface::network_dependencies

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 135 · function

```
webrtc::webrtc_pc_e2e::PeerNetworkDependencies webrtc::EmulatedNetworkManagerInterface::network_dependencies()
```

AST · строки 135–137

```
136 Возвращает {network_thread(), network_manager(), packet_socket_factory()}
```

<a id="sym-1984438"></a>

## webrtc::EmulatedNetworkManagerInterface::endpoints

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 140 · prototype

```
std::vector<EmulatedEndpoint * > webrtc::EmulatedNetworkManagerInterface::endpoints() const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984439"></a>

## webrtc::EmulatedNetworkManagerInterface::GetStats

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 146 · prototype

```
void webrtc::EmulatedNetworkManagerInterface::GetStats(std::function<void (std::unique_ptr<EmulatedNetworkStats>)> stats_callback) const
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984440"></a>

## webrtc::EmulatedNetworkManagerInterface::GetStats

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 149 · prototype

```
void webrtc::EmulatedNetworkManagerInterface::GetStats(std::function<void (EmulatedNetworkStats)> stats_callback) const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984441"></a>

## webrtc::AbslParseFlag

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 159 · prototype

```
bool webrtc::AbslParseFlag(absl::string_view text,TimeMode * mode,std::string * error)
```

Комментарий исходника

```
Called implicitly when parsing an ABSL_FLAG of type TimeMode.
from the command line flag value `text`.
Returns `true` and sets `*mode` on success;
returns `false` and sets `*error` on failure.
```

<a id="sym-1984442"></a>

## webrtc::AbslUnparseFlag

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 163 · prototype

```
std::string webrtc::AbslUnparseFlag(TimeMode mode)
```

Комментарий исходника

```
AbslUnparseFlag returns a textual flag value corresponding to the TimeMode
`mode`.
```

<a id="sym-1984443"></a>

## webrtc::NetworkEmulationManager::SimulatedNetworkNode::Builder::Builder

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 178 · function

```
webrtc::NetworkEmulationManager::SimulatedNetworkNode::Builder::Builder(NetworkEmulationManager * net)
```

AST · строки 178–178

```
178 Инициализирует — : net_(net)
178 Пустое тело функции.
```

<a id="sym-1984444"></a>

## webrtc::NetworkEmulationManager::SimulatedNetworkNode::Builder::Builder

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 179 · function

```
webrtc::NetworkEmulationManager::SimulatedNetworkNode::Builder::Builder()
```

AST · строки 179–179

```
179 Инициализирует — : net_(nullptr)
179 Пустое тело функции.
```

<a id="sym-1984445"></a>

## webrtc::NetworkEmulationManager::SimulatedNetworkNode::Builder::Builder

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 180 · prototype

```
webrtc::NetworkEmulationManager::SimulatedNetworkNode::Builder::Builder(const Builder &)
```

Явное объявление · строки 180–180

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984446"></a>

## webrtc::NetworkEmulationManager::SimulatedNetworkNode::Builder::config

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 183 · prototype

```
Builder & webrtc::NetworkEmulationManager::SimulatedNetworkNode::Builder::config(BuiltInNetworkBehaviorConfig config)
```

Комментарий исходника

```
Sets the config state, note that this will replace any previously set
values.
```

<a id="sym-1984447"></a>

## webrtc::NetworkEmulationManager::SimulatedNetworkNode::Builder::delay_ms

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 184 · prototype

```
Builder & webrtc::NetworkEmulationManager::SimulatedNetworkNode::Builder::delay_ms(int queue_delay_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984448"></a>

## webrtc::NetworkEmulationManager::SimulatedNetworkNode::Builder::capacity_kbps

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 185 · prototype

```
Builder & webrtc::NetworkEmulationManager::SimulatedNetworkNode::Builder::capacity_kbps(int link_capacity_kbps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984449"></a>

## webrtc::NetworkEmulationManager::SimulatedNetworkNode::Builder::capacity_Mbps

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 186 · prototype

```
Builder & webrtc::NetworkEmulationManager::SimulatedNetworkNode::Builder::capacity_Mbps(int link_capacity_Mbps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984450"></a>

## webrtc::NetworkEmulationManager::SimulatedNetworkNode::Builder::loss

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 187 · prototype

```
Builder & webrtc::NetworkEmulationManager::SimulatedNetworkNode::Builder::loss(double loss_rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984451"></a>

## webrtc::NetworkEmulationManager::SimulatedNetworkNode::Builder::packet_queue_length

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 188 · prototype

```
Builder & webrtc::NetworkEmulationManager::SimulatedNetworkNode::Builder::packet_queue_length(int max_queue_length_in_packets)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984452"></a>

## webrtc::NetworkEmulationManager::SimulatedNetworkNode::Builder::Build

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 189 · prototype

```
SimulatedNetworkNode webrtc::NetworkEmulationManager::SimulatedNetworkNode::Builder::Build(uint64_t random_seed=1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984453"></a>

## webrtc::NetworkEmulationManager::SimulatedNetworkNode::Builder::Build

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 190 · prototype

```
SimulatedNetworkNode webrtc::NetworkEmulationManager::SimulatedNetworkNode::Builder::Build(NetworkEmulationManager * net,uint64_t random_seed=1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984454"></a>

## webrtc::NetworkEmulationManager::~NetworkEmulationManager

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 198 · prototype

```
webrtc::NetworkEmulationManager::~NetworkEmulationManager()
```

Явное объявление · строки 198–198

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984455"></a>

## webrtc::NetworkEmulationManager::time_controller

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 200 · prototype

```
TimeController * webrtc::NetworkEmulationManager::time_controller()
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984456"></a>

## webrtc::NetworkEmulationManager::time_mode

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 202 · prototype

```
TimeMode webrtc::NetworkEmulationManager::time_mode() const
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984457"></a>

## webrtc::NetworkEmulationManager::CreateUnconstrainedEmulatedNode

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 206 · function

```
EmulatedNetworkNode * webrtc::NetworkEmulationManager::CreateUnconstrainedEmulatedNode()
```

AST · строки 206–208

```
207 Возвращает CreateEmulatedNode(BuiltInNetworkBehaviorConfig())
```

<a id="sym-1984458"></a>

## webrtc::NetworkEmulationManager::CreateEmulatedNode

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 213 · prototype

```
EmulatedNetworkNode * webrtc::NetworkEmulationManager::CreateEmulatedNode(BuiltInNetworkBehaviorConfig config,uint64_t random_seed=1)
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984459"></a>

## webrtc::NetworkEmulationManager::CreateEmulatedNode

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 219 · prototype

```
EmulatedNetworkNode * webrtc::NetworkEmulationManager::CreateEmulatedNode(std::unique_ptr<NetworkBehaviorInterface> network_behavior)
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984460"></a>

## webrtc::NetworkEmulationManager::NodeBuilder

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 222 · prototype

```
SimulatedNetworkNode::Builder webrtc::NetworkEmulationManager::NodeBuilder()
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984461"></a>

## webrtc::NetworkEmulationManager::CreateEndpoint

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 226 · prototype

```
EmulatedEndpoint * webrtc::NetworkEmulationManager::CreateEndpoint(EmulatedEndpointConfig config)
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984462"></a>

## webrtc::NetworkEmulationManager::EnableEndpoint

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 229 · prototype

```
void webrtc::NetworkEmulationManager::EnableEndpoint(EmulatedEndpoint * endpoint)
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984463"></a>

## webrtc::NetworkEmulationManager::DisableEndpoint

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 232 · prototype

```
void webrtc::NetworkEmulationManager::DisableEndpoint(EmulatedEndpoint * endpoint)
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984464"></a>

## webrtc::NetworkEmulationManager::CreateRoute

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 254 · prototype

```
EmulatedRoute * webrtc::NetworkEmulationManager::CreateRoute(EmulatedEndpoint * from,const std::vector<EmulatedNetworkNode * > & via_nodes,EmulatedEndpoint * to)
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984465"></a>

## webrtc::NetworkEmulationManager::CreateRoute

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 262 · prototype

```
EmulatedRoute * webrtc::NetworkEmulationManager::CreateRoute(const std::vector<EmulatedNetworkNode * > & via_nodes)
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984466"></a>

## webrtc::NetworkEmulationManager::CreateDefaultRoute

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 289 · prototype

```
EmulatedRoute * webrtc::NetworkEmulationManager::CreateDefaultRoute(EmulatedEndpoint * from,const std::vector<EmulatedNetworkNode * > & via_nodes,EmulatedEndpoint * to)
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984467"></a>

## webrtc::NetworkEmulationManager::ClearRoute

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 298 · prototype

```
void webrtc::NetworkEmulationManager::ClearRoute(EmulatedRoute * route)
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984468"></a>

## webrtc::NetworkEmulationManager::CreateTcpRoute

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 304 · prototype

```
TcpMessageRoute * webrtc::NetworkEmulationManager::CreateTcpRoute(EmulatedRoute * send_route,EmulatedRoute * ret_route)
```

Явное объявление · строки 304–304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984469"></a>

## webrtc::NetworkEmulationManager::CreateCrossTrafficRoute

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 309 · prototype

```
CrossTrafficRoute * webrtc::NetworkEmulationManager::CreateCrossTrafficRoute(const std::vector<EmulatedNetworkNode * > & via_nodes)
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984470"></a>

## webrtc::NetworkEmulationManager::StartCrossTraffic

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 314 · prototype

```
CrossTrafficGenerator * webrtc::NetworkEmulationManager::StartCrossTraffic(std::unique_ptr<CrossTrafficGenerator> generator)
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984471"></a>

## webrtc::NetworkEmulationManager::StopCrossTraffic

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 319 · prototype

```
void webrtc::NetworkEmulationManager::StopCrossTraffic(CrossTrafficGenerator * generator)
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984472"></a>

## webrtc::NetworkEmulationManager::CreateEmulatedNetworkManagerInterface

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 327 · prototype

```
EmulatedNetworkManagerInterface * webrtc::NetworkEmulationManager::CreateEmulatedNetworkManagerInterface(const std::vector<EmulatedEndpoint * > & endpoints)
```

Явное объявление · строки 327–327

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984473"></a>

## webrtc::NetworkEmulationManager::GetStats

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 334 · prototype

```
void webrtc::NetworkEmulationManager::GetStats(rtc::ArrayView<EmulatedEndpoint * const> endpoints,std::function<void (std::unique_ptr<EmulatedNetworkStats>)> stats_callback)
```

Явное объявление · строки 334–334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984474"></a>

## webrtc::NetworkEmulationManager::GetStats

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 338 · prototype

```
void webrtc::NetworkEmulationManager::GetStats(rtc::ArrayView<EmulatedEndpoint * const> endpoints,std::function<void (EmulatedNetworkStats)> stats_callback)
```

Явное объявление · строки 338–338

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984475"></a>

## webrtc::NetworkEmulationManager::CreateTURNServer

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 346 · prototype

```
EmulatedTURNServerInterface * webrtc::NetworkEmulationManager::CreateTURNServer(EmulatedTURNServerConfig config)
```

Явное объявление · строки 346–346

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984476"></a>

## webrtc::NetworkEmulationManager::CreateEndpointPairWithTwoWayRoutes

Source/ThirdParty/WebRTC/5414/Include/api/test/network_emulation_manager.h, строка 351 · prototype

```
std::pair<EmulatedNetworkManagerInterface *,EmulatedNetworkManagerInterface * > webrtc::NetworkEmulationManager::CreateEndpointPairWithTwoWayRoutes(const BuiltInNetworkBehaviorConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984477"></a>

## webrtc::webrtc_pc_e2e::ScreenShareConfig::ScreenShareConfig

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 99 · prototype

```
webrtc::webrtc_pc_e2e::ScreenShareConfig::ScreenShareConfig(TimeDelta slide_change_interval)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984478"></a>

## webrtc::webrtc_pc_e2e::VideoSimulcastConfig::VideoSimulcastConfig

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 139 · prototype

```
webrtc::webrtc_pc_e2e::VideoSimulcastConfig::VideoSimulcastConfig(int simulcast_streams_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984479"></a>

## webrtc::webrtc_pc_e2e::EmulatedSFUConfig::EmulatedSFUConfig

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 158 · prototype

```
webrtc::webrtc_pc_e2e::EmulatedSFUConfig::EmulatedSFUConfig()
```

Явное объявление · строки 158–158

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984480"></a>

## webrtc::webrtc_pc_e2e::EmulatedSFUConfig::EmulatedSFUConfig

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 159 · prototype

```
webrtc::webrtc_pc_e2e::EmulatedSFUConfig::EmulatedSFUConfig(int target_layer_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984481"></a>

## webrtc::webrtc_pc_e2e::EmulatedSFUConfig::EmulatedSFUConfig

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 160 · prototype

```
webrtc::webrtc_pc_e2e::EmulatedSFUConfig::EmulatedSFUConfig(absl::optional<int> target_layer_index,absl::optional<int> target_temporal_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984482"></a>

## webrtc::webrtc_pc_e2e::VideoResolution::VideoResolution

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 197 · prototype

```
webrtc::webrtc_pc_e2e::VideoResolution::VideoResolution(size_t width,size_t height,int32_t fps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984483"></a>

## webrtc::webrtc_pc_e2e::VideoResolution::VideoResolution

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 198 · prototype

```
webrtc::webrtc_pc_e2e::VideoResolution::VideoResolution(Spec spec=Spec::kNone)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984484"></a>

## webrtc::webrtc_pc_e2e::VideoResolution::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 200 · prototype

```
bool webrtc::webrtc_pc_e2e::VideoResolution::operator ==(const VideoResolution & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984485"></a>

## webrtc::webrtc_pc_e2e::VideoResolution::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 201 · prototype

```
bool webrtc::webrtc_pc_e2e::VideoResolution::operator !=(const VideoResolution & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984486"></a>

## webrtc::webrtc_pc_e2e::VideoResolution::width

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 203 · function

```
size_t webrtc::webrtc_pc_e2e::VideoResolution::width() const
```

AST · строки 203–203

```
203 Возвращает width_
```

<a id="sym-1984487"></a>

## webrtc::webrtc_pc_e2e::VideoResolution::set_width

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 204 · function

```
void webrtc::webrtc_pc_e2e::VideoResolution::set_width(size_t width)
```

Выполняет присваивание width_ из width. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 204–204

```
204 Записывает в width_ значение width
```

<a id="sym-1984488"></a>

## webrtc::webrtc_pc_e2e::VideoResolution::height

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 205 · function

```
size_t webrtc::webrtc_pc_e2e::VideoResolution::height() const
```

AST · строки 205–205

```
205 Возвращает height_
```

<a id="sym-1984489"></a>

## webrtc::webrtc_pc_e2e::VideoResolution::set_height

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 206 · function

```
void webrtc::webrtc_pc_e2e::VideoResolution::set_height(size_t height)
```

Выполняет присваивание height_ из height. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 206–206

```
206 Записывает в height_ значение height
```

<a id="sym-1984490"></a>

## webrtc::webrtc_pc_e2e::VideoResolution::fps

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 207 · function

```
int32_t webrtc::webrtc_pc_e2e::VideoResolution::fps() const
```

AST · строки 207–207

```
207 Возвращает fps_
```

<a id="sym-1984491"></a>

## webrtc::webrtc_pc_e2e::VideoResolution::set_fps

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 208 · function

```
void webrtc::webrtc_pc_e2e::VideoResolution::set_fps(int32_t fps)
```

Выполняет присваивание fps_ из fps. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 208–208

```
208 Записывает в fps_ значение fps
```

<a id="sym-1984492"></a>

## webrtc::webrtc_pc_e2e::VideoResolution::IsRegular

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 212 · prototype

```
bool webrtc::webrtc_pc_e2e::VideoResolution::IsRegular() const
```

Комментарий исходника

```
Returns if it is a regular resolution or not. The resolution is regular
if it's spec is `Spec::kNone`.
```

<a id="sym-1984493"></a>

## webrtc::webrtc_pc_e2e::VideoResolution::ToString

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 214 · prototype

```
std::string webrtc::webrtc_pc_e2e::VideoResolution::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984494"></a>

## webrtc::webrtc_pc_e2e::VideoDumpOptions::VideoDumpOptions

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 245 · prototype

```
webrtc::webrtc_pc_e2e::VideoDumpOptions::VideoDumpOptions(absl::string_view output_directory,int sampling_modulo=kDefaultSamplingModulo,bool export_frame_ids=false,std::function<std::unique_ptr<test::VideoFrameWriter> (absl::string_view file_name_prefix,const VideoResolution & resolution)> video_frame_writer_factory=Y4mVideoFrameWriterFactory)
```

Комментарий исходника

```
output_directory - the output directory where stream will be dumped. The
output files' names will be constructed as
<stream_name>_<receiver_name>_<resolution>.<extension> for output dumps
and <stream_name>_<resolution>.<extension> for input dumps.
By default <extension> is "y4m". Resolution is in the format
<width>x<height>_<fps>.
sampling_modulo - the module for the video frames to be dumped. Modulo
equals X means every Xth frame will be written to the dump file. The
value must be greater than 0. (Default: 1)
export_frame_ids - specifies if frame ids should be exported together
with content of the stream. If true, an output file with the same name as
video dump and suffix ".frame_ids.txt" will be created. It will contain
the frame ids in the same order as original frames in the output
file with stream content. File will contain one frame id per line.
(Default: false)
`video_frame_writer_factory` - factory function to create a video frame
writer for input and output video files. (Default: Y4M video writer
factory).
```

<a id="sym-1984495"></a>

## webrtc::webrtc_pc_e2e::VideoDumpOptions::VideoDumpOptions

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 253 · prototype

```
webrtc::webrtc_pc_e2e::VideoDumpOptions::VideoDumpOptions(absl::string_view output_directory,bool export_frame_ids)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984496"></a>

## webrtc::webrtc_pc_e2e::VideoDumpOptions::VideoDumpOptions

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 255 · prototype

```
webrtc::webrtc_pc_e2e::VideoDumpOptions::VideoDumpOptions(const VideoDumpOptions &)
```

Явное объявление · строки 255–255

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984497"></a>

## webrtc::webrtc_pc_e2e::VideoDumpOptions::operator =

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 256 · prototype

```
VideoDumpOptions & webrtc::webrtc_pc_e2e::VideoDumpOptions::operator =(const VideoDumpOptions &)
```

Явное объявление · строки 256–256

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1984498"></a>

## webrtc::webrtc_pc_e2e::VideoDumpOptions::VideoDumpOptions

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 257 · prototype

```
webrtc::webrtc_pc_e2e::VideoDumpOptions::VideoDumpOptions(VideoDumpOptions &&)
```

Явное объявление · строки 257–257

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984499"></a>

## webrtc::webrtc_pc_e2e::VideoDumpOptions::operator =

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 258 · prototype

```
VideoDumpOptions & webrtc::webrtc_pc_e2e::VideoDumpOptions::operator =(VideoDumpOptions &&)
```

Явное объявление · строки 258–258

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1984500"></a>

## webrtc::webrtc_pc_e2e::VideoDumpOptions::output_directory

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 260 · function

```
std::string webrtc::webrtc_pc_e2e::VideoDumpOptions::output_directory() const
```

AST · строки 260–260

```
260 Возвращает output_directory_
```

<a id="sym-1984501"></a>

## webrtc::webrtc_pc_e2e::VideoDumpOptions::sampling_modulo

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 261 · function

```
int webrtc::webrtc_pc_e2e::VideoDumpOptions::sampling_modulo() const
```

AST · строки 261–261

```
261 Возвращает sampling_modulo_
```

<a id="sym-1984502"></a>

## webrtc::webrtc_pc_e2e::VideoDumpOptions::export_frame_ids

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 262 · function

```
bool webrtc::webrtc_pc_e2e::VideoDumpOptions::export_frame_ids() const
```

AST · строки 262–262

```
262 Возвращает export_frame_ids_
```

<a id="sym-1984503"></a>

## webrtc::webrtc_pc_e2e::VideoDumpOptions::CreateInputDumpVideoFrameWriter

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 264 · prototype

```
std::unique_ptr<test::VideoFrameWriter> webrtc::webrtc_pc_e2e::VideoDumpOptions::CreateInputDumpVideoFrameWriter(absl::string_view stream_label,const VideoResolution & resolution) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984504"></a>

## webrtc::webrtc_pc_e2e::VideoDumpOptions::CreateOutputDumpVideoFrameWriter

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 268 · prototype

```
std::unique_ptr<test::VideoFrameWriter> webrtc::webrtc_pc_e2e::VideoDumpOptions::CreateOutputDumpVideoFrameWriter(absl::string_view stream_label,absl::string_view receiver,const VideoResolution & resolution) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984505"></a>

## webrtc::webrtc_pc_e2e::VideoDumpOptions::ToString

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 273 · prototype

```
std::string webrtc::webrtc_pc_e2e::VideoDumpOptions::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984506"></a>

## webrtc::webrtc_pc_e2e::VideoDumpOptions::Y4mVideoFrameWriterFactory

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 276 · prototype

```
std::unique_ptr<test::VideoFrameWriter> webrtc::webrtc_pc_e2e::VideoDumpOptions::Y4mVideoFrameWriterFactory(absl::string_view file_name_prefix,const VideoResolution & resolution)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984507"></a>

## webrtc::webrtc_pc_e2e::VideoDumpOptions::GetInputDumpFileName

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 279 · prototype

```
std::string webrtc::webrtc_pc_e2e::VideoDumpOptions::GetInputDumpFileName(absl::string_view stream_label,const VideoResolution & resolution) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984508"></a>

## webrtc::webrtc_pc_e2e::VideoDumpOptions::GetInputFrameIdsDumpFileName

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 283 · prototype

```
absl::optional<std::string> webrtc::webrtc_pc_e2e::VideoDumpOptions::GetInputFrameIdsDumpFileName(absl::string_view stream_label,const VideoResolution & resolution) const
```

Комментарий исходника

```
Returns file name for input frame ids dump if `export_frame_ids()` is
true, absl::nullopt otherwise.
```

<a id="sym-1984509"></a>

## webrtc::webrtc_pc_e2e::VideoDumpOptions::GetOutputDumpFileName

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 286 · prototype

```
std::string webrtc::webrtc_pc_e2e::VideoDumpOptions::GetOutputDumpFileName(absl::string_view stream_label,absl::string_view receiver,const VideoResolution & resolution) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984510"></a>

## webrtc::webrtc_pc_e2e::VideoDumpOptions::GetOutputFrameIdsDumpFileName

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 291 · prototype

```
absl::optional<std::string> webrtc::webrtc_pc_e2e::VideoDumpOptions::GetOutputFrameIdsDumpFileName(absl::string_view stream_label,absl::string_view receiver,const VideoResolution & resolution) const
```

Комментарий исходника

```
Returns file name for output frame ids dump if `export_frame_ids()` is
true, absl::nullopt otherwise.
```

<a id="sym-1984511"></a>

## webrtc::webrtc_pc_e2e::VideoConfig::VideoConfig

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 307 · prototype

```
webrtc::webrtc_pc_e2e::VideoConfig::VideoConfig(const VideoResolution & resolution)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984512"></a>

## webrtc::webrtc_pc_e2e::VideoConfig::VideoConfig

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 308 · prototype

```
webrtc::webrtc_pc_e2e::VideoConfig::VideoConfig(size_t width,size_t height,int32_t fps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984513"></a>

## webrtc::webrtc_pc_e2e::VideoConfig::VideoConfig

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 309 · prototype

```
webrtc::webrtc_pc_e2e::VideoConfig::VideoConfig(std::string stream_label,size_t width,size_t height,int32_t fps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984514"></a>

## webrtc::webrtc_pc_e2e::VideoConfig::GetResolution

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 319 · function

```
VideoResolution webrtc::webrtc_pc_e2e::VideoConfig::GetResolution() const
```

Возвращает результат VideoResolution с аргументами width, height, fps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–321

```
320 Возвращает VideoResolution(width, height, fps)
```

<a id="sym-1984515"></a>

## webrtc::webrtc_pc_e2e::AudioConfig::AudioConfig

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 383 · prototype

```
webrtc::webrtc_pc_e2e::AudioConfig::AudioConfig()
```

Явное объявление · строки 383–383

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984516"></a>

## webrtc::webrtc_pc_e2e::AudioConfig::AudioConfig

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 384 · prototype

```
webrtc::webrtc_pc_e2e::AudioConfig::AudioConfig(std::string stream_label)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984517"></a>

## webrtc::webrtc_pc_e2e::VideoCodecConfig::VideoCodecConfig

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 408 · prototype

```
webrtc::webrtc_pc_e2e::VideoCodecConfig::VideoCodecConfig(std::string name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984518"></a>

## webrtc::webrtc_pc_e2e::VideoCodecConfig::VideoCodecConfig

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 409 · prototype

```
webrtc::webrtc_pc_e2e::VideoCodecConfig::VideoCodecConfig(std::string name,std::map<std::string,std::string> required_params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984519"></a>

## webrtc::webrtc_pc_e2e::VideoSubscription::GetMaxResolution

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 432 · prototype

```
absl::optional<VideoResolution> webrtc::webrtc_pc_e2e::VideoSubscription::GetMaxResolution(rtc::ArrayView<const VideoConfig> video_configs)
```

Комментарий исходника

```
Returns the resolution constructed as maximum from all resolution
dimensions: width, height and fps.
```

<a id="sym-1984520"></a>

## webrtc::webrtc_pc_e2e::VideoSubscription::GetMaxResolution

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 434 · prototype

```
absl::optional<VideoResolution> webrtc::webrtc_pc_e2e::VideoSubscription::GetMaxResolution(rtc::ArrayView<const VideoResolution> resolutions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984521"></a>

## webrtc::webrtc_pc_e2e::VideoSubscription::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 437 · prototype

```
bool webrtc::webrtc_pc_e2e::VideoSubscription::operator ==(const VideoSubscription & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984522"></a>

## webrtc::webrtc_pc_e2e::VideoSubscription::operator !=

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 438 · prototype

```
bool webrtc::webrtc_pc_e2e::VideoSubscription::operator !=(const VideoSubscription & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984523"></a>

## webrtc::webrtc_pc_e2e::VideoSubscription::SubscribeToPeer

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 443 · prototype

```
VideoSubscription & webrtc::webrtc_pc_e2e::VideoSubscription::SubscribeToPeer(absl::string_view peer_name,VideoResolution resolution=VideoResolution (VideoResolution::Spec::kMaxFromSender))
```

Комментарий исходника

```
Subscribes receiver to all streams sent by the specified peer with
specified resolution. It will override any resolution that was used in
`SubscribeToAll` independently from methods call order.
```

<a id="sym-1984524"></a>

## webrtc::webrtc_pc_e2e::VideoSubscription::SubscribeToAllPeers

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 452 · prototype

```
VideoSubscription & webrtc::webrtc_pc_e2e::VideoSubscription::SubscribeToAllPeers(VideoResolution resolution=VideoResolution (VideoResolution::Spec::kMaxFromSender))
```

Комментарий исходника

```
Subscribes receiver to the all sent streams with specified resolution.
If any stream was subscribed to with `SubscribeTo` method that will
override resolution passed to this function independently from methods
call order.
```

<a id="sym-1984525"></a>

## webrtc::webrtc_pc_e2e::VideoSubscription::GetResolutionForPeer

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 460 · prototype

```
absl::optional<VideoResolution> webrtc::webrtc_pc_e2e::VideoSubscription::GetResolutionForPeer(absl::string_view peer_name) const
```

Комментарий исходника

```
Returns resolution for specific sender. If no specific resolution was
set for this sender, then will return resolution used for all streams.
If subscription doesn't subscribe to all streams, `absl::nullopt` will be
returned.
```

<a id="sym-1984526"></a>

## webrtc::webrtc_pc_e2e::VideoSubscription::GetSubscribedPeers

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 465 · prototype

```
std::vector<std::string> webrtc::webrtc_pc_e2e::VideoSubscription::GetSubscribedPeers() const
```

Комментарий исходника

```
Returns a maybe empty list of senders for which peer explicitly
subscribed to with specific resolution.
```

<a id="sym-1984527"></a>

## webrtc::webrtc_pc_e2e::VideoSubscription::ToString

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_configuration.h, строка 467 · prototype

```
std::string webrtc::webrtc_pc_e2e::VideoSubscription::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984528"></a>

## webrtc::webrtc_pc_e2e::PeerConnectionComponents::PeerConnectionComponents

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_quality_test_params.h, строка 77 · function

```
webrtc::webrtc_pc_e2e::PeerConnectionComponents::PeerConnectionComponents(rtc::NetworkManager * network_manager,rtc::PacketSocketFactory * packet_socket_factory)
```

AST · строки 77–82

```
79 Инициализирует — : network_manager(network_manager), packet_socket_factory(packet_socket_factory)
81 Вызывает RTC_CHECK(network_manager)
```

<a id="sym-1984529"></a>

## webrtc::webrtc_pc_e2e::InjectableComponents::InjectableComponents

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_quality_test_params.h, строка 95 · function

```
webrtc::webrtc_pc_e2e::InjectableComponents::InjectableComponents(rtc::Thread * network_thread,rtc::NetworkManager * network_manager,rtc::PacketSocketFactory * packet_socket_factory)
```

AST · строки 95–105

```
98 Инициализирует — : network_thread(network_thread), worker_thread(nullptr), pcf_dependencies(std::make_unique<PeerConnectionFactoryComponents>()), pc_dependencies( std::make_unique<PeerConnectionComponents>(network_manager, packet_socket_factory))
104 Вызывает RTC_CHECK(network_thread)
```

<a id="sym-1984530"></a>

## webrtc::webrtc_pc_e2e::RunParams::RunParams

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/media_quality_test_params.h, строка 160 · function

```
webrtc::webrtc_pc_e2e::RunParams::RunParams(TimeDelta run_duration)
```

AST · строки 160–160

```
160 Инициализирует — : run_duration(run_duration)
160 Пустое тело функции.
```

<a id="sym-1984531"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::PeerConfigurer

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 48 · prototype

```
webrtc::webrtc_pc_e2e::PeerConfigurer::PeerConfigurer(const PeerNetworkDependencies & network_dependencies)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984532"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::PeerConfigurer

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 50 · function

```
webrtc::webrtc_pc_e2e::PeerConfigurer::PeerConfigurer(rtc::Thread * network_thread,rtc::NetworkManager * network_manager,rtc::PacketSocketFactory * packet_socket_factory)
```

AST · строки 50–58

```
53 Инициализирует — : components_( std::make_unique<InjectableComponents>(network_thread, network_manager, packet_socket_factory)), params_(std::make_unique<Params>()), configurable_params_(std::make_unique<ConfigurableParams>())
58 Пустое тело функции.
```

<a id="sym-1984533"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetName

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 63 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetName(absl::string_view name)
```

Комментарий исходника

```
Sets peer name that will be used to report metrics related to this peer.
If not set, some default name will be assigned. All names have to be
unique.
```

<a id="sym-1984534"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetTaskQueueFactory

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 68 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetTaskQueueFactory(std::unique_ptr<TaskQueueFactory> task_queue_factory)
```

Комментарий исходника

```
The parameters of the following 9 methods will be passed to the
PeerConnectionFactoryInterface implementation that will be created for
this peer.
```

<a id="sym-1984535"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetCallFactory

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 70 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetCallFactory(std::unique_ptr<CallFactoryInterface> call_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984536"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetEventLogFactory

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 72 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetEventLogFactory(std::unique_ptr<RtcEventLogFactoryInterface> event_log_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984537"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetFecControllerFactory

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 74 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetFecControllerFactory(std::unique_ptr<FecControllerFactoryInterface> fec_controller_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984538"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetNetworkControllerFactory

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 76 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetNetworkControllerFactory(std::unique_ptr<NetworkControllerFactoryInterface> network_controller_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984539"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetVideoEncoderFactory

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 79 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetVideoEncoderFactory(std::unique_ptr<VideoEncoderFactory> video_encoder_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984540"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetVideoDecoderFactory

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 81 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetVideoDecoderFactory(std::unique_ptr<VideoDecoderFactory> video_decoder_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984541"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetNetEqFactory

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 84 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetNetEqFactory(std::unique_ptr<NetEqFactory> neteq_factory)
```

Комментарий исходника

```
Set a custom NetEqFactory to be used in the call.
```

<a id="sym-1984542"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetAudioProcessing

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 85 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetAudioProcessing(rtc::scoped_refptr<webrtc::AudioProcessing> audio_processing)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984543"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetAudioMixer

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 87 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetAudioMixer(rtc::scoped_refptr<webrtc::AudioMixer> audio_mixer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984544"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetUseNetworkThreadAsWorkerThread

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 92 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetUseNetworkThreadAsWorkerThread()
```

Комментарий исходника

```
Forces the Peerconnection to use the network thread as the worker thread.
Ie, worker thread and the network thread is the same thread.
```

<a id="sym-1984545"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetAsyncResolverFactory

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 97 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetAsyncResolverFactory(std::unique_ptr<webrtc::AsyncResolverFactory> async_resolver_factory)
```

Комментарий исходника

```
The parameters of the following 4 methods will be passed to the
PeerConnectionInterface implementation that will be created for this
peer.
```

<a id="sym-1984546"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetRTCCertificateGenerator

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 99 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetRTCCertificateGenerator(std::unique_ptr<rtc::RTCCertificateGeneratorInterface> cert_generator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984547"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetSSLCertificateVerifier

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 101 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetSSLCertificateVerifier(std::unique_ptr<rtc::SSLCertificateVerifier> tls_cert_verifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984548"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetIceTransportFactory

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 103 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetIceTransportFactory(std::unique_ptr<IceTransportFactory> factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984549"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetPortAllocatorExtraFlags

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 108 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetPortAllocatorExtraFlags(uint32_t extra_flags)
```

Комментарий исходника

```
Flags to set on `cricket::PortAllocator`. These flags will be added
to the default ones that are presented on the port allocator.
For possible values check p2p/base/port_allocator.h.
```

<a id="sym-1984550"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::AddVideoConfig

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 112 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::AddVideoConfig(VideoConfig config)
```

Комментарий исходника

```
Add new video stream to the call that will be sent from this peer.
Default implementation of video frames generator will be used.
```

<a id="sym-1984551"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::AddVideoConfig

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 115 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::AddVideoConfig(VideoConfig config,std::unique_ptr<test::FrameGeneratorInterface> generator)
```

Комментарий исходника

```
Add new video stream to the call that will be sent from this peer with
provided own implementation of video frames generator.
```

<a id="sym-1984552"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::AddVideoConfig

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 120 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::AddVideoConfig(VideoConfig config,CapturingDeviceIndex capturing_device_index)
```

Комментарий исходника

```
Add new video stream to the call that will be sent from this peer.
Capturing device with specified index will be used to get input video.
```

<a id="sym-1984553"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetVideoSubscription

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 125 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetVideoSubscription(VideoSubscription subscription)
```

Комментарий исходника

```
Sets video subscription for the peer. By default subscription will
include all streams with `VideoSubscription::kSameAsSendStream`
resolution. To this behavior use this method.
```

<a id="sym-1984554"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetVideoCodecs

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 132 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetVideoCodecs(std::vector<VideoCodecConfig> video_codecs)
```

Комментарий исходника

```
Set the list of video codecs used by the peer during the test. These
codecs will be negotiated in SDP during offer/answer exchange. The order
of these codecs during negotiation will be the same as in `video_codecs`.
Codecs have to be available in codecs list provided by peer connection to
be negotiated. If some of specified codecs won't be found, the test will
crash.
```

<a id="sym-1984555"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetAudioConfig

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 135 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetAudioConfig(AudioConfig config)
```

Комментарий исходника

```
Set the audio stream for the call from this peer. If this method won't
be invoked, this peer will send no audio.
```

<a id="sym-1984556"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetUseUlpFEC

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 138 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetUseUlpFEC(bool value)
```

Комментарий исходника

```
Set if ULP FEC should be used or not. False by default.
```

<a id="sym-1984557"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetUseFlexFEC

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 142 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetUseFlexFEC(bool value)
```

Комментарий исходника

```
Set if Flex FEC should be used or not. False by default.
Client also must enable `enable_flex_fec_support` in the `RunParams` to
be able to use this feature.
```

<a id="sym-1984558"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetVideoEncoderBitrateMultiplier

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 149 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetVideoEncoderBitrateMultiplier(double multiplier)
```

Комментарий исходника

```
Specifies how much video encoder target bitrate should be different than
target bitrate, provided by WebRTC stack. Must be greater than 0. Can be
used to emulate overshooting of video encoders. This multiplier will
be applied for all video encoder on both sides for all layers. Bitrate
estimated by WebRTC stack will be multiplied by this multiplier and then
provided into VideoEncoder::SetRates(...). 1.0 by default.
```

<a id="sym-1984559"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetRtcEventLogPath

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 153 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetRtcEventLogPath(std::string path)
```

Комментарий исходника

```
If is set, an RTCEventLog will be saved in that location and it will be
available for further analysis.
```

<a id="sym-1984560"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetAecDumpPath

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 156 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetAecDumpPath(std::string path)
```

Комментарий исходника

```
If is set, an AEC dump will be saved in that location and it will be
available for further analysis.
```

<a id="sym-1984561"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetRTCConfiguration

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 157 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetRTCConfiguration(PeerConnectionInterface::RTCConfiguration configuration)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984562"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetRTCOfferAnswerOptions

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 159 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetRTCOfferAnswerOptions(PeerConnectionInterface::RTCOfferAnswerOptions options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984563"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::SetBitrateSettings

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 163 · prototype

```
PeerConfigurer * webrtc::webrtc_pc_e2e::PeerConfigurer::SetBitrateSettings(BitrateSettings bitrate_settings)
```

Комментарий исходника

```
Set bitrate parameters on PeerConnection. This constraints will be
applied to all summed RTP streams for this peer.
```

<a id="sym-1984564"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::ReleaseComponents

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 167 · prototype

```
std::unique_ptr<InjectableComponents> webrtc::webrtc_pc_e2e::PeerConfigurer::ReleaseComponents()
```

Комментарий исходника

```
Returns InjectableComponents and transfer ownership to the caller.
Can be called once.
```

<a id="sym-1984565"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::ReleaseParams

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 171 · prototype

```
std::unique_ptr<Params> webrtc::webrtc_pc_e2e::PeerConfigurer::ReleaseParams()
```

Комментарий исходника

```
Returns Params and transfer ownership to the caller.
Can be called once.
```

<a id="sym-1984566"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::ReleaseConfigurableParams

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 175 · prototype

```
std::unique_ptr<ConfigurableParams> webrtc::webrtc_pc_e2e::PeerConfigurer::ReleaseConfigurableParams()
```

Комментарий исходника

```
Returns ConfigurableParams and transfer ownership to the caller.
Can be called once.
```

<a id="sym-1984567"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::ReleaseVideoSources

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 179 · prototype

```
std::vector<VideoSource> webrtc::webrtc_pc_e2e::PeerConfigurer::ReleaseVideoSources()
```

Комментарий исходника

```
Returns video sources and transfer frame generators ownership to the
caller. Can be called once.
```

<a id="sym-1984568"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::components

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 181 · function

```
InjectableComponents * webrtc::webrtc_pc_e2e::PeerConfigurer::components()
```

Возвращает результат components_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает components_.get()
```

<a id="sym-1984569"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::params

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 182 · function

```
Params * webrtc::webrtc_pc_e2e::PeerConfigurer::params()
```

Возвращает результат params_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает params_.get()
```

<a id="sym-1984570"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::configurable_params

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 183 · function

```
ConfigurableParams * webrtc::webrtc_pc_e2e::PeerConfigurer::configurable_params()
```

Возвращает результат configurable_params_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–185

```
184 Возвращает configurable_params_.get()
```

<a id="sym-1984571"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::params

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 186 · function

```
const Params & webrtc::webrtc_pc_e2e::PeerConfigurer::params() const
```

Границы Ctags · строки 186–186

```
186 Возвращает *params_
```

<a id="sym-1984572"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::configurable_params

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 187 · function

```
const ConfigurableParams & webrtc::webrtc_pc_e2e::PeerConfigurer::configurable_params() const
```

Границы Ctags · строки 187–189

```
188 Возвращает *configurable_params_
```

<a id="sym-1984573"></a>

## webrtc::webrtc_pc_e2e::PeerConfigurer::video_sources

Source/ThirdParty/WebRTC/5414/Include/api/test/pclf/peer_configurer.h, строка 190 · function

```
std::vector<VideoSource> * webrtc::webrtc_pc_e2e::PeerConfigurer::video_sources()
```

Применяет унарный оператор & к video_sources_ и возвращает результат.

AST · строки 190–190

```
190 Возвращает &video_sources_
```

<a id="sym-1984574"></a>

## webrtc::webrtc_pc_e2e::PeerConnectionE2EQualityTestFixture::QualityMetricsReporter::~QualityMetricsReporter

Source/ThirdParty/WebRTC/5414/Include/api/test/peerconnection_quality_test_fixture.h, строка 86 · prototype

```
webrtc::webrtc_pc_e2e::PeerConnectionE2EQualityTestFixture::QualityMetricsReporter::~QualityMetricsReporter()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984575"></a>

## webrtc::webrtc_pc_e2e::PeerConnectionE2EQualityTestFixture::QualityMetricsReporter::Start

Source/ThirdParty/WebRTC/5414/Include/api/test/peerconnection_quality_test_fixture.h, строка 96 · prototype

```
void webrtc::webrtc_pc_e2e::PeerConnectionE2EQualityTestFixture::QualityMetricsReporter::Start(absl::string_view test_case_name,const TrackIdStreamInfoMap * reporter_helper)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984576"></a>

## webrtc::webrtc_pc_e2e::PeerConnectionE2EQualityTestFixture::QualityMetricsReporter::StopAndReportResults

Source/ThirdParty/WebRTC/5414/Include/api/test/peerconnection_quality_test_fixture.h, строка 101 · prototype

```
void webrtc::webrtc_pc_e2e::PeerConnectionE2EQualityTestFixture::QualityMetricsReporter::StopAndReportResults()
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984577"></a>

## webrtc::webrtc_pc_e2e::PeerConnectionE2EQualityTestFixture::PeerHandle::~PeerHandle

Source/ThirdParty/WebRTC/5414/Include/api/test/peerconnection_quality_test_fixture.h, строка 108 · prototype

```
webrtc::webrtc_pc_e2e::PeerConnectionE2EQualityTestFixture::PeerHandle::~PeerHandle()
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984578"></a>

## webrtc::webrtc_pc_e2e::PeerConnectionE2EQualityTestFixture::~PeerConnectionE2EQualityTestFixture

Source/ThirdParty/WebRTC/5414/Include/api/test/peerconnection_quality_test_fixture.h, строка 111 · prototype

```
webrtc::webrtc_pc_e2e::PeerConnectionE2EQualityTestFixture::~PeerConnectionE2EQualityTestFixture()
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984579"></a>

## webrtc::webrtc_pc_e2e::PeerConnectionE2EQualityTestFixture::ExecuteAt

Source/ThirdParty/WebRTC/5414/Include/api/test/peerconnection_quality_test_fixture.h, строка 117 · prototype

```
void webrtc::webrtc_pc_e2e::PeerConnectionE2EQualityTestFixture::ExecuteAt(TimeDelta target_time_since_start,std::function<void (TimeDelta)> func)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984580"></a>

## webrtc::webrtc_pc_e2e::PeerConnectionE2EQualityTestFixture::ExecuteEvery

Source/ThirdParty/WebRTC/5414/Include/api/test/peerconnection_quality_test_fixture.h, строка 123 · prototype

```
void webrtc::webrtc_pc_e2e::PeerConnectionE2EQualityTestFixture::ExecuteEvery(TimeDelta initial_delay_since_start,TimeDelta interval,std::function<void (TimeDelta)> func)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984581"></a>

## webrtc::webrtc_pc_e2e::PeerConnectionE2EQualityTestFixture::AddQualityMetricsReporter

Source/ThirdParty/WebRTC/5414/Include/api/test/peerconnection_quality_test_fixture.h, строка 128 · prototype

```
void webrtc::webrtc_pc_e2e::PeerConnectionE2EQualityTestFixture::AddQualityMetricsReporter(std::unique_ptr<QualityMetricsReporter> quality_metrics_reporter)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984582"></a>

## webrtc::webrtc_pc_e2e::PeerConnectionE2EQualityTestFixture::AddPeer

Source/ThirdParty/WebRTC/5414/Include/api/test/peerconnection_quality_test_fixture.h, строка 136 · function

```
PeerHandle * webrtc::webrtc_pc_e2e::PeerConnectionE2EQualityTestFixture::AddPeer(const PeerNetworkDependencies & network_dependencies,rtc::FunctionView<void (PeerConfigurer *)> configurer)
```

AST · строки 136–141

```
139 Вызывает RTC_CHECK_NOTREACHED()
140 Возвращает nullptr
```

<a id="sym-1984583"></a>

## webrtc::webrtc_pc_e2e::PeerConnectionE2EQualityTestFixture::AddPeer

Source/ThirdParty/WebRTC/5414/Include/api/test/peerconnection_quality_test_fixture.h, строка 144 · function

```
PeerHandle * webrtc::webrtc_pc_e2e::PeerConnectionE2EQualityTestFixture::AddPeer(std::unique_ptr<PeerConfigurer> configurer)
```

AST · строки 144–147

```
145 Вызывает RTC_CHECK_NOTREACHED()
146 Возвращает nullptr
```

<a id="sym-1984584"></a>

## webrtc::webrtc_pc_e2e::PeerConnectionE2EQualityTestFixture::Run

Source/ThirdParty/WebRTC/5414/Include/api/test/peerconnection_quality_test_fixture.h, строка 155 · prototype

```
void webrtc::webrtc_pc_e2e::PeerConnectionE2EQualityTestFixture::Run(RunParams run_params)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984585"></a>

## webrtc::webrtc_pc_e2e::PeerConnectionE2EQualityTestFixture::GetRealTestDuration

Source/ThirdParty/WebRTC/5414/Include/api/test/peerconnection_quality_test_fixture.h, строка 162 · prototype

```
TimeDelta webrtc::webrtc_pc_e2e::PeerConnectionE2EQualityTestFixture::GetRealTestDuration() const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984586"></a>

## webrtc::PacketInFlightInfo::PacketInFlightInfo

Source/ThirdParty/WebRTC/5414/Include/api/test/simulated_network.h, строка 28 · function

```
webrtc::PacketInFlightInfo::PacketInFlightInfo(size_t size,int64_t send_time_us,uint64_t packet_id)
```

AST · строки 28–29

```
29 Инициализирует — : size(size), send_time_us(send_time_us), packet_id(packet_id)
29 Пустое тело функции.
```

<a id="sym-1984587"></a>

## webrtc::PacketDeliveryInfo::PacketDeliveryInfo

Source/ThirdParty/WebRTC/5414/Include/api/test/simulated_network.h, строка 39 · function

```
webrtc::PacketDeliveryInfo::PacketDeliveryInfo(PacketInFlightInfo source,int64_t receive_time_us)
```

AST · строки 39–40

```
40 Инициализирует — : receive_time_us(receive_time_us), packet_id(source.packet_id)
40 Пустое тело функции.
```

<a id="sym-1984588"></a>

## webrtc::PacketDeliveryInfo::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/test/simulated_network.h, строка 42 · function

```
bool webrtc::PacketDeliveryInfo::operator ==(const PacketDeliveryInfo & other) const
```

AST · строки 42–45

```
43 Возвращает receive_time_us == other.receive_time_us && packet_id == other.packet_id
```

<a id="sym-1984589"></a>

## webrtc::NetworkBehaviorInterface::EnqueuePacket

Source/ThirdParty/WebRTC/5414/Include/api/test/simulated_network.h, строка 103 · prototype

```
bool webrtc::NetworkBehaviorInterface::EnqueuePacket(PacketInFlightInfo packet_info)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984590"></a>

## webrtc::NetworkBehaviorInterface::DequeueDeliverablePackets

Source/ThirdParty/WebRTC/5414/Include/api/test/simulated_network.h, строка 110 · prototype

```
std::vector<PacketDeliveryInfo> webrtc::NetworkBehaviorInterface::DequeueDeliverablePackets(int64_t receive_time_us)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984591"></a>

## webrtc::NetworkBehaviorInterface::NextDeliveryTimeUs

Source/ThirdParty/WebRTC/5414/Include/api/test/simulated_network.h, строка 117 · prototype

```
absl::optional<int64_t> webrtc::NetworkBehaviorInterface::NextDeliveryTimeUs() const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984592"></a>

## webrtc::NetworkBehaviorInterface::~NetworkBehaviorInterface

Source/ThirdParty/WebRTC/5414/Include/api/test/simulated_network.h, строка 118 · prototype

```
webrtc::NetworkBehaviorInterface::~NetworkBehaviorInterface()
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984593"></a>

## webrtc::SimulatedNetworkInterface::SetConfig

Source/ThirdParty/WebRTC/5414/Include/api/test/simulated_network.h, строка 127 · prototype

```
void webrtc::SimulatedNetworkInterface::SetConfig(const BuiltInNetworkBehaviorConfig & config)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984594"></a>

## webrtc::SimulatedNetworkInterface::UpdateConfig

Source/ThirdParty/WebRTC/5414/Include/api/test/simulated_network.h, строка 128 · prototype

```
void webrtc::SimulatedNetworkInterface::UpdateConfig(std::function<void (BuiltInNetworkBehaviorConfig *)> config_modifier)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984595"></a>

## webrtc::SimulatedNetworkInterface::PauseTransmissionUntil

Source/ThirdParty/WebRTC/5414/Include/api/test/simulated_network.h, строка 134 · prototype

```
void webrtc::SimulatedNetworkInterface::PauseTransmissionUntil(int64_t until_us)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984596"></a>

## webrtc::test::SimulcastTestFixture::~SimulcastTestFixture

Source/ThirdParty/WebRTC/5414/Include/api/test/simulcast_test_fixture.h, строка 19 · prototype

```
webrtc::test::SimulcastTestFixture::~SimulcastTestFixture()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984597"></a>

## webrtc::test::SimulcastTestFixture::TestKeyFrameRequestsOnAllStreams

Source/ThirdParty/WebRTC/5414/Include/api/test/simulcast_test_fixture.h, строка 21 · prototype

```
void webrtc::test::SimulcastTestFixture::TestKeyFrameRequestsOnAllStreams()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984598"></a>

## webrtc::test::SimulcastTestFixture::TestPaddingAllStreams

Source/ThirdParty/WebRTC/5414/Include/api/test/simulcast_test_fixture.h, строка 22 · prototype

```
void webrtc::test::SimulcastTestFixture::TestPaddingAllStreams()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984599"></a>

## webrtc::test::SimulcastTestFixture::TestPaddingTwoStreams

Source/ThirdParty/WebRTC/5414/Include/api/test/simulcast_test_fixture.h, строка 23 · prototype

```
void webrtc::test::SimulcastTestFixture::TestPaddingTwoStreams()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984600"></a>

## webrtc::test::SimulcastTestFixture::TestPaddingTwoStreamsOneMaxedOut

Source/ThirdParty/WebRTC/5414/Include/api/test/simulcast_test_fixture.h, строка 24 · prototype

```
void webrtc::test::SimulcastTestFixture::TestPaddingTwoStreamsOneMaxedOut()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984601"></a>

## webrtc::test::SimulcastTestFixture::TestPaddingOneStream

Source/ThirdParty/WebRTC/5414/Include/api/test/simulcast_test_fixture.h, строка 25 · prototype

```
void webrtc::test::SimulcastTestFixture::TestPaddingOneStream()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984602"></a>

## webrtc::test::SimulcastTestFixture::TestPaddingOneStreamTwoMaxedOut

Source/ThirdParty/WebRTC/5414/Include/api/test/simulcast_test_fixture.h, строка 26 · prototype

```
void webrtc::test::SimulcastTestFixture::TestPaddingOneStreamTwoMaxedOut()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984603"></a>

## webrtc::test::SimulcastTestFixture::TestSendAllStreams

Source/ThirdParty/WebRTC/5414/Include/api/test/simulcast_test_fixture.h, строка 27 · prototype

```
void webrtc::test::SimulcastTestFixture::TestSendAllStreams()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984604"></a>

## webrtc::test::SimulcastTestFixture::TestDisablingStreams

Source/ThirdParty/WebRTC/5414/Include/api/test/simulcast_test_fixture.h, строка 28 · prototype

```
void webrtc::test::SimulcastTestFixture::TestDisablingStreams()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984605"></a>

## webrtc::test::SimulcastTestFixture::TestActiveStreams

Source/ThirdParty/WebRTC/5414/Include/api/test/simulcast_test_fixture.h, строка 29 · prototype

```
void webrtc::test::SimulcastTestFixture::TestActiveStreams()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984606"></a>

## webrtc::test::SimulcastTestFixture::TestSwitchingToOneStream

Source/ThirdParty/WebRTC/5414/Include/api/test/simulcast_test_fixture.h, строка 30 · prototype

```
void webrtc::test::SimulcastTestFixture::TestSwitchingToOneStream()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984607"></a>

## webrtc::test::SimulcastTestFixture::TestSwitchingToOneOddStream

Source/ThirdParty/WebRTC/5414/Include/api/test/simulcast_test_fixture.h, строка 31 · prototype

```
void webrtc::test::SimulcastTestFixture::TestSwitchingToOneOddStream()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984608"></a>

## webrtc::test::SimulcastTestFixture::TestSwitchingToOneSmallStream

Source/ThirdParty/WebRTC/5414/Include/api/test/simulcast_test_fixture.h, строка 32 · prototype

```
void webrtc::test::SimulcastTestFixture::TestSwitchingToOneSmallStream()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984609"></a>

## webrtc::test::SimulcastTestFixture::TestSpatioTemporalLayers333PatternEncoder

Source/ThirdParty/WebRTC/5414/Include/api/test/simulcast_test_fixture.h, строка 33 · prototype

```
void webrtc::test::SimulcastTestFixture::TestSpatioTemporalLayers333PatternEncoder()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984610"></a>

## webrtc::test::SimulcastTestFixture::TestSpatioTemporalLayers321PatternEncoder

Source/ThirdParty/WebRTC/5414/Include/api/test/simulcast_test_fixture.h, строка 34 · prototype

```
void webrtc::test::SimulcastTestFixture::TestSpatioTemporalLayers321PatternEncoder()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984611"></a>

## webrtc::test::SimulcastTestFixture::TestStrideEncodeDecode

Source/ThirdParty/WebRTC/5414/Include/api/test/simulcast_test_fixture.h, строка 35 · prototype

```
void webrtc::test::SimulcastTestFixture::TestStrideEncodeDecode()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984612"></a>

## webrtc::test::SimulcastTestFixture::TestDecodeWidthHeightSet

Source/ThirdParty/WebRTC/5414/Include/api/test/simulcast_test_fixture.h, строка 36 · prototype

```
void webrtc::test::SimulcastTestFixture::TestDecodeWidthHeightSet()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984613"></a>

## webrtc::test::SimulcastTestFixture::TestEncoderInfoForDefaultTemporalLayerProfileHasFpsAllocation

Source/ThirdParty/WebRTC/5414/Include/api/test/simulcast_test_fixture.h, строка 38 · prototype

```
void webrtc::test::SimulcastTestFixture::TestEncoderInfoForDefaultTemporalLayerProfileHasFpsAllocation()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984614"></a>

## webrtc::webrtc_pc_e2e::StatsObserverInterface::~StatsObserverInterface

Source/ThirdParty/WebRTC/5414/Include/api/test/stats_observer_interface.h, строка 23 · prototype

```
webrtc::webrtc_pc_e2e::StatsObserverInterface::~StatsObserverInterface()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984615"></a>

## webrtc::webrtc_pc_e2e::StatsObserverInterface::OnStatsReports

Source/ThirdParty/WebRTC/5414/Include/api/test/stats_observer_interface.h, строка 27 · prototype

```
void webrtc::webrtc_pc_e2e::StatsObserverInterface::OnStatsReports(absl::string_view pc_label,const rtc::scoped_refptr<const RTCStatsReport> & report)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984616"></a>

## webrtc::TestDependencyFactory::~TestDependencyFactory

Source/ThirdParty/WebRTC/5414/Include/api/test/test_dependency_factory.h, строка 28 · prototype

```
webrtc::TestDependencyFactory::~TestDependencyFactory()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984617"></a>

## webrtc::TestDependencyFactory::GetInstance

Source/ThirdParty/WebRTC/5414/Include/api/test/test_dependency_factory.h, строка 32 · prototype

```
const TestDependencyFactory & webrtc::TestDependencyFactory::GetInstance()
```

Комментарий исходника

```
The singleton MUST be stateless since tests execute in any order. It must
be set before tests start executing.
```

<a id="sym-1984618"></a>

## webrtc::TestDependencyFactory::SetInstance

Source/ThirdParty/WebRTC/5414/Include/api/test/test_dependency_factory.h, строка 33 · prototype

```
void webrtc::TestDependencyFactory::SetInstance(std::unique_ptr<TestDependencyFactory> instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984619"></a>

## webrtc::TestDependencyFactory::CreateComponents

Source/ThirdParty/WebRTC/5414/Include/api/test/test_dependency_factory.h, строка 40 · prototype

```
std::unique_ptr<VideoQualityTestFixtureInterface::InjectionComponents> webrtc::TestDependencyFactory::CreateComponents() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984620"></a>

## webrtc::TimeController::~TimeController

Source/ThirdParty/WebRTC/5414/Include/api/test/time_controller.h, строка 30 · prototype

```
webrtc::TimeController::~TimeController()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984621"></a>

## webrtc::TimeController::GetClock

Source/ThirdParty/WebRTC/5414/Include/api/test/time_controller.h, строка 33 · prototype

```
Clock * webrtc::TimeController::GetClock()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984622"></a>

## webrtc::TimeController::GetTaskQueueFactory

Source/ThirdParty/WebRTC/5414/Include/api/test/time_controller.h, строка 36 · prototype

```
TaskQueueFactory * webrtc::TimeController::GetTaskQueueFactory()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984623"></a>

## webrtc::TimeController::CreateTaskQueueFactory

Source/ThirdParty/WebRTC/5414/Include/api/test/time_controller.h, строка 41 · prototype

```
std::unique_ptr<TaskQueueFactory> webrtc::TimeController::CreateTaskQueueFactory()
```

Комментарий исходника

```
Simple helper to create an owned factory that can be used as a parameter
for PeerConnectionFactory. Note that this might depend on the underlying
time controller and therfore must be destroyed before the time controller
is destroyed.
```

<a id="sym-1984624"></a>

## webrtc::TimeController::CreateThread

Source/ThirdParty/WebRTC/5414/Include/api/test/time_controller.h, строка 46 · prototype

```
std::unique_ptr<rtc::Thread> webrtc::TimeController::CreateThread(const std::string & name,std::unique_ptr<rtc::SocketServer> socket_server=nullptr)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984625"></a>

## webrtc::TimeController::GetMainThread

Source/ThirdParty/WebRTC/5414/Include/api/test/time_controller.h, строка 52 · prototype

```
rtc::Thread * webrtc::TimeController::GetMainThread()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984626"></a>

## webrtc::TimeController::AdvanceTime

Source/ThirdParty/WebRTC/5414/Include/api/test/time_controller.h, строка 55 · prototype

```
void webrtc::TimeController::AdvanceTime(TimeDelta duration)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984627"></a>

## webrtc::TimeController::Wait

Source/ThirdParty/WebRTC/5414/Include/api/test/time_controller.h, строка 61 · prototype

```
bool webrtc::TimeController::Wait(const std::function<bool ()> & condition,TimeDelta max_duration=TimeDelta::Seconds (5))
```

Комментарий исходника

```
Waits until condition() == true, polling condition() in small time
intervals.
Returns true if condition() was evaluated to true before `max_duration`
elapsed and false otherwise.
```

<a id="sym-1984628"></a>

## webrtc::ControlledAlarmClock::~ControlledAlarmClock

Source/ThirdParty/WebRTC/5414/Include/api/test/time_controller.h, строка 69 · prototype

```
webrtc::ControlledAlarmClock::~ControlledAlarmClock()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984629"></a>

## webrtc::ControlledAlarmClock::GetClock

Source/ThirdParty/WebRTC/5414/Include/api/test/time_controller.h, строка 72 · prototype

```
Clock * webrtc::ControlledAlarmClock::GetClock()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984630"></a>

## webrtc::ControlledAlarmClock::ScheduleAlarmAt

Source/ThirdParty/WebRTC/5414/Include/api/test/time_controller.h, строка 79 · prototype

```
bool webrtc::ControlledAlarmClock::ScheduleAlarmAt(Timestamp deadline)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984631"></a>

## webrtc::ControlledAlarmClock::SetCallback

Source/ThirdParty/WebRTC/5414/Include/api/test/time_controller.h, строка 82 · prototype

```
void webrtc::ControlledAlarmClock::SetCallback(std::function<void ()> callback)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984632"></a>

## webrtc::ControlledAlarmClock::Sleep

Source/ThirdParty/WebRTC/5414/Include/api/test/time_controller.h, строка 85 · prototype

```
void webrtc::ControlledAlarmClock::Sleep(TimeDelta duration)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984633"></a>

## webrtc::webrtc_pc_e2e::TrackIdStreamInfoMap::~TrackIdStreamInfoMap

Source/ThirdParty/WebRTC/5414/Include/api/test/track_id_stream_info_map.h, строка 31 · prototype

```
webrtc::webrtc_pc_e2e::TrackIdStreamInfoMap::~TrackIdStreamInfoMap()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984634"></a>

## webrtc::webrtc_pc_e2e::TrackIdStreamInfoMap::GetStreamInfoFromTrackId

Source/ThirdParty/WebRTC/5414/Include/api/test/track_id_stream_info_map.h, строка 37 · prototype

```
StreamInfo webrtc::webrtc_pc_e2e::TrackIdStreamInfoMap::GetStreamInfoFromTrackId(absl::string_view track_id) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984635"></a>

## webrtc::test::FunctionVideoDecoderFactory::__anonff99cec10102

Source/ThirdParty/WebRTC/5414/Include/api/test/video/function_video_decoder_factory.h, строка 32 · function

```
webrtc::test::FunctionVideoDecoderFactory::__anonff99cec10102(const SdpVideoFormat&)
```

Лямбда AST · строки 32–34

```
32 Захват лямбды — [create = std::move(create)]
33 Возвращает create()
```

<a id="sym-1984636"></a>

## webrtc::test::FunctionVideoDecoderFactory::FunctionVideoDecoderFactory

Source/ThirdParty/WebRTC/5414/Include/api/test/video/function_video_decoder_factory.h, строка 30 · function

```
webrtc::test::FunctionVideoDecoderFactory::FunctionVideoDecoderFactory(std::function<std::unique_ptr<VideoDecoder> ()> create)
```

AST · строки 30–34

```
32 Инициализирует — : create_([create = std::move(create)](const SdpVideoFormat&) { return create(); })
34 Пустое тело функции.
```

<a id="sym-1984637"></a>

## webrtc::test::FunctionVideoDecoderFactory::FunctionVideoDecoderFactory

Source/ThirdParty/WebRTC/5414/Include/api/test/video/function_video_decoder_factory.h, строка 35 · function

```
webrtc::test::FunctionVideoDecoderFactory::FunctionVideoDecoderFactory(std::function<std::unique_ptr<VideoDecoder> (const SdpVideoFormat &)> create)
```

AST · строки 35–38

```
38 Инициализирует — : create_(std::move(create))
38 Пустое тело функции.
```

<a id="sym-1984638"></a>

## webrtc::test::FunctionVideoDecoderFactory::__anonff99cec10202

Source/ThirdParty/WebRTC/5414/Include/api/test/video/function_video_decoder_factory.h, строка 42 · function

```
webrtc::test::FunctionVideoDecoderFactory::__anonff99cec10202(const SdpVideoFormat&)
```

Лямбда AST · строки 42–44

```
42 Захват лямбды — [create = std::move(create)]
43 Возвращает create()
```

<a id="sym-1984639"></a>

## webrtc::test::FunctionVideoDecoderFactory::FunctionVideoDecoderFactory

Source/ThirdParty/WebRTC/5414/Include/api/test/video/function_video_decoder_factory.h, строка 39 · function

```
webrtc::test::FunctionVideoDecoderFactory::FunctionVideoDecoderFactory(std::function<std::unique_ptr<VideoDecoder> ()> create,std::vector<SdpVideoFormat> sdp_video_formats)
```

AST · строки 39–45

```
42 Инициализирует — : create_([create = std::move(create)](const SdpVideoFormat&) { return create(); }), sdp_video_formats_(std::move(sdp_video_formats))
45 Пустое тело функции.
```

<a id="sym-1984640"></a>

## webrtc::test::FunctionVideoDecoderFactory::GetSupportedFormats

Source/ThirdParty/WebRTC/5414/Include/api/test/video/function_video_decoder_factory.h, строка 47 · function

```
std::vector<SdpVideoFormat> webrtc::test::FunctionVideoDecoderFactory::GetSupportedFormats() const
```

AST · строки 47–49

```
48 Возвращает sdp_video_formats_
```

<a id="sym-1984641"></a>

## webrtc::test::FunctionVideoDecoderFactory::CreateVideoDecoder

Source/ThirdParty/WebRTC/5414/Include/api/test/video/function_video_decoder_factory.h, строка 51 · function

```
std::unique_ptr<VideoDecoder> webrtc::test::FunctionVideoDecoderFactory::CreateVideoDecoder(const SdpVideoFormat & format)
```

Возвращает результат create_ с аргументами format. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает create_(format)
```

<a id="sym-1984642"></a>

## webrtc::test::FunctionVideoEncoderFactory::__anon005205ab0102

Source/ThirdParty/WebRTC/5414/Include/api/test/video/function_video_encoder_factory.h, строка 33 · function

```
webrtc::test::FunctionVideoEncoderFactory::__anon005205ab0102(const SdpVideoFormat&)
```

Лямбда AST · строки 33–35

```
33 Захват лямбды — [create = std::move(create)]
34 Возвращает create()
```

<a id="sym-1984643"></a>

## webrtc::test::FunctionVideoEncoderFactory::FunctionVideoEncoderFactory

Source/ThirdParty/WebRTC/5414/Include/api/test/video/function_video_encoder_factory.h, строка 31 · function

```
webrtc::test::FunctionVideoEncoderFactory::FunctionVideoEncoderFactory(std::function<std::unique_ptr<VideoEncoder> ()> create)
```

AST · строки 31–35

```
33 Инициализирует — : create_([create = std::move(create)](const SdpVideoFormat&) { return create(); })
35 Пустое тело функции.
```

<a id="sym-1984644"></a>

## webrtc::test::FunctionVideoEncoderFactory::FunctionVideoEncoderFactory

Source/ThirdParty/WebRTC/5414/Include/api/test/video/function_video_encoder_factory.h, строка 36 · function

```
webrtc::test::FunctionVideoEncoderFactory::FunctionVideoEncoderFactory(std::function<std::unique_ptr<VideoEncoder> (const SdpVideoFormat &)> create)
```

AST · строки 36–39

```
39 Инициализирует — : create_(std::move(create))
39 Пустое тело функции.
```

<a id="sym-1984645"></a>

## webrtc::test::FunctionVideoEncoderFactory::GetSupportedFormats

Source/ThirdParty/WebRTC/5414/Include/api/test/video/function_video_encoder_factory.h, строка 42 · function

```
std::vector<SdpVideoFormat> webrtc::test::FunctionVideoEncoderFactory::GetSupportedFormats() const
```

AST · строки 42–45

```
43 Вызывает RTC_DCHECK_NOTREACHED()
44 Возвращает {}
```

<a id="sym-1984646"></a>

## webrtc::test::FunctionVideoEncoderFactory::CreateVideoEncoder

Source/ThirdParty/WebRTC/5414/Include/api/test/video/function_video_encoder_factory.h, строка 47 · function

```
std::unique_ptr<VideoEncoder> webrtc::test::FunctionVideoEncoderFactory::CreateVideoEncoder(const SdpVideoFormat & format)
```

Возвращает результат create_ с аргументами format. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает create_(format)
```

<a id="sym-1984647"></a>

## webrtc::test::VideoFrameWriter::~VideoFrameWriter

Source/ThirdParty/WebRTC/5414/Include/api/test/video/video_frame_writer.h, строка 21 · prototype

```
webrtc::test::VideoFrameWriter::~VideoFrameWriter()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984648"></a>

## webrtc::test::VideoFrameWriter::WriteFrame

Source/ThirdParty/WebRTC/5414/Include/api/test/video/video_frame_writer.h, строка 27 · prototype

```
bool webrtc::test::VideoFrameWriter::WriteFrame(const VideoFrame & frame)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984649"></a>

## webrtc::test::VideoFrameWriter::Close

Source/ThirdParty/WebRTC/5414/Include/api/test/video/video_frame_writer.h, строка 31 · prototype

```
void webrtc::test::VideoFrameWriter::Close()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984650"></a>

## webrtc::VideoQualityAnalyzerInterface::~VideoQualityAnalyzerInterface

Source/ThirdParty/WebRTC/5414/Include/api/test/video_quality_analyzer_interface.h, строка 74 · prototype

```
webrtc::VideoQualityAnalyzerInterface::~VideoQualityAnalyzerInterface()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984651"></a>

## webrtc::VideoQualityAnalyzerInterface::Start

Source/ThirdParty/WebRTC/5414/Include/api/test/video_quality_analyzer_interface.h, строка 83 · function

```
void webrtc::VideoQualityAnalyzerInterface::Start(std::string test_case_name,rtc::ArrayView<const std::string> peer_names,int max_threads_count)
```

AST · строки 83–85

```
85 Пустое тело функции.
```

<a id="sym-1984652"></a>

## webrtc::VideoQualityAnalyzerInterface::OnFrameCaptured

Source/ThirdParty/WebRTC/5414/Include/api/test/video_quality_analyzer_interface.h, строка 90 · prototype

```
uint16_t webrtc::VideoQualityAnalyzerInterface::OnFrameCaptured(absl::string_view peer_name,const std::string & stream_label,const VideoFrame & frame)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984653"></a>

## webrtc::VideoQualityAnalyzerInterface::OnFramePreEncode

Source/ThirdParty/WebRTC/5414/Include/api/test/video_quality_analyzer_interface.h, строка 95 · function

```
void webrtc::VideoQualityAnalyzerInterface::OnFramePreEncode(absl::string_view peer_name,const VideoFrame & frame)
```

AST · строки 95–96

```
96 Пустое тело функции.
```

<a id="sym-1984654"></a>

## webrtc::VideoQualityAnalyzerInterface::OnFrameEncoded

Source/ThirdParty/WebRTC/5414/Include/api/test/video_quality_analyzer_interface.h, строка 101 · function

```
void webrtc::VideoQualityAnalyzerInterface::OnFrameEncoded(absl::string_view peer_name,uint16_t frame_id,const EncodedImage & encoded_image,const EncoderStats & stats,bool discarded)
```

AST · строки 101–105

```
105 Пустое тело функции.
```

<a id="sym-1984655"></a>

## webrtc::VideoQualityAnalyzerInterface::OnFrameDropped

Source/ThirdParty/WebRTC/5414/Include/api/test/video_quality_analyzer_interface.h, строка 108 · function

```
void webrtc::VideoQualityAnalyzerInterface::OnFrameDropped(absl::string_view peer_name,EncodedImageCallback::DropReason reason)
```

AST · строки 108–109

```
109 Пустое тело функции.
```

<a id="sym-1984656"></a>

## webrtc::VideoQualityAnalyzerInterface::OnFramePreDecode

Source/ThirdParty/WebRTC/5414/Include/api/test/video_quality_analyzer_interface.h, строка 112 · function

```
void webrtc::VideoQualityAnalyzerInterface::OnFramePreDecode(absl::string_view peer_name,uint16_t frame_id,const EncodedImage & encoded_image)
```

AST · строки 112–114

```
114 Пустое тело функции.
```

<a id="sym-1984657"></a>

## webrtc::VideoQualityAnalyzerInterface::OnFrameDecoded

Source/ThirdParty/WebRTC/5414/Include/api/test/video_quality_analyzer_interface.h, строка 117 · function

```
void webrtc::VideoQualityAnalyzerInterface::OnFrameDecoded(absl::string_view peer_name,const VideoFrame & frame,const DecoderStats & stats)
```

AST · строки 117–119

```
119 Пустое тело функции.
```

<a id="sym-1984658"></a>

## webrtc::VideoQualityAnalyzerInterface::OnFrameRendered

Source/ThirdParty/WebRTC/5414/Include/api/test/video_quality_analyzer_interface.h, строка 122 · function

```
void webrtc::VideoQualityAnalyzerInterface::OnFrameRendered(absl::string_view peer_name,const VideoFrame & frame)
```

AST · строки 122–123

```
123 Пустое тело функции.
```

<a id="sym-1984659"></a>

## webrtc::VideoQualityAnalyzerInterface::OnEncoderError

Source/ThirdParty/WebRTC/5414/Include/api/test/video_quality_analyzer_interface.h, строка 128 · function

```
void webrtc::VideoQualityAnalyzerInterface::OnEncoderError(absl::string_view peer_name,const VideoFrame & frame,int32_t error_code)
```

AST · строки 128–130

```
130 Пустое тело функции.
```

<a id="sym-1984660"></a>

## webrtc::VideoQualityAnalyzerInterface::OnDecoderError

Source/ThirdParty/WebRTC/5414/Include/api/test/video_quality_analyzer_interface.h, строка 135 · function

```
void webrtc::VideoQualityAnalyzerInterface::OnDecoderError(absl::string_view peer_name,uint16_t frame_id,int32_t error_code,const DecoderStats & stats)
```

AST · строки 135–138

```
138 Пустое тело функции.
```

<a id="sym-1984661"></a>

## webrtc::VideoQualityAnalyzerInterface::OnStatsReports

Source/ThirdParty/WebRTC/5414/Include/api/test/video_quality_analyzer_interface.h, строка 141 · function

```
void webrtc::VideoQualityAnalyzerInterface::OnStatsReports(absl::string_view pc_label,const rtc::scoped_refptr<const RTCStatsReport> & report)
```

AST · строки 141–143

```
143 Пустое тело функции.
```

<a id="sym-1984662"></a>

## webrtc::VideoQualityAnalyzerInterface::RegisterParticipantInCall

Source/ThirdParty/WebRTC/5414/Include/api/test/video_quality_analyzer_interface.h, строка 146 · function

```
void webrtc::VideoQualityAnalyzerInterface::RegisterParticipantInCall(absl::string_view peer_name)
```

AST · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-1984663"></a>

## webrtc::VideoQualityAnalyzerInterface::UnregisterParticipantInCall

Source/ThirdParty/WebRTC/5414/Include/api/test/video_quality_analyzer_interface.h, строка 149 · function

```
void webrtc::VideoQualityAnalyzerInterface::UnregisterParticipantInCall(absl::string_view peer_name)
```

AST · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-1984664"></a>

## webrtc::VideoQualityAnalyzerInterface::Stop

Source/ThirdParty/WebRTC/5414/Include/api/test/video_quality_analyzer_interface.h, строка 153 · function

```
void webrtc::VideoQualityAnalyzerInterface::Stop()
```

AST · строки 153–153

```
153 Пустое тело функции.
```

<a id="sym-1984665"></a>

## webrtc::VideoQualityAnalyzerInterface::GetStreamLabel

Source/ThirdParty/WebRTC/5414/Include/api/test/video_quality_analyzer_interface.h, строка 158 · prototype

```
std::string webrtc::VideoQualityAnalyzerInterface::GetStreamLabel(uint16_t frame_id)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984666"></a>

## webrtc::VideoQualityTestFixtureInterface::InjectionComponents::InjectionComponents

Source/ThirdParty/WebRTC/5414/Include/api/test/video_quality_test_fixture.h, строка 114 · prototype

```
webrtc::VideoQualityTestFixtureInterface::InjectionComponents::InjectionComponents()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984667"></a>

## webrtc::VideoQualityTestFixtureInterface::InjectionComponents::~InjectionComponents

Source/ThirdParty/WebRTC/5414/Include/api/test/video_quality_test_fixture.h, строка 115 · prototype

```
webrtc::VideoQualityTestFixtureInterface::InjectionComponents::~InjectionComponents()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984668"></a>

## webrtc::VideoQualityTestFixtureInterface::~VideoQualityTestFixtureInterface

Source/ThirdParty/WebRTC/5414/Include/api/test/video_quality_test_fixture.h, строка 132 · prototype

```
webrtc::VideoQualityTestFixtureInterface::~VideoQualityTestFixtureInterface()
```

Явное объявление · строки 132–132

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984669"></a>

## webrtc::VideoQualityTestFixtureInterface::RunWithAnalyzer

Source/ThirdParty/WebRTC/5414/Include/api/test/video_quality_test_fixture.h, строка 134 · prototype

```
void webrtc::VideoQualityTestFixtureInterface::RunWithAnalyzer(const Params & params)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984670"></a>

## webrtc::VideoQualityTestFixtureInterface::RunWithRenderers

Source/ThirdParty/WebRTC/5414/Include/api/test/video_quality_test_fixture.h, строка 135 · prototype

```
void webrtc::VideoQualityTestFixtureInterface::RunWithRenderers(const Params & params)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984671"></a>

## webrtc::VideoQualityTestFixtureInterface::payload_type_map

Source/ThirdParty/WebRTC/5414/Include/api/test/video_quality_test_fixture.h, строка 137 · prototype

```
const std::map<uint8_t,webrtc::MediaType> & webrtc::VideoQualityTestFixtureInterface::payload_type_map()
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984672"></a>

## webrtc::test::VideoCodecTestFixture::EncodedFrameChecker::~EncodedFrameChecker

Source/ThirdParty/WebRTC/5414/Include/api/test/videocodec_test_fixture.h, строка 61 · prototype

```
webrtc::test::VideoCodecTestFixture::EncodedFrameChecker::~EncodedFrameChecker()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984673"></a>

## webrtc::test::VideoCodecTestFixture::EncodedFrameChecker::CheckEncodedFrame

Source/ThirdParty/WebRTC/5414/Include/api/test/videocodec_test_fixture.h, строка 62 · prototype

```
void webrtc::test::VideoCodecTestFixture::EncodedFrameChecker::CheckEncodedFrame(VideoCodecType codec,const EncodedImage & encoded_frame) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984674"></a>

## webrtc::test::VideoCodecTestFixture::Config::Config

Source/ThirdParty/WebRTC/5414/Include/api/test/videocodec_test_fixture.h, строка 67 · prototype

```
webrtc::test::VideoCodecTestFixture::Config::Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984675"></a>

## webrtc::test::VideoCodecTestFixture::Config::SetCodecSettings

Source/ThirdParty/WebRTC/5414/Include/api/test/videocodec_test_fixture.h, строка 68 · prototype

```
void webrtc::test::VideoCodecTestFixture::Config::SetCodecSettings(std::string codec_name,size_t num_simulcast_streams,size_t num_spatial_layers,size_t num_temporal_layers,bool denoising_on,bool frame_dropper_on,bool spatial_resize_on,size_t width,size_t height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984676"></a>

## webrtc::test::VideoCodecTestFixture::Config::NumberOfCores

Source/ThirdParty/WebRTC/5414/Include/api/test/videocodec_test_fixture.h, строка 78 · prototype

```
size_t webrtc::test::VideoCodecTestFixture::Config::NumberOfCores() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984677"></a>

## webrtc::test::VideoCodecTestFixture::Config::NumberOfTemporalLayers

Source/ThirdParty/WebRTC/5414/Include/api/test/videocodec_test_fixture.h, строка 79 · prototype

```
size_t webrtc::test::VideoCodecTestFixture::Config::NumberOfTemporalLayers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984678"></a>

## webrtc::test::VideoCodecTestFixture::Config::NumberOfSpatialLayers

Source/ThirdParty/WebRTC/5414/Include/api/test/videocodec_test_fixture.h, строка 80 · prototype

```
size_t webrtc::test::VideoCodecTestFixture::Config::NumberOfSpatialLayers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984679"></a>

## webrtc::test::VideoCodecTestFixture::Config::NumberOfSimulcastStreams

Source/ThirdParty/WebRTC/5414/Include/api/test/videocodec_test_fixture.h, строка 81 · prototype

```
size_t webrtc::test::VideoCodecTestFixture::Config::NumberOfSimulcastStreams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984680"></a>

## webrtc::test::VideoCodecTestFixture::Config::ToString

Source/ThirdParty/WebRTC/5414/Include/api/test/videocodec_test_fixture.h, строка 83 · prototype

```
std::string webrtc::test::VideoCodecTestFixture::Config::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984681"></a>

## webrtc::test::VideoCodecTestFixture::Config::CodecName

Source/ThirdParty/WebRTC/5414/Include/api/test/videocodec_test_fixture.h, строка 84 · prototype

```
std::string webrtc::test::VideoCodecTestFixture::Config::CodecName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984682"></a>

## webrtc::test::VideoCodecTestFixture::~VideoCodecTestFixture

Source/ThirdParty/WebRTC/5414/Include/api/test/videocodec_test_fixture.h, строка 165 · prototype

```
webrtc::test::VideoCodecTestFixture::~VideoCodecTestFixture()
```

Явное объявление · строки 165–165

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984683"></a>

## webrtc::test::VideoCodecTestFixture::RunTest

Source/ThirdParty/WebRTC/5414/Include/api/test/videocodec_test_fixture.h, строка 167 · prototype

```
void webrtc::test::VideoCodecTestFixture::RunTest(const std::vector<RateProfile> & rate_profiles,const std::vector<RateControlThresholds> * rc_thresholds,const std::vector<QualityThresholds> * quality_thresholds,const BitstreamThresholds * bs_thresholds)
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984684"></a>

## webrtc::test::VideoCodecTestFixture::GetStats

Source/ThirdParty/WebRTC/5414/Include/api/test/videocodec_test_fixture.h, строка 171 · prototype

```
VideoCodecTestStats & webrtc::test::VideoCodecTestFixture::GetStats()
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984685"></a>

## webrtc::test::VideoCodecTestStats::FrameStatistics::FrameStatistics

Source/ThirdParty/WebRTC/5414/Include/api/test/videocodec_test_stats.h, строка 31 · prototype

```
webrtc::test::VideoCodecTestStats::FrameStatistics::FrameStatistics(size_t frame_number,size_t rtp_timestamp,size_t spatial_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984686"></a>

## webrtc::test::VideoCodecTestStats::FrameStatistics::ToString

Source/ThirdParty/WebRTC/5414/Include/api/test/videocodec_test_stats.h, строка 35 · prototype

```
std::string webrtc::test::VideoCodecTestStats::FrameStatistics::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984687"></a>

## webrtc::test::VideoCodecTestStats::FrameStatistics::ToMap

Source/ThirdParty/WebRTC/5414/Include/api/test/videocodec_test_stats.h, строка 38 · prototype

```
std::map<std::string,std::string> webrtc::test::VideoCodecTestStats::FrameStatistics::ToMap() const
```

Комментарий исходника

```
Returns name -> value text map of frame statistics.
```

<a id="sym-1984688"></a>

## webrtc::test::VideoCodecTestStats::VideoStatistics::ToString

Source/ThirdParty/WebRTC/5414/Include/api/test/videocodec_test_stats.h, строка 83 · prototype

```
std::string webrtc::test::VideoCodecTestStats::VideoStatistics::ToString(std::string prefix) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984689"></a>

## webrtc::test::VideoCodecTestStats::VideoStatistics::ToMap

Source/ThirdParty/WebRTC/5414/Include/api/test/videocodec_test_stats.h, строка 86 · prototype

```
std::map<std::string,std::string> webrtc::test::VideoCodecTestStats::VideoStatistics::ToMap() const
```

Комментарий исходника

```
Returns name -> value text map of video statistics.
```

<a id="sym-1984690"></a>

## webrtc::test::VideoCodecTestStats::~VideoCodecTestStats

Source/ThirdParty/WebRTC/5414/Include/api/test/videocodec_test_stats.h, строка 136 · prototype

```
webrtc::test::VideoCodecTestStats::~VideoCodecTestStats()
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984691"></a>

## webrtc::test::VideoCodecTestStats::GetFrameStatistics

Source/ThirdParty/WebRTC/5414/Include/api/test/videocodec_test_stats.h, строка 138 · prototype

```
std::vector<FrameStatistics> webrtc::test::VideoCodecTestStats::GetFrameStatistics()
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984692"></a>

## webrtc::test::VideoCodecTestStats::SliceAndCalcLayerVideoStatistic

Source/ThirdParty/WebRTC/5414/Include/api/test/videocodec_test_stats.h, строка 140 · prototype

```
std::vector<VideoStatistics> webrtc::test::VideoCodecTestStats::SliceAndCalcLayerVideoStatistic(size_t first_frame_num,size_t last_frame_num)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984693"></a>

## webrtc::BitrateSettings::BitrateSettings

Source/ThirdParty/WebRTC/5414/Include/api/transport/bitrate_settings.h, строка 27 · prototype

```
webrtc::BitrateSettings::BitrateSettings()
```

Вхождение вызова · строки 27–27

```
27 В теле другой функции вызывается BitrateSettings(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1984694"></a>

## webrtc::BitrateSettings::~BitrateSettings

Source/ThirdParty/WebRTC/5414/Include/api/transport/bitrate_settings.h, строка 28 · prototype

```
webrtc::BitrateSettings::~BitrateSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984695"></a>

## webrtc::BitrateSettings::BitrateSettings

Source/ThirdParty/WebRTC/5414/Include/api/transport/bitrate_settings.h, строка 29 · prototype

```
webrtc::BitrateSettings::BitrateSettings(const BitrateSettings &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984696"></a>

## webrtc::DataChannelSink::~DataChannelSink

Source/ThirdParty/WebRTC/5414/Include/api/transport/data_channel_transport_interface.h, строка 62 · prototype

```
webrtc::DataChannelSink::~DataChannelSink()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984697"></a>

## webrtc::DataChannelSink::OnDataReceived

Source/ThirdParty/WebRTC/5414/Include/api/transport/data_channel_transport_interface.h, строка 65 · prototype

```
void webrtc::DataChannelSink::OnDataReceived(int channel_id,DataMessageType type,const rtc::CopyOnWriteBuffer & buffer)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984698"></a>

## webrtc::DataChannelSink::OnChannelClosing

Source/ThirdParty/WebRTC/5414/Include/api/transport/data_channel_transport_interface.h, строка 71 · prototype

```
void webrtc::DataChannelSink::OnChannelClosing(int channel_id)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984699"></a>

## webrtc::DataChannelSink::OnChannelClosed

Source/ThirdParty/WebRTC/5414/Include/api/transport/data_channel_transport_interface.h, строка 76 · prototype

```
void webrtc::DataChannelSink::OnChannelClosed(int channel_id)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984700"></a>

## webrtc::DataChannelSink::OnReadyToSend

Source/ThirdParty/WebRTC/5414/Include/api/transport/data_channel_transport_interface.h, строка 83 · prototype

```
void webrtc::DataChannelSink::OnReadyToSend()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984701"></a>

## webrtc::DataChannelSink::OnTransportClosed

Source/ThirdParty/WebRTC/5414/Include/api/transport/data_channel_transport_interface.h, строка 88 · function

```
void webrtc::DataChannelSink::OnTransportClosed(RTCError error)
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-1984702"></a>

## webrtc::DataChannelTransportInterface::~DataChannelTransportInterface

Source/ThirdParty/WebRTC/5414/Include/api/transport/data_channel_transport_interface.h, строка 94 · prototype

```
webrtc::DataChannelTransportInterface::~DataChannelTransportInterface()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984703"></a>

## webrtc::DataChannelTransportInterface::OpenChannel

Source/ThirdParty/WebRTC/5414/Include/api/transport/data_channel_transport_interface.h, строка 98 · prototype

```
RTCError webrtc::DataChannelTransportInterface::OpenChannel(int channel_id)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984704"></a>

## webrtc::DataChannelTransportInterface::SendData

Source/ThirdParty/WebRTC/5414/Include/api/transport/data_channel_transport_interface.h, строка 103 · prototype

```
RTCError webrtc::DataChannelTransportInterface::SendData(int channel_id,const SendDataParams & params,const rtc::CopyOnWriteBuffer & buffer)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984705"></a>

## webrtc::DataChannelTransportInterface::CloseChannel

Source/ThirdParty/WebRTC/5414/Include/api/transport/data_channel_transport_interface.h, строка 110 · prototype

```
RTCError webrtc::DataChannelTransportInterface::CloseChannel(int channel_id)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984706"></a>

## webrtc::DataChannelTransportInterface::SetDataSink

Source/ThirdParty/WebRTC/5414/Include/api/transport/data_channel_transport_interface.h, строка 115 · prototype

```
void webrtc::DataChannelTransportInterface::SetDataSink(DataChannelSink * sink)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984707"></a>

## webrtc::DataChannelTransportInterface::IsReadyToSend

Source/ThirdParty/WebRTC/5414/Include/api/transport/data_channel_transport_interface.h, строка 120 · prototype

```
bool webrtc::DataChannelTransportInterface::IsReadyToSend() const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984708"></a>

## webrtc::FieldTrialBasedConfig::GetValue

Source/ThirdParty/WebRTC/5414/Include/api/transport/field_trial_based_config.h, строка 22 · prototype

```
std::string webrtc::FieldTrialBasedConfig::GetValue(absl::string_view key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984709"></a>

## webrtc::GoogCcNetworkControllerFactory::GoogCcNetworkControllerFactory

Source/ThirdParty/WebRTC/5414/Include/api/transport/goog_cc_factory.h, строка 33 · prototype

```
webrtc::GoogCcNetworkControllerFactory::GoogCcNetworkControllerFactory()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984710"></a>

## webrtc::GoogCcNetworkControllerFactory::GoogCcNetworkControllerFactory

Source/ThirdParty/WebRTC/5414/Include/api/transport/goog_cc_factory.h, строка 35 · prototype

```
webrtc::GoogCcNetworkControllerFactory::GoogCcNetworkControllerFactory(RtcEventLog * event_log)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984711"></a>

## webrtc::GoogCcNetworkControllerFactory::GoogCcNetworkControllerFactory

Source/ThirdParty/WebRTC/5414/Include/api/transport/goog_cc_factory.h, строка 36 · prototype

```
webrtc::GoogCcNetworkControllerFactory::GoogCcNetworkControllerFactory(NetworkStatePredictorFactoryInterface * network_state_predictor_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984712"></a>

## webrtc::GoogCcNetworkControllerFactory::GoogCcNetworkControllerFactory

Source/ThirdParty/WebRTC/5414/Include/api/transport/goog_cc_factory.h, строка 39 · prototype

```
webrtc::GoogCcNetworkControllerFactory::GoogCcNetworkControllerFactory(GoogCcFactoryConfig config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984713"></a>

## webrtc::GoogCcNetworkControllerFactory::Create

Source/ThirdParty/WebRTC/5414/Include/api/transport/goog_cc_factory.h, строка 40 · prototype

```
std::unique_ptr<NetworkControllerInterface> webrtc::GoogCcNetworkControllerFactory::Create(NetworkControllerConfig config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984714"></a>

## webrtc::GoogCcNetworkControllerFactory::GetProcessInterval

Source/ThirdParty/WebRTC/5414/Include/api/transport/goog_cc_factory.h, строка 42 · prototype

```
TimeDelta webrtc::GoogCcNetworkControllerFactory::GetProcessInterval() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984715"></a>

## webrtc::GoogCcFeedbackNetworkControllerFactory::GoogCcFeedbackNetworkControllerFactory

Source/ThirdParty/WebRTC/5414/Include/api/transport/goog_cc_factory.h, строка 56 · prototype

```
webrtc::GoogCcFeedbackNetworkControllerFactory::GoogCcFeedbackNetworkControllerFactory(RtcEventLog * event_log)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984716"></a>

## webrtc::TargetTransferRateObserver::~TargetTransferRateObserver

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_control.h, строка 26 · prototype

```
webrtc::TargetTransferRateObserver::~TargetTransferRateObserver()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984717"></a>

## webrtc::TargetTransferRateObserver::OnTargetTransferRate

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_control.h, строка 29 · prototype

```
void webrtc::TargetTransferRateObserver::OnTargetTransferRate(TargetTransferRate)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984718"></a>

## webrtc::TargetTransferRateObserver::OnStartRateUpdate

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_control.h, строка 32 · function

```
void webrtc::TargetTransferRateObserver::OnStartRateUpdate(DataRate)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1984719"></a>

## webrtc::NetworkControllerInterface::~NetworkControllerInterface

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_control.h, строка 61 · prototype

```
webrtc::NetworkControllerInterface::~NetworkControllerInterface()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984720"></a>

## webrtc::NetworkControllerInterface::OnNetworkAvailability

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_control.h, строка 64 · prototype

```
ABSL_MUST_USE_RESULT NetworkControlUpdate webrtc::NetworkControllerInterface::OnNetworkAvailability(NetworkAvailability)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984721"></a>

## webrtc::NetworkControllerInterface::OnNetworkRouteChange

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_control.h, строка 67 · prototype

```
ABSL_MUST_USE_RESULT NetworkControlUpdate webrtc::NetworkControllerInterface::OnNetworkRouteChange(NetworkRouteChange)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984722"></a>

## webrtc::NetworkControllerInterface::OnProcessInterval

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_control.h, строка 71 · prototype

```
ABSL_MUST_USE_RESULT NetworkControlUpdate webrtc::NetworkControllerInterface::OnProcessInterval(ProcessInterval)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984723"></a>

## webrtc::NetworkControllerInterface::OnRemoteBitrateReport

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_control.h, строка 74 · prototype

```
ABSL_MUST_USE_RESULT NetworkControlUpdate webrtc::NetworkControllerInterface::OnRemoteBitrateReport(RemoteBitrateReport)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984724"></a>

## webrtc::NetworkControllerInterface::OnRoundTripTimeUpdate

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_control.h, строка 77 · prototype

```
ABSL_MUST_USE_RESULT NetworkControlUpdate webrtc::NetworkControllerInterface::OnRoundTripTimeUpdate(RoundTripTimeUpdate)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984725"></a>

## webrtc::NetworkControllerInterface::OnSentPacket

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_control.h, строка 80 · prototype

```
ABSL_MUST_USE_RESULT NetworkControlUpdate webrtc::NetworkControllerInterface::OnSentPacket(SentPacket)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984726"></a>

## webrtc::NetworkControllerInterface::OnReceivedPacket

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_control.h, строка 83 · prototype

```
ABSL_MUST_USE_RESULT NetworkControlUpdate webrtc::NetworkControllerInterface::OnReceivedPacket(ReceivedPacket)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984727"></a>

## webrtc::NetworkControllerInterface::OnStreamsConfig

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_control.h, строка 86 · prototype

```
ABSL_MUST_USE_RESULT NetworkControlUpdate webrtc::NetworkControllerInterface::OnStreamsConfig(StreamsConfig)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984728"></a>

## webrtc::NetworkControllerInterface::OnTargetRateConstraints

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_control.h, строка 89 · prototype

```
ABSL_MUST_USE_RESULT NetworkControlUpdate webrtc::NetworkControllerInterface::OnTargetRateConstraints(TargetRateConstraints)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984729"></a>

## webrtc::NetworkControllerInterface::OnTransportLossReport

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_control.h, строка 92 · prototype

```
ABSL_MUST_USE_RESULT NetworkControlUpdate webrtc::NetworkControllerInterface::OnTransportLossReport(TransportLossReport)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984730"></a>

## webrtc::NetworkControllerInterface::OnTransportPacketsFeedback

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_control.h, строка 95 · prototype

```
ABSL_MUST_USE_RESULT NetworkControlUpdate webrtc::NetworkControllerInterface::OnTransportPacketsFeedback(TransportPacketsFeedback)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984731"></a>

## webrtc::NetworkControllerInterface::OnNetworkStateEstimate

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_control.h, строка 98 · prototype

```
ABSL_MUST_USE_RESULT NetworkControlUpdate webrtc::NetworkControllerInterface::OnNetworkStateEstimate(NetworkStateEstimate)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984732"></a>

## webrtc::NetworkControllerFactoryInterface::~NetworkControllerFactoryInterface

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_control.h, строка 106 · prototype

```
webrtc::NetworkControllerFactoryInterface::~NetworkControllerFactoryInterface()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984733"></a>

## webrtc::NetworkControllerFactoryInterface::Create

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_control.h, строка 110 · prototype

```
std::unique_ptr<NetworkControllerInterface> webrtc::NetworkControllerFactoryInterface::Create(NetworkControllerConfig config)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984734"></a>

## webrtc::NetworkControllerFactoryInterface::GetProcessInterval

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_control.h, строка 114 · prototype

```
TimeDelta webrtc::NetworkControllerFactoryInterface::GetProcessInterval() const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984735"></a>

## webrtc::NetworkStateEstimator::GetCurrentEstimate

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_control.h, строка 121 · prototype

```
absl::optional<NetworkStateEstimate> webrtc::NetworkStateEstimator::GetCurrentEstimate()
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984736"></a>

## webrtc::NetworkStateEstimator::OnTransportPacketsFeedback

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_control.h, строка 124 · prototype

```
void webrtc::NetworkStateEstimator::OnTransportPacketsFeedback(const TransportPacketsFeedback &)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984737"></a>

## webrtc::NetworkStateEstimator::OnReceivedPacket

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_control.h, строка 127 · function

```
void webrtc::NetworkStateEstimator::OnReceivedPacket(const PacketResult &)
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-1984738"></a>

## webrtc::NetworkStateEstimator::OnRouteChange

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_control.h, строка 129 · prototype

```
void webrtc::NetworkStateEstimator::OnRouteChange(const NetworkRouteChange &)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984739"></a>

## webrtc::NetworkStateEstimator::~NetworkStateEstimator

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_control.h, строка 130 · prototype

```
webrtc::NetworkStateEstimator::~NetworkStateEstimator()
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984740"></a>

## webrtc::NetworkStateEstimatorFactory::Create

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_control.h, строка 134 · prototype

```
std::unique_ptr<NetworkStateEstimator> webrtc::NetworkStateEstimatorFactory::Create(const FieldTrialsView * key_value_config)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984741"></a>

## webrtc::NetworkStateEstimatorFactory::~NetworkStateEstimatorFactory

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_control.h, строка 136 · prototype

```
webrtc::NetworkStateEstimatorFactory::~NetworkStateEstimatorFactory()
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984742"></a>

## webrtc::StreamsConfig::StreamsConfig

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 44 · prototype

```
webrtc::StreamsConfig::StreamsConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984743"></a>

## webrtc::StreamsConfig::StreamsConfig

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 45 · prototype

```
webrtc::StreamsConfig::StreamsConfig(const StreamsConfig &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984744"></a>

## webrtc::StreamsConfig::~StreamsConfig

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 46 · prototype

```
webrtc::StreamsConfig::~StreamsConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984745"></a>

## webrtc::TargetRateConstraints::TargetRateConstraints

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 58 · prototype

```
webrtc::TargetRateConstraints::TargetRateConstraints()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984746"></a>

## webrtc::TargetRateConstraints::TargetRateConstraints

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 59 · prototype

```
webrtc::TargetRateConstraints::TargetRateConstraints(const TargetRateConstraints &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984747"></a>

## webrtc::TargetRateConstraints::~TargetRateConstraints

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 60 · prototype

```
webrtc::TargetRateConstraints::~TargetRateConstraints()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984748"></a>

## webrtc::NetworkRouteChange::NetworkRouteChange

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 77 · prototype

```
webrtc::NetworkRouteChange::NetworkRouteChange()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984749"></a>

## webrtc::NetworkRouteChange::NetworkRouteChange

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 78 · prototype

```
webrtc::NetworkRouteChange::NetworkRouteChange(const NetworkRouteChange &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984750"></a>

## webrtc::NetworkRouteChange::~NetworkRouteChange

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 79 · prototype

```
webrtc::NetworkRouteChange::~NetworkRouteChange()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984751"></a>

## webrtc::PacedPacketInfo::PacedPacketInfo

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 87 · prototype

```
webrtc::PacedPacketInfo::PacedPacketInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984752"></a>

## webrtc::PacedPacketInfo::PacedPacketInfo

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 88 · prototype

```
webrtc::PacedPacketInfo::PacedPacketInfo(int probe_cluster_id,int probe_cluster_min_probes,int probe_cluster_min_bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984753"></a>

## webrtc::PacedPacketInfo::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 92 · prototype

```
bool webrtc::PacedPacketInfo::operator ==(const PacedPacketInfo & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984754"></a>

## webrtc::PacketResult::ReceiveTimeOrder::operator ()

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 154 · prototype

```
bool webrtc::PacketResult::ReceiveTimeOrder::operator ()(const PacketResult & lhs,const PacketResult & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984755"></a>

## webrtc::PacketResult::PacketResult

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 157 · prototype

```
webrtc::PacketResult::PacketResult()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984756"></a>

## webrtc::PacketResult::PacketResult

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 158 · prototype

```
webrtc::PacketResult::PacketResult(const PacketResult &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984757"></a>

## webrtc::PacketResult::~PacketResult

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 159 · prototype

```
webrtc::PacketResult::~PacketResult()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984758"></a>

## webrtc::PacketResult::IsReceived

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 161 · function

```
bool webrtc::PacketResult::IsReceived() const
```

AST · строки 161–161

```
161 Возвращает !receive_time.IsPlusInfinity()
```

<a id="sym-1984759"></a>

## webrtc::TransportPacketsFeedback::TransportPacketsFeedback

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 168 · prototype

```
webrtc::TransportPacketsFeedback::TransportPacketsFeedback()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984760"></a>

## webrtc::TransportPacketsFeedback::TransportPacketsFeedback

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 169 · prototype

```
webrtc::TransportPacketsFeedback::TransportPacketsFeedback(const TransportPacketsFeedback & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984761"></a>

## webrtc::TransportPacketsFeedback::~TransportPacketsFeedback

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 170 · prototype

```
webrtc::TransportPacketsFeedback::~TransportPacketsFeedback()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984762"></a>

## webrtc::TransportPacketsFeedback::ReceivedWithSendInfo

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 181 · prototype

```
std::vector<PacketResult> webrtc::TransportPacketsFeedback::ReceivedWithSendInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984763"></a>

## webrtc::TransportPacketsFeedback::LostWithSendInfo

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 182 · prototype

```
std::vector<PacketResult> webrtc::TransportPacketsFeedback::LostWithSendInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984764"></a>

## webrtc::TransportPacketsFeedback::PacketsWithFeedback

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 183 · prototype

```
std::vector<PacketResult> webrtc::TransportPacketsFeedback::PacketsWithFeedback() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984765"></a>

## webrtc::TransportPacketsFeedback::SortedByReceiveTime

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 184 · prototype

```
std::vector<PacketResult> webrtc::TransportPacketsFeedback::SortedByReceiveTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984766"></a>

## webrtc::PacerConfig::data_rate

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 208 · function

```
DataRate webrtc::PacerConfig::data_rate() const
```

AST · строки 208–208

```
208 Возвращает data_window / time_window
```

<a id="sym-1984767"></a>

## webrtc::PacerConfig::pad_rate

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 209 · function

```
DataRate webrtc::PacerConfig::pad_rate() const
```

AST · строки 209–209

```
209 Возвращает pad_window / time_window
```

<a id="sym-1984768"></a>

## webrtc::NetworkControlUpdate::NetworkControlUpdate

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 233 · prototype

```
webrtc::NetworkControlUpdate::NetworkControlUpdate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984769"></a>

## webrtc::NetworkControlUpdate::NetworkControlUpdate

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 234 · prototype

```
webrtc::NetworkControlUpdate::NetworkControlUpdate(const NetworkControlUpdate &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984770"></a>

## webrtc::NetworkControlUpdate::~NetworkControlUpdate

Source/ThirdParty/WebRTC/5414/Include/api/transport/network_types.h, строка 235 · prototype

```
webrtc::NetworkControlUpdate::~NetworkControlUpdate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984771"></a>

## webrtc::FrameDependencyTemplate::S

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/dependency_descriptor.h, строка 39 · prototype

```
FrameDependencyTemplate & webrtc::FrameDependencyTemplate::S(int spatial_layer)
```

[Разбор связанной реализации](symbols-1985.md#sym-1984779)

Комментарий исходника

```
Setters are named briefly to chain them when building the template.
```

<a id="sym-1984772"></a>

## webrtc::FrameDependencyTemplate::T

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/dependency_descriptor.h, строка 40 · prototype

```
FrameDependencyTemplate & webrtc::FrameDependencyTemplate::T(int temporal_layer)
```

[Разбор связанной реализации](symbols-1985.md#sym-1984780)

<a id="sym-1984773"></a>

## webrtc::FrameDependencyTemplate::Dtis

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/dependency_descriptor.h, строка 41 · prototype

```
FrameDependencyTemplate & webrtc::FrameDependencyTemplate::Dtis(absl::string_view dtis)
```

[Разбор связанной реализации](symbols-1985.md#sym-1984781)

<a id="sym-1984774"></a>

## webrtc::FrameDependencyTemplate::FrameDiffs

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/dependency_descriptor.h, строка 42 · prototype

```
FrameDependencyTemplate & webrtc::FrameDependencyTemplate::FrameDiffs(std::initializer_list<int> diffs)
```

[Разбор связанной реализации](symbols-1985.md#sym-1984782)

<a id="sym-1984775"></a>

## webrtc::FrameDependencyTemplate::ChainDiffs

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/dependency_descriptor.h, строка 43 · prototype

```
FrameDependencyTemplate & webrtc::FrameDependencyTemplate::ChainDiffs(std::initializer_list<int> diffs)
```

[Разбор связанной реализации](symbols-1985.md#sym-1984783)

<a id="sym-1984776"></a>

## webrtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/dependency_descriptor.h, строка 45 · function

```
bool webrtc::operator ==(const FrameDependencyTemplate & lhs,const FrameDependencyTemplate & rhs)
```

AST · строки 45–52

```
47 Возвращает lhs.spatial_id == rhs.spatial_id && lhs.temporal_id == rhs.temporal_id && lhs.decode_target_indications == rhs.decode_target_indications && lhs.frame_diffs == rhs.frame_diffs && lhs.chain_diffs == rhs.chain_diffs
```

<a id="sym-1984777"></a>

## webrtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/dependency_descriptor.h, строка 62 · function

```
bool webrtc::operator ==(const FrameDependencyStructure & lhs,const FrameDependencyStructure & rhs)
```

AST · строки 62–69

```
64 Возвращает lhs.num_decode_targets == rhs.num_decode_targets && lhs.num_chains == rhs.num_chains && lhs.decode_target_protected_by_chain == rhs.decode_target_protected_by_chain && lhs.resolutions == rhs.resolutions && lhs.templates == rhs.templates
```

<a id="sym-1984778"></a>

## webrtc::webrtc_impl::StringToDecodeTargetIndications

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/dependency_descriptor.h, строка 98 · prototype

```
absl::InlinedVector<DecodeTargetIndication,10> webrtc::webrtc_impl::StringToDecodeTargetIndications(absl::string_view indication_symbols)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984779"></a>

## webrtc::FrameDependencyTemplate::S

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/dependency_descriptor.h, строка 102 · function

```
FrameDependencyTemplate & webrtc::FrameDependencyTemplate::S(int spatial_layer)
```

Границы Ctags · строки 102–105

```
103 Записывает в this->spatial_id значение spatial_layer
104 Возвращает *this
```

<a id="sym-1984780"></a>

## webrtc::FrameDependencyTemplate::T

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/dependency_descriptor.h, строка 106 · function

```
FrameDependencyTemplate & webrtc::FrameDependencyTemplate::T(int temporal_layer)
```

Границы Ctags · строки 106–109

```
107 Записывает в this->temporal_id значение temporal_layer
108 Возвращает *this
```

<a id="sym-1984781"></a>

## webrtc::FrameDependencyTemplate::Dtis

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/dependency_descriptor.h, строка 110 · function

```
FrameDependencyTemplate & webrtc::FrameDependencyTemplate::Dtis(absl::string_view dtis)
```

Границы Ctags · строки 110–115

```
112 Записывает в this->decode_target_indications значение webrtc_impl::StringToDecodeTargetIndications(dtis)
114 Возвращает *this
```

<a id="sym-1984782"></a>

## webrtc::FrameDependencyTemplate::FrameDiffs

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/dependency_descriptor.h, строка 116 · function

```
FrameDependencyTemplate & webrtc::FrameDependencyTemplate::FrameDiffs(std::initializer_list<int> diffs)
```

Границы Ctags · строки 116–120

```
118 Вызывает this->frame_diffs.assign(diffs.begin(), diffs.end())
119 Возвращает *this
```

<a id="sym-1984783"></a>

## webrtc::FrameDependencyTemplate::ChainDiffs

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/dependency_descriptor.h, строка 121 · function

```
FrameDependencyTemplate & webrtc::FrameDependencyTemplate::ChainDiffs(std::initializer_list<int> diffs)
```

Границы Ctags · строки 121–125

```
123 Вызывает this->chain_diffs.assign(diffs.begin(), diffs.end())
124 Возвращает *this
```

<a id="sym-1984784"></a>

## webrtc::RtpSource::RtpSource

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/rtp_source.h, строка 45 · prototype

```
webrtc::RtpSource::RtpSource()
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1984785"></a>

## webrtc::RtpSource::RtpSource

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/rtp_source.h, строка 47 · function

```
webrtc::RtpSource::RtpSource(int64_t timestamp_ms,uint32_t source_id,RtpSourceType source_type,uint32_t rtp_timestamp,const RtpSource::Extensions & extensions)
```

AST · строки 47–56

```
52 Инициализирует — : timestamp_ms_(timestamp_ms), source_id_(source_id), source_type_(source_type), extensions_(extensions), rtp_timestamp_(rtp_timestamp)
56 Пустое тело функции.
```

<a id="sym-1984786"></a>

## webrtc::RtpSource::RtpSource

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/rtp_source.h, строка 58 · prototype

```
webrtc::RtpSource::RtpSource(const RtpSource &)
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984787"></a>

## webrtc::RtpSource::operator =

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/rtp_source.h, строка 59 · prototype

```
RtpSource & webrtc::RtpSource::operator =(const RtpSource &)
```

Явное объявление · строки 59–59

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1984788"></a>

## webrtc::RtpSource::~RtpSource

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/rtp_source.h, строка 60 · prototype

```
webrtc::RtpSource::~RtpSource()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984789"></a>

## webrtc::RtpSource::timestamp_ms

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/rtp_source.h, строка 62 · function

```
int64_t webrtc::RtpSource::timestamp_ms() const
```

AST · строки 62–62

```
62 Возвращает timestamp_ms_
```

<a id="sym-1984790"></a>

## webrtc::RtpSource::update_timestamp_ms

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/rtp_source.h, строка 63 · function

```
void webrtc::RtpSource::update_timestamp_ms(int64_t timestamp_ms)
```

AST · строки 63–66

```
64 Вызывает RTC_DCHECK_LE(timestamp_ms_, timestamp_ms)
65 Записывает в timestamp_ms_ значение timestamp_ms
```

<a id="sym-1984791"></a>

## webrtc::RtpSource::source_id

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/rtp_source.h, строка 69 · function

```
uint32_t webrtc::RtpSource::source_id() const
```

AST · строки 69–69

```
69 Возвращает source_id_
```

<a id="sym-1984792"></a>

## webrtc::RtpSource::source_type

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/rtp_source.h, строка 72 · function

```
RtpSourceType webrtc::RtpSource::source_type() const
```

AST · строки 72–72

```
72 Возвращает source_type_
```

<a id="sym-1984793"></a>

## webrtc::RtpSource::audio_level

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/rtp_source.h, строка 74 · function

```
absl::optional<uint8_t> webrtc::RtpSource::audio_level() const
```

AST · строки 74–76

```
75 Возвращает extensions_.audio_level
```

<a id="sym-1984794"></a>

## webrtc::RtpSource::set_audio_level

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/rtp_source.h, строка 78 · function

```
void webrtc::RtpSource::set_audio_level(const absl::optional<uint8_t> & level)
```

Выполняет присваивание extensions_.audio_level из level. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–80

```
79 Записывает в extensions_.audio_level значение level
```

<a id="sym-1984795"></a>

## webrtc::RtpSource::rtp_timestamp

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/rtp_source.h, строка 82 · function

```
uint32_t webrtc::RtpSource::rtp_timestamp() const
```

AST · строки 82–82

```
82 Возвращает rtp_timestamp_
```

<a id="sym-1984796"></a>

## webrtc::RtpSource::absolute_capture_time

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/rtp_source.h, строка 84 · function

```
absl::optional<AbsoluteCaptureTime> webrtc::RtpSource::absolute_capture_time() const
```

AST · строки 84–86

```
85 Возвращает extensions_.absolute_capture_time
```

<a id="sym-1984797"></a>

## webrtc::RtpSource::local_capture_clock_offset

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/rtp_source.h, строка 88 · function

```
absl::optional<TimeDelta> webrtc::RtpSource::local_capture_clock_offset() const
```

AST · строки 88–90

```
89 Возвращает extensions_.local_capture_clock_offset
```

<a id="sym-1984798"></a>

## webrtc::RtpSource::operator ==

Source/ThirdParty/WebRTC/5414/Include/api/transport/rtp/rtp_source.h, строка 92 · function

```
bool webrtc::RtpSource::operator ==(const RtpSource & o) const
```

AST · строки 92–99

```
93 Возвращает timestamp_ms_ == o.timestamp_ms() && source_id_ == o.source_id() && source_type_ == o.source_type() && extensions_.audio_level == o.extensions_.audio_level && extensions_.absolute_capture_time == o.extensions_.absolute_capture_time && rtp_timestamp_ == o.rtp_timestamp()
```

<a id="sym-1984799"></a>

## webrtc::SctpTransportFactoryInterface::~SctpTransportFactoryInterface

Source/ThirdParty/WebRTC/5414/Include/api/transport/sctp_transport_factory_interface.h, строка 33 · prototype

```
webrtc::SctpTransportFactoryInterface::~SctpTransportFactoryInterface()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984800"></a>

## webrtc::SctpTransportFactoryInterface::CreateSctpTransport

Source/ThirdParty/WebRTC/5414/Include/api/transport/sctp_transport_factory_interface.h, строка 36 · prototype

```
std::unique_ptr<cricket::SctpTransportInternal> webrtc::SctpTransportFactoryInterface::CreateSctpTransport(rtc::PacketTransportInternal * channel)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984801"></a>

## cricket::StunMessage::StunMessage

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 150 · prototype

```
cricket::StunMessage::StunMessage()
```

Комментарий исходника

```
Constructs a StunMessage with an invalid type and empty, legacy length
(16 bytes, RFC3489) transaction id.
```

<a id="sym-1984802"></a>

## cricket::StunMessage::StunMessage

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 154 · prototype

```
cricket::StunMessage::StunMessage(uint16_t type)
```

Комментарий исходника

```
Construct a `StunMessage` with a specific type and generate a new
12 byte transaction id (RFC5389).
```

<a id="sym-1984803"></a>

## cricket::StunMessage::StunMessage

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 156 · prototype

```
cricket::StunMessage::StunMessage(uint16_t type,absl::string_view transaction_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984804"></a>

## cricket::StunMessage::~StunMessage

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 158 · prototype

```
cricket::StunMessage::~StunMessage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984805"></a>

## cricket::StunMessage::type

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 172 · function

```
int cricket::StunMessage::type() const
```

AST · строки 172–172

```
172 Возвращает type_
```

<a id="sym-1984806"></a>

## cricket::StunMessage::length

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 173 · function

```
size_t cricket::StunMessage::length() const
```

AST · строки 173–173

```
173 Возвращает length_
```

<a id="sym-1984807"></a>

## cricket::StunMessage::transaction_id

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 174 · function

```
const std::string & cricket::StunMessage::transaction_id() const
```

Границы Ctags · строки 174–174

```
174 Возвращает transaction_id_
```

<a id="sym-1984808"></a>

## cricket::StunMessage::reduced_transaction_id

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 175 · function

```
uint32_t cricket::StunMessage::reduced_transaction_id() const
```

AST · строки 175–175

```
175 Возвращает reduced_transaction_id_
```

<a id="sym-1984809"></a>

## cricket::StunMessage::IsLegacy

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 182 · prototype

```
bool cricket::StunMessage::IsLegacy() const
```

Комментарий исходника

```
Returns true if the message confirms to RFC3489 rather than
RFC5389. The main difference between the two versions of the STUN
protocol is the presence of the magic cookie and different length
of transaction ID. For outgoing packets the version of the protocol
is determined by the lengths of the transaction ID.
```

<a id="sym-1984810"></a>

## cricket::StunMessage::SetType

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 184 · function

```
void cricket::StunMessage::SetType(int type)
```

AST · строки 184–184

```
184 Записывает в type_ значение static_cast<uint16_t>(type)
```

<a id="sym-1984811"></a>

## cricket::StunMessage::SetTransactionID

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 185 · function

```
bool cricket::StunMessage::SetTransactionID(absl::string_view transaction_id)
```

AST · строки 185–190

```
186 Если (!IsValidTransactionId(transaction_id))
187   Возвращает false
188 Вызывает SetTransactionIdForTesting(transaction_id)
189 Возвращает true
```

<a id="sym-1984812"></a>

## cricket::StunMessage::GetNonComprehendedAttributes

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 194 · prototype

```
std::vector<uint16_t> cricket::StunMessage::GetNonComprehendedAttributes() const
```

Комментарий исходника

```
Get a list of all of the attribute types in the "comprehension required"
range that were not recognized.
```

<a id="sym-1984813"></a>

## cricket::StunMessage::GetAddress

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 197 · prototype

```
const StunAddressAttribute * cricket::StunMessage::GetAddress(int type) const
```

Комментарий исходника

```
Gets the desired attribute value, or NULL if no such attribute type exists.
```

<a id="sym-1984814"></a>

## cricket::StunMessage::GetUInt32

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 198 · prototype

```
const StunUInt32Attribute * cricket::StunMessage::GetUInt32(int type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984815"></a>

## cricket::StunMessage::GetUInt64

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 199 · prototype

```
const StunUInt64Attribute * cricket::StunMessage::GetUInt64(int type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984816"></a>

## cricket::StunMessage::GetByteString

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 200 · prototype

```
const StunByteStringAttribute * cricket::StunMessage::GetByteString(int type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984817"></a>

## cricket::StunMessage::GetUInt16List

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 201 · prototype

```
const StunUInt16ListAttribute * cricket::StunMessage::GetUInt16List(int type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984818"></a>

## cricket::StunMessage::GetErrorCode

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 204 · prototype

```
const StunErrorCodeAttribute * cricket::StunMessage::GetErrorCode() const
```

Комментарий исходника

```
Gets these specific attribute values.
```

<a id="sym-1984819"></a>

## cricket::StunMessage::GetErrorCodeValue

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 207 · prototype

```
int cricket::StunMessage::GetErrorCodeValue() const
```

Комментарий исходника

```
Returns the code inside the error code attribute, if present, and
STUN_ERROR_GLOBAL_FAILURE otherwise.
```

<a id="sym-1984820"></a>

## cricket::StunMessage::GetUnknownAttributes

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 208 · prototype

```
const StunUInt16ListAttribute * cricket::StunMessage::GetUnknownAttributes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984821"></a>

## cricket::StunMessage::AddAttribute

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 211 · prototype

```
void cricket::StunMessage::AddAttribute(std::unique_ptr<StunAttribute> attr)
```

Комментарий исходника

```
Takes ownership of the specified attribute and adds it to the message.
```

<a id="sym-1984822"></a>

## cricket::StunMessage::RemoveAttribute

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 214 · prototype

```
std::unique_ptr<StunAttribute> cricket::StunMessage::RemoveAttribute(int type)
```

Комментарий исходника

```
Remove the last occurrence of an attribute.
```

<a id="sym-1984823"></a>

## cricket::StunMessage::ClearAttributes

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 217 · prototype

```
void cricket::StunMessage::ClearAttributes()
```

Комментарий исходника

```
Remote all attributes and releases them.
```

<a id="sym-1984824"></a>

## cricket::StunMessage::ValidateMessageIntegrity

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 221 · prototype

```
IntegrityStatus cricket::StunMessage::ValidateMessageIntegrity(const std::string & password)
```

Комментарий исходника

```
Validates that a STUN message has a correct MESSAGE-INTEGRITY value.
This uses the buffered raw-format message stored by Read().
```

<a id="sym-1984825"></a>

## cricket::StunMessage::RevalidateMessageIntegrity

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 226 · prototype

```
IntegrityStatus cricket::StunMessage::RevalidateMessageIntegrity(const std::string & password)
```

Комментарий исходника

```
Revalidates the STUN message with (possibly) a new password.
Indicates that calling logic needs review - probably previous call
was checking with the wrong password.
```

<a id="sym-1984826"></a>

## cricket::StunMessage::integrity

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 229 · function

```
IntegrityStatus cricket::StunMessage::integrity() const
```

AST · строки 229–229

```
229 Возвращает integrity_
```

<a id="sym-1984827"></a>

## cricket::StunMessage::IntegrityOk

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 232 · function

```
bool cricket::StunMessage::IntegrityOk() const
```

Результат определяет оператор == для левого операнда integrity_ и правого операнда IntegrityStatus::kIntegrityOk.

AST · строки 232–234

```
233 Возвращает integrity_ == IntegrityStatus::kIntegrityOk
```

<a id="sym-1984828"></a>

## cricket::StunMessage::password

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 238 · function

```
std::string cricket::StunMessage::password() const
```

AST · строки 238–241

```
239 Вызывает RTC_DCHECK(integrity_ != IntegrityStatus::kNotSet)
240 Возвращает password_
```

<a id="sym-1984829"></a>

## cricket::StunMessage::AddMessageIntegrity

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 244 · prototype

```
bool cricket::StunMessage::AddMessageIntegrity(absl::string_view password)
```

Комментарий исходника

```
Adds a MESSAGE-INTEGRITY attribute that is valid for the current message.
```

<a id="sym-1984830"></a>

## cricket::StunMessage::AddMessageIntegrity32

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 248 · prototype

```
bool cricket::StunMessage::AddMessageIntegrity32(absl::string_view password)
```

Комментарий исходника

```
Adds a STUN_ATTR_GOOG_MESSAGE_INTEGRITY_32 attribute that is valid for the
current message.
```

<a id="sym-1984831"></a>

## cricket::StunMessage::IsStunMethod

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 252 · prototype

```
bool cricket::StunMessage::IsStunMethod(rtc::ArrayView<int> methods,const char * data,size_t size)
```

Комментарий исходника

```
Verify that a buffer has stun magic cookie and one of the specified
methods. Note that it does not check for the existance of FINGERPRINT.
```

<a id="sym-1984832"></a>

## cricket::StunMessage::ValidateFingerprint

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 257 · prototype

```
bool cricket::StunMessage::ValidateFingerprint(const char * data,size_t size)
```

Комментарий исходника

```
Verifies that a given buffer is STUN by checking for a correct FINGERPRINT.
```

<a id="sym-1984833"></a>

## cricket::StunMessage::GenerateTransactionId

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 260 · prototype

```
std::string cricket::StunMessage::GenerateTransactionId()
```

Комментарий исходника

```
Generates a new 12 byte (RFC5389) transaction id.
```

<a id="sym-1984834"></a>

## cricket::StunMessage::AddFingerprint

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 263 · prototype

```
bool cricket::StunMessage::AddFingerprint()
```

Комментарий исходника

```
Adds a FINGERPRINT attribute that is valid for the current message.
```

<a id="sym-1984835"></a>

## cricket::StunMessage::Read

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 267 · prototype

```
bool cricket::StunMessage::Read(rtc::ByteBufferReader * buf)
```

Комментарий исходника

```
Parses the STUN packet in the given buffer and records it here. The
return value indicates whether this was successful.
```

<a id="sym-1984836"></a>

## cricket::StunMessage::Write

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 271 · prototype

```
bool cricket::StunMessage::Write(rtc::ByteBufferWriter * buf) const
```

Комментарий исходника

```
Writes this object into a STUN packet. The return value indicates whether
this was successful.
```

<a id="sym-1984837"></a>

## cricket::StunMessage::CreateNew

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 274 · prototype

```
StunMessage * cricket::StunMessage::CreateNew() const
```

Комментарий исходника

```
Creates an empty message. Overridable by derived classes.
```

<a id="sym-1984838"></a>

## cricket::StunMessage::SetStunMagicCookie

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 278 · prototype

```
void cricket::StunMessage::SetStunMagicCookie(uint32_t val)
```

Комментарий исходника

```
Modify the stun magic cookie used for this STUN message.
This is used for testing.
```

<a id="sym-1984839"></a>

## cricket::StunMessage::SetTransactionIdForTesting

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 281 · prototype

```
void cricket::StunMessage::SetTransactionIdForTesting(absl::string_view transaction_id)
```

Комментарий исходника

```
Change the internal transaction id. Used only for testing.
```

<a id="sym-1984840"></a>

## cricket::StunMessage::Clone

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 284 · prototype

```
std::unique_ptr<StunMessage> cricket::StunMessage::Clone() const
```

Комментарий исходника

```
Contruct a copy of `this`.
```

<a id="sym-1984841"></a>

## cricket::StunMessage::EqualAttributes

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 288 · prototype

```
bool cricket::StunMessage::EqualAttributes(const StunMessage * other,std::function<bool (int type)> attribute_type_mask) const
```

Комментарий исходника

```
Check if the attributes of this StunMessage equals those of `other`
for all attributes that `attribute_type_mask` return true
```

<a id="sym-1984842"></a>

## cricket::StunMessage::ValidateMessageIntegrity

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 295 · prototype

```
bool cricket::StunMessage::ValidateMessageIntegrity(const char * data,size_t size,const std::string & password)
```

Комментарий исходника

```
Validates that a STUN message in byte buffer form
has a correct MESSAGE-INTEGRITY value.
These functions are not recommended and will be deprecated; use
ValidateMessageIntegrity(password) on the parsed form instead.
```

<a id="sym-1984843"></a>

## cricket::StunMessage::ValidateMessageIntegrity32

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 299 · prototype

```
bool cricket::StunMessage::ValidateMessageIntegrity32(const char * data,size_t size,const std::string & password)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984844"></a>

## cricket::StunMessage::ValidateMessageIntegrityForTesting

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 305 · prototype

```
bool cricket::StunMessage::ValidateMessageIntegrityForTesting(const char * data,size_t size,const std::string & password)
```

Комментарий исходника

```
Expose raw-buffer ValidateMessageIntegrity function for testing.
```

<a id="sym-1984845"></a>

## cricket::StunMessage::ValidateMessageIntegrity32ForTesting

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 309 · prototype

```
bool cricket::StunMessage::ValidateMessageIntegrity32ForTesting(const char * data,size_t size,const std::string & password)
```

Комментарий исходника

```
Expose raw-buffer ValidateMessageIntegrity function for testing.
```

<a id="sym-1984846"></a>

## cricket::StunMessage::GetAttributeValueType

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 315 · prototype

```
StunAttributeValueType cricket::StunMessage::GetAttributeValueType(int type) const
```

Комментарий исходника

```
Verifies that the given attribute is allowed for this message.
```

<a id="sym-1984847"></a>

## cricket::StunMessage::CreateAttribute

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 320 · prototype

```
StunAttribute * cricket::StunMessage::CreateAttribute(int type,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984848"></a>

## cricket::StunMessage::GetAttribute

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 321 · prototype

```
const StunAttribute * cricket::StunMessage::GetAttribute(int type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984849"></a>

## cricket::StunMessage::IsValidTransactionId

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 322 · prototype

```
bool cricket::StunMessage::IsValidTransactionId(absl::string_view transaction_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984850"></a>

## cricket::StunMessage::AddMessageIntegrityOfType

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 323 · prototype

```
bool cricket::StunMessage::AddMessageIntegrityOfType(int mi_attr_type,size_t mi_attr_size,absl::string_view key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984851"></a>

## cricket::StunMessage::ValidateMessageIntegrityOfType

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 326 · prototype

```
bool cricket::StunMessage::ValidateMessageIntegrityOfType(int mi_attr_type,size_t mi_attr_size,const char * data,size_t size,const std::string & password)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984852"></a>

## cricket::StunAttribute::~StunAttribute

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 346 · function

```
cricket::StunAttribute::~StunAttribute()
```

AST · строки 346–346

```
346 Пустое тело функции.
```

<a id="sym-1984853"></a>

## cricket::StunAttribute::type

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 348 · function

```
int cricket::StunAttribute::type() const
```

AST · строки 348–348

```
348 Возвращает type_
```

<a id="sym-1984854"></a>

## cricket::StunAttribute::length

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 349 · function

```
size_t cricket::StunAttribute::length() const
```

AST · строки 349–349

```
349 Возвращает length_
```

<a id="sym-1984855"></a>

## cricket::StunAttribute::value_type

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 352 · prototype

```
StunAttributeValueType cricket::StunAttribute::value_type() const
```

Явное объявление · строки 352–352

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984856"></a>

## cricket::StunAttribute::SetOwner

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 355 · function

```
void cricket::StunAttribute::SetOwner(StunMessage * owner)
```

AST · строки 355–355

```
355 Пустое тело функции.
```

<a id="sym-1984857"></a>

## cricket::StunAttribute::Read

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 359 · prototype

```
bool cricket::StunAttribute::Read(rtc::ByteBufferReader * buf)
```

Явное объявление · строки 359–359

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984858"></a>

## cricket::StunAttribute::Write

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 363 · prototype

```
bool cricket::StunAttribute::Write(rtc::ByteBufferWriter * buf) const
```

Явное объявление · строки 363–363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984859"></a>

## cricket::StunAttribute::Create

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 366 · prototype

```
StunAttribute * cricket::StunAttribute::Create(StunAttributeValueType value_type,uint16_t type,uint16_t length,StunMessage * owner)
```

Комментарий исходника

```
Creates an attribute object with the given type and smallest length.
```

<a id="sym-1984860"></a>

## cricket::StunAttribute::CreateAddress

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 372 · prototype

```
std::unique_ptr<StunAddressAttribute> cricket::StunAttribute::CreateAddress(uint16_t type)
```

Комментарий исходника

```
TODO(?): Allow these create functions to take parameters, to reduce
the amount of work callers need to do to initialize attributes.
```

<a id="sym-1984861"></a>

## cricket::StunAttribute::CreateXorAddress

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 373 · prototype

```
std::unique_ptr<StunXorAddressAttribute> cricket::StunAttribute::CreateXorAddress(uint16_t type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984862"></a>

## cricket::StunAttribute::CreateUInt32

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 375 · prototype

```
std::unique_ptr<StunUInt32Attribute> cricket::StunAttribute::CreateUInt32(uint16_t type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984863"></a>

## cricket::StunAttribute::CreateUInt64

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 376 · prototype

```
std::unique_ptr<StunUInt64Attribute> cricket::StunAttribute::CreateUInt64(uint16_t type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984864"></a>

## cricket::StunAttribute::CreateByteString

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 377 · prototype

```
std::unique_ptr<StunByteStringAttribute> cricket::StunAttribute::CreateByteString(uint16_t type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984865"></a>

## cricket::StunAttribute::CreateUInt16ListAttribute

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 379 · prototype

```
std::unique_ptr<StunUInt16ListAttribute> cricket::StunAttribute::CreateUInt16ListAttribute(uint16_t type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984866"></a>

## cricket::StunAttribute::CreateErrorCode

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 381 · prototype

```
std::unique_ptr<StunErrorCodeAttribute> cricket::StunAttribute::CreateErrorCode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984867"></a>

## cricket::StunAttribute::CreateUnknownAttributes

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 382 · prototype

```
std::unique_ptr<StunUInt16ListAttribute> cricket::StunAttribute::CreateUnknownAttributes()
```

Реализация для этой записи пока не установлена.

<a id="sym-1984868"></a>

## cricket::StunAttribute::StunAttribute

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 385 · prototype

```
cricket::StunAttribute::StunAttribute(uint16_t type,uint16_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984869"></a>

## cricket::StunAttribute::SetLength

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 386 · function

```
void cricket::StunAttribute::SetLength(uint16_t length)
```

Выполняет присваивание length_ из length. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 386–386

```
386 Записывает в length_ значение length
```

<a id="sym-1984870"></a>

## cricket::StunAttribute::WritePadding

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 387 · prototype

```
void cricket::StunAttribute::WritePadding(rtc::ByteBufferWriter * buf) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984871"></a>

## cricket::StunAttribute::ConsumePadding

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 388 · prototype

```
void cricket::StunAttribute::ConsumePadding(rtc::ByteBufferReader * buf) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984872"></a>

## cricket::StunAddressAttribute::StunAddressAttribute

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 401 · prototype

```
cricket::StunAddressAttribute::StunAddressAttribute(uint16_t type,const rtc::SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984873"></a>

## cricket::StunAddressAttribute::StunAddressAttribute

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 402 · prototype

```
cricket::StunAddressAttribute::StunAddressAttribute(uint16_t type,uint16_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984874"></a>

## cricket::StunAddressAttribute::value_type

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 404 · prototype

```
StunAttributeValueType cricket::StunAddressAttribute::value_type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984875"></a>

## cricket::StunAddressAttribute::family

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 406 · function

```
StunAddressFamily cricket::StunAddressAttribute::family() const
```

AST · строки 406–414

```
407 Выбор ветви — switch (address_.ipaddr().family())
408   Ветка AF_INET
409     Возвращает STUN_ADDRESS_IPV4
410   Ветка AF_INET6
411     Возвращает STUN_ADDRESS_IPV6
413 Возвращает STUN_ADDRESS_UNDEF
```

<a id="sym-1984876"></a>

## cricket::StunAddressAttribute::GetAddress

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 416 · function

```
const rtc::SocketAddress & cricket::StunAddressAttribute::GetAddress() const
```

Границы Ctags · строки 416–416

```
416 Возвращает address_
```

<a id="sym-1984877"></a>

## cricket::StunAddressAttribute::ipaddr

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 417 · function

```
const rtc::IPAddress & cricket::StunAddressAttribute::ipaddr() const
```

Возвращает результат address_.ipaddr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 417–417

```
417 Возвращает address_.ipaddr()
```

<a id="sym-1984878"></a>

## cricket::StunAddressAttribute::port

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 418 · function

```
uint16_t cricket::StunAddressAttribute::port() const
```

Возвращает результат address_.port без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–418

```
418 Возвращает address_.port()
```

<a id="sym-1984879"></a>

## cricket::StunAddressAttribute::SetAddress

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 420 · function

```
void cricket::StunAddressAttribute::SetAddress(const rtc::SocketAddress & addr)
```

AST · строки 420–423

```
421 Записывает в address_ значение addr
422 Вызывает EnsureAddressLength()
```

<a id="sym-1984880"></a>

## cricket::StunAddressAttribute::SetIP

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 424 · function

```
void cricket::StunAddressAttribute::SetIP(const rtc::IPAddress & ip)
```

AST · строки 424–427

```
425 Вызывает address_.SetIP(ip)
426 Вызывает EnsureAddressLength()
```

<a id="sym-1984881"></a>

## cricket::StunAddressAttribute::SetPort

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 428 · function

```
void cricket::StunAddressAttribute::SetPort(uint16_t port)
```

Передаёт управление address_.SetPort с аргументами port. Сам вызов записан как отдельная инструкция.

AST · строки 428–428

```
428 Вызывает address_.SetPort(port)
```

<a id="sym-1984882"></a>

## cricket::StunAddressAttribute::Read

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 430 · prototype

```
bool cricket::StunAddressAttribute::Read(rtc::ByteBufferReader * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984883"></a>

## cricket::StunAddressAttribute::Write

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 431 · prototype

```
bool cricket::StunAddressAttribute::Write(rtc::ByteBufferWriter * buf) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984884"></a>

## cricket::StunAddressAttribute::EnsureAddressLength

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 434 · function

```
void cricket::StunAddressAttribute::EnsureAddressLength()
```

AST · строки 434–449

```
435 Выбор ветви — switch (family())
436   Ветка STUN_ADDRESS_IPV4
437     Вызывает SetLength(SIZE_IP4)
438     Выходит из ближайшего цикла или switch — break;
440   Ветка STUN_ADDRESS_IPV6
441     Вызывает SetLength(SIZE_IP6)
442     Выходит из ближайшего цикла или switch — break;
444   Ветка default
445     Вызывает SetLength(SIZE_UNDEF)
446     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1984885"></a>

## cricket::StunXorAddressAttribute::StunXorAddressAttribute

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 458 · prototype

```
cricket::StunXorAddressAttribute::StunXorAddressAttribute(uint16_t type,const rtc::SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984886"></a>

## cricket::StunXorAddressAttribute::StunXorAddressAttribute

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 459 · prototype

```
cricket::StunXorAddressAttribute::StunXorAddressAttribute(uint16_t type,uint16_t length,StunMessage * owner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984887"></a>

## cricket::StunXorAddressAttribute::value_type

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 461 · prototype

```
StunAttributeValueType cricket::StunXorAddressAttribute::value_type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984888"></a>

## cricket::StunXorAddressAttribute::SetOwner

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 462 · prototype

```
void cricket::StunXorAddressAttribute::SetOwner(StunMessage * owner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984889"></a>

## cricket::StunXorAddressAttribute::Read

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 463 · prototype

```
bool cricket::StunXorAddressAttribute::Read(rtc::ByteBufferReader * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984890"></a>

## cricket::StunXorAddressAttribute::Write

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 464 · prototype

```
bool cricket::StunXorAddressAttribute::Write(rtc::ByteBufferWriter * buf) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984891"></a>

## cricket::StunXorAddressAttribute::GetXoredIP

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 467 · prototype

```
rtc::IPAddress cricket::StunXorAddressAttribute::GetXoredIP() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984892"></a>

## cricket::StunUInt32Attribute::StunUInt32Attribute

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 475 · prototype

```
cricket::StunUInt32Attribute::StunUInt32Attribute(uint16_t type,uint32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984893"></a>

## cricket::StunUInt32Attribute::StunUInt32Attribute

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 476 · prototype

```
cricket::StunUInt32Attribute::StunUInt32Attribute(uint16_t type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984894"></a>

## cricket::StunUInt32Attribute::value_type

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 478 · prototype

```
StunAttributeValueType cricket::StunUInt32Attribute::value_type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984895"></a>

## cricket::StunUInt32Attribute::value

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 480 · function

```
uint32_t cricket::StunUInt32Attribute::value() const
```

AST · строки 480–480

```
480 Возвращает bits_
```

<a id="sym-1984896"></a>

## cricket::StunUInt32Attribute::SetValue

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 481 · function

```
void cricket::StunUInt32Attribute::SetValue(uint32_t bits)
```

Выполняет присваивание bits_ из bits. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 481–481

```
481 Записывает в bits_ значение bits
```

<a id="sym-1984897"></a>

## cricket::StunUInt32Attribute::GetBit

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 483 · prototype

```
bool cricket::StunUInt32Attribute::GetBit(size_t index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984898"></a>

## cricket::StunUInt32Attribute::SetBit

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 484 · prototype

```
void cricket::StunUInt32Attribute::SetBit(size_t index,bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984899"></a>

## cricket::StunUInt32Attribute::Read

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 486 · prototype

```
bool cricket::StunUInt32Attribute::Read(rtc::ByteBufferReader * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984900"></a>

## cricket::StunUInt32Attribute::Write

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 487 · prototype

```
bool cricket::StunUInt32Attribute::Write(rtc::ByteBufferWriter * buf) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984901"></a>

## cricket::StunUInt64Attribute::StunUInt64Attribute

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 496 · prototype

```
cricket::StunUInt64Attribute::StunUInt64Attribute(uint16_t type,uint64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984902"></a>

## cricket::StunUInt64Attribute::StunUInt64Attribute

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 497 · prototype

```
cricket::StunUInt64Attribute::StunUInt64Attribute(uint16_t type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984903"></a>

## cricket::StunUInt64Attribute::value_type

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 499 · prototype

```
StunAttributeValueType cricket::StunUInt64Attribute::value_type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984904"></a>

## cricket::StunUInt64Attribute::value

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 501 · function

```
uint64_t cricket::StunUInt64Attribute::value() const
```

AST · строки 501–501

```
501 Возвращает bits_
```

<a id="sym-1984905"></a>

## cricket::StunUInt64Attribute::SetValue

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 502 · function

```
void cricket::StunUInt64Attribute::SetValue(uint64_t bits)
```

Выполняет присваивание bits_ из bits. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 502–502

```
502 Записывает в bits_ значение bits
```

<a id="sym-1984906"></a>

## cricket::StunUInt64Attribute::Read

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 504 · prototype

```
bool cricket::StunUInt64Attribute::Read(rtc::ByteBufferReader * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984907"></a>

## cricket::StunUInt64Attribute::Write

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 505 · prototype

```
bool cricket::StunUInt64Attribute::Write(rtc::ByteBufferWriter * buf) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984908"></a>

## cricket::StunByteStringAttribute::StunByteStringAttribute

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 514 · prototype

```
cricket::StunByteStringAttribute::StunByteStringAttribute(uint16_t type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984909"></a>

## cricket::StunByteStringAttribute::StunByteStringAttribute

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 515 · prototype

```
cricket::StunByteStringAttribute::StunByteStringAttribute(uint16_t type,absl::string_view str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984910"></a>

## cricket::StunByteStringAttribute::StunByteStringAttribute

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 516 · prototype

```
cricket::StunByteStringAttribute::StunByteStringAttribute(uint16_t type,const void * bytes,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984911"></a>

## cricket::StunByteStringAttribute::StunByteStringAttribute

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 517 · prototype

```
cricket::StunByteStringAttribute::StunByteStringAttribute(uint16_t type,uint16_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984912"></a>

## cricket::StunByteStringAttribute::value_type

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 520 · prototype

```
StunAttributeValueType cricket::StunByteStringAttribute::value_type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984913"></a>

## cricket::StunByteStringAttribute::bytes

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 522 · function

```
const char * cricket::StunByteStringAttribute::bytes() const
```

AST · строки 522–522

```
522 Возвращает bytes_
```

<a id="sym-1984914"></a>

## cricket::StunByteStringAttribute::string_view

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 523 · function

```
absl::string_view cricket::StunByteStringAttribute::string_view() const
```

AST · строки 523–525

```
524 Возвращает absl::string_view(bytes_, length())
```

<a id="sym-1984915"></a>

## cricket::StunByteStringAttribute::GetString

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 527 · function

```
std::string cricket::StunByteStringAttribute::GetString() const
```

AST · строки 527–529

```
528 Возвращает std::string(bytes_, length())
```

<a id="sym-1984916"></a>

## cricket::StunByteStringAttribute::CopyBytes

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 531 · prototype

```
void cricket::StunByteStringAttribute::CopyBytes(const void * bytes,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984917"></a>

## cricket::StunByteStringAttribute::CopyBytes

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 532 · prototype

```
void cricket::StunByteStringAttribute::CopyBytes(absl::string_view bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984918"></a>

## cricket::StunByteStringAttribute::GetByte

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 534 · prototype

```
uint8_t cricket::StunByteStringAttribute::GetByte(size_t index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984919"></a>

## cricket::StunByteStringAttribute::SetByte

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 535 · prototype

```
void cricket::StunByteStringAttribute::SetByte(size_t index,uint8_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984920"></a>

## cricket::StunByteStringAttribute::Read

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 537 · prototype

```
bool cricket::StunByteStringAttribute::Read(rtc::ByteBufferReader * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984921"></a>

## cricket::StunByteStringAttribute::Write

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 538 · prototype

```
bool cricket::StunByteStringAttribute::Write(rtc::ByteBufferWriter * buf) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984922"></a>

## cricket::StunByteStringAttribute::SetBytes

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 541 · prototype

```
void cricket::StunByteStringAttribute::SetBytes(char * bytes,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984923"></a>

## cricket::StunErrorCodeAttribute::StunErrorCodeAttribute

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 550 · prototype

```
cricket::StunErrorCodeAttribute::StunErrorCodeAttribute(uint16_t type,int code,const std::string & reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984924"></a>

## cricket::StunErrorCodeAttribute::StunErrorCodeAttribute

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 551 · prototype

```
cricket::StunErrorCodeAttribute::StunErrorCodeAttribute(uint16_t type,uint16_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984925"></a>

## cricket::StunErrorCodeAttribute::value_type

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 554 · prototype

```
StunAttributeValueType cricket::StunErrorCodeAttribute::value_type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984926"></a>

## cricket::StunErrorCodeAttribute::code

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 557 · prototype

```
int cricket::StunErrorCodeAttribute::code() const
```

Комментарий исходника

```
The combined error and class, e.g. 0x400.
```

<a id="sym-1984927"></a>

## cricket::StunErrorCodeAttribute::SetCode

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 558 · prototype

```
void cricket::StunErrorCodeAttribute::SetCode(int code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984928"></a>

## cricket::StunErrorCodeAttribute::eclass

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 561 · function

```
int cricket::StunErrorCodeAttribute::eclass() const
```

AST · строки 561–561

```
561 Возвращает class_
```

<a id="sym-1984929"></a>

## cricket::StunErrorCodeAttribute::number

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 562 · function

```
int cricket::StunErrorCodeAttribute::number() const
```

AST · строки 562–562

```
562 Возвращает number_
```

<a id="sym-1984930"></a>

## cricket::StunErrorCodeAttribute::reason

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 563 · function

```
const std::string & cricket::StunErrorCodeAttribute::reason() const
```

Границы Ctags · строки 563–563

```
563 Возвращает reason_
```

<a id="sym-1984931"></a>

## cricket::StunErrorCodeAttribute::SetClass

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 564 · function

```
void cricket::StunErrorCodeAttribute::SetClass(uint8_t eclass)
```

Выполняет присваивание class_ из eclass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 564–564

```
564 Записывает в class_ значение eclass
```

<a id="sym-1984932"></a>

## cricket::StunErrorCodeAttribute::SetNumber

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 565 · function

```
void cricket::StunErrorCodeAttribute::SetNumber(uint8_t number)
```

Выполняет присваивание number_ из number. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 565–565

```
565 Записывает в number_ значение number
```

<a id="sym-1984933"></a>

## cricket::StunErrorCodeAttribute::SetReason

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 566 · prototype

```
void cricket::StunErrorCodeAttribute::SetReason(const std::string & reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984934"></a>

## cricket::StunErrorCodeAttribute::Read

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 568 · prototype

```
bool cricket::StunErrorCodeAttribute::Read(rtc::ByteBufferReader * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984935"></a>

## cricket::StunErrorCodeAttribute::Write

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 569 · prototype

```
bool cricket::StunErrorCodeAttribute::Write(rtc::ByteBufferWriter * buf) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984936"></a>

## cricket::StunUInt16ListAttribute::StunUInt16ListAttribute

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 580 · prototype

```
cricket::StunUInt16ListAttribute::StunUInt16ListAttribute(uint16_t type,uint16_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984937"></a>

## cricket::StunUInt16ListAttribute::value_type

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 583 · prototype

```
StunAttributeValueType cricket::StunUInt16ListAttribute::value_type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984938"></a>

## cricket::StunUInt16ListAttribute::Size

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 585 · prototype

```
size_t cricket::StunUInt16ListAttribute::Size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984939"></a>

## cricket::StunUInt16ListAttribute::GetType

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 586 · prototype

```
uint16_t cricket::StunUInt16ListAttribute::GetType(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984940"></a>

## cricket::StunUInt16ListAttribute::SetType

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 587 · prototype

```
void cricket::StunUInt16ListAttribute::SetType(int index,uint16_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984941"></a>

## cricket::StunUInt16ListAttribute::AddType

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 588 · prototype

```
void cricket::StunUInt16ListAttribute::AddType(uint16_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984942"></a>

## cricket::StunUInt16ListAttribute::AddTypeAtIndex

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 589 · prototype

```
void cricket::StunUInt16ListAttribute::AddTypeAtIndex(uint16_t index,uint16_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984943"></a>

## cricket::StunUInt16ListAttribute::Read

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 591 · prototype

```
bool cricket::StunUInt16ListAttribute::Read(rtc::ByteBufferReader * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984944"></a>

## cricket::StunUInt16ListAttribute::Write

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 592 · prototype

```
bool cricket::StunUInt16ListAttribute::Write(rtc::ByteBufferWriter * buf) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984945"></a>

## cricket::StunMethodToString

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 599 · prototype

```
std::string cricket::StunMethodToString(int msg_type)
```

Комментарий исходника

```
Return a string e.g "STUN BINDING request".
```

<a id="sym-1984946"></a>

## cricket::GetStunSuccessResponseType

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 603 · prototype

```
int cricket::GetStunSuccessResponseType(int request_type)
```

Комментарий исходника

```
Returns the (successful) response type for the given request type.
Returns -1 if `request_type` is not a valid request type.
```

<a id="sym-1984947"></a>

## cricket::GetStunErrorResponseType

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 607 · prototype

```
int cricket::GetStunErrorResponseType(int request_type)
```

Комментарий исходника

```
Returns the error response type for the given request type.
Returns -1 if `request_type` is not a valid request type.
```

<a id="sym-1984948"></a>

## cricket::IsStunRequestType

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 610 · prototype

```
bool cricket::IsStunRequestType(int msg_type)
```

Комментарий исходника

```
Returns whether a given message is a request type.
```

<a id="sym-1984949"></a>

## cricket::IsStunIndicationType

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 613 · prototype

```
bool cricket::IsStunIndicationType(int msg_type)
```

Комментарий исходника

```
Returns whether a given message is an indication type.
```

<a id="sym-1984950"></a>

## cricket::IsStunSuccessResponseType

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 616 · prototype

```
bool cricket::IsStunSuccessResponseType(int msg_type)
```

Комментарий исходника

```
Returns whether a given response is a success type.
```

<a id="sym-1984951"></a>

## cricket::IsStunErrorResponseType

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 619 · prototype

```
bool cricket::IsStunErrorResponseType(int msg_type)
```

Комментарий исходника

```
Returns whether a given response is an error type.
```

<a id="sym-1984952"></a>

## cricket::ComputeStunCredentialHash

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 622 · prototype

```
bool cricket::ComputeStunCredentialHash(const std::string & username,const std::string & realm,const std::string & password,std::string * hash)
```

Комментарий исходника

```
Computes the STUN long-term credential hash.
```

<a id="sym-1984953"></a>

## cricket::CopyStunAttribute

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 635 · prototype

```
std::unique_ptr<StunAttribute> cricket::CopyStunAttribute(const StunAttribute & attribute,rtc::ByteBufferWriter * tmp_buffer_ptr=0)
```

Комментарий исходника

```
Make a copy af `attribute` and return a new StunAttribute.
This is useful if you don't care about what kind of attribute you
are handling.

The implementation copies by calling Write() followed by Read().

If `tmp_buffer` is supplied this buffer will be used, otherwise
a buffer will created in the method.
```

<a id="sym-1984954"></a>

## cricket::RelayMessage::GetAttributeValueType

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 674 · prototype

```
StunAttributeValueType cricket::RelayMessage::GetAttributeValueType(int type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984955"></a>

## cricket::RelayMessage::CreateNew

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 675 · prototype

```
StunMessage * cricket::RelayMessage::CreateNew() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984956"></a>

## cricket::TurnMessage::GetAttributeValueType

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 731 · prototype

```
StunAttributeValueType cricket::TurnMessage::GetAttributeValueType(int type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984957"></a>

## cricket::TurnMessage::CreateNew

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 732 · prototype

```
StunMessage * cricket::TurnMessage::CreateNew() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984958"></a>

## cricket::IceMessage::GetAttributeValueType

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 792 · prototype

```
StunAttributeValueType cricket::IceMessage::GetAttributeValueType(int type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984959"></a>

## cricket::IceMessage::CreateNew

Source/ThirdParty/WebRTC/5414/Include/api/transport/stun.h, строка 793 · prototype

```
StunMessage * cricket::IceMessage::CreateNew() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1984960"></a>

## webrtc::CreateFeedbackGenerator

Source/ThirdParty/WebRTC/5414/Include/api/transport/test/create_feedback_generator.h, строка 18 · prototype

```
std::unique_ptr<FeedbackGenerator> webrtc::CreateFeedbackGenerator(FeedbackGenerator::Config confg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1984961"></a>

## webrtc::FeedbackGenerator::~FeedbackGenerator

Source/ThirdParty/WebRTC/5414/Include/api/transport/test/feedback_generator_interface.h, строка 27 · prototype

```
webrtc::FeedbackGenerator::~FeedbackGenerator()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1984962"></a>

## webrtc::FeedbackGenerator::Now

Source/ThirdParty/WebRTC/5414/Include/api/transport/test/feedback_generator_interface.h, строка 28 · prototype

```
Timestamp webrtc::FeedbackGenerator::Now()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984963"></a>

## webrtc::FeedbackGenerator::Sleep

Source/ThirdParty/WebRTC/5414/Include/api/transport/test/feedback_generator_interface.h, строка 29 · prototype

```
void webrtc::FeedbackGenerator::Sleep(TimeDelta duration)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984964"></a>

## webrtc::FeedbackGenerator::SendPacket

Source/ThirdParty/WebRTC/5414/Include/api/transport/test/feedback_generator_interface.h, строка 30 · prototype

```
void webrtc::FeedbackGenerator::SendPacket(size_t size)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984965"></a>

## webrtc::FeedbackGenerator::PopFeedback

Source/ThirdParty/WebRTC/5414/Include/api/transport/test/feedback_generator_interface.h, строка 31 · prototype

```
std::vector<TransportPacketsFeedback> webrtc::FeedbackGenerator::PopFeedback()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984966"></a>

## webrtc::FeedbackGenerator::SetSendConfig

Source/ThirdParty/WebRTC/5414/Include/api/transport/test/feedback_generator_interface.h, строка 32 · prototype

```
void webrtc::FeedbackGenerator::SetSendConfig(BuiltInNetworkBehaviorConfig config)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984967"></a>

## webrtc::FeedbackGenerator::SetReturnConfig

Source/ThirdParty/WebRTC/5414/Include/api/transport/test/feedback_generator_interface.h, строка 33 · prototype

```
void webrtc::FeedbackGenerator::SetReturnConfig(BuiltInNetworkBehaviorConfig config)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984968"></a>

## webrtc::FeedbackGenerator::SetSendLinkCapacity

Source/ThirdParty/WebRTC/5414/Include/api/transport/test/feedback_generator_interface.h, строка 34 · prototype

```
void webrtc::FeedbackGenerator::SetSendLinkCapacity(DataRate capacity)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984969"></a>

## webrtc::TurnCustomizer::MaybeModifyOutgoingStunMessage

Source/ThirdParty/WebRTC/5414/Include/api/turn_customizer.h, строка 28 · prototype

```
void webrtc::TurnCustomizer::MaybeModifyOutgoingStunMessage(cricket::PortInterface * port,cricket::StunMessage * message)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984970"></a>

## webrtc::TurnCustomizer::AllowChannelData

Source/ThirdParty/WebRTC/5414/Include/api/turn_customizer.h, строка 36 · prototype

```
bool webrtc::TurnCustomizer::AllowChannelData(cricket::PortInterface * port,const void * data,size_t size,bool payload)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1984971"></a>

## webrtc::TurnCustomizer::~TurnCustomizer

Source/ThirdParty/WebRTC/5414/Include/api/turn_customizer.h, строка 41 · function

```
webrtc::TurnCustomizer::~TurnCustomizer()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1984972"></a>

## webrtc::DataRate::BitsPerSec

Source/ThirdParty/WebRTC/5414/Include/api/units/data_rate.h, строка 35 · function

```
DataRate webrtc::DataRate::BitsPerSec(T value)
```

AST · строки 35–38

```
36 Операция — static_assert(std::is_arithmetic<T>::value, "");
37 Возвращает FromValue(value)
```

<a id="sym-1984973"></a>

## webrtc::DataRate::BytesPerSec

Source/ThirdParty/WebRTC/5414/Include/api/units/data_rate.h, строка 40 · function

```
DataRate webrtc::DataRate::BytesPerSec(T value)
```

AST · строки 40–43

```
41 Операция — static_assert(std::is_arithmetic<T>::value, "");
42 Возвращает FromFraction(8, value)
```

<a id="sym-1984974"></a>

## webrtc::DataRate::KilobitsPerSec

Source/ThirdParty/WebRTC/5414/Include/api/units/data_rate.h, строка 45 · function

```
DataRate webrtc::DataRate::KilobitsPerSec(T value)
```

AST · строки 45–48

```
46 Операция — static_assert(std::is_arithmetic<T>::value, "");
47 Возвращает FromFraction(1000, value)
```

<a id="sym-1984975"></a>

## webrtc::DataRate::Infinity

Source/ThirdParty/WebRTC/5414/Include/api/units/data_rate.h, строка 49 · function

```
DataRate webrtc::DataRate::Infinity()
```

Возвращает результат PlusInfinity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает PlusInfinity()
```

<a id="sym-1984976"></a>

## webrtc::DataRate::DataRate

Source/ThirdParty/WebRTC/5414/Include/api/units/data_rate.h, строка 51 · prototype

```
webrtc::DataRate::DataRate()
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1984977"></a>

## webrtc::DataRate::bps

Source/ThirdParty/WebRTC/5414/Include/api/units/data_rate.h, строка 54 · function

```
T webrtc::DataRate::bps() const
```

AST · строки 54–56

```
55 Возвращает ToValue<T>()
```

<a id="sym-1984978"></a>

## webrtc::DataRate::bytes_per_sec

Source/ThirdParty/WebRTC/5414/Include/api/units/data_rate.h, строка 58 · function

```
T webrtc::DataRate::bytes_per_sec() const
```

AST · строки 58–60

```
59 Возвращает ToFraction<8, T>()
```

<a id="sym-1984979"></a>

## webrtc::DataRate::kbps

Source/ThirdParty/WebRTC/5414/Include/api/units/data_rate.h, строка 62 · function

```
T webrtc::DataRate::kbps() const
```

AST · строки 62–64

```
63 Возвращает ToFraction<1000, T>()
```

<a id="sym-1984980"></a>

## webrtc::DataRate::bps_or

Source/ThirdParty/WebRTC/5414/Include/api/units/data_rate.h, строка 65 · function

```
int64_t webrtc::DataRate::bps_or(int64_t fallback_value) const
```

Возвращает результат ToValueOr с аргументами fallback_value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–67

```
66 Возвращает ToValueOr(fallback_value)
```

<a id="sym-1984981"></a>

## webrtc::DataRate::kbps_or

Source/ThirdParty/WebRTC/5414/Include/api/units/data_rate.h, строка 68 · function

```
int64_t webrtc::DataRate::kbps_or(int64_t fallback_value) const
```

AST · строки 68–70

```
69 Возвращает ToFractionOr<1000>(fallback_value)
```

<a id="sym-1984982"></a>

## webrtc::data_rate_impl::Microbits

Source/ThirdParty/WebRTC/5414/Include/api/units/data_rate.h, строка 81 · function

```
int64_t webrtc::data_rate_impl::Microbits(const DataSize & size)
```

AST · строки 81–87

```
82 Объявляет — constexpr int64_t kMaxBeforeConversion = std::numeric_limits<int64_t>::max() / 8000000;
84 Операция — RTC_DCHECK_LE(size.bytes(), kMaxBeforeConversion) << "size is too large to be expressed in microbits"
86 Возвращает size.bytes() * 8000000
```

<a id="sym-1984983"></a>

## webrtc::data_rate_impl::MillibytePerSec

Source/ThirdParty/WebRTC/5414/Include/api/units/data_rate.h, строка 89 · function

```
int64_t webrtc::data_rate_impl::MillibytePerSec(const DataRate & size)
```

AST · строки 89–95

```
90 Объявляет — constexpr int64_t kMaxBeforeConversion = std::numeric_limits<int64_t>::max() / (1000 / 8);
92 Операция — RTC_DCHECK_LE(size.bps(), kMaxBeforeConversion) << "rate is too large to be expressed in microbytes per second"
94 Возвращает size.bps() * (1000 / 8)
```

<a id="sym-1984984"></a>

## webrtc::operator /

Source/ThirdParty/WebRTC/5414/Include/api/units/data_rate.h, строка 98 · function

```
DataRate webrtc::operator /(const DataSize size,const TimeDelta duration)
```

AST · строки 98–101

```
100 Возвращает DataRate::BitsPerSec(data_rate_impl::Microbits(size) / duration.us())
```

<a id="sym-1984985"></a>

## webrtc::operator /

Source/ThirdParty/WebRTC/5414/Include/api/units/data_rate.h, строка 102 · function

```
TimeDelta webrtc::operator /(const DataSize size,const DataRate rate)
```

AST · строки 102–104

```
103 Возвращает TimeDelta::Micros(data_rate_impl::Microbits(size) / rate.bps())
```

<a id="sym-1984986"></a>

## webrtc::operator *

Source/ThirdParty/WebRTC/5414/Include/api/units/data_rate.h, строка 105 · function

```
DataSize webrtc::operator *(const DataRate rate,const TimeDelta duration)
```

AST · строки 105–109

```
107 Объявляет — int64_t microbits = rate.bps() * duration.us();
108 Возвращает DataSize::Bytes((microbits + 4000000) / 8000000)
```

<a id="sym-1984987"></a>

## webrtc::operator *

Source/ThirdParty/WebRTC/5414/Include/api/units/data_rate.h, строка 110 · function

```
DataSize webrtc::operator *(const TimeDelta duration,const DataRate rate)
```

AST · строки 110–113

```
112 Возвращает rate * duration
```

<a id="sym-1984988"></a>

## webrtc::operator /

Source/ThirdParty/WebRTC/5414/Include/api/units/data_rate.h, строка 115 · function

```
DataSize webrtc::operator /(const DataRate rate,const Frequency frequency)
```

AST · строки 115–121

```
117 Объявляет — int64_t millihertz = frequency.millihertz<int64_t>();
120 Возвращает DataSize::Bytes(data_rate_impl::MillibytePerSec(rate) / millihertz)
```

<a id="sym-1984989"></a>

## webrtc::operator /

Source/ThirdParty/WebRTC/5414/Include/api/units/data_rate.h, строка 122 · function

```
Frequency webrtc::operator /(const DataRate rate,const DataSize size)
```

AST · строки 122–125

```
123 Возвращает Frequency::MilliHertz(data_rate_impl::MillibytePerSec(rate) / size.bytes())
```

<a id="sym-1984990"></a>

## webrtc::operator *

Source/ThirdParty/WebRTC/5414/Include/api/units/data_rate.h, строка 126 · function

```
DataRate webrtc::operator *(const DataSize size,const Frequency frequency)
```

AST · строки 126–134

```
128 Вызывает RTC_DCHECK(frequency.IsZero() || size.bytes() <= std::numeric_limits<int64_t>::max() / 8 / frequency.millihertz<int64_t>())
131 Объявляет — int64_t millibits_per_second = size.bytes() * 8 * frequency.millihertz<int64_t>();
133 Возвращает DataRate::BitsPerSec((millibits_per_second + 500) / 1000)
```

<a id="sym-1984991"></a>

## webrtc::operator *

Source/ThirdParty/WebRTC/5414/Include/api/units/data_rate.h, строка 135 · function

```
DataRate webrtc::operator *(const Frequency frequency,const DataSize size)
```

AST · строки 135–138

```
137 Возвращает size * frequency
```

<a id="sym-1984992"></a>

## webrtc::ToString

Source/ThirdParty/WebRTC/5414/Include/api/units/data_rate.h, строка 140 · prototype

```
std::string webrtc::ToString(DataRate value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 142](symbols-1985.md#sym-1984993) · [строка 53](symbols-1986.md#sym-1985001) · [строка 89](symbols-1986.md#sym-1985014) · [строка 97](symbols-1986.md#sym-1985030)

<a id="sym-1984993"></a>

## webrtc::ToLogString

Source/ThirdParty/WebRTC/5414/Include/api/units/data_rate.h, строка 141 · function

```
std::string webrtc::ToLogString(DataRate value)
```

Возвращает результат ToString с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–143

```
142 Возвращает ToString(value)
```

<a id="sym-1984994"></a>

## webrtc::operator <<

Source/ThirdParty/WebRTC/5414/Include/api/units/data_rate.h, строка 146 · function

```
std::ostream & webrtc::operator <<(std::ostream & stream,DataRate value)
```

Границы Ctags · строки 146–150

```
149 Возвращает stream << ToString(value)
```

<a id="sym-1984995"></a>

## webrtc::DataSize::Bytes

Source/ThirdParty/WebRTC/5414/Include/api/units/data_size.h, строка 28 · function

```
DataSize webrtc::DataSize::Bytes(T value)
```

AST · строки 28–31

```
29 Операция — static_assert(std::is_arithmetic<T>::value, "");
30 Возвращает FromValue(value)
```

<a id="sym-1984996"></a>

## webrtc::DataSize::Infinity

Source/ThirdParty/WebRTC/5414/Include/api/units/data_size.h, строка 32 · function

```
DataSize webrtc::DataSize::Infinity()
```

Возвращает результат PlusInfinity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает PlusInfinity()
```

<a id="sym-1984997"></a>

## webrtc::DataSize::DataSize

Source/ThirdParty/WebRTC/5414/Include/api/units/data_size.h, строка 34 · prototype

```
webrtc::DataSize::DataSize()
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1984998"></a>

## webrtc::DataSize::bytes

Source/ThirdParty/WebRTC/5414/Include/api/units/data_size.h, строка 37 · function

```
T webrtc::DataSize::bytes() const
```

AST · строки 37–39

```
38 Возвращает ToValue<T>()
```

<a id="sym-1984999"></a>

## webrtc::DataSize::bytes_or

Source/ThirdParty/WebRTC/5414/Include/api/units/data_size.h, строка 41 · function

```
int64_t webrtc::DataSize::bytes_or(int64_t fallback_value) const
```

Возвращает результат ToValueOr с аргументами fallback_value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–43

```
42 Возвращает ToValueOr(fallback_value)
```

<a id="sym-1985000"></a>

## webrtc::ToString

Source/ThirdParty/WebRTC/5414/Include/api/units/data_size.h, строка 51 · prototype

```
std::string webrtc::ToString(DataSize value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 142](symbols-1985.md#sym-1984993) · [строка 53](symbols-1986.md#sym-1985001) · [строка 89](symbols-1986.md#sym-1985014) · [строка 97](symbols-1986.md#sym-1985030)

