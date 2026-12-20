# Записи 2068001–2069000

[По модулям](README.md) · [Предыдущий том](symbols-2068.md) · [Следующий том](symbols-2070.md)

<a id="sym-2068001"></a>

## absl::log_internal::OnVLogVerbosityUpdate

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/vlog_config.h, строка 154 · prototype

```
void absl::log_internal::OnVLogVerbosityUpdate(std::function<void ()> cb)
```

Комментарий исходника

```
Registers `on_update` to be called whenever `v` or `vmodule` change.
Allocates memory.
```

<a id="sym-2068002"></a>

## absl::log_internal::SetVModuleListHeadForTestOnly

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/vlog_config.h, строка 157 · prototype

```
VLogSite * absl::log_internal::SetVModuleListHeadForTestOnly(VLogSite * v)
```

Комментарий исходника

```
Does not allocate memory.
```

<a id="sym-2068003"></a>

## absl::log_internal::Voidify::operator &&

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/voidify.h, строка 37 · function

```
void absl::log_internal::Voidify::operator &&(const T &) const
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-2068004"></a>

## absl::LogEntry::LogEntry

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_entry.h, строка 63 · prototype

```
absl::LogEntry::LogEntry(const LogEntry &)
```

Явное объявление · строки 63–63

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2068005"></a>

## absl::LogEntry::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_entry.h, строка 64 · prototype

```
LogEntry & absl::LogEntry::operator =(const LogEntry &)
```

Явное объявление · строки 64–64

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2068006"></a>

## absl::LogEntry::source_filename

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_entry.h, строка 75 · function

```
absl::string_view absl::LogEntry::source_filename() const
```

Границы Ctags · строки 75–77

```
76 Возвращает full_filename_
```

<a id="sym-2068007"></a>

## absl::LogEntry::source_basename

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_entry.h, строка 78 · function

```
absl::string_view absl::LogEntry::source_basename() const
```

Границы Ctags · строки 78–80

```
79 Возвращает base_filename_
```

<a id="sym-2068008"></a>

## absl::LogEntry::source_line

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_entry.h, строка 81 · function

```
int absl::LogEntry::source_line() const
```

AST · строки 81–81

```
81 Возвращает line_
```

<a id="sym-2068009"></a>

## absl::LogEntry::prefix

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_entry.h, строка 88 · function

```
bool absl::LogEntry::prefix() const
```

AST · строки 88–88

```
88 Возвращает prefix_
```

<a id="sym-2068010"></a>

## absl::LogEntry::log_severity

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_entry.h, строка 94 · function

```
absl::LogSeverity absl::LogEntry::log_severity() const
```

AST · строки 94–94

```
94 Возвращает severity_
```

<a id="sym-2068011"></a>

## absl::LogEntry::verbosity

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_entry.h, строка 101 · function

```
int absl::LogEntry::verbosity() const
```

AST · строки 101–101

```
101 Возвращает verbose_level_
```

<a id="sym-2068012"></a>

## absl::LogEntry::timestamp

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_entry.h, строка 112 · function

```
absl::Time absl::LogEntry::timestamp() const
```

AST · строки 112–112

```
112 Возвращает timestamp_
```

<a id="sym-2068013"></a>

## absl::LogEntry::tid

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_entry.h, строка 121 · function

```
tid_t absl::LogEntry::tid() const
```

AST · строки 121–121

```
121 Возвращает tid_
```

<a id="sym-2068014"></a>

## absl::LogEntry::text_message_with_prefix_and_newline

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_entry.h, строка 145 · function

```
absl::string_view absl::LogEntry::text_message_with_prefix_and_newline() const
```

AST · строки 145–150

```
147 Возвращает absl::string_view( text_message_with_prefix_and_newline_and_nul_.data(), text_message_with_prefix_and_newline_and_nul_.size() - 1)
```

<a id="sym-2068015"></a>

## absl::LogEntry::text_message_with_prefix

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_entry.h, строка 151 · function

```
absl::string_view absl::LogEntry::text_message_with_prefix() const
```

AST · строки 151–156

```
153 Возвращает absl::string_view( text_message_with_prefix_and_newline_and_nul_.data(), text_message_with_prefix_and_newline_and_nul_.size() - 2)
```

<a id="sym-2068016"></a>

## absl::LogEntry::text_message_with_newline

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_entry.h, строка 157 · function

```
absl::string_view absl::LogEntry::text_message_with_newline() const
```

AST · строки 157–162

```
159 Возвращает absl::string_view( text_message_with_prefix_and_newline_and_nul_.data() + prefix_len_, text_message_with_prefix_and_newline_and_nul_.size() - prefix_len_ - 1)
```

<a id="sym-2068017"></a>

## absl::LogEntry::text_message

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_entry.h, строка 163 · function

```
absl::string_view absl::LogEntry::text_message() const
```

Границы Ctags · строки 163–167

```
164 Возвращает absl::string_view( text_message_with_prefix_and_newline_and_nul_.data() + prefix_len_, text_message_with_prefix_and_newline_and_nul_.size() - prefix_len_ - 2)
```

<a id="sym-2068018"></a>

## absl::LogEntry::text_message_with_prefix_and_newline_c_str

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_entry.h, строка 168 · function

```
const char * absl::LogEntry::text_message_with_prefix_and_newline_c_str() const
```

Возвращает результат text_message_with_prefix_and_newline_and_nul_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает text_message_with_prefix_and_newline_and_nul_.data()
```

<a id="sym-2068019"></a>

## absl::LogEntry::encoded_message

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_entry.h, строка 178 · function

```
absl::string_view absl::LogEntry::encoded_message() const
```

Границы Ctags · строки 178–180

```
179 Возвращает encoding_
```

<a id="sym-2068020"></a>

## absl::LogEntry::stacktrace

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_entry.h, строка 194 · function

```
absl::string_view absl::LogEntry::stacktrace() const
```

Границы Ctags · строки 194–196

```
195 Возвращает stacktrace_
```

<a id="sym-2068021"></a>

## absl::LogEntry::LogEntry

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_entry.h, строка 199 · prototype

```
absl::LogEntry::LogEntry()
```

Явное объявление · строки 199–199

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068022"></a>

## absl::LogSink::~LogSink

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_sink.h, строка 39 · prototype

```
absl::LogSink::~LogSink()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068023"></a>

## absl::LogSink::Send

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_sink.h, строка 49 · prototype

```
void absl::LogSink::Send(const absl::LogEntry & entry)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2068024"></a>

## absl::LogSink::Flush

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_sink.h, строка 55 · function

```
void absl::LogSink::Flush()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-2068025"></a>

## absl::LogSink::LogSink

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_sink.h, строка 58 · prototype

```
absl::LogSink::LogSink()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068026"></a>

## absl::LogSink::LogSink

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_sink.h, строка 60 · prototype

```
absl::LogSink::LogSink(const LogSink &)
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068027"></a>

## absl::LogSink::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_sink.h, строка 61 · prototype

```
LogSink & absl::LogSink::operator =(const LogSink &)
```

Явное объявление · строки 61–61

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2068028"></a>

## absl::LogSink::KeyFunction

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_sink.h, строка 65 · prototype

```
void absl::LogSink::KeyFunction() const
```

Комментарий исходника

```
https://lld.llvm.org/missingkeyfunction.html#missing-key-function
```

<a id="sym-2068029"></a>

## absl::AddLogSink

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_sink_registry.h, строка 46 · function

```
ABSL_NAMESPACE_BEGIN void absl::AddLogSink(absl::LogSink * sink)
```

Передаёт управление log_internal::AddLogSink с аргументами sink. Сам вызов записан как отдельная инструкция.

AST · строки 46–46

```
46 Вызывает log_internal::AddLogSink(sink)
```

<a id="sym-2068030"></a>

## absl::RemoveLogSink

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_sink_registry.h, строка 47 · function

```
void absl::RemoveLogSink(absl::LogSink * sink)
```

Передаёт управление log_internal::RemoveLogSink с аргументами sink. Сам вызов записан как отдельная инструкция.

AST · строки 47–49

```
48 Вызывает log_internal::RemoveLogSink(sink)
```

<a id="sym-2068031"></a>

## absl::FlushLogSinks

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_sink_registry.h, строка 56 · function

```
void absl::FlushLogSinks()
```

Передаёт управление log_internal::FlushLogSinks без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–56

```
56 Вызывает log_internal::FlushLogSinks()
```

<a id="sym-2068032"></a>

## absl::LogStreamer::LogStreamer

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_streamer.h, строка 80 · function

```
absl::LogStreamer::LogStreamer(absl::LogSeverity severity,absl::string_view file,int line)
```

AST · строки 80–88

```
82 Инициализирует — : severity_(severity), line_(line), file_(file), stream_(absl::in_place, &buf_)
87 Вызывает stream_->setf(std::ios_base::showbase | std::ios_base::boolalpha)
```

<a id="sym-2068033"></a>

## absl::LogStreamer::LogStreamer

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_streamer.h, строка 92 · function

```
absl::LogStreamer::LogStreamer(LogStreamer && that)
```

AST · строки 92–100

```
93 Инициализирует — : severity_(that.severity_), line_(that.line_), file_(std::move(that.file_)), buf_(std::move(that.buf_)), stream_(std::move(that.stream_))
98 Если (stream_.has_value())
98   Вызывает stream_->str(&buf_)
99 Вызывает that.stream_.reset()
```

<a id="sym-2068034"></a>

## absl::LogStreamer::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_streamer.h, строка 101 · function

```
LogStreamer & absl::LogStreamer::operator =(LogStreamer && that)
```

Границы Ctags · строки 101–111

```
102 Операция — ABSL_LOG_IF(LEVEL(severity_), stream_).AtLocation(file_, line_) << buf_
103 Записывает в severity_ значение that.severity_
104 Записывает в file_ значение std::move(that.file_)
105 Записывает в line_ значение that.line_
106 Записывает в buf_ значение std::move(that.buf_)
107 Записывает в stream_ значение std::move(that.stream_)
108 Если (stream_.has_value())
108   Вызывает stream_->str(&buf_)
109 Вызывает that.stream_.reset()
110 Возвращает *this
```

<a id="sym-2068035"></a>

## absl::LogStreamer::~LogStreamer

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_streamer.h, строка 116 · function

```
absl::LogStreamer::~LogStreamer()
```

AST · строки 116–119

```
117 Операция — ABSL_LOG_IF(LEVEL(severity_), stream_.has_value()).AtLocation(file_, line_) << buf_
```

<a id="sym-2068036"></a>

## absl::LogStreamer::stream

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_streamer.h, строка 125 · function

```
std::ostream & absl::LogStreamer::stream()
```

Границы Ctags · строки 125–125

```
125 Возвращает *stream_
```

<a id="sym-2068037"></a>

## absl::LogInfoStreamer

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_streamer.h, строка 140 · function

```
LogStreamer absl::LogInfoStreamer(absl::string_view file,int line)
```

Возвращает результат absl::LogStreamer с аргументами absl::LogSeverity::kInfo, file, line. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–142

```
141 Возвращает absl::LogStreamer(absl::LogSeverity::kInfo, file, line)
```

<a id="sym-2068038"></a>

## absl::LogWarningStreamer

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_streamer.h, строка 147 · function

```
LogStreamer absl::LogWarningStreamer(absl::string_view file,int line)
```

Возвращает результат absl::LogStreamer с аргументами absl::LogSeverity::kWarning, file, line. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–149

```
148 Возвращает absl::LogStreamer(absl::LogSeverity::kWarning, file, line)
```

<a id="sym-2068039"></a>

## absl::LogErrorStreamer

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_streamer.h, строка 154 · function

```
LogStreamer absl::LogErrorStreamer(absl::string_view file,int line)
```

Возвращает результат absl::LogStreamer с аргументами absl::LogSeverity::kError, file, line. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–156

```
155 Возвращает absl::LogStreamer(absl::LogSeverity::kError, file, line)
```

<a id="sym-2068040"></a>

## absl::LogFatalStreamer

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_streamer.h, строка 164 · function

```
LogStreamer absl::LogFatalStreamer(absl::string_view file,int line)
```

Возвращает результат absl::LogStreamer с аргументами absl::LogSeverity::kFatal, file, line. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–166

```
165 Возвращает absl::LogStreamer(absl::LogSeverity::kFatal, file, line)
```

<a id="sym-2068041"></a>

## absl::LogDebugFatalStreamer

Source/ThirdParty/abseil/20240722.0/include/absl/log/log_streamer.h, строка 174 · function

```
LogStreamer absl::LogDebugFatalStreamer(absl::string_view file,int line)
```

Возвращает результат absl::LogStreamer с аргументами absl::kLogDebugFatal, file, line. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–176

```
175 Возвращает absl::LogStreamer(absl::kLogDebugFatal, file, line)
```

<a id="sym-2068042"></a>

## absl::ScopedMockLog::ScopedMockLog

Source/ThirdParty/abseil/20240722.0/include/absl/log/scoped_mock_log.h, строка 98 · prototype

```
absl::ScopedMockLog::ScopedMockLog(MockLogDefault default_exp=MockLogDefault::kIgnoreUnexpected)
```

Комментарий исходника

```
ScopedMockLog::ScopedMockLog()

Sets up the log and adds default expectations.
```

<a id="sym-2068043"></a>

## absl::ScopedMockLog::ScopedMockLog

Source/ThirdParty/abseil/20240722.0/include/absl/log/scoped_mock_log.h, строка 100 · prototype

```
absl::ScopedMockLog::ScopedMockLog(const ScopedMockLog &)
```

Явное объявление · строки 100–100

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2068044"></a>

## absl::ScopedMockLog::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/log/scoped_mock_log.h, строка 101 · prototype

```
ScopedMockLog & absl::ScopedMockLog::operator =(const ScopedMockLog &)
```

Явное объявление · строки 101–101

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2068045"></a>

## absl::ScopedMockLog::~ScopedMockLog

Source/ThirdParty/abseil/20240722.0/include/absl/log/scoped_mock_log.h, строка 106 · prototype

```
absl::ScopedMockLog::~ScopedMockLog()
```

Комментарий исходника

```
ScopedMockLog::~ScopedMockLog()

Stops intercepting logs and destroys this ScopedMockLog.
```

<a id="sym-2068046"></a>

## absl::ScopedMockLog::StartCapturingLogs

Source/ThirdParty/abseil/20240722.0/include/absl/log/scoped_mock_log.h, строка 118 · prototype

```
void absl::ScopedMockLog::StartCapturingLogs()
```

Комментарий исходника

```
ScopedMockLog::StartCapturingLogs()

Starts log capturing if the object isn't already doing so. Otherwise
crashes.

Usually this method is called in the same thread that created this
ScopedMockLog. It is the user's responsibility to not call this method if
another thread may be calling it or StopCapturingLogs() at the same time.
It is undefined behavior to add expectations while capturing logs is
enabled.
```

<a id="sym-2068047"></a>

## absl::ScopedMockLog::StopCapturingLogs

Source/ThirdParty/abseil/20240722.0/include/absl/log/scoped_mock_log.h, строка 129 · prototype

```
void absl::ScopedMockLog::StopCapturingLogs()
```

Комментарий исходника

```
ScopedMockLog::StopCapturingLogs()

Stops log capturing if the object is capturing logs. Otherwise crashes.

Usually this method is called in the same thread that created this object.
It is the user's responsibility to not call this method if another thread
may be calling it or StartCapturingLogs() at the same time.

It is UB to add expectations, while capturing logs is enabled.
```

<a id="sym-2068048"></a>

## absl::ScopedMockLog::UseAsLocalSink

Source/ThirdParty/abseil/20240722.0/include/absl/log/scoped_mock_log.h, строка 137 · prototype

```
absl::LogSink & absl::ScopedMockLog::UseAsLocalSink()
```

Комментарий исходника

```
ScopedMockLog::UseAsLocalSink()

Each `ScopedMockLog` is implemented with an `absl::LogSink`; this method
returns a reference to that sink (e.g. for use with
`LOG(...).ToSinkOnly()`) and marks the `ScopedMockLog` as having been used
even if `StartCapturingLogs` is never called.
```

<a id="sym-2068049"></a>

## absl::ScopedMockLog::ForwardingSink::ForwardingSink

Source/ThirdParty/abseil/20240722.0/include/absl/log/scoped_mock_log.h, строка 176 · function

```
absl::ScopedMockLog::ForwardingSink::ForwardingSink(ScopedMockLog * sml)
```

AST · строки 176–176

```
176 Инициализирует — : sml_(sml)
176 Пустое тело функции.
```

<a id="sym-2068050"></a>

## absl::ScopedMockLog::ForwardingSink::ForwardingSink

Source/ThirdParty/abseil/20240722.0/include/absl/log/scoped_mock_log.h, строка 177 · prototype

```
absl::ScopedMockLog::ForwardingSink::ForwardingSink(const ForwardingSink &)
```

Явное объявление · строки 177–177

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2068051"></a>

## absl::ScopedMockLog::ForwardingSink::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/log/scoped_mock_log.h, строка 178 · prototype

```
ForwardingSink & absl::ScopedMockLog::ForwardingSink::operator =(const ForwardingSink &)
```

Явное объявление · строки 178–178

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2068052"></a>

## absl::ScopedMockLog::ForwardingSink::Send

Source/ThirdParty/abseil/20240722.0/include/absl/log/scoped_mock_log.h, строка 179 · function

```
void absl::ScopedMockLog::ForwardingSink::Send(const absl::LogEntry & entry)
```

Передаёт управление sml_->Send с аргументами entry. Сам вызов записан как отдельная инструкция.

AST · строки 179–179

```
179 Вызывает sml_->Send(entry)
```

<a id="sym-2068053"></a>

## absl::ScopedMockLog::ForwardingSink::Flush

Source/ThirdParty/abseil/20240722.0/include/absl/log/scoped_mock_log.h, строка 180 · function

```
void absl::ScopedMockLog::ForwardingSink::Flush()
```

Передаёт управление sml_->Flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 180–180

```
180 Вызывает sml_->Flush()
```

<a id="sym-2068054"></a>

## absl::LogAsLiteral

Source/ThirdParty/abseil/20240722.0/include/absl/log/structured.h, строка 63 · function

```
ABSL_NAMESPACE_BEGIN log_internal::AsLiteralImpl absl::LogAsLiteral(absl::string_view s)
```

Возвращает результат log_internal::AsLiteralImpl с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–65

```
64 Возвращает log_internal::AsLiteralImpl(s)
```

<a id="sym-2068055"></a>

## absl::WrapUnique

Source/ThirdParty/abseil/20240722.0/include/absl/memory/memory.h, строка 72 · function

```
ABSL_NAMESPACE_BEGIN std::unique_ptr<T> absl::WrapUnique(T * ptr)
```

AST · строки 72–76

```
73 Операция — static_assert(!std::is_array<T>::value, "array types are unsupported");
74 Операция — static_assert(std::is_object<T>::value, "non-object types are unsupported");
75 Возвращает std::unique_ptr<T>(ptr)
```

<a id="sym-2068056"></a>

## absl::RawPtr

Source/ThirdParty/abseil/20240722.0/include/absl/memory/memory.h, строка 107 · function

```
decltype(std::addressof (* ptr)) absl::RawPtr(T && ptr)
```

AST · строки 107–110

```
109 Возвращает (ptr != nullptr) ? std::addressof(*ptr) : nullptr
```

<a id="sym-2068057"></a>

## absl::RawPtr

Source/ThirdParty/abseil/20240722.0/include/absl/memory/memory.h, строка 111 · function

```
std::nullptr_t absl::RawPtr(std::nullptr_t)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 111–111

```
111 Возвращает nullptr
```

<a id="sym-2068058"></a>

## absl::ShareUniquePtr

Source/ThirdParty/abseil/20240722.0/include/absl/memory/memory.h, строка 137 · function

```
std::shared_ptr<T> absl::ShareUniquePtr(std::unique_ptr<T,D> && ptr)
```

AST · строки 137–139

```
138 Возвращает ptr ? std::shared_ptr<T>(std::move(ptr)) : std::shared_ptr<T>()
```

<a id="sym-2068059"></a>

## absl::WeakenPtr

Source/ThirdParty/abseil/20240722.0/include/absl/memory/memory.h, строка 157 · function

```
std::weak_ptr<T> absl::WeakenPtr(const std::shared_ptr<T> & ptr)
```

AST · строки 157–159

```
158 Возвращает std::weak_ptr<T>(ptr)
```

<a id="sym-2068060"></a>

## absl::memory_internal::ConstructRange

Source/ThirdParty/abseil/20240722.0/include/absl/memory/memory.h, строка 239 · function

```
void absl::memory_internal::ConstructRange(Allocator & alloc,Iterator first,Iterator last,const Args &...args)
```

AST с фрагментами · строки 239–254

```
241 Цикл — for (Iterator cur = first; cur != last; ++cur)
242   Операция — ABSL_INTERNAL_TRY { std::allocator_traits<Allocator>::construct(alloc, std::addressof(*cur), args...)
246 Фрагмент с неоднозначным синтаксисом — ABSL_INTERNAL_CATCH_ANY { while (cur != first) { --cur; std::allocator_traits<Allocator>::destroy(alloc, std::addressof(*cur)); } ABSL_INTERNAL_RETHROW; } }
```

<a id="sym-2068061"></a>

## absl::memory_internal::CopyRange

Source/ThirdParty/abseil/20240722.0/include/absl/memory/memory.h, строка 257 · function

```
void absl::memory_internal::CopyRange(Allocator & alloc,Iterator destination,InputIterator first,InputIterator last)
```

AST с фрагментами · строки 257–273

```
259 Цикл — for (Iterator cur = destination; first != last; static_cast<void>(++cur), static_cast<void>(++first))
261   Операция — ABSL_INTERNAL_TRY { std::allocator_traits<Allocator>::construct(alloc, std::addressof(*cur), *first)
265 Фрагмент с неоднозначным синтаксисом — ABSL_INTERNAL_CATCH_ANY { while (cur != destination) { --cur; std::allocator_traits<Allocator>::destroy(alloc, std::addressof(*cur)); } ABSL_INTERNAL_RETHROW; } }
```

<a id="sym-2068062"></a>

## absl::type_traits_internal::AssertHashEnabledHelper::Sink

Source/ThirdParty/abseil/20240722.0/include/absl/meta/type_traits.h, строка 355 · function

```
void absl::type_traits_internal::AssertHashEnabledHelper::Sink(...)
```

AST · строки 355–355

```
355 Пустое тело функции.
```

<a id="sym-2068063"></a>

## absl::type_traits_internal::AssertHashEnabledHelper::GetReturnType

Source/ThirdParty/abseil/20240722.0/include/absl/meta/type_traits.h, строка 359 · prototype

```
decltype(std::declval<std::hash<Key>> ()(std::declval<Key const &> ())) absl::type_traits_internal::AssertHashEnabledHelper::GetReturnType(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068064"></a>

## absl::type_traits_internal::AssertHashEnabledHelper::GetReturnType

Source/ThirdParty/abseil/20240722.0/include/absl/meta/type_traits.h, строка 362 · prototype

```
NAT absl::type_traits_internal::AssertHashEnabledHelper::GetReturnType(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068065"></a>

## absl::type_traits_internal::AssertHashEnabledHelper::DoIt

Source/ThirdParty/abseil/20240722.0/include/absl/meta/type_traits.h, строка 365 · function

```
std::nullptr_t absl::type_traits_internal::AssertHashEnabledHelper::DoIt()
```

AST · строки 365–383

```
366 Операция — static_assert(IsHashable<Key>::value, "std::hash<Key> does not provide a call operator");
368 Операция — static_assert( std::is_default_constructible<std::hash<Key>>::value, "std::hash<Key> must be default constructible when it is enabled");
371 Операция — static_assert( std::is_copy_constructible<std::hash<Key>>::value, "std::hash<Key> must be copy constructible when it is enabled");
374 Операция — static_assert(absl::is_copy_assignable<std::hash<Key>>::value, "std::hash<Key> must be copy assignable when it is enabled");
378 Операция — using ReturnType = decltype(GetReturnType<Key>(0));
379 Операция — static_assert(std::is_same<ReturnType, NAT>::value || std::is_same<ReturnType, size_t>::value, "std::hash<Key> must return size_t");
382 Возвращает nullptr
```

<a id="sym-2068066"></a>

## absl::type_traits_internal::AssertHashEnabled

Source/ThirdParty/abseil/20240722.0/include/absl/meta/type_traits.h, строка 390 · function

```
void absl::type_traits_internal::AssertHashEnabled()
```

AST · строки 390–393

```
391 Операция — using Helper = AssertHashEnabledHelper;
392 Вызывает Helper::Sink(Helper::DoIt<Ts>()...)
```

<a id="sym-2068067"></a>

## absl::swap_internal::swap

Source/ThirdParty/abseil/20240722.0/include/absl/meta/type_traits.h, строка 406 · prototype

```
void absl::swap_internal::swap()
```

Комментарий исходника

```
This declaration prevents global `swap` and `absl::swap` overloads from being
considered unless ADL picks them up.
```

<a id="sym-2068068"></a>

## absl::swap_internal::Swap

Source/ThirdParty/abseil/20240722.0/include/absl/meta/type_traits.h, строка 438 · function

```
void absl::swap_internal::Swap(T & lhs,T & rhs)
```

Передаёт управление swap с аргументами lhs, rhs. Сам вызов записан как отдельная инструкция.

AST · строки 438–440

```
439 Вызывает swap(lhs, rhs)
```

<a id="sym-2068069"></a>

## absl::is_constant_evaluated

Source/ThirdParty/abseil/20240722.0/include/absl/meta/type_traits.h, строка 558 · function

```
bool absl::is_constant_evaluated()
```

AST · строки 558–564

```
559 Ветка препроцессора — #ifdef __cpp_lib_is_constant_evaluated
560   Возвращает std::is_constant_evaluated()
561   Ветка препроцессора — #elif ABSL_HAVE_BUILTIN(__builtin_is_constant_evaluated)
562     Возвращает __builtin_is_constant_evaluated()
```

<a id="sym-2068070"></a>

## absl::countl_zero

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/bits.h, строка 103 · function

```
ABSL_INTERNAL_CONSTEXPR_CLZ typename std::enable_if<std::is_unsigned<T>::value,int>::type absl::countl_zero(T x)
```

Возвращает результат numeric_internal::CountLeadingZeroes с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–105

```
104 Возвращает numeric_internal::CountLeadingZeroes(x)
```

<a id="sym-2068071"></a>

## absl::countl_one

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/bits.h, строка 110 · function

```
ABSL_INTERNAL_CONSTEXPR_CLZ typename std::enable_if<std::is_unsigned<T>::value,int>::type absl::countl_one(T x)
```

AST · строки 110–113

```
112 Возвращает countl_zero(static_cast<T>(~x))
```

<a id="sym-2068072"></a>

## absl::countr_zero

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/bits.h, строка 118 · function

```
ABSL_INTERNAL_CONSTEXPR_CTZ typename std::enable_if<std::is_unsigned<T>::value,int>::type absl::countr_zero(T x)
```

Возвращает результат numeric_internal::CountTrailingZeroes с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–120

```
119 Возвращает numeric_internal::CountTrailingZeroes(x)
```

<a id="sym-2068073"></a>

## absl::countr_one

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/bits.h, строка 125 · function

```
ABSL_INTERNAL_CONSTEXPR_CTZ typename std::enable_if<std::is_unsigned<T>::value,int>::type absl::countr_one(T x)
```

AST · строки 125–128

```
127 Возвращает countr_zero(static_cast<T>(~x))
```

<a id="sym-2068074"></a>

## absl::popcount

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/bits.h, строка 133 · function

```
ABSL_INTERNAL_CONSTEXPR_POPCOUNT typename std::enable_if<std::is_unsigned<T>::value,int>::type absl::popcount(T x)
```

Возвращает результат numeric_internal::Popcount с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–135

```
134 Возвращает numeric_internal::Popcount(x)
```

<a id="sym-2068075"></a>

## absl::has_single_bit

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/bits.h, строка 151 · function

```
std::enable_if<std::is_unsigned<T>::value,bool>::type absl::has_single_bit(T x)
```

AST · строки 151–153

```
152 Возвращает x != 0 && (x & (x - 1)) == 0
```

<a id="sym-2068076"></a>

## absl::bit_width

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/bits.h, строка 160 · function

```
ABSL_INTERNAL_CONSTEXPR_CLZ typename std::enable_if<std::is_unsigned<T>::value,int>::type absl::bit_width(T x)
```

AST · строки 160–162

```
161 Возвращает std::numeric_limits<T>::digits - countl_zero(x)
```

<a id="sym-2068077"></a>

## absl::bit_floor

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/bits.h, строка 169 · function

```
ABSL_INTERNAL_CONSTEXPR_CLZ typename std::enable_if<std::is_unsigned<T>::value,T>::type absl::bit_floor(T x)
```

AST · строки 169–171

```
170 Возвращает x == 0 ? 0 : T{1} << (bit_width(x) - 1)
```

<a id="sym-2068078"></a>

## absl::bit_ceil

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/bits.h, строка 179 · function

```
ABSL_INTERNAL_CONSTEXPR_CLZ typename std::enable_if<std::is_unsigned<T>::value,T>::type absl::bit_ceil(T x)
```

AST · строки 179–189

```
187 Возвращает has_single_bit(x) ? T{1} << (bit_width(x) - 1) : numeric_internal::BitCeilNonPowerOf2(x)
```

<a id="sym-2068079"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 112 · prototype

```
absl::uint128::uint128()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068080"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 115 · prototype

```
absl::uint128::uint128(int v)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2069.md#sym-2068247) · [вариант 2](symbols-2069.md#sym-2068257)

Комментарий исходника

```
Constructors from arithmetic types
```

<a id="sym-2068081"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 116 · prototype

```
absl::uint128::uint128(unsigned int v)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2069.md#sym-2068250) · [вариант 2](symbols-2069.md#sym-2068260)

<a id="sym-2068082"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 117 · prototype

```
absl::uint128::uint128(long v)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2069.md#sym-2068248) · [вариант 2](symbols-2069.md#sym-2068258)

<a id="sym-2068083"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 118 · prototype

```
absl::uint128::uint128(unsigned long v)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2069.md#sym-2068251) · [вариант 2](symbols-2069.md#sym-2068261)

<a id="sym-2068084"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 119 · prototype

```
absl::uint128::uint128(long long v)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2069.md#sym-2068249) · [вариант 2](symbols-2069.md#sym-2068259)

<a id="sym-2068085"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 120 · prototype

```
absl::uint128::uint128(unsigned long long v)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2069.md#sym-2068252) · [вариант 2](symbols-2069.md#sym-2068262)

<a id="sym-2068086"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 122 · prototype

```
absl::uint128::uint128(__int128 v)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2069.md#sym-2068253) · [вариант 2](symbols-2069.md#sym-2068263)

<a id="sym-2068087"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 123 · prototype

```
absl::uint128::uint128(unsigned __int128 v)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2069.md#sym-2068254) · [вариант 2](symbols-2069.md#sym-2068264)

<a id="sym-2068088"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 125 · prototype

```
absl::uint128::uint128(int128 v)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2069.md#sym-2068255) · [вариант 2](symbols-2069.md#sym-2068265)

<a id="sym-2068089"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 126 · prototype

```
absl::uint128::uint128(float v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068090"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 127 · prototype

```
absl::uint128::uint128(double v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068091"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 128 · prototype

```
absl::uint128::uint128(long double v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068092"></a>

## absl::uint128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 131 · prototype

```
uint128 & absl::uint128::operator =(int v)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068221)

Комментарий исходника

```
Assignment operators from arithmetic types
```

<a id="sym-2068093"></a>

## absl::uint128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 132 · prototype

```
uint128 & absl::uint128::operator =(unsigned int v)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068222)

<a id="sym-2068094"></a>

## absl::uint128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 133 · prototype

```
uint128 & absl::uint128::operator =(long v)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068223)

<a id="sym-2068095"></a>

## absl::uint128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 134 · prototype

```
uint128 & absl::uint128::operator =(unsigned long v)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068224)

<a id="sym-2068096"></a>

## absl::uint128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 135 · prototype

```
uint128 & absl::uint128::operator =(long long v)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068225)

<a id="sym-2068097"></a>

## absl::uint128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 136 · prototype

```
uint128 & absl::uint128::operator =(unsigned long long v)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068226)

<a id="sym-2068098"></a>

## absl::uint128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 138 · prototype

```
uint128 & absl::uint128::operator =(__int128 v)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068227)

<a id="sym-2068099"></a>

## absl::uint128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 139 · prototype

```
uint128 & absl::uint128::operator =(unsigned __int128 v)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068228)

<a id="sym-2068100"></a>

## absl::uint128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 141 · prototype

```
uint128 & absl::uint128::operator =(int128 v)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068229)

<a id="sym-2068101"></a>

## absl::uint128::operator bool

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 144 · prototype

```
absl::uint128::operator bool() const
```

[Разбор связанной реализации](symbols-2069.md#sym-2068266)

Комментарий исходника

```
Conversion operators to other arithmetic types
```

<a id="sym-2068102"></a>

## absl::uint128::operator char

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 145 · prototype

```
absl::uint128::operator char() const
```

[Разбор связанной реализации](symbols-2069.md#sym-2068267)

<a id="sym-2068103"></a>

## absl::uint128::operator signed char

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 146 · prototype

```
absl::uint128::operator signed char() const
```

[Разбор связанной реализации](symbols-2069.md#sym-2068268)

<a id="sym-2068104"></a>

## absl::uint128::operator unsigned char

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 147 · prototype

```
absl::uint128::operator unsigned char() const
```

[Разбор связанной реализации](symbols-2069.md#sym-2068269)

<a id="sym-2068105"></a>

## absl::uint128::operator char16_t

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 148 · prototype

```
absl::uint128::operator char16_t() const
```

[Разбор связанной реализации](symbols-2069.md#sym-2068270)

<a id="sym-2068106"></a>

## absl::uint128::operator char32_t

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 149 · prototype

```
absl::uint128::operator char32_t() const
```

[Разбор связанной реализации](symbols-2069.md#sym-2068271)

<a id="sym-2068107"></a>

## absl::uint128::operator ABSL_INTERNAL_WCHAR_T

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 150 · prototype

```
absl::uint128::operator ABSL_INTERNAL_WCHAR_T() const
```

[Разбор связанной реализации](symbols-2069.md#sym-2068272)

<a id="sym-2068108"></a>

## absl::uint128::operator short

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 151 · prototype

```
absl::uint128::operator short() const
```

[Разбор связанной реализации](symbols-2069.md#sym-2068273)

<a id="sym-2068109"></a>

## absl::uint128::operator unsigned short

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 153 · prototype

```
absl::uint128::operator unsigned short() const
```

[Разбор связанной реализации](symbols-2069.md#sym-2068274)

Комментарий исходника

```
NOLINTNEXTLINE(runtime/int)
```

<a id="sym-2068110"></a>

## absl::uint128::operator int

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 154 · prototype

```
absl::uint128::operator int() const
```

[Разбор связанной реализации](symbols-2069.md#sym-2068275)

<a id="sym-2068111"></a>

## absl::uint128::operator unsigned int

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 155 · prototype

```
absl::uint128::operator unsigned int() const
```

[Разбор связанной реализации](symbols-2069.md#sym-2068276)

<a id="sym-2068112"></a>

## absl::uint128::operator long

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 156 · prototype

```
absl::uint128::operator long() const
```

[Разбор связанной реализации](symbols-2069.md#sym-2068277)

<a id="sym-2068113"></a>

## absl::uint128::operator unsigned long

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 158 · prototype

```
absl::uint128::operator unsigned long() const
```

[Разбор связанной реализации](symbols-2069.md#sym-2068278)

Комментарий исходника

```
NOLINTNEXTLINE(runtime/int)
```

<a id="sym-2068114"></a>

## absl::uint128::operator long long

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 160 · prototype

```
absl::uint128::operator long long() const
```

[Разбор связанной реализации](symbols-2069.md#sym-2068279)

Комментарий исходника

```
NOLINTNEXTLINE(runtime/int)
```

<a id="sym-2068115"></a>

## absl::uint128::operator unsigned long long

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 162 · prototype

```
absl::uint128::operator unsigned long long() const
```

[Разбор связанной реализации](symbols-2069.md#sym-2068280)

Комментарий исходника

```
NOLINTNEXTLINE(runtime/int)
```

<a id="sym-2068116"></a>

## absl::uint128::operator __int128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 164 · prototype

```
absl::uint128::operator __int128() const
```

[Разбор связанной реализации](symbols-2069.md#sym-2068281)

<a id="sym-2068117"></a>

## absl::uint128::operator unsigned __int128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 165 · prototype

```
absl::uint128::operator unsigned __int128() const
```

[Разбор связанной реализации](symbols-2069.md#sym-2068282)

<a id="sym-2068118"></a>

## absl::uint128::operator float

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 167 · prototype

```
absl::uint128::operator float() const
```

[Разбор связанной реализации](symbols-2069.md#sym-2068283)

<a id="sym-2068119"></a>

## absl::uint128::operator double

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 168 · prototype

```
absl::uint128::operator double() const
```

[Разбор связанной реализации](symbols-2069.md#sym-2068284)

<a id="sym-2068120"></a>

## absl::uint128::operator long double

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 169 · prototype

```
absl::uint128::operator long double() const
```

[Разбор связанной реализации](symbols-2069.md#sym-2068285)

<a id="sym-2068121"></a>

## absl::uint128::operator +=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 174 · prototype

```
uint128 & absl::uint128::operator +=(uint128 other)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068239)

Комментарий исходника

```
Arithmetic operators.
```

<a id="sym-2068122"></a>

## absl::uint128::operator -=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 175 · prototype

```
uint128 & absl::uint128::operator -=(uint128 other)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068240)

<a id="sym-2068123"></a>

## absl::uint128::operator *=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 176 · prototype

```
uint128 & absl::uint128::operator *=(uint128 other)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068241)

<a id="sym-2068124"></a>

## absl::uint128::operator /=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 178 · prototype

```
uint128 & absl::uint128::operator /=(uint128 other)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068242)

Комментарий исходника

```
Long division/modulo for uint128.
```

<a id="sym-2068125"></a>

## absl::uint128::operator %=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 179 · prototype

```
uint128 & absl::uint128::operator %=(uint128 other)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068243)

<a id="sym-2068126"></a>

## absl::uint128::operator ++

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 180 · prototype

```
uint128 absl::uint128::operator ++(int)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068313)

<a id="sym-2068127"></a>

## absl::uint128::operator --

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 181 · prototype

```
uint128 absl::uint128::operator --(int)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068314)

<a id="sym-2068128"></a>

## absl::uint128::operator <<=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 182 · prototype

```
uint128 & absl::uint128::operator <<=(int)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068237)

<a id="sym-2068129"></a>

## absl::uint128::operator >>=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 183 · prototype

```
uint128 & absl::uint128::operator >>=(int)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068238)

<a id="sym-2068130"></a>

## absl::uint128::operator &=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 184 · prototype

```
uint128 & absl::uint128::operator &=(uint128 other)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068302)

<a id="sym-2068131"></a>

## absl::uint128::operator |=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 185 · prototype

```
uint128 & absl::uint128::operator |=(uint128 other)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068301)

<a id="sym-2068132"></a>

## absl::uint128::operator ^=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 186 · prototype

```
uint128 & absl::uint128::operator ^=(uint128 other)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068303)

<a id="sym-2068133"></a>

## absl::uint128::operator ++

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 187 · prototype

```
uint128 & absl::uint128::operator ++()
```

[Разбор связанной реализации](symbols-2069.md#sym-2068315)

<a id="sym-2068134"></a>

## absl::uint128::operator --

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 188 · prototype

```
uint128 & absl::uint128::operator --()
```

[Разбор связанной реализации](symbols-2069.md#sym-2068316)

<a id="sym-2068135"></a>

## absl::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 218 · function

```
H absl::AbslHashValue(H h,uint128 v)
```

AST · строки 218–220

```
219 Возвращает H::combine(std::move(h), Uint128High64(v), Uint128Low64(v))
```

<a id="sym-2068136"></a>

## absl::AbslStringify

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 224 · function

```
void absl::AbslStringify(Sink & sink,uint128 v)
```

AST · строки 224–226

```
225 Вызывает sink.Append(v.ToString())
```

<a id="sym-2068137"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 229 · prototype

```
absl::uint128::uint128(uint64_t high,uint64_t low)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2069.md#sym-2068246) · [вариант 2](symbols-2069.md#sym-2068256)

<a id="sym-2068138"></a>

## absl::uint128::ToString

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 231 · prototype

```
std::string absl::uint128::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2068139"></a>

## absl::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 249 · prototype

```
std::ostream & absl::operator <<(std::ostream & os,uint128 v)
```

Комментарий исходника

```
allow uint128 to be logged
```

<a id="sym-2068140"></a>

## absl::Uint128Max

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 253 · function

```
uint128 absl::Uint128Max()
```

AST · строки 253–256

```
254 Возвращает uint128((std::numeric_limits<uint64_t>::max)(), (std::numeric_limits<uint64_t>::max)())
```

<a id="sym-2068141"></a>

## std::numeric_limits::absl::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 296 · function

```
std::numeric_limits::absl::uint128(min)
```

AST · строки 296–296

```
296 Возвращает 0
```

<a id="sym-2068142"></a>

## std::numeric_limits::lowest

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 297 · function

```
absl::uint128 std::numeric_limits::lowest()
```

AST · строки 297–297

```
297 Возвращает 0
```

<a id="sym-2068143"></a>

## std::numeric_limits::absl::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 298 · function

```
std::numeric_limits::absl::uint128(max)
```

Возвращает результат absl::Uint128Max без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–298

```
298 Возвращает absl::Uint128Max()
```

<a id="sym-2068144"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 299 · function

```
absl::uint128 std::numeric_limits::epsilon()
```

AST · строки 299–299

```
299 Возвращает 0
```

<a id="sym-2068145"></a>

## std::numeric_limits::round_error

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 300 · function

```
absl::uint128 std::numeric_limits::round_error()
```

AST · строки 300–300

```
300 Возвращает 0
```

<a id="sym-2068146"></a>

## std::numeric_limits::infinity

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 301 · function

```
absl::uint128 std::numeric_limits::infinity()
```

AST · строки 301–301

```
301 Возвращает 0
```

<a id="sym-2068147"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 302 · function

```
absl::uint128 std::numeric_limits::quiet_NaN()
```

AST · строки 302–302

```
302 Возвращает 0
```

<a id="sym-2068148"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 303 · function

```
absl::uint128 std::numeric_limits::signaling_NaN()
```

AST · строки 303–303

```
303 Возвращает 0
```

<a id="sym-2068149"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 304 · function

```
absl::uint128 std::numeric_limits::denorm_min()
```

AST · строки 304–304

```
304 Возвращает 0
```

<a id="sym-2068150"></a>

## absl::int128::int128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 347 · prototype

```
absl::int128::int128()
```

Явное объявление · строки 347–347

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068151"></a>

## absl::int128::int128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 350 · prototype

```
absl::int128::int128(int v)
```

Комментарий исходника

```
Constructors from arithmetic types
```

<a id="sym-2068152"></a>

## absl::int128::int128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 351 · prototype

```
absl::int128::int128(unsigned int v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068153"></a>

## absl::int128::int128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 352 · prototype

```
absl::int128::int128(long v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068154"></a>

## absl::int128::int128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 353 · prototype

```
absl::int128::int128(unsigned long v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068155"></a>

## absl::int128::int128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 354 · prototype

```
absl::int128::int128(long long v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068156"></a>

## absl::int128::int128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 355 · prototype

```
absl::int128::int128(unsigned long long v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068157"></a>

## absl::int128::int128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 357 · prototype

```
absl::int128::int128(__int128 v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068158"></a>

## absl::int128::int128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 358 · prototype

```
absl::int128::int128(unsigned __int128 v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068159"></a>

## absl::int128::int128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 360 · prototype

```
absl::int128::int128(uint128 v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068160"></a>

## absl::int128::int128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 361 · prototype

```
absl::int128::int128(float v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068161"></a>

## absl::int128::int128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 362 · prototype

```
absl::int128::int128(double v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068162"></a>

## absl::int128::int128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 363 · prototype

```
absl::int128::int128(long double v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068163"></a>

## absl::int128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 366 · prototype

```
int128 & absl::int128::operator =(int v)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068318)

Комментарий исходника

```
Assignment operators from arithmetic types
```

<a id="sym-2068164"></a>

## absl::int128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 367 · prototype

```
int128 & absl::int128::operator =(unsigned int v)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068319)

<a id="sym-2068165"></a>

## absl::int128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 368 · prototype

```
int128 & absl::int128::operator =(long v)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068320)

<a id="sym-2068166"></a>

## absl::int128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 369 · prototype

```
int128 & absl::int128::operator =(unsigned long v)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068321)

<a id="sym-2068167"></a>

## absl::int128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 370 · prototype

```
int128 & absl::int128::operator =(long long v)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068322)

<a id="sym-2068168"></a>

## absl::int128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 371 · prototype

```
int128 & absl::int128::operator =(unsigned long long v)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068323)

<a id="sym-2068169"></a>

## absl::int128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 373 · prototype

```
int128 & absl::int128::operator =(__int128 v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068170"></a>

## absl::int128::operator bool

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 377 · prototype

```
absl::int128::operator bool() const
```

Комментарий исходника

```
Conversion operators to other arithmetic types
```

<a id="sym-2068171"></a>

## absl::int128::operator char

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 378 · prototype

```
absl::int128::operator char() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2068172"></a>

## absl::int128::operator signed char

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 379 · prototype

```
absl::int128::operator signed char() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2068173"></a>

## absl::int128::operator unsigned char

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 380 · prototype

```
absl::int128::operator unsigned char() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2068174"></a>

## absl::int128::operator char16_t

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 381 · prototype

```
absl::int128::operator char16_t() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2068175"></a>

## absl::int128::operator char32_t

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 382 · prototype

```
absl::int128::operator char32_t() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2068176"></a>

## absl::int128::operator ABSL_INTERNAL_WCHAR_T

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 383 · prototype

```
absl::int128::operator ABSL_INTERNAL_WCHAR_T() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2068177"></a>

## absl::int128::operator short

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 384 · prototype

```
absl::int128::operator short() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2068178"></a>

## absl::int128::operator unsigned short

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 386 · prototype

```
absl::int128::operator unsigned short() const
```

Комментарий исходника

```
NOLINTNEXTLINE(runtime/int)
```

<a id="sym-2068179"></a>

## absl::int128::operator int

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 387 · prototype

```
absl::int128::operator int() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2068180"></a>

## absl::int128::operator unsigned int

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 388 · prototype

```
absl::int128::operator unsigned int() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2068181"></a>

## absl::int128::operator long

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 389 · prototype

```
absl::int128::operator long() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2068182"></a>

## absl::int128::operator unsigned long

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 391 · prototype

```
absl::int128::operator unsigned long() const
```

Комментарий исходника

```
NOLINTNEXTLINE(runtime/int)
```

<a id="sym-2068183"></a>

## absl::int128::operator long long

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 393 · prototype

```
absl::int128::operator long long() const
```

Комментарий исходника

```
NOLINTNEXTLINE(runtime/int)
```

<a id="sym-2068184"></a>

## absl::int128::operator unsigned long long

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 395 · prototype

```
absl::int128::operator unsigned long long() const
```

Комментарий исходника

```
NOLINTNEXTLINE(runtime/int)
```

<a id="sym-2068185"></a>

## absl::int128::operator __int128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 397 · prototype

```
absl::int128::operator __int128() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2068186"></a>

## absl::int128::operator unsigned __int128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 398 · prototype

```
absl::int128::operator unsigned __int128() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2068187"></a>

## absl::int128::operator float

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 400 · prototype

```
absl::int128::operator float() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2068188"></a>

## absl::int128::operator double

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 401 · prototype

```
absl::int128::operator double() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2068189"></a>

## absl::int128::operator long double

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 402 · prototype

```
absl::int128::operator long double() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2068190"></a>

## absl::int128::operator +=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 407 · prototype

```
int128 & absl::int128::operator +=(int128 other)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068335)

Комментарий исходника

```
Arithmetic operators
```

<a id="sym-2068191"></a>

## absl::int128::operator -=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 408 · prototype

```
int128 & absl::int128::operator -=(int128 other)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068336)

<a id="sym-2068192"></a>

## absl::int128::operator *=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 409 · prototype

```
int128 & absl::int128::operator *=(int128 other)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068337)

<a id="sym-2068193"></a>

## absl::int128::operator /=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 410 · prototype

```
int128 & absl::int128::operator /=(int128 other)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068338)

<a id="sym-2068194"></a>

## absl::int128::operator %=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 411 · prototype

```
int128 & absl::int128::operator %=(int128 other)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068339)

<a id="sym-2068195"></a>

## absl::int128::operator ++

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 412 · prototype

```
int128 absl::int128::operator ++(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068196"></a>

## absl::int128::operator --

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 413 · prototype

```
int128 absl::int128::operator --(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068197"></a>

## absl::int128::operator ++

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 414 · prototype

```
int128 & absl::int128::operator ++()
```

Реализация для этой записи пока не установлена.

<a id="sym-2068198"></a>

## absl::int128::operator --

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 415 · prototype

```
int128 & absl::int128::operator --()
```

Реализация для этой записи пока не установлена.

<a id="sym-2068199"></a>

## absl::int128::operator &=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 416 · prototype

```
int128 & absl::int128::operator &=(int128 other)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068341)

<a id="sym-2068200"></a>

## absl::int128::operator |=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 417 · prototype

```
int128 & absl::int128::operator |=(int128 other)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068340)

<a id="sym-2068201"></a>

## absl::int128::operator ^=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 418 · prototype

```
int128 & absl::int128::operator ^=(int128 other)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068342)

<a id="sym-2068202"></a>

## absl::int128::operator <<=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 419 · prototype

```
int128 & absl::int128::operator <<=(int amount)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068343)

<a id="sym-2068203"></a>

## absl::int128::operator >>=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 420 · prototype

```
int128 & absl::int128::operator >>=(int amount)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068344)

<a id="sym-2068204"></a>

## absl::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 460 · function

```
H absl::AbslHashValue(H h,int128 v)
```

AST · строки 460–462

```
461 Возвращает H::combine(std::move(h), Int128High64(v), Int128Low64(v))
```

<a id="sym-2068205"></a>

## absl::AbslStringify

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 466 · function

```
void absl::AbslStringify(Sink & sink,int128 v)
```

AST · строки 466–468

```
467 Вызывает sink.Append(v.ToString())
```

<a id="sym-2068206"></a>

## absl::int128::int128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 471 · prototype

```
absl::int128::int128(int64_t high,uint64_t low)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068207"></a>

## absl::int128::ToString

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 473 · prototype

```
std::string absl::int128::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2068208"></a>

## absl::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 490 · prototype

```
std::ostream & absl::operator <<(std::ostream & os,int128 v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068209"></a>

## absl::Int128Max

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 494 · function

```
int128 absl::Int128Max()
```

AST · строки 494–497

```
495 Возвращает int128((std::numeric_limits<int64_t>::max)(), (std::numeric_limits<uint64_t>::max)())
```

<a id="sym-2068210"></a>

## absl::Int128Min

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 499 · function

```
int128 absl::Int128Min()
```

AST · строки 499–501

```
500 Возвращает int128((std::numeric_limits<int64_t>::min)(), 0)
```

<a id="sym-2068211"></a>

## std::numeric_limits::absl::int128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 541 · function

```
std::numeric_limits::absl::int128(min)
```

Возвращает результат absl::Int128Min без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 541–541

```
541 Возвращает absl::Int128Min()
```

<a id="sym-2068212"></a>

## std::numeric_limits::lowest

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 542 · function

```
absl::int128 std::numeric_limits::lowest()
```

Возвращает результат absl::Int128Min без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 542–542

```
542 Возвращает absl::Int128Min()
```

<a id="sym-2068213"></a>

## std::numeric_limits::absl::int128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 543 · function

```
std::numeric_limits::absl::int128(max)
```

Возвращает результат absl::Int128Max без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 543–543

```
543 Возвращает absl::Int128Max()
```

<a id="sym-2068214"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 544 · function

```
absl::int128 std::numeric_limits::epsilon()
```

AST · строки 544–544

```
544 Возвращает 0
```

<a id="sym-2068215"></a>

## std::numeric_limits::round_error

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 545 · function

```
absl::int128 std::numeric_limits::round_error()
```

AST · строки 545–545

```
545 Возвращает 0
```

<a id="sym-2068216"></a>

## std::numeric_limits::infinity

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 546 · function

```
absl::int128 std::numeric_limits::infinity()
```

AST · строки 546–546

```
546 Возвращает 0
```

<a id="sym-2068217"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 547 · function

```
absl::int128 std::numeric_limits::quiet_NaN()
```

AST · строки 547–547

```
547 Возвращает 0
```

<a id="sym-2068218"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 548 · function

```
absl::int128 std::numeric_limits::signaling_NaN()
```

AST · строки 548–548

```
548 Возвращает 0
```

<a id="sym-2068219"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 549 · function

```
absl::int128 std::numeric_limits::denorm_min()
```

AST · строки 549–549

```
549 Возвращает 0
```

<a id="sym-2068220"></a>

## absl::MakeUint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 559 · function

```
ABSL_NAMESPACE_BEGIN uint128 absl::MakeUint128(uint64_t high,uint64_t low)
```

Возвращает результат uint128 с аргументами high, low. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 559–561

```
560 Возвращает uint128(high, low)
```

<a id="sym-2068221"></a>

## absl::uint128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 565 · function

```
uint128 & absl::uint128::operator =(int v)
```

Границы Ctags · строки 565–565

```
565 Возвращает *this = uint128(v)
```

<a id="sym-2068222"></a>

## absl::uint128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 567 · function

```
uint128 & absl::uint128::operator =(unsigned int v)
```

Границы Ctags · строки 567–569

```
568 Возвращает *this = uint128(v)
```

<a id="sym-2068223"></a>

## absl::uint128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 571 · function

```
uint128 & absl::uint128::operator =(long v)
```

Границы Ctags · строки 571–573

```
572 Возвращает *this = uint128(v)
```

<a id="sym-2068224"></a>

## absl::uint128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 576 · function

```
uint128 & absl::uint128::operator =(unsigned long v)
```

Границы Ctags · строки 576–578

```
577 Возвращает *this = uint128(v)
```

<a id="sym-2068225"></a>

## absl::uint128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 581 · function

```
uint128 & absl::uint128::operator =(long long v)
```

Границы Ctags · строки 581–581

```
581 Возвращает *this = uint128(v)
```

<a id="sym-2068226"></a>

## absl::uint128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 584 · function

```
uint128 & absl::uint128::operator =(unsigned long long v)
```

Границы Ctags · строки 584–586

```
585 Возвращает *this = uint128(v)
```

<a id="sym-2068227"></a>

## absl::uint128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 589 · function

```
uint128 & absl::uint128::operator =(__int128 v)
```

Границы Ctags · строки 589–589

```
589 Возвращает *this = uint128(v)
```

<a id="sym-2068228"></a>

## absl::uint128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 591 · function

```
uint128 & absl::uint128::operator =(unsigned __int128 v)
```

Границы Ctags · строки 591–593

```
592 Возвращает *this = uint128(v)
```

<a id="sym-2068229"></a>

## absl::uint128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 596 · function

```
uint128 & absl::uint128::operator =(int128 v)
```

Границы Ctags · строки 596–596

```
596 Возвращает *this = uint128(v)
```

<a id="sym-2068230"></a>

## absl::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 600 · prototype

```
uint128 absl::operator <<(uint128 lhs,int amount)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068304)

<a id="sym-2068231"></a>

## absl::operator >>

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 601 · prototype

```
uint128 absl::operator >>(uint128 lhs,int amount)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068305)

<a id="sym-2068232"></a>

## absl::operator +

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 602 · prototype

```
uint128 absl::operator +(uint128 lhs,uint128 rhs)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068307)

<a id="sym-2068233"></a>

## absl::operator -

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 603 · prototype

```
uint128 absl::operator -(uint128 lhs,uint128 rhs)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068309)

<a id="sym-2068234"></a>

## absl::operator *

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 604 · prototype

```
uint128 absl::operator *(uint128 lhs,uint128 rhs)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068310)

<a id="sym-2068235"></a>

## absl::operator /

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 605 · prototype

```
uint128 absl::operator /(uint128 lhs,uint128 rhs)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068311)

<a id="sym-2068236"></a>

## absl::operator %

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 606 · prototype

```
uint128 absl::operator %(uint128 lhs,uint128 rhs)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068312)

<a id="sym-2068237"></a>

## absl::uint128::operator <<=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 608 · function

```
uint128 & absl::uint128::operator <<=(int amount)
```

Границы Ctags · строки 608–611

```
609 Записывает в *this значение *this << amount
610 Возвращает *this
```

<a id="sym-2068238"></a>

## absl::uint128::operator >>=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 613 · function

```
uint128 & absl::uint128::operator >>=(int amount)
```

Границы Ctags · строки 613–616

```
614 Записывает в *this значение *this >> amount
615 Возвращает *this
```

<a id="sym-2068239"></a>

## absl::uint128::operator +=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 618 · function

```
uint128 & absl::uint128::operator +=(uint128 other)
```

Границы Ctags · строки 618–621

```
619 Записывает в *this значение *this + other
620 Возвращает *this
```

<a id="sym-2068240"></a>

## absl::uint128::operator -=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 623 · function

```
uint128 & absl::uint128::operator -=(uint128 other)
```

Границы Ctags · строки 623–626

```
624 Записывает в *this значение *this - other
625 Возвращает *this
```

<a id="sym-2068241"></a>

## absl::uint128::operator *=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 628 · function

```
uint128 & absl::uint128::operator *=(uint128 other)
```

Границы Ctags · строки 628–631

```
629 Записывает в *this значение *this * other
630 Возвращает *this
```

<a id="sym-2068242"></a>

## absl::uint128::operator /=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 633 · function

```
uint128 & absl::uint128::operator /=(uint128 other)
```

Границы Ctags · строки 633–636

```
634 Записывает в *this значение *this / other
635 Возвращает *this
```

<a id="sym-2068243"></a>

## absl::uint128::operator %=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 638 · function

```
uint128 & absl::uint128::operator %=(uint128 other)
```

Границы Ctags · строки 638–641

```
639 Записывает в *this значение *this % other
640 Возвращает *this
```

<a id="sym-2068244"></a>

## absl::Uint128Low64

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 643 · function

```
uint64_t absl::Uint128Low64(uint128 v)
```

AST · строки 643–643

```
643 Возвращает v.lo_
```

<a id="sym-2068245"></a>

## absl::Uint128High64

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 645 · function

```
uint64_t absl::Uint128High64(uint128 v)
```

AST · строки 645–645

```
645 Возвращает v.hi_
```

<a id="sym-2068246"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 651 · function

```
absl::uint128::uint128(uint64_t high,uint64_t low)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN)
```

AST · строки 651–651

```
651 Инициализирует — : lo_{low}, hi_{high}
651 Пустое тело функции.
```

<a id="sym-2068247"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 653 · function

```
absl::uint128::uint128(int v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN)
```

AST · строки 653–655

```
654 Инициализирует — : lo_{static_cast<uint64_t>(v)}, hi_{v < 0 ? (std::numeric_limits<uint64_t>::max)() : 0}
655 Пустое тело функции.
```

<a id="sym-2068248"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 656 · function

```
absl::uint128::uint128(long v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN)
```

AST · строки 656–658

```
657 Инициализирует — : lo_{static_cast<uint64_t>(v)}, hi_{v < 0 ? (std::numeric_limits<uint64_t>::max)() : 0}
658 Пустое тело функции.
```

<a id="sym-2068249"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 659 · function

```
absl::uint128::uint128(long long v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN)
```

AST · строки 659–661

```
660 Инициализирует — : lo_{static_cast<uint64_t>(v)}, hi_{v < 0 ? (std::numeric_limits<uint64_t>::max)() : 0}
661 Пустое тело функции.
```

<a id="sym-2068250"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 663 · function

```
absl::uint128::uint128(unsigned int v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN)
```

AST · строки 663–663

```
663 Инициализирует — : lo_{v}, hi_{0}
663 Пустое тело функции.
```

<a id="sym-2068251"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 665 · function

```
absl::uint128::uint128(unsigned long v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN)
```

AST · строки 665–665

```
665 Инициализирует — : lo_{v}, hi_{0}
665 Пустое тело функции.
```

<a id="sym-2068252"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 667 · function

```
absl::uint128::uint128(unsigned long long v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN)
```

AST · строки 667–667

```
667 Инициализирует — : lo_{v}, hi_{0}
667 Пустое тело функции.
```

<a id="sym-2068253"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 670 · function

```
absl::uint128::uint128(__int128 v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN)
#ifdef ABSL_HAVE_INTRINSIC_INT128
```

AST · строки 670–672

```
671 Инициализирует — : lo_{static_cast<uint64_t>(v & ~uint64_t{0})}, hi_{static_cast<uint64_t>(static_cast<unsigned __int128>(v) >> 64)}
672 Пустое тело функции.
```

<a id="sym-2068254"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 673 · function

```
absl::uint128::uint128(unsigned __int128 v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN)
#ifdef ABSL_HAVE_INTRINSIC_INT128
```

AST · строки 673–675

```
674 Инициализирует — : lo_{static_cast<uint64_t>(v & ~uint64_t{0})}, hi_{static_cast<uint64_t>(v >> 64)}
675 Пустое тело функции.
```

<a id="sym-2068255"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 678 · function

```
absl::uint128::uint128(int128 v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN)
```

AST · строки 678–679

```
679 Инициализирует — : lo_{Int128Low64(v)}, hi_{static_cast<uint64_t>(Int128High64(v))}
679 Пустое тело функции.
```

<a id="sym-2068256"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 683 · function

```
absl::uint128::uint128(uint64_t high,uint64_t low)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN) → #elif defined(ABSL_IS_BIG_ENDIAN)
```

AST · строки 683–683

```
683 Инициализирует — : hi_{high}, lo_{low}
683 Пустое тело функции.
```

<a id="sym-2068257"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 685 · function

```
absl::uint128::uint128(int v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN) → #elif defined(ABSL_IS_BIG_ENDIAN)
```

AST · строки 685–687

```
686 Инициализирует — : hi_{v < 0 ? (std::numeric_limits<uint64_t>::max)() : 0}, lo_{static_cast<uint64_t>(v)}
687 Пустое тело функции.
```

<a id="sym-2068258"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 688 · function

```
absl::uint128::uint128(long v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN) → #elif defined(ABSL_IS_BIG_ENDIAN)
```

AST · строки 688–690

```
689 Инициализирует — : hi_{v < 0 ? (std::numeric_limits<uint64_t>::max)() : 0}, lo_{static_cast<uint64_t>(v)}
690 Пустое тело функции.
```

<a id="sym-2068259"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 691 · function

```
absl::uint128::uint128(long long v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN) → #elif defined(ABSL_IS_BIG_ENDIAN)
```

AST · строки 691–693

```
692 Инициализирует — : hi_{v < 0 ? (std::numeric_limits<uint64_t>::max)() : 0}, lo_{static_cast<uint64_t>(v)}
693 Пустое тело функции.
```

<a id="sym-2068260"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 695 · function

```
absl::uint128::uint128(unsigned int v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN) → #elif defined(ABSL_IS_BIG_ENDIAN)
```

AST · строки 695–695

```
695 Инициализирует — : hi_{0}, lo_{v}
695 Пустое тело функции.
```

<a id="sym-2068261"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 697 · function

```
absl::uint128::uint128(unsigned long v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN) → #elif defined(ABSL_IS_BIG_ENDIAN)
```

AST · строки 697–697

```
697 Инициализирует — : hi_{0}, lo_{v}
697 Пустое тело функции.
```

<a id="sym-2068262"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 699 · function

```
absl::uint128::uint128(unsigned long long v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN) → #elif defined(ABSL_IS_BIG_ENDIAN)
```

AST · строки 699–699

```
699 Инициализирует — : hi_{0}, lo_{v}
699 Пустое тело функции.
```

<a id="sym-2068263"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 702 · function

```
absl::uint128::uint128(__int128 v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN) → #elif defined(ABSL_IS_BIG_ENDIAN)
#ifdef ABSL_HAVE_INTRINSIC_INT128
```

AST · строки 702–704

```
703 Инициализирует — : hi_{static_cast<uint64_t>(static_cast<unsigned __int128>(v) >> 64)}, lo_{static_cast<uint64_t>(v & ~uint64_t{0})}
704 Пустое тело функции.
```

<a id="sym-2068264"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 705 · function

```
absl::uint128::uint128(unsigned __int128 v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN) → #elif defined(ABSL_IS_BIG_ENDIAN)
#ifdef ABSL_HAVE_INTRINSIC_INT128
```

AST · строки 705–707

```
706 Инициализирует — : hi_{static_cast<uint64_t>(v >> 64)}, lo_{static_cast<uint64_t>(v & ~uint64_t{0})}
707 Пустое тело функции.
```

<a id="sym-2068265"></a>

## absl::uint128::uint128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 710 · function

```
absl::uint128::uint128(int128 v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN) → #elif defined(ABSL_IS_BIG_ENDIAN)
```

AST · строки 710–711

```
711 Инициализирует — : hi_{static_cast<uint64_t>(Int128High64(v))}, lo_{Int128Low64(v)}
711 Пустое тело функции.
```

<a id="sym-2068266"></a>

## absl::uint128::operator bool

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 719 · function

```
absl::uint128::operator bool() const
```

Границы Ctags · строки 719–719

```
719 Возвращает lo_ || hi_
```

<a id="sym-2068267"></a>

## absl::uint128::operator char

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 721 · function

```
absl::uint128::operator char() const
```

Границы Ctags · строки 721–721

```
721 Возвращает static_cast<char>(lo_)
```

<a id="sym-2068268"></a>

## absl::uint128::operator signed char

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 723 · function

```
absl::uint128::operator signed char() const
```

Границы Ctags · строки 723–725

```
724 Возвращает static_cast<signed char>(lo_)
```

<a id="sym-2068269"></a>

## absl::uint128::operator unsigned char

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 727 · function

```
absl::uint128::operator unsigned char() const
```

Границы Ctags · строки 727–729

```
728 Возвращает static_cast<unsigned char>(lo_)
```

<a id="sym-2068270"></a>

## absl::uint128::operator char16_t

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 731 · function

```
absl::uint128::operator char16_t() const
```

Границы Ctags · строки 731–733

```
732 Возвращает static_cast<char16_t>(lo_)
```

<a id="sym-2068271"></a>

## absl::uint128::operator char32_t

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 735 · function

```
absl::uint128::operator char32_t() const
```

Границы Ctags · строки 735–737

```
736 Возвращает static_cast<char32_t>(lo_)
```

<a id="sym-2068272"></a>

## absl::uint128::operator ABSL_INTERNAL_WCHAR_T

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 739 · function

```
absl::uint128::operator ABSL_INTERNAL_WCHAR_T() const
```

Границы Ctags · строки 739–741

```
740 Возвращает static_cast<ABSL_INTERNAL_WCHAR_T>(lo_)
```

<a id="sym-2068273"></a>

## absl::uint128::operator short

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 744 · function

```
absl::uint128::operator short() const
```

Границы Ctags · строки 744–744

```
744 Возвращает static_cast<short>(lo_)
```

<a id="sym-2068274"></a>

## absl::uint128::operator unsigned short

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 746 · function

```
absl::uint128::operator unsigned short() const
```

Границы Ctags · строки 746–748

```
747 Возвращает static_cast<unsigned short>(lo_)
```

<a id="sym-2068275"></a>

## absl::uint128::operator int

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 750 · function

```
absl::uint128::operator int() const
```

Границы Ctags · строки 750–750

```
750 Возвращает static_cast<int>(lo_)
```

<a id="sym-2068276"></a>

## absl::uint128::operator unsigned int

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 752 · function

```
absl::uint128::operator unsigned int() const
```

Границы Ctags · строки 752–754

```
753 Возвращает static_cast<unsigned int>(lo_)
```

<a id="sym-2068277"></a>

## absl::uint128::operator long

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 757 · function

```
absl::uint128::operator long() const
```

Границы Ctags · строки 757–757

```
757 Возвращает static_cast<long>(lo_)
```

<a id="sym-2068278"></a>

## absl::uint128::operator unsigned long

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 759 · function

```
absl::uint128::operator unsigned long() const
```

Границы Ctags · строки 759–761

```
760 Возвращает static_cast<unsigned long>(lo_)
```

<a id="sym-2068279"></a>

## absl::uint128::operator long long

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 763 · function

```
absl::uint128::operator long long() const
```

Границы Ctags · строки 763–765

```
764 Возвращает static_cast<long long>(lo_)
```

<a id="sym-2068280"></a>

## absl::uint128::operator unsigned long long

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 767 · function

```
absl::uint128::operator unsigned long long() const
```

Границы Ctags · строки 767–769

```
768 Возвращает static_cast<unsigned long long>(lo_)
```

<a id="sym-2068281"></a>

## absl::uint128::operator __int128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 772 · function

```
absl::uint128::operator __int128() const
```

Границы Ctags · строки 772–774

```
773 Возвращает (static_cast<__int128>(hi_) << 64) + lo_
```

<a id="sym-2068282"></a>

## absl::uint128::operator unsigned __int128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 776 · function

```
absl::uint128::operator unsigned __int128() const
```

Границы Ctags · строки 776–778

```
777 Возвращает (static_cast<unsigned __int128>(hi_) << 64) + lo_
```

<a id="sym-2068283"></a>

## absl::uint128::operator float

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 783 · function

```
absl::uint128::operator float() const
```

Границы Ctags · строки 783–785

```
784 Возвращает static_cast<float>(lo_) + std::ldexp(static_cast<float>(hi_), 64)
```

<a id="sym-2068284"></a>

## absl::uint128::operator double

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 787 · function

```
absl::uint128::operator double() const
```

Границы Ctags · строки 787–789

```
788 Возвращает static_cast<double>(lo_) + std::ldexp(static_cast<double>(hi_), 64)
```

<a id="sym-2068285"></a>

## absl::uint128::operator long double

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 791 · function

```
absl::uint128::operator long double() const
```

Границы Ctags · строки 791–794

```
792 Возвращает static_cast<long double>(lo_) + std::ldexp(static_cast<long double>(hi_), 64)
```

<a id="sym-2068286"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 798 · function

```
bool absl::operator ==(uint128 lhs,uint128 rhs)
```

AST · строки 798–806

```
799 Ветка препроцессора — #if defined(ABSL_HAVE_INTRINSIC_INT128)
800   Возвращает static_cast<unsigned __int128>(lhs) == static_cast<unsigned __int128>(rhs)
802   Ветка препроцессора — #else
803     Возвращает (Uint128Low64(lhs) == Uint128Low64(rhs) && Uint128High64(lhs) == Uint128High64(rhs))
```

<a id="sym-2068287"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 808 · function

```
bool absl::operator !=(uint128 lhs,uint128 rhs)
```

AST · строки 808–808

```
808 Возвращает !(lhs == rhs)
```

<a id="sym-2068288"></a>

## absl::operator <

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 810 · function

```
bool absl::operator <(uint128 lhs,uint128 rhs)
```

AST · строки 810–819

```
811 Ветка препроцессора — #ifdef ABSL_HAVE_INTRINSIC_INT128
812   Возвращает static_cast<unsigned __int128>(lhs) < static_cast<unsigned __int128>(rhs)
814   Ветка препроцессора — #else
815     Возвращает (Uint128High64(lhs) == Uint128High64(rhs)) ? (Uint128Low64(lhs) < Uint128Low64(rhs)) : (Uint128High64(lhs) < Uint128High64(rhs))
```

<a id="sym-2068289"></a>

## absl::operator >

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 821 · function

```
bool absl::operator >(uint128 lhs,uint128 rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 821–821

```
821 Возвращает rhs < lhs
```

<a id="sym-2068290"></a>

## absl::operator <=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 823 · function

```
bool absl::operator <=(uint128 lhs,uint128 rhs)
```

AST · строки 823–823

```
823 Возвращает !(rhs < lhs)
```

<a id="sym-2068291"></a>

## absl::operator >=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 825 · function

```
bool absl::operator >=(uint128 lhs,uint128 rhs)
```

AST · строки 825–825

```
825 Возвращает !(lhs < rhs)
```

<a id="sym-2068292"></a>

## absl::operator <=>

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 828 · function

```
absl::strong_ordering absl::operator <=>(uint128 lhs,uint128 rhs)
```

AST · строки 828–854

```
829 Ветка препроцессора — #if defined(ABSL_HAVE_INTRINSIC_INT128)
830   Если (auto lhs_128 = static_cast<unsigned __int128>(lhs), rhs_128 = static_cast<unsigned __int128>(rhs); lhs_128 < rhs_128)
833     Возвращает absl::strong_ordering::less
834   Иначе
834     Если (lhs_128 > rhs_128)
835       Возвращает absl::strong_ordering::greater
836     Иначе
837       Возвращает absl::strong_ordering::equal
839   Ветка препроцессора — #else
840     Если (uint64_t lhs_high = Uint128High64(lhs), rhs_high = Uint128High64(rhs); lhs_high < rhs_high)
842       Возвращает absl::strong_ordering::less
843     Иначе
843       Если (lhs_high > rhs_high)
844         Возвращает absl::strong_ordering::greater
845       Иначе
845         Если (uint64_t lhs_low = Uint128Low64(lhs), rhs_low = Uint128Low64(rhs); lhs_low < rhs_low)
847           Возвращает absl::strong_ordering::less
848         Иначе
848           Если (lhs_low > rhs_low)
849             Возвращает absl::strong_ordering::greater
850           Иначе
851             Возвращает absl::strong_ordering::equal
```

<a id="sym-2068293"></a>

## absl::operator +

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 859 · function

```
uint128 absl::operator +(uint128 val)
```

AST · строки 859–859

```
859 Возвращает val
```

<a id="sym-2068294"></a>

## absl::operator +

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 861 · function

```
int128 absl::operator +(int128 val)
```

AST · строки 861–861

```
861 Возвращает val
```

<a id="sym-2068295"></a>

## absl::operator -

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 863 · function

```
uint128 absl::operator -(uint128 val)
```

AST · строки 863–871

```
864 Ветка препроцессора — #if defined(ABSL_HAVE_INTRINSIC_INT128)
865   Возвращает -static_cast<unsigned __int128>(val)
866   Ветка препроцессора — #else
867     Возвращает MakeUint128( ~Uint128High64(val) + static_cast<unsigned long>(Uint128Low64(val) == 0), ~Uint128Low64(val) + 1)
```

<a id="sym-2068296"></a>

## absl::operator !

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 873 · function

```
bool absl::operator !(uint128 val)
```

AST · строки 873–879

```
874 Ветка препроцессора — #if defined(ABSL_HAVE_INTRINSIC_INT128)
875   Возвращает !static_cast<unsigned __int128>(val)
876   Ветка препроцессора — #else
877     Возвращает !Uint128High64(val) && !Uint128Low64(val)
```

<a id="sym-2068297"></a>

## absl::operator ~

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 883 · function

```
uint128 absl::operator ~(uint128 val)
```

AST · строки 883–889

```
884 Ветка препроцессора — #if defined(ABSL_HAVE_INTRINSIC_INT128)
885   Возвращает ~static_cast<unsigned __int128>(val)
886   Ветка препроцессора — #else
887     Возвращает MakeUint128(~Uint128High64(val), ~Uint128Low64(val))
```

<a id="sym-2068298"></a>

## absl::operator |

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 891 · function

```
uint128 absl::operator |(uint128 lhs,uint128 rhs)
```

AST · строки 891–899

```
892 Ветка препроцессора — #if defined(ABSL_HAVE_INTRINSIC_INT128)
893   Возвращает static_cast<unsigned __int128>(lhs) | static_cast<unsigned __int128>(rhs)
895   Ветка препроцессора — #else
896     Возвращает MakeUint128(Uint128High64(lhs) | Uint128High64(rhs), Uint128Low64(lhs) | Uint128Low64(rhs))
```

<a id="sym-2068299"></a>

## absl::operator &

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 901 · function

```
uint128 absl::operator &(uint128 lhs,uint128 rhs)
```

AST · строки 901–909

```
902 Ветка препроцессора — #if defined(ABSL_HAVE_INTRINSIC_INT128)
903   Возвращает static_cast<unsigned __int128>(lhs) & static_cast<unsigned __int128>(rhs)
905   Ветка препроцессора — #else
906     Возвращает MakeUint128(Uint128High64(lhs) & Uint128High64(rhs), Uint128Low64(lhs) & Uint128Low64(rhs))
```

<a id="sym-2068300"></a>

## absl::operator ^

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 911 · function

```
uint128 absl::operator ^(uint128 lhs,uint128 rhs)
```

AST · строки 911–919

```
912 Ветка препроцессора — #if defined(ABSL_HAVE_INTRINSIC_INT128)
913   Возвращает static_cast<unsigned __int128>(lhs) ^ static_cast<unsigned __int128>(rhs)
915   Ветка препроцессора — #else
916     Возвращает MakeUint128(Uint128High64(lhs) ^ Uint128High64(rhs), Uint128Low64(lhs) ^ Uint128Low64(rhs))
```

<a id="sym-2068301"></a>

## absl::uint128::operator |=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 921 · function

```
uint128 & absl::uint128::operator |=(uint128 other)
```

Границы Ctags · строки 921–924

```
922 Записывает в *this значение *this | other
923 Возвращает *this
```

<a id="sym-2068302"></a>

## absl::uint128::operator &=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 926 · function

```
uint128 & absl::uint128::operator &=(uint128 other)
```

Границы Ctags · строки 926–929

```
927 Записывает в *this значение *this & other
928 Возвращает *this
```

<a id="sym-2068303"></a>

## absl::uint128::operator ^=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 931 · function

```
uint128 & absl::uint128::operator ^=(uint128 other)
```

Границы Ctags · строки 931–934

```
932 Записывает в *this значение *this ^ other
933 Возвращает *this
```

<a id="sym-2068304"></a>

## absl::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 938 · function

```
uint128 absl::operator <<(uint128 lhs,int amount)
```

AST · строки 938–950

```
939 Ветка препроцессора — #ifdef ABSL_HAVE_INTRINSIC_INT128
940   Возвращает static_cast<unsigned __int128>(lhs) << amount
941   Ветка препроцессора — #else
944     Возвращает amount >= 64 ? MakeUint128(Uint128Low64(lhs) << (amount - 64), 0) : amount == 0 ? lhs : MakeUint128((Uint128High64(lhs) << amount) | (Uint128Low64(lhs) >> (64 - amount)), Uint128Low64(lhs) << amount)
```

<a id="sym-2068305"></a>

## absl::operator >>

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 952 · function

```
uint128 absl::operator >>(uint128 lhs,int amount)
```

AST · строки 952–964

```
953 Ветка препроцессора — #ifdef ABSL_HAVE_INTRINSIC_INT128
954   Возвращает static_cast<unsigned __int128>(lhs) >> amount
955   Ветка препроцессора — #else
958     Возвращает amount >= 64 ? MakeUint128(0, Uint128High64(lhs) >> (amount - 64)) : amount == 0 ? lhs : MakeUint128(Uint128High64(lhs) >> amount, (Uint128Low64(lhs) >> amount) | (Uint128High64(lhs) << (64 - amount)))
```

<a id="sym-2068306"></a>

## absl::int128_internal::AddResult

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 968 · function

```
uint128 absl::int128_internal::AddResult(uint128 result,uint128 lhs)
```

AST · строки 968–973

```
970 Возвращает (Uint128Low64(result) < Uint128Low64(lhs)) ? MakeUint128(Uint128High64(result) + 1, Uint128Low64(result)) : result
```

<a id="sym-2068307"></a>

## absl::operator +

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 977 · function

```
uint128 absl::operator +(uint128 lhs,uint128 rhs)
```

AST · строки 977–987

```
978 Ветка препроцессора — #if defined(ABSL_HAVE_INTRINSIC_INT128)
979   Возвращает static_cast<unsigned __int128>(lhs) + static_cast<unsigned __int128>(rhs)
981   Ветка препроцессора — #else
982     Возвращает int128_internal::AddResult( MakeUint128(Uint128High64(lhs) + Uint128High64(rhs), Uint128Low64(lhs) + Uint128Low64(rhs)), lhs)
```

<a id="sym-2068308"></a>

## absl::int128_internal::SubstructResult

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 991 · function

```
uint128 absl::int128_internal::SubstructResult(uint128 result,uint128 lhs,uint128 rhs)
```

AST · строки 991–996

```
993 Возвращает (Uint128Low64(lhs) < Uint128Low64(rhs)) ? MakeUint128(Uint128High64(result) - 1, Uint128Low64(result)) : result
```

<a id="sym-2068309"></a>

## absl::operator -

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1000 · function

```
uint128 absl::operator -(uint128 lhs,uint128 rhs)
```

AST · строки 1000–1010

```
1001 Ветка препроцессора — #if defined(ABSL_HAVE_INTRINSIC_INT128)
1002   Возвращает static_cast<unsigned __int128>(lhs) - static_cast<unsigned __int128>(rhs)
1004   Ветка препроцессора — #else
1005     Возвращает int128_internal::SubstructResult( MakeUint128(Uint128High64(lhs) - Uint128High64(rhs), Uint128Low64(lhs) - Uint128Low64(rhs)), lhs, rhs)
```

<a id="sym-2068310"></a>

## absl::operator *

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1012 · function

```
uint128 absl::operator *(uint128 lhs,uint128 rhs)
```

AST · строки 1012–1037

```
1013 Ветка препроцессора — #if defined(ABSL_HAVE_INTRINSIC_INT128)
1016   Возвращает static_cast<unsigned __int128>(lhs) * static_cast<unsigned __int128>(rhs)
1018   Ветка препроцессора — #elif defined(_MSC_VER) && defined(_M_X64) && !defined(_M_ARM64EC)
1019     Объявляет — uint64_t carry;
1020     Объявляет — uint64_t low = _umul128(Uint128Low64(lhs), Uint128Low64(rhs), &carry);
1021     Возвращает MakeUint128(Uint128Low64(lhs) * Uint128High64(rhs) + Uint128High64(lhs) * Uint128Low64(rhs) + carry, low)
1024     Ветка препроцессора — #else // ABSL_HAVE_INTRINSIC128
1025       Объявляет — uint64_t a32 = Uint128Low64(lhs) >> 32;
1026       Объявляет — uint64_t a00 = Uint128Low64(lhs) & 0xffffffff;
1027       Объявляет — uint64_t b32 = Uint128Low64(rhs) >> 32;
1028       Объявляет — uint64_t b00 = Uint128Low64(rhs) & 0xffffffff;
1029       Объявляет — uint128 result = MakeUint128(Uint128High64(lhs) * Uint128Low64(rhs) + Uint128Low64(lhs) * Uint128High64(rhs) + a32 * b32, a00 * b00);
1033       Обновляет result операцией += с uint128(a32 * b00) << 32
1034       Обновляет result операцией += с uint128(a00 * b32) << 32
1035       Возвращает result
```

<a id="sym-2068311"></a>

## absl::operator /

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1040 · function

```
uint128 absl::operator /(uint128 lhs,uint128 rhs)
```

AST · строки 1040–1043

```
1041 Возвращает static_cast<unsigned __int128>(lhs) / static_cast<unsigned __int128>(rhs)
```

<a id="sym-2068312"></a>

## absl::operator %

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1045 · function

```
uint128 absl::operator %(uint128 lhs,uint128 rhs)
```

AST · строки 1045–1048

```
1046 Возвращает static_cast<unsigned __int128>(lhs) % static_cast<unsigned __int128>(rhs)
```

<a id="sym-2068313"></a>

## absl::uint128::operator ++

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1053 · function

```
uint128 absl::uint128::operator ++(int)
```

AST · строки 1053–1057

```
1054 Объявляет — uint128 tmp(*this);
1055 Обновляет *this операцией += с 1
1056 Возвращает tmp
```

<a id="sym-2068314"></a>

## absl::uint128::operator --

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1059 · function

```
uint128 absl::uint128::operator --(int)
```

AST · строки 1059–1063

```
1060 Объявляет — uint128 tmp(*this);
1061 Обновляет *this операцией -= с 1
1062 Возвращает tmp
```

<a id="sym-2068315"></a>

## absl::uint128::operator ++

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1065 · function

```
uint128 & absl::uint128::operator ++()
```

Границы Ctags · строки 1065–1068

```
1066 Обновляет *this операцией += с 1
1067 Возвращает *this
```

<a id="sym-2068316"></a>

## absl::uint128::operator --

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1070 · function

```
uint128 & absl::uint128::operator --()
```

Границы Ctags · строки 1070–1073

```
1071 Обновляет *this операцией -= с 1
1072 Возвращает *this
```

<a id="sym-2068317"></a>

## absl::MakeInt128

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1075 · function

```
int128 absl::MakeInt128(int64_t high,uint64_t low)
```

Возвращает результат int128 с аргументами high, low. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1075–1077

```
1076 Возвращает int128(high, low)
```

<a id="sym-2068318"></a>

## absl::int128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1080 · function

```
int128 & absl::int128::operator =(int v)
```

Границы Ctags · строки 1080–1080

```
1080 Возвращает *this = int128(v)
```

<a id="sym-2068319"></a>

## absl::int128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1082 · function

```
int128 & absl::int128::operator =(unsigned int v)
```

Границы Ctags · строки 1082–1082

```
1082 Возвращает *this = int128(v)
```

<a id="sym-2068320"></a>

## absl::int128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1084 · function

```
int128 & absl::int128::operator =(long v)
```

Границы Ctags · строки 1084–1086

```
1085 Возвращает *this = int128(v)
```

<a id="sym-2068321"></a>

## absl::int128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1089 · function

```
int128 & absl::int128::operator =(unsigned long v)
```

Границы Ctags · строки 1089–1089

```
1089 Возвращает *this = int128(v)
```

<a id="sym-2068322"></a>

## absl::int128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1092 · function

```
int128 & absl::int128::operator =(long long v)
```

Границы Ctags · строки 1092–1092

```
1092 Возвращает *this = int128(v)
```

<a id="sym-2068323"></a>

## absl::int128::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1095 · function

```
int128 & absl::int128::operator =(unsigned long long v)
```

Границы Ctags · строки 1095–1097

```
1096 Возвращает *this = int128(v)
```

<a id="sym-2068324"></a>

## absl::operator -

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1100 · prototype

```
int128 absl::operator -(int128 v)
```

Комментарий исходника

```
Arithmetic operators.
```

<a id="sym-2068325"></a>

## absl::operator +

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1101 · prototype

```
int128 absl::operator +(int128 lhs,int128 rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068326"></a>

## absl::operator -

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1102 · prototype

```
int128 absl::operator -(int128 lhs,int128 rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068327"></a>

## absl::operator *

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1103 · prototype

```
int128 absl::operator *(int128 lhs,int128 rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068328"></a>

## absl::operator /

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1104 · prototype

```
int128 absl::operator /(int128 lhs,int128 rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068329"></a>

## absl::operator %

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1105 · prototype

```
int128 absl::operator %(int128 lhs,int128 rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068330"></a>

## absl::operator |

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1106 · prototype

```
int128 absl::operator |(int128 lhs,int128 rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068331"></a>

## absl::operator &

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1107 · prototype

```
int128 absl::operator &(int128 lhs,int128 rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068332"></a>

## absl::operator ^

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1108 · prototype

```
int128 absl::operator ^(int128 lhs,int128 rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068333"></a>

## absl::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1109 · prototype

```
int128 absl::operator <<(int128 lhs,int amount)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068334"></a>

## absl::operator >>

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1110 · prototype

```
int128 absl::operator >>(int128 lhs,int amount)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068335"></a>

## absl::int128::operator +=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1112 · function

```
int128 & absl::int128::operator +=(int128 other)
```

Границы Ctags · строки 1112–1115

```
1113 Записывает в *this значение *this + other
1114 Возвращает *this
```

<a id="sym-2068336"></a>

## absl::int128::operator -=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1117 · function

```
int128 & absl::int128::operator -=(int128 other)
```

Границы Ctags · строки 1117–1120

```
1118 Записывает в *this значение *this - other
1119 Возвращает *this
```

<a id="sym-2068337"></a>

## absl::int128::operator *=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1122 · function

```
int128 & absl::int128::operator *=(int128 other)
```

Границы Ctags · строки 1122–1125

```
1123 Записывает в *this значение *this * other
1124 Возвращает *this
```

<a id="sym-2068338"></a>

## absl::int128::operator /=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1127 · function

```
int128 & absl::int128::operator /=(int128 other)
```

Границы Ctags · строки 1127–1130

```
1128 Записывает в *this значение *this / other
1129 Возвращает *this
```

<a id="sym-2068339"></a>

## absl::int128::operator %=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1132 · function

```
int128 & absl::int128::operator %=(int128 other)
```

Границы Ctags · строки 1132–1135

```
1133 Записывает в *this значение *this % other
1134 Возвращает *this
```

<a id="sym-2068340"></a>

## absl::int128::operator |=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1137 · function

```
int128 & absl::int128::operator |=(int128 other)
```

Границы Ctags · строки 1137–1140

```
1138 Записывает в *this значение *this | other
1139 Возвращает *this
```

<a id="sym-2068341"></a>

## absl::int128::operator &=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1142 · function

```
int128 & absl::int128::operator &=(int128 other)
```

Границы Ctags · строки 1142–1145

```
1143 Записывает в *this значение *this & other
1144 Возвращает *this
```

<a id="sym-2068342"></a>

## absl::int128::operator ^=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1147 · function

```
int128 & absl::int128::operator ^=(int128 other)
```

Границы Ctags · строки 1147–1150

```
1148 Записывает в *this значение *this ^ other
1149 Возвращает *this
```

<a id="sym-2068343"></a>

## absl::int128::operator <<=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1152 · function

```
int128 & absl::int128::operator <<=(int amount)
```

Границы Ctags · строки 1152–1155

```
1153 Записывает в *this значение *this << amount
1154 Возвращает *this
```

<a id="sym-2068344"></a>

## absl::int128::operator >>=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1157 · function

```
int128 & absl::int128::operator >>=(int amount)
```

Границы Ctags · строки 1157–1160

```
1158 Записывает в *this значение *this >> amount
1159 Возвращает *this
```

<a id="sym-2068345"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1163 · prototype

```
bool absl::operator !=(int128 lhs,int128 rhs)
```

Комментарий исходника

```
Forward declaration for comparison operators.
```

<a id="sym-2068346"></a>

## absl::int128_internal::BitCastToSigned

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/int128.h, строка 1169 · function

```
int64_t absl::int128_internal::BitCastToSigned(uint64_t v)
```

AST · строки 1169–1177

```
1175 Возвращает v & (uint64_t{1} << 63) ? ~static_cast<int64_t>(~v) : static_cast<int64_t>(v)
```

<a id="sym-2068347"></a>

## absl::numeric_internal::IsPowerOf2

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/internal/bits.h, строка 69 · function

```
bool absl::numeric_internal::IsPowerOf2(unsigned int x)
```

AST · строки 69–71

```
70 Возвращает x != 0 && (x & (x - 1)) == 0
```

<a id="sym-2068348"></a>

## absl::numeric_internal::RotateRight

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/internal/bits.h, строка 74 · function

```
ABSL_MUST_USE_RESULT ABSL_ATTRIBUTE_ALWAYS_INLINE T absl::numeric_internal::RotateRight(T x,int s)
```

AST · строки 74–82

```
76 Операция — static_assert(std::is_unsigned<T>::value, "T must be unsigned");
77 Операция — static_assert(IsPowerOf2(std::numeric_limits<T>::digits), "T must have a power-of-2 size");
80 Возвращает static_cast<T>(x >> (s & (std::numeric_limits<T>::digits - 1))) | static_cast<T>(x << ((-s) & (std::numeric_limits<T>::digits - 1)))
```

<a id="sym-2068349"></a>

## absl::numeric_internal::RotateLeft

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/internal/bits.h, строка 85 · function

```
ABSL_MUST_USE_RESULT ABSL_ATTRIBUTE_ALWAYS_INLINE T absl::numeric_internal::RotateLeft(T x,int s)
```

AST · строки 85–93

```
87 Операция — static_assert(std::is_unsigned<T>::value, "T must be unsigned");
88 Операция — static_assert(IsPowerOf2(std::numeric_limits<T>::digits), "T must have a power-of-2 size");
91 Возвращает static_cast<T>(x << (s & (std::numeric_limits<T>::digits - 1))) | static_cast<T>(x >> ((-s) & (std::numeric_limits<T>::digits - 1)))
```

<a id="sym-2068350"></a>

## absl::numeric_internal::Popcount32

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/internal/bits.h, строка 96 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE ABSL_INTERNAL_CONSTEXPR_POPCOUNT int absl::numeric_internal::Popcount32(uint32_t x)
```

AST · строки 96–106

```
97 Ветка препроцессора — #if ABSL_NUMERIC_INTERNAL_HAVE_BUILTIN_OR_GCC(__builtin_popcount)
98   Операция — static_assert(sizeof(unsigned int) == sizeof(x), "__builtin_popcount does not take 32-bit arg");
100   Возвращает __builtin_popcount(x)
101   Ветка препроцессора — #else
102     Обновляет x операцией -= с ((x >> 1) & 0x55555555)
103     Записывает в x значение ((x >> 2) & 0x33333333) + (x & 0x33333333)
104     Возвращает static_cast<int>((((x + (x >> 4)) & 0xF0F0F0F) * 0x1010101) >> 24)
```

<a id="sym-2068351"></a>

## absl::numeric_internal::Popcount64

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/internal/bits.h, строка 109 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE ABSL_INTERNAL_CONSTEXPR_POPCOUNT int absl::numeric_internal::Popcount64(uint64_t x)
```

AST · строки 109–120

```
110 Ветка препроцессора — #if ABSL_NUMERIC_INTERNAL_HAVE_BUILTIN_OR_GCC(__builtin_popcountll)
111   Операция — static_assert(sizeof(unsigned long long) == sizeof(x), // NOLINT(runtime/int) "__builtin_popcount does not take 64-bit arg");
113   Возвращает __builtin_popcountll(x)
114   Ветка препроцессора — #else
115     Обновляет x операцией -= с (x >> 1) & 0x5555555555555555ULL
116     Записывает в x значение ((x >> 2) & 0x3333333333333333ULL) + (x & 0x3333333333333333ULL)
117     Возвращает static_cast<int>( (((x + (x >> 4)) & 0xF0F0F0F0F0F0F0FULL) * 0x101010101010101ULL) >> 56)
```

<a id="sym-2068352"></a>

## absl::numeric_internal::Popcount

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/internal/bits.h, строка 124 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE ABSL_INTERNAL_CONSTEXPR_POPCOUNT int absl::numeric_internal::Popcount(T x)
```

AST · строки 124–130

```
125 Операция — static_assert(std::is_unsigned<T>::value, "T must be unsigned");
126 Операция — static_assert(IsPowerOf2(std::numeric_limits<T>::digits), "T must have a power-of-2 size");
128 Операция — static_assert(sizeof(x) <= sizeof(uint64_t), "T is too large");
129 Возвращает sizeof(x) <= sizeof(uint32_t) ? Popcount32(x) : Popcount64(x)
```

<a id="sym-2068353"></a>

## absl::numeric_internal::CountLeadingZeroes32

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/internal/bits.h, строка 133 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE ABSL_INTERNAL_CONSTEXPR_CLZ int absl::numeric_internal::CountLeadingZeroes32(uint32_t x)
```

AST · строки 133–166

```
134 Ветка препроцессора — #if ABSL_NUMERIC_INTERNAL_HAVE_BUILTIN_OR_GCC(__builtin_clz)
140   Операция — static_assert(sizeof(unsigned int) == sizeof(x), "__builtin_clz does not take 32-bit arg");
143   Возвращает x == 0 ? 32 : __builtin_clz(x)
144   Ветка препроцессора — #elif defined(_MSC_VER) && !defined(__clang__)
145     Объявляет — unsigned long result = 0;
146     Если (_BitScanReverse(&result, x))
147       Возвращает 31 - result
149     Возвращает 32
150     Ветка препроцессора — #else
151       Объявляет — int zeroes = 28;
152       Если (x >> 16)
153         Обновляет zeroes операцией -= с 16
154         Обновляет x операцией >>= с 16
156       Если (x >> 8)
157         Обновляет zeroes операцией -= с 8
158         Обновляет x операцией >>= с 8
160       Если (x >> 4)
161         Обновляет zeroes операцией -= с 4
162         Обновляет x операцией >>= с 4
164       Возвращает "\4\3\2\2\1\1\1\1\0\0\0\0\0\0\0"[x] + zeroes
```

<a id="sym-2068354"></a>

## absl::numeric_internal::CountLeadingZeroes16

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/internal/bits.h, строка 169 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE ABSL_INTERNAL_CONSTEXPR_CLZ int absl::numeric_internal::CountLeadingZeroes16(uint16_t x)
```

AST · строки 169–179

```
170 Ветка препроцессора — #if ABSL_HAVE_BUILTIN(__builtin_clzg)
171   Возвращает x == 0 ? 16 : __builtin_clzg(x)
172   Ветка препроцессора — #elif ABSL_HAVE_BUILTIN(__builtin_clzs)
173     Операция — static_assert(sizeof(unsigned short) == sizeof(x), // NOLINT(runtime/int) "__builtin_clzs does not take 16-bit arg");
175     Возвращает x == 0 ? 16 : __builtin_clzs(x)
176     Ветка препроцессора — #else
177       Возвращает CountLeadingZeroes32(x) - 16
```

<a id="sym-2068355"></a>

## absl::numeric_internal::CountLeadingZeroes64

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/internal/bits.h, строка 182 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE ABSL_INTERNAL_CONSTEXPR_CLZ int absl::numeric_internal::CountLeadingZeroes64(uint64_t x)
```

AST · строки 182–232

```
183 Ветка препроцессора — #if ABSL_NUMERIC_INTERNAL_HAVE_BUILTIN_OR_GCC(__builtin_clzll)
188   Операция — static_assert(sizeof(unsigned long long) == sizeof(x), // NOLINT(runtime/int) "__builtin_clzll does not take 64-bit arg");
192   Возвращает x == 0 ? 64 : __builtin_clzll(x)
193   Ветка препроцессора — #elif defined(_MSC_VER) && !defined(__clang__) && \
196     Объявляет — unsigned long result = 0;
197     Если (_BitScanReverse64(&result, x))
198       Возвращает 63 - result
200     Возвращает 64
201     Ветка препроцессора — #elif defined(_MSC_VER) && !defined(__clang__)
203       Объявляет — unsigned long result = 0;
204       Если ((x >> 32) && _BitScanReverse(&result, static_cast<unsigned long>(x >> 32)))
206         Возвращает 31 - result
208       Если (_BitScanReverse(&result, static_cast<unsigned long>(x)))
209         Возвращает 63 - result
211       Возвращает 64
212       Ветка препроцессора — #else
213         Объявляет — int zeroes = 60;
214         Если (x >> 32)
215           Обновляет zeroes операцией -= с 32
216           Обновляет x операцией >>= с 32
218         Если (x >> 16)
219           Обновляет zeroes операцией -= с 16
220           Обновляет x операцией >>= с 16
222         Если (x >> 8)
223           Обновляет zeroes операцией -= с 8
224           Обновляет x операцией >>= с 8
226         Если (x >> 4)
227           Обновляет zeroes операцией -= с 4
228           Обновляет x операцией >>= с 4
230         Возвращает "\4\3\2\2\1\1\1\1\0\0\0\0\0\0\0"[x] + zeroes
```

<a id="sym-2068356"></a>

## absl::numeric_internal::CountLeadingZeroes

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/internal/bits.h, строка 236 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE ABSL_INTERNAL_CONSTEXPR_CLZ int absl::numeric_internal::CountLeadingZeroes(T x)
```

AST · строки 236–250

```
237 Операция — static_assert(std::is_unsigned<T>::value, "T must be unsigned");
238 Операция — static_assert(IsPowerOf2(std::numeric_limits<T>::digits), "T must have a power-of-2 size");
240 Операция — static_assert(sizeof(T) <= sizeof(uint64_t), "T too large");
241 Возвращает sizeof(T) <= sizeof(uint16_t) ? CountLeadingZeroes16(static_cast<uint16_t>(x)) - (std::numeric_limits<uint16_t>::digits - std::numeric_limits<T>::digits) : (sizeof(T) <= sizeof(uint32_t) ? CountLeadingZeroes32(static_cast<uint32_t>(x)) - (std::numeric_limits<uint32_t>::digits - std::numeric_limits<T>::digits) : CountLeadingZeroes64(x))
```

<a id="sym-2068357"></a>

## absl::numeric_internal::CountTrailingZeroesNonzero32

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/internal/bits.h, строка 253 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE ABSL_INTERNAL_CONSTEXPR_CTZ int absl::numeric_internal::CountTrailingZeroesNonzero32(uint32_t x)
```

AST · строки 253–272

```
254 Ветка препроцессора — #if ABSL_NUMERIC_INTERNAL_HAVE_BUILTIN_OR_GCC(__builtin_ctz)
255   Операция — static_assert(sizeof(unsigned int) == sizeof(x), "__builtin_ctz does not take 32-bit arg");
257   Возвращает __builtin_ctz(x)
258   Ветка препроцессора — #elif defined(_MSC_VER) && !defined(__clang__)
259     Объявляет — unsigned long result = 0;
260     Вызывает _BitScanForward(&result, x)
261     Возвращает result
262     Ветка препроцессора — #else
263       Объявляет — int c = 31;
264       Обновляет x операцией &= с ~x + 1
265       Если (x & 0x0000FFFF)
265         Обновляет c операцией -= с 16
266       Если (x & 0x00FF00FF)
266         Обновляет c операцией -= с 8
267       Если (x & 0x0F0F0F0F)
267         Обновляет c операцией -= с 4
268       Если (x & 0x33333333)
268         Обновляет c операцией -= с 2
269       Если (x & 0x55555555)
269         Обновляет c операцией -= с 1
270       Возвращает c
```

<a id="sym-2068358"></a>

## absl::numeric_internal::CountTrailingZeroesNonzero64

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/internal/bits.h, строка 275 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE ABSL_INTERNAL_CONSTEXPR_CTZ int absl::numeric_internal::CountTrailingZeroesNonzero64(uint64_t x)
```

AST · строки 275–304

```
276 Ветка препроцессора — #if ABSL_NUMERIC_INTERNAL_HAVE_BUILTIN_OR_GCC(__builtin_ctzll)
277   Операция — static_assert(sizeof(unsigned long long) == sizeof(x), // NOLINT(runtime/int) "__builtin_ctzll does not take 64-bit arg");
279   Возвращает __builtin_ctzll(x)
280   Ветка препроцессора — #elif defined(_MSC_VER) && !defined(__clang__) && \
282     Объявляет — unsigned long result = 0;
283     Вызывает _BitScanForward64(&result, x)
284     Возвращает result
285     Ветка препроцессора — #elif defined(_MSC_VER) && !defined(__clang__)
286       Объявляет — unsigned long result = 0;
287       Если (static_cast<uint32_t>(x) == 0)
288         Вызывает _BitScanForward(&result, static_cast<unsigned long>(x >> 32))
289         Возвращает result + 32
291       Вызывает _BitScanForward(&result, static_cast<unsigned long>(x))
292       Возвращает result
293       Ветка препроцессора — #else
294         Объявляет — int c = 63;
295         Обновляет x операцией &= с ~x + 1
296         Если (x & 0x00000000FFFFFFFF)
296           Обновляет c операцией -= с 32
297         Если (x & 0x0000FFFF0000FFFF)
297           Обновляет c операцией -= с 16
298         Если (x & 0x00FF00FF00FF00FF)
298           Обновляет c операцией -= с 8
299         Если (x & 0x0F0F0F0F0F0F0F0F)
299           Обновляет c операцией -= с 4
300         Если (x & 0x3333333333333333)
300           Обновляет c операцией -= с 2
301         Если (x & 0x5555555555555555)
301           Обновляет c операцией -= с 1
302         Возвращает c
```

<a id="sym-2068359"></a>

## absl::numeric_internal::CountTrailingZeroesNonzero16

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/internal/bits.h, строка 307 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE ABSL_INTERNAL_CONSTEXPR_CTZ int absl::numeric_internal::CountTrailingZeroesNonzero16(uint16_t x)
```

AST · строки 307–317

```
308 Ветка препроцессора — #if ABSL_HAVE_BUILTIN(__builtin_ctzg)
309   Возвращает __builtin_ctzg(x)
310   Ветка препроцессора — #elif ABSL_HAVE_BUILTIN(__builtin_ctzs)
311     Операция — static_assert(sizeof(unsigned short) == sizeof(x), // NOLINT(runtime/int) "__builtin_ctzs does not take 16-bit arg");
313     Возвращает __builtin_ctzs(x)
314     Ветка препроцессора — #else
315       Возвращает CountTrailingZeroesNonzero32(x)
```

<a id="sym-2068360"></a>

## absl::numeric_internal::CountTrailingZeroes

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/internal/bits.h, строка 321 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE ABSL_INTERNAL_CONSTEXPR_CTZ int absl::numeric_internal::CountTrailingZeroes(T x)
```

AST · строки 321–333

```
322 Операция — static_assert(std::is_unsigned<T>::value, "T must be unsigned");
323 Операция — static_assert(IsPowerOf2(std::numeric_limits<T>::digits), "T must have a power-of-2 size");
325 Операция — static_assert(sizeof(T) <= sizeof(uint64_t), "T too large");
326 Возвращает x == 0 ? std::numeric_limits<T>::digits : (sizeof(T) <= sizeof(uint16_t) ? CountTrailingZeroesNonzero16(static_cast<uint16_t>(x)) : (sizeof(T) <= sizeof(uint32_t) ? CountTrailingZeroesNonzero32( static_cast<uint32_t>(x)) : CountTrailingZeroesNonzero64(x)))
```

<a id="sym-2068361"></a>

## absl::numeric_internal::BitCeilPromotionHelper

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/internal/bits.h, строка 341 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE ABSL_INTERNAL_CONSTEXPR_CLZ typename std::enable_if<std::is_unsigned<T>::value,T>::type absl::numeric_internal::BitCeilPromotionHelper(T x,T promotion)
```

AST · строки 341–343

```
342 Возвращает (T{1} << (x + promotion)) >> promotion
```

<a id="sym-2068362"></a>

## absl::numeric_internal::BitCeilNonPowerOf2

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/internal/bits.h, строка 348 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE ABSL_INTERNAL_CONSTEXPR_CLZ typename std::enable_if<std::is_unsigned<T>::value,T>::type absl::numeric_internal::BitCeilNonPowerOf2(T x)
```

AST · строки 348–356

```
351 Возвращает BitCeilPromotionHelper( static_cast<T>(std::numeric_limits<T>::digits - CountLeadingZeroes(x)), T{sizeof(T) >= sizeof(unsigned) ? 0 : std::numeric_limits<unsigned>::digits - std::numeric_limits<T>::digits})
```

<a id="sym-2068363"></a>

## absl::numeric_internal::IsDoubleDouble

Source/ThirdParty/abseil/20240722.0/include/absl/numeric/internal/representation.h, строка 28 · function

```
bool absl::numeric_internal::IsDoubleDouble()
```

AST · строки 28–49

```
47 Возвращает std::numeric_limits<long double>::digits == 2 * std::numeric_limits<double>::digits
```

<a id="sym-2068364"></a>

## absl::profiling_internal::ExponentialBiased::GetSkipCount

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/exponential_biased.h, строка 93 · prototype

```
int64_t absl::profiling_internal::ExponentialBiased::GetSkipCount(int64_t mean)
```

Комментарий исходника

```
`GetSkipCount()` returns the number of events to skip before some chosen
event happens. For example, randomly tossing a coin, we will on average
throw heads once before we get tails. We can simulate random coin tosses
using GetSkipCount() as:

ExponentialBiased eb;
for (...) {
int number_of_heads_before_tail = eb.GetSkipCount(1);
for (int flips = 0; flips < number_of_heads_before_tail; ++flips) {
printf("head...");
}
printf("tail\n");
}
```

<a id="sym-2068365"></a>

## absl::profiling_internal::ExponentialBiased::GetStride

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/exponential_biased.h, строка 99 · prototype

```
int64_t absl::profiling_internal::ExponentialBiased::GetStride(int64_t mean)
```

Комментарий исходника

```
GetStride() returns the number of events required for a specific event to
happen. See the class comments for a usage example. `GetStride()` is
equivalent to `GetSkipCount(mean - 1) + 1`. When to use `GetStride()` or
`GetSkipCount()` depends mostly on what best fits the use case.
```

<a id="sym-2068366"></a>

## absl::profiling_internal::ExponentialBiased::NextRandom

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/exponential_biased.h, строка 104 · prototype

```
uint64_t absl::profiling_internal::ExponentialBiased::NextRandom(uint64_t rnd)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068368)

Комментарий исходника

```
Computes a random number in the range [0, 1<<(kPrngNumBits+1) - 1]

This is public to enable testing.
```

<a id="sym-2068367"></a>

## absl::profiling_internal::ExponentialBiased::Initialize

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/exponential_biased.h, строка 107 · prototype

```
void absl::profiling_internal::ExponentialBiased::Initialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-2068368"></a>

## absl::profiling_internal::ExponentialBiased::NextRandom

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/exponential_biased.h, строка 117 · function

```
uint64_t absl::profiling_internal::ExponentialBiased::NextRandom(uint64_t rnd)
```

AST · строки 117–124

```
118 Объявляет — const uint64_t prng_mult = uint64_t{0x5DEECE66D};
119 Объявляет — const uint64_t prng_add = 0xB;
120 Объявляет — const uint64_t prng_mod_power = 48;
121 Объявляет — const uint64_t prng_mod_mask = ~((~static_cast<uint64_t>(0)) << prng_mod_power);
123 Возвращает (prng_mult * rnd + prng_add) & prng_mod_mask
```

<a id="sym-2068369"></a>

## absl::profiling_internal::PeriodicSamplerBase::PeriodicSamplerBase

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/periodic_sampler.h, строка 39 · prototype

```
absl::profiling_internal::PeriodicSamplerBase::PeriodicSamplerBase()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068370"></a>

## absl::profiling_internal::PeriodicSamplerBase::PeriodicSamplerBase

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/periodic_sampler.h, строка 40 · prototype

```
absl::profiling_internal::PeriodicSamplerBase::PeriodicSamplerBase(PeriodicSamplerBase &&)
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068371"></a>

## absl::profiling_internal::PeriodicSamplerBase::PeriodicSamplerBase

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/periodic_sampler.h, строка 41 · prototype

```
absl::profiling_internal::PeriodicSamplerBase::PeriodicSamplerBase(const PeriodicSamplerBase &)
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068372"></a>

## absl::profiling_internal::PeriodicSamplerBase::Sample

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/periodic_sampler.h, строка 47 · prototype

```
bool absl::profiling_internal::PeriodicSamplerBase::Sample()
```

[Разбор связанной реализации](symbols-2069.md#sym-2068379)

Комментарий исходника

```
Returns true roughly once every `period` calls. This is established by a
randomly picked `stride` that is counted down on each call to `Sample`.
This stride is picked such that the probability of `Sample()` returning
true is 1 in `period`.
```

<a id="sym-2068373"></a>

## absl::profiling_internal::PeriodicSamplerBase::SubtleMaybeSample

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/periodic_sampler.h, строка 98 · prototype

```
bool absl::profiling_internal::PeriodicSamplerBase::SubtleMaybeSample()
```

[Разбор связанной реализации](symbols-2069.md#sym-2068378)

Комментарий исходника

```
The below methods are intended for optimized use cases where the
size of the inlined fast path code is highly important. Applications
should use the `Sample()` method unless they have proof that their
specific use case requires the optimizations offered by these methods.

An example of such a use case is SwissTable sampling. All sampling checks
are in inlined SwissTable methods, and the number of call sites is huge.
In this case, the inlined code size added to each translation unit calling
SwissTable methods is non-trivial.

The `SubtleMaybeSample()` function spuriously returns true even if the
function should not be sampled, applications MUST match each call to
'SubtleMaybeSample()' returning true with a `SubtleConfirmSample()` call,
and use the result of the latter as the sampling decision.
In other words: the code should logically be equivalent to:

if (SubtleMaybeSample() && SubtleConfirmSample()) {
// Sample this call
}

In the 'inline-size' optimized case, the `SubtleConfirmSample()` call can
be placed out of line, for example, the typical use case looks as follows:

// --- frobber.h -----------
void FrobberSampled();

inline void FrobberImpl() {
// ...
}

inline void Frobber() {
if (ABSL_PREDICT_FALSE(sampler.SubtleMaybeSample())) {
FrobberSampled();
} else {
FrobberImpl();
}
}

// --- frobber.cc -----------
void FrobberSampled() {
if (!sampler.SubtleConfirmSample())) {
// Spurious false positive
FrobberImpl();
return;
}

// Sampled execution
// ...
}
```

<a id="sym-2068374"></a>

## absl::profiling_internal::PeriodicSamplerBase::SubtleConfirmSample

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/periodic_sampler.h, строка 99 · prototype

```
bool absl::profiling_internal::PeriodicSamplerBase::SubtleConfirmSample()
```

Реализация для этой записи пока не установлена.

<a id="sym-2068375"></a>

## absl::profiling_internal::PeriodicSamplerBase::~PeriodicSamplerBase

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/periodic_sampler.h, строка 105 · prototype

```
absl::profiling_internal::PeriodicSamplerBase::~PeriodicSamplerBase()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068376"></a>

## absl::profiling_internal::PeriodicSamplerBase::GetExponentialBiased

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/periodic_sampler.h, строка 109 · prototype

```
int64_t absl::profiling_internal::PeriodicSamplerBase::GetExponentialBiased(int period)
```

Комментарий исходника

```
Returns the next stride for our sampler.
This function is virtual for testing purposes only.
```

<a id="sym-2068377"></a>

## absl::profiling_internal::PeriodicSamplerBase::period

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/periodic_sampler.h, строка 113 · prototype

```
int absl::profiling_internal::PeriodicSamplerBase::period() const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2068378"></a>

## absl::profiling_internal::PeriodicSamplerBase::SubtleMaybeSample

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/periodic_sampler.h, строка 155 · function

```
bool absl::profiling_internal::PeriodicSamplerBase::SubtleMaybeSample()
```

AST · строки 155–161

```
157 Если (ABSL_PREDICT_TRUE(static_cast<int64_t>(++stride_) < 0))
158   Возвращает false
160 Возвращает true
```

<a id="sym-2068379"></a>

## absl::profiling_internal::PeriodicSamplerBase::Sample

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/periodic_sampler.h, строка 163 · function

```
bool absl::profiling_internal::PeriodicSamplerBase::Sample()
```

AST · строки 163–166

```
164 Возвращает ABSL_PREDICT_FALSE(SubtleMaybeSample()) ? SubtleConfirmSample() : false
```

<a id="sym-2068380"></a>

## absl::profiling_internal::PeriodicSampler::~PeriodicSampler

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/periodic_sampler.h, строка 186 · prototype

```
absl::profiling_internal::PeriodicSampler::~PeriodicSampler()
```

Явное объявление · строки 186–186

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068381"></a>

## absl::profiling_internal::PeriodicSampler::period

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/periodic_sampler.h, строка 188 · function

```
int absl::profiling_internal::PeriodicSampler::period() const
```

Возвращает результат period_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–190

```
189 Возвращает period_.load(std::memory_order_relaxed)
```

<a id="sym-2068382"></a>

## absl::profiling_internal::PeriodicSampler::SetGlobalPeriod

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/periodic_sampler.h, строка 196 · function

```
void absl::profiling_internal::PeriodicSampler::SetGlobalPeriod(int period)
```

Передаёт управление period_.store с аргументами period, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 196–198

```
197 Вызывает period_.store(period, std::memory_order_relaxed)
```

<a id="sym-2068383"></a>

## absl::profiling_internal::PeriodicSampler::period_

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/periodic_sampler.h, строка 205 · prototype

```
std::atomic<int> absl::profiling_internal::PeriodicSampler::period_(default_period)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068384"></a>

## absl::profiling_internal::Sample::ABSL_GUARDED_BY

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/sample_recorder.h, строка 48 · prototype

```
T * dead absl::profiling_internal::Sample::ABSL_GUARDED_BY(init_mu)
```

[Одноимённые определения макроса](macros.md#macro-7)

<a id="sym-2068385"></a>

## absl::profiling_internal::SampleRecorder::SampleRecorder

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/sample_recorder.h, строка 59 · prototype

```
absl::profiling_internal::SampleRecorder::SampleRecorder()
```

[Разбор связанной реализации](symbols-2069.md#sym-2068397)

<a id="sym-2068386"></a>

## absl::profiling_internal::SampleRecorder::~SampleRecorder

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/sample_recorder.h, строка 60 · prototype

```
absl::profiling_internal::SampleRecorder::~SampleRecorder()
```

[Разбор связанной реализации](symbols-2069.md#sym-2068398)

<a id="sym-2068387"></a>

## absl::profiling_internal::SampleRecorder::Register

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/sample_recorder.h, строка 64 · prototype

```
T * absl::profiling_internal::SampleRecorder::Register(Targs &&...args)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068402)

Комментарий исходника

```
Registers for sampling.  Returns an opaque registration info.
```

<a id="sym-2068388"></a>

## absl::profiling_internal::SampleRecorder::Unregister

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/sample_recorder.h, строка 67 · prototype

```
void absl::profiling_internal::SampleRecorder::Unregister(T * sample)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068403)

Комментарий исходника

```
Unregisters the sample.
```

<a id="sym-2068389"></a>

## absl::profiling_internal::SampleRecorder::SetDisposeCallback

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/sample_recorder.h, строка 74 · prototype

```
DisposeCallback absl::profiling_internal::SampleRecorder::SetDisposeCallback(DisposeCallback f)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068396)

<a id="sym-2068390"></a>

## absl::profiling_internal::SampleRecorder::Iterate

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/sample_recorder.h, строка 78 · prototype

```
int64_t absl::profiling_internal::SampleRecorder::Iterate(const std::function<void (const T & stack)> & f)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068404)

Комментарий исходника

```
Iterates over all the registered `StackInfo`s.  Returning the number of
samples that have been dropped.
```

<a id="sym-2068391"></a>

## absl::profiling_internal::SampleRecorder::GetMaxSamples

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/sample_recorder.h, строка 80 · prototype

```
size_t absl::profiling_internal::SampleRecorder::GetMaxSamples() const
```

[Разбор связанной реализации](symbols-2069.md#sym-2068406)

<a id="sym-2068392"></a>

## absl::profiling_internal::SampleRecorder::SetMaxSamples

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/sample_recorder.h, строка 81 · prototype

```
void absl::profiling_internal::SampleRecorder::SetMaxSamples(size_t max)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068405)

<a id="sym-2068393"></a>

## absl::profiling_internal::SampleRecorder::PushNew

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/sample_recorder.h, строка 84 · prototype

```
void absl::profiling_internal::SampleRecorder::PushNew(T * sample)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068399)

<a id="sym-2068394"></a>

## absl::profiling_internal::SampleRecorder::PushDead

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/sample_recorder.h, строка 85 · prototype

```
void absl::profiling_internal::SampleRecorder::PushDead(T * sample)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068400)

<a id="sym-2068395"></a>

## absl::profiling_internal::SampleRecorder::PopDead

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/sample_recorder.h, строка 87 · prototype

```
T * absl::profiling_internal::SampleRecorder::PopDead(Targs...args)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068401)

<a id="sym-2068396"></a>

## absl::profiling_internal::SampleRecorder::SetDisposeCallback

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/sample_recorder.h, строка 126 · function

```
SampleRecorder<T>::DisposeCallback absl::profiling_internal::SampleRecorder::SetDisposeCallback(DisposeCallback f)
```

Возвращает результат dispose_.exchange с аргументами f, std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–128

```
127 Возвращает dispose_.exchange(f, std::memory_order_relaxed)
```

<a id="sym-2068397"></a>

## absl::profiling_internal::SampleRecorder::SampleRecorder

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/sample_recorder.h, строка 131 · function

```
absl::profiling_internal::SampleRecorder::SampleRecorder()
```

AST · строки 131–135

```
132 Инициализирует — : dropped_samples_(0), size_estimate_(0), all_(nullptr), dispose_(nullptr)
133 Объявляет — absl::MutexLock l(&graveyard_.init_mu);
134 Записывает в graveyard_.dead значение &graveyard_
```

<a id="sym-2068398"></a>

## absl::profiling_internal::SampleRecorder::~SampleRecorder

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/sample_recorder.h, строка 138 · function

```
absl::profiling_internal::SampleRecorder::~SampleRecorder()
```

AST · строки 138–145

```
139 Объявляет — T* s = all_.load(std::memory_order_acquire);
140 Цикл с условием — while (s != nullptr)
141   Объявляет — T* next = s->next;
142   Операция — delete s
143   Записывает в s значение next
```

<a id="sym-2068399"></a>

## absl::profiling_internal::SampleRecorder::PushNew

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/sample_recorder.h, строка 148 · function

```
void absl::profiling_internal::SampleRecorder::PushNew(T * sample)
```

AST · строки 148–154

```
149 Записывает в sample->next значение all_.load(std::memory_order_relaxed)
150 Цикл с условием — while (!all_.compare_exchange_weak(sample->next, sample, std::memory_order_release, std::memory_order_relaxed))
```

<a id="sym-2068400"></a>

## absl::profiling_internal::SampleRecorder::PushDead

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/sample_recorder.h, строка 157 · function

```
void absl::profiling_internal::SampleRecorder::PushDead(T * sample)
```

AST · строки 157–166

```
158 Если (auto* dispose = dispose_.load(std::memory_order_relaxed))
159   Вызывает dispose(*sample)
162 Объявляет — absl::MutexLock graveyard_lock(&graveyard_.init_mu);
163 Объявляет — absl::MutexLock sample_lock(&sample->init_mu);
164 Записывает в sample->dead значение graveyard_.dead
165 Записывает в graveyard_.dead значение sample
```

<a id="sym-2068401"></a>

## absl::profiling_internal::SampleRecorder::PopDead

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/sample_recorder.h, строка 170 · function

```
T * absl::profiling_internal::SampleRecorder::PopDead(Targs...args)
```

AST · строки 170–184

```
171 Объявляет — absl::MutexLock graveyard_lock(&graveyard_.init_mu);
176 Объявляет — T* sample = graveyard_.dead;
177 Если (sample == &graveyard_)
177   Возвращает nullptr
179 Объявляет — absl::MutexLock sample_lock(&sample->init_mu);
180 Записывает в graveyard_.dead значение sample->dead
181 Записывает в sample->dead значение nullptr
182 Вызывает sample->PrepareForSampling(std::forward<Targs>(args)...)
183 Возвращает sample
```

<a id="sym-2068402"></a>

## absl::profiling_internal::SampleRecorder::Register

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/sample_recorder.h, строка 188 · function

```
T * absl::profiling_internal::SampleRecorder::Register(Targs &&...args)
```

AST · строки 188–216

```
189 Объявляет — size_t size = size_estimate_.fetch_add(1, std::memory_order_relaxed);
190 Если (size > max_samples_.load(std::memory_order_relaxed))
191   Вызывает size_estimate_.fetch_sub(1, std::memory_order_relaxed)
192   Вызывает dropped_samples_.fetch_add(1, std::memory_order_relaxed)
193   Возвращает nullptr
196 Объявляет — T* sample = PopDead(args...);
197 Если (sample == nullptr)
199   Записывает в sample значение new T()
201   Объявляет — absl::MutexLock sample_lock(&sample->init_mu);
209   Вызывает sample->init_mu.ForgetDeadlockInfo()
210   Вызывает sample->PrepareForSampling(std::forward<Targs>(args)...)
212   Вызывает PushNew(sample)
215 Возвращает sample
```

<a id="sym-2068403"></a>

## absl::profiling_internal::SampleRecorder::Unregister

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/sample_recorder.h, строка 219 · function

```
void absl::profiling_internal::SampleRecorder::Unregister(T * sample)
```

AST · строки 219–222

```
220 Вызывает PushDead(sample)
221 Вызывает size_estimate_.fetch_sub(1, std::memory_order_relaxed)
```

<a id="sym-2068404"></a>

## absl::profiling_internal::SampleRecorder::Iterate

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/sample_recorder.h, строка 225 · function

```
int64_t absl::profiling_internal::SampleRecorder::Iterate(const std::function<void (const T & stack)> & f)
```

AST · строки 225–237

```
227 Объявляет — T* s = all_.load(std::memory_order_acquire);
228 Цикл с условием — while (s != nullptr)
229   Объявляет — absl::MutexLock l(&s->init_mu);
230   Если (s->dead == nullptr)
231     Вызывает f(*s)
233   Записывает в s значение s->next
236 Возвращает dropped_samples_.load(std::memory_order_relaxed)
```

<a id="sym-2068405"></a>

## absl::profiling_internal::SampleRecorder::SetMaxSamples

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/sample_recorder.h, строка 240 · function

```
void absl::profiling_internal::SampleRecorder::SetMaxSamples(size_t max)
```

Передаёт управление max_samples_.store с аргументами max, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 240–242

```
241 Вызывает max_samples_.store(max, std::memory_order_release)
```

<a id="sym-2068406"></a>

## absl::profiling_internal::SampleRecorder::GetMaxSamples

Source/ThirdParty/abseil/20240722.0/include/absl/profiling/internal/sample_recorder.h, строка 245 · function

```
size_t absl::profiling_internal::SampleRecorder::GetMaxSamples() const
```

Возвращает результат max_samples_.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–247

```
246 Возвращает max_samples_.load(std::memory_order_acquire)
```

<a id="sym-2068407"></a>

## absl::bernoulli_distribution::param_type::param_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/bernoulli_distribution.h, строка 43 · function

```
absl::bernoulli_distribution::param_type::param_type(double p=0.5)
```

AST · строки 43–45

```
43 Инициализирует — : prob_(p)
44 Вызывает assert(p >= 0.0 && p <= 1.0)
```

<a id="sym-2068408"></a>

## absl::bernoulli_distribution::param_type::p

Source/ThirdParty/abseil/20240722.0/include/absl/random/bernoulli_distribution.h, строка 47 · function

```
double absl::bernoulli_distribution::param_type::p() const
```

AST · строки 47–47

```
47 Возвращает prob_
```

<a id="sym-2068409"></a>

## absl::bernoulli_distribution::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/random/bernoulli_distribution.h, строка 49 · function

```
bool absl::bernoulli_distribution::operator ==(const param_type & p1,const param_type & p2)
```

AST · строки 49–51

```
50 Возвращает p1.p() == p2.p()
```

<a id="sym-2068410"></a>

## absl::bernoulli_distribution::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/random/bernoulli_distribution.h, строка 52 · function

```
bool absl::bernoulli_distribution::operator !=(const param_type & p1,const param_type & p2)
```

AST · строки 52–54

```
53 Возвращает p1.p() != p2.p()
```

<a id="sym-2068411"></a>

## absl::bernoulli_distribution::bernoulli_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/bernoulli_distribution.h, строка 60 · function

```
absl::bernoulli_distribution::bernoulli_distribution()
```

AST · строки 60–60

```
60 Инициализирует — : bernoulli_distribution(0.5)
60 Пустое тело функции.
```

<a id="sym-2068412"></a>

## absl::bernoulli_distribution::bernoulli_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/bernoulli_distribution.h, строка 62 · function

```
absl::bernoulli_distribution::bernoulli_distribution(double p)
```

AST · строки 62–62

```
62 Инициализирует — : param_(p)
62 Пустое тело функции.
```

<a id="sym-2068413"></a>

## absl::bernoulli_distribution::bernoulli_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/bernoulli_distribution.h, строка 64 · function

```
absl::bernoulli_distribution::bernoulli_distribution(param_type p)
```

AST · строки 64–64

```
64 Инициализирует — : param_(p)
64 Пустое тело функции.
```

<a id="sym-2068414"></a>

## absl::bernoulli_distribution::reset

Source/ThirdParty/abseil/20240722.0/include/absl/random/bernoulli_distribution.h, строка 67 · function

```
void absl::bernoulli_distribution::reset()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-2068415"></a>

## absl::bernoulli_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/bernoulli_distribution.h, строка 70 · function

```
bool absl::bernoulli_distribution::operator ()(URBG & g)
```

AST · строки 70–72

```
71 Возвращает Generate(param_.p(), g)
```

<a id="sym-2068416"></a>

## absl::bernoulli_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/bernoulli_distribution.h, строка 75 · function

```
bool absl::bernoulli_distribution::operator ()(URBG & g,const param_type & param)
```

AST · строки 75–78

```
77 Возвращает Generate(param.p(), g)
```

<a id="sym-2068417"></a>

## absl::bernoulli_distribution::param

Source/ThirdParty/abseil/20240722.0/include/absl/random/bernoulli_distribution.h, строка 80 · function

```
param_type absl::bernoulli_distribution::param() const
```

AST · строки 80–80

```
80 Возвращает param_
```

<a id="sym-2068418"></a>

## absl::bernoulli_distribution::param

Source/ThirdParty/abseil/20240722.0/include/absl/random/bernoulli_distribution.h, строка 81 · function

```
void absl::bernoulli_distribution::param(const param_type & param)
```

Выполняет присваивание param_ из param. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–81

```
81 Записывает в param_ значение param
```

<a id="sym-2068419"></a>

## absl::bernoulli_distribution::p

Source/ThirdParty/abseil/20240722.0/include/absl/random/bernoulli_distribution.h, строка 83 · function

```
double absl::bernoulli_distribution::p() const
```

Возвращает результат param_.p без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает param_.p()
```

<a id="sym-2068420"></a>

## absl::bernoulli_distribution::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/bernoulli_distribution.h, строка 85 · function

```
absl::bernoulli_distribution::result_type(min)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–85

```
85 Возвращает false
```

<a id="sym-2068421"></a>

## absl::bernoulli_distribution::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/bernoulli_distribution.h, строка 86 · function

```
absl::bernoulli_distribution::result_type(max)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–86

```
86 Возвращает true
```

<a id="sym-2068422"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/random/bernoulli_distribution.h, строка 88 · function

```
bool absl::operator ==(const bernoulli_distribution & d1,const bernoulli_distribution & d2)
```

Результат определяет оператор == для левого операнда d1.param_ и правого операнда d2.param_.

AST · строки 88–91

```
90 Возвращает d1.param_ == d2.param_
```

<a id="sym-2068423"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/random/bernoulli_distribution.h, строка 93 · function

```
bool absl::operator !=(const bernoulli_distribution & d1,const bernoulli_distribution & d2)
```

Результат определяет оператор != для левого операнда d1.param_ и правого операнда d2.param_.

AST · строки 93–96

```
95 Возвращает d1.param_ != d2.param_
```

<a id="sym-2068424"></a>

## absl::bernoulli_distribution::Generate

Source/ThirdParty/abseil/20240722.0/include/absl/random/bernoulli_distribution.h, строка 102 · prototype

```
bool absl::bernoulli_distribution::Generate(double p,URBG & g)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068427)

<a id="sym-2068425"></a>

## absl::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/random/bernoulli_distribution.h, строка 108 · function

```
std::basic_ostream<CharT,Traits> & absl::operator <<(std::basic_ostream<CharT,Traits> & os,const bernoulli_distribution & x)
```

Границы Ctags · строки 108–115

```
111 Объявляет — auto saver = random_internal::make_ostream_state_saver(os);
112 Вызывает os.precision(random_internal::stream_precision_helper<double>::kPrecision)
113 Операция — os << x.p()
114 Возвращает os
```

<a id="sym-2068426"></a>

## absl::operator >>

Source/ThirdParty/abseil/20240722.0/include/absl/random/bernoulli_distribution.h, строка 118 · function

```
std::basic_istream<CharT,Traits> & absl::operator >>(std::basic_istream<CharT,Traits> & is,bernoulli_distribution & x)
```

Границы Ctags · строки 118–127

```
121 Объявляет — auto saver = random_internal::make_istream_state_saver(is);
122 Объявляет — auto p = random_internal::read_floating_point<double>(is);
123 Если (!is.fail())
124   Вызывает x.param(bernoulli_distribution::param_type(p))
126 Возвращает is
```

<a id="sym-2068427"></a>

## absl::bernoulli_distribution::Generate

Source/ThirdParty/abseil/20240722.0/include/absl/random/bernoulli_distribution.h, строка 130 · function

```
bool absl::bernoulli_distribution::Generate(double p,URBG & g)
```

AST · строки 130–195

```
132 Объявляет — random_internal::FastUniformBits<uint32_t> fast_u32;
134 Цикл с условием — while (true)
150   Объявляет — const uint64_t c = static_cast<uint64_t>(static_cast<int64_t>(p * kP32));
151   Объявляет — const uint32_t v = fast_u32(g);
156   Если (ABSL_PREDICT_TRUE(v != c))
156     Возвращает v < c
162   Объявляет — const double q = static_cast<double>(c) / kP32;
180   Объявляет — const double left = p - q;
185   Объявляет — const double here = left * kP32;
192   Если (here == 0)
192     Возвращает false
193   Записывает в p значение here
```

<a id="sym-2068428"></a>

## absl::beta_distribution::param_type::param_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 57 · function

```
absl::beta_distribution::param_type::param_type(result_type alpha,result_type beta)
```

AST · строки 57–118

```
58 Инициализирует — : alpha_(alpha), beta_(beta)
59 Вызывает assert(alpha >= 0)
60 Вызывает assert(beta >= 0)
61 Вызывает assert(alpha <= (std::numeric_limits<result_type>::max)())
62 Вызывает assert(beta <= (std::numeric_limits<result_type>::max)())
63 Если (alpha == 0 || beta == 0)
64   Записывает в method_ значение DEGENERATE_SMALL
65   Записывает в x_ значение (alpha >= beta) ? 1 : 0
66   Завершает вызов без значения
69 Если (beta < alpha)
70   Записывает в inverted_ значение true
71   Записывает в a_ значение beta
72   Записывает в b_ значение alpha
73 Иначе
74   Записывает в inverted_ значение false
75   Записывает в a_ значение alpha
76   Записывает в b_ значение beta
78 Если (a_ <= 1 && b_ >= ThresholdForLargeA())
79   Записывает в method_ значение DEGENERATE_SMALL
80   Записывает в x_ значение inverted_ ? result_type(1) : result_type(0)
81   Завершает вызов без значения
86 Если ((b_ < 1.0 && a_ + b_ <= 1.2) || a_ <= ThresholdForSmallA())
89   Записывает в method_ значение JOEHNK
90   Записывает в a_ значение result_type(1) / alpha_
91   Записывает в b_ значение result_type(1) / beta_
92   Если (std::isinf(a_) || std::isinf(b_))
93     Записывает в method_ значение DEGENERATE_SMALL
94     Записывает в x_ значение inverted_ ? result_type(1) : result_type(0)
96   Завершает вызов без значения
98 Если (a_ >= ThresholdForLargeA())
99   Записывает в method_ значение DEGENERATE_LARGE
102   Объявляет — result_type r = a_ / b_;
103   Записывает в x_ значение (inverted_ ? result_type(1) : r) / (1 + r)
104   Завершает вызов без значения
106 Записывает в x_ значение a_ + b_
107 Записывает в log_x_ значение std::log(x_)
108 Если (a_ <= 1)
109   Записывает в method_ значение CHENG_BA
110   Записывает в y_ значение result_type(1) / a_
111   Записывает в gamma_ значение a_ + a_
112   Завершает вызов без значения
114 Записывает в method_ значение CHENG_BB
115 Объявляет — result_type r = (a_ - 1) / (b_ - 1);
116 Записывает в y_ значение std::sqrt((1 + r) / (b_ * r * 2 - r + 1))
117 Записывает в gamma_ значение a_ + result_type(1) / y_
```

<a id="sym-2068429"></a>

## absl::beta_distribution::param_type::alpha

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 120 · function

```
result_type absl::beta_distribution::param_type::alpha() const
```

AST · строки 120–120

```
120 Возвращает alpha_
```

<a id="sym-2068430"></a>

## absl::beta_distribution::param_type::beta

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 121 · function

```
result_type absl::beta_distribution::param_type::beta() const
```

AST · строки 121–121

```
121 Возвращает beta_
```

<a id="sym-2068431"></a>

## absl::beta_distribution::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 123 · function

```
bool absl::beta_distribution::operator ==(const param_type & a,const param_type & b)
```

AST · строки 123–125

```
124 Возвращает a.alpha_ == b.alpha_ && a.beta_ == b.beta_
```

<a id="sym-2068432"></a>

## absl::beta_distribution::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 127 · function

```
bool absl::beta_distribution::operator !=(const param_type & a,const param_type & b)
```

AST · строки 127–129

```
128 Возвращает !(a == b)
```

<a id="sym-2068433"></a>

## absl::beta_distribution::param_type::ThresholdForSmallA

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 145 · function

```
ABSL_RANDOM_INTERNAL_LOG_EXP_CONSTEXPR result_type absl::beta_distribution::param_type::ThresholdForSmallA()
```

AST · строки 145–148

```
146 Возвращает result_type(1) / std::log((std::numeric_limits<result_type>::max)())
```

<a id="sym-2068434"></a>

## absl::beta_distribution::param_type::ThresholdForLargeA

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 152 · function

```
ABSL_RANDOM_INTERNAL_LOG_EXP_CONSTEXPR result_type absl::beta_distribution::param_type::ThresholdForLargeA()
```

AST · строки 152–157

```
153 Возвращает std::exp( std::log((std::numeric_limits<result_type>::max)()) - std::log(std::log((std::numeric_limits<result_type>::max)())) - ThresholdPadding())
```

<a id="sym-2068435"></a>

## absl::beta_distribution::param_type::ThresholdPadding

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 163 · function

```
result_type absl::beta_distribution::param_type::ThresholdPadding()
```

AST · строки 163–163

```
163 Возвращает 0
```

<a id="sym-2068436"></a>

## absl::beta_distribution::beta_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 202 · function

```
absl::beta_distribution::beta_distribution()
```

AST · строки 202–202

```
202 Инициализирует — : beta_distribution(1)
202 Пустое тело функции.
```

<a id="sym-2068437"></a>

## absl::beta_distribution::beta_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 204 · function

```
absl::beta_distribution::beta_distribution(result_type alpha,result_type beta=1)
```

AST · строки 204–205

```
205 Инициализирует — : param_(alpha, beta)
205 Пустое тело функции.
```

<a id="sym-2068438"></a>

## absl::beta_distribution::beta_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 207 · function

```
absl::beta_distribution::beta_distribution(const param_type & p)
```

AST · строки 207–207

```
207 Инициализирует — : param_(p)
207 Пустое тело функции.
```

<a id="sym-2068439"></a>

## absl::beta_distribution::reset

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 209 · function

```
void absl::beta_distribution::reset()
```

AST · строки 209–209

```
209 Пустое тело функции.
```

<a id="sym-2068440"></a>

## absl::beta_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 213 · function

```
result_type absl::beta_distribution::operator ()(URBG & g)
```

AST · строки 213–215

```
214 Возвращает (*this)(g, param_)
```

<a id="sym-2068441"></a>

## absl::beta_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 218 · prototype

```
result_type absl::beta_distribution::operator ()(URBG & g,const param_type & p)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068456)

<a id="sym-2068442"></a>

## absl::beta_distribution::param

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 221 · function

```
param_type absl::beta_distribution::param() const
```

AST · строки 221–221

```
221 Возвращает param_
```

<a id="sym-2068443"></a>

## absl::beta_distribution::param

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 222 · function

```
void absl::beta_distribution::param(const param_type & p)
```

Выполняет присваивание param_ из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 222–222

```
222 Записывает в param_ значение p
```

<a id="sym-2068444"></a>

## absl::beta_distribution::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 224 · function

```
absl::beta_distribution::result_type(min)
```

AST · строки 224–224

```
224 Возвращает 0
```

<a id="sym-2068445"></a>

## absl::beta_distribution::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 225 · function

```
absl::beta_distribution::result_type(max)
```

AST · строки 225–225

```
225 Возвращает 1
```

<a id="sym-2068446"></a>

## absl::beta_distribution::alpha

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 227 · function

```
result_type absl::beta_distribution::alpha() const
```

Возвращает результат param_.alpha без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–227

```
227 Возвращает param_.alpha()
```

<a id="sym-2068447"></a>

## absl::beta_distribution::beta

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 228 · function

```
result_type absl::beta_distribution::beta() const
```

Возвращает результат param_.beta без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает param_.beta()
```

<a id="sym-2068448"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 230 · function

```
bool absl::operator ==(const beta_distribution & a,const beta_distribution & b)
```

Результат определяет оператор == для левого операнда a.param_ и правого операнда b.param_.

AST · строки 230–233

```
232 Возвращает a.param_ == b.param_
```

<a id="sym-2068449"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 234 · function

```
bool absl::operator !=(const beta_distribution & a,const beta_distribution & b)
```

Результат определяет оператор != для левого операнда a.param_ и правого операнда b.param_.

AST · строки 234–237

```
236 Возвращает a.param_ != b.param_
```

<a id="sym-2068450"></a>

## absl::beta_distribution::AlgorithmJoehnk

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 241 · prototype

```
result_type absl::beta_distribution::AlgorithmJoehnk(URBG & g,const param_type & p)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068454)

<a id="sym-2068451"></a>

## absl::beta_distribution::AlgorithmCheng

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 245 · prototype

```
result_type absl::beta_distribution::AlgorithmCheng(URBG & g,const param_type & p)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068455)

<a id="sym-2068452"></a>

## absl::beta_distribution::DegenerateCase

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 249 · function

```
result_type absl::beta_distribution::DegenerateCase(URBG & g,const param_type & p)
```

AST · строки 249–258

```
251 Если (p.method_ == param_type::DEGENERATE_SMALL && p.alpha_ == p.beta_)
253   Объявляет — random_internal::FastUniformBits<uint8_t> fast_u8;
254   Возвращает static_cast<result_type>((fast_u8(g) & 0x10) != 0)
257 Возвращает p.x_
```

<a id="sym-2068453"></a>

## absl::beta_distribution::param_type::ThresholdPadding

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 269 · function

```
long double absl::beta_distribution::param_type::ThresholdPadding()
```

Границы Ctags · строки 269–271

```
270 Возвращает 10
```

<a id="sym-2068454"></a>

## absl::beta_distribution::AlgorithmJoehnk

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 277 · function

```
beta_distribution<RealType>::result_type absl::beta_distribution::AlgorithmJoehnk(URBG & g,const param_type & p)
```

AST · строки 277–330

```
280 Объявляет — using random_internal::GeneratePositiveTag;
281 Объявляет — using random_internal::GenerateRealFromBits;
282 Операция — using real_type = absl::conditional_t<std::is_same<RealType, float>::value, float, double>;
289 Объявляет — result_type u, v, x, y, z;
290 Цикл — for (;;)
291   Записывает в u значение GenerateRealFromBits<real_type, GeneratePositiveTag, false>( fast_u64_(g))
293   Записывает в v значение GenerateRealFromBits<real_type, GeneratePositiveTag, false>( fast_u64_(g))
298   Если (!std::is_same<float, result_type>::value)
299     Записывает в x значение std::pow(u, p.a_)
300     Записывает в y значение std::pow(v, p.b_)
301     Записывает в z значение x + y
302     Если (z > 1)
304       Переходит к следующей итерации — continue;
306     Если (z > 0)
309       Возвращает x / z
316   Записывает в x значение std::log(u) * p.a_
317   Записывает в y значение std::log(v) * p.b_
318   Если (!std::isfinite(x) || !std::isfinite(y))
319     Переходит к следующей итерации — continue;
322   Записывает в z значение x > y ? (x + std::log(1 + std::exp(y - x))) : (y + std::log(1 + std::exp(x - y)))
325   Если (z > 0)
326     Переходит к следующей итерации — continue;
328   Возвращает std::exp(x - z)
```

<a id="sym-2068455"></a>

## absl::beta_distribution::AlgorithmCheng

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 335 · function

```
beta_distribution<RealType>::result_type absl::beta_distribution::AlgorithmCheng(URBG & g,const param_type & p)
```

AST · строки 335–377

```
338 Объявляет — using random_internal::GeneratePositiveTag;
339 Объявляет — using random_internal::GenerateRealFromBits;
340 Операция — using real_type = absl::conditional_t<std::is_same<RealType, float>::value, float, double>;
346 Объявляет — static constexpr result_type kLogFour = result_type(1.3862943611198906188344642429163531361);
348 Объявляет — static constexpr result_type kS = result_type(2.6094379124341003746007593332261876);
351 Объявляет — const bool use_algorithm_ba = (p.method_ == param_type::CHENG_BA);
352 Объявляет — result_type u1, u2, v, w, z, r, s, t, bw_inv, lhs;
353 Цикл — for (;;)
354   Записывает в u1 значение GenerateRealFromBits<real_type, GeneratePositiveTag, false>( fast_u64_(g))
356   Записывает в u2 значение GenerateRealFromBits<real_type, GeneratePositiveTag, false>( fast_u64_(g))
358   Записывает в v значение p.y_ * std::log(u1 / (1 - u1))
359   Записывает в w значение p.a_ * std::exp(v)
360   Записывает в bw_inv значение result_type(1) / (p.b_ + w)
361   Записывает в r значение p.gamma_ * v - kLogFour
362   Записывает в s значение p.a_ + r - w
363   Записывает в z значение u1 * u1 * u2
364   Если (!use_algorithm_ba && s + kS >= 5 * z)
365     Выходит из ближайшего цикла или switch — break;
367   Записывает в t значение std::log(z)
368   Если (!use_algorithm_ba && s >= t)
369     Выходит из ближайшего цикла или switch — break;
371   Записывает в lhs значение p.x_ * (p.log_x_ + std::log(bw_inv)) + r
372   Если (lhs >= t)
373     Выходит из ближайшего цикла или switch — break;
376 Возвращает p.inverted_ ? (1 - w * bw_inv) : w * bw_inv
```

<a id="sym-2068456"></a>

## absl::beta_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 382 · function

```
beta_distribution<RealType>::result_type absl::beta_distribution::operator ()(URBG & g,const param_type & p)
```

AST · строки 382–394

```
384 Выбор ветви — switch (p.method_)
385   Ветка param_type::JOEHNK
386     Возвращает AlgorithmJoehnk(g, p)
387   Ветка param_type::CHENG_BA
388     Операция — ABSL_FALLTHROUGH_INTENDED
389   Ветка param_type::CHENG_BB
390     Возвращает AlgorithmCheng(g, p)
391   Ветка default
392     Возвращает DegenerateCase(g, p)
```

<a id="sym-2068457"></a>

## absl::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 397 · function

```
std::basic_ostream<CharT,Traits> & absl::operator <<(std::basic_ostream<CharT,Traits> & os,const beta_distribution<RealType> & x)
```

Границы Ctags · строки 397–404

```
400 Объявляет — auto saver = random_internal::make_ostream_state_saver(os);
401 Вызывает os.precision(random_internal::stream_precision_helper<RealType>::kPrecision)
402 Операция — os << x.alpha() << os.fill() << x.beta()
403 Возвращает os
```

<a id="sym-2068458"></a>

## absl::operator >>

Source/ThirdParty/abseil/20240722.0/include/absl/random/beta_distribution.h, строка 407 · function

```
std::basic_istream<CharT,Traits> & absl::operator >>(std::basic_istream<CharT,Traits> & is,beta_distribution<RealType> & x)
```

Границы Ctags · строки 407–422

```
410 Операция — using result_type = typename beta_distribution<RealType>::result_type;
411 Операция — using param_type = typename beta_distribution<RealType>::param_type;
412 Объявляет — result_type alpha, beta;
414 Объявляет — auto saver = random_internal::make_istream_state_saver(is);
415 Записывает в alpha значение random_internal::read_floating_point<result_type>(is)
416 Если (is.fail())
416   Возвращает is
417 Записывает в beta значение random_internal::read_floating_point<result_type>(is)
418 Если (!is.fail())
419   Вызывает x.param(param_type(alpha, beta))
421 Возвращает is
```

<a id="sym-2068459"></a>

## absl::BitGenRef::BitGenRef

Source/ThirdParty/abseil/20240722.0/include/absl/random/bit_gen_ref.h, строка 109 · prototype

```
absl::BitGenRef::BitGenRef(const BitGenRef &)
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068460"></a>

## absl::BitGenRef::BitGenRef

Source/ThirdParty/abseil/20240722.0/include/absl/random/bit_gen_ref.h, строка 110 · prototype

```
absl::BitGenRef::BitGenRef(BitGenRef &&)
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068461"></a>

## absl::BitGenRef::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/random/bit_gen_ref.h, строка 111 · prototype

```
BitGenRef & absl::BitGenRef::operator =(const BitGenRef &)
```

Явное объявление · строки 111–111

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2068462"></a>

## absl::BitGenRef::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/random/bit_gen_ref.h, строка 112 · prototype

```
BitGenRef & absl::BitGenRef::operator =(BitGenRef &&)
```

Явное объявление · строки 112–112

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2068463"></a>

## absl::BitGenRef::BitGenRef

Source/ThirdParty/abseil/20240722.0/include/absl/random/bit_gen_ref.h, строка 119 · function

```
absl::BitGenRef::BitGenRef(URBGRef && gen ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

Границы Ctags · строки 119–122

```
122 Пустое тело функции.
```

<a id="sym-2068464"></a>

## absl::BitGenRef::BitGenRef

Source/ThirdParty/abseil/20240722.0/include/absl/random/bit_gen_ref.h, строка 128 · function

```
absl::BitGenRef::BitGenRef(URBGRef && gen ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

Границы Ctags · строки 128–131

```
131 Пустое тело функции.
```

<a id="sym-2068465"></a>

## absl::BitGenRef::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/bit_gen_ref.h, строка 135 · function

```
absl::BitGenRef::result_type(min)
```

AST · строки 135–137

```
136 Возвращает (std::numeric_limits<result_type>::min)()
```

<a id="sym-2068466"></a>

## absl::BitGenRef::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/bit_gen_ref.h, строка 139 · function

```
absl::BitGenRef::result_type(max)
```

AST · строки 139–141

```
140 Возвращает (std::numeric_limits<result_type>::max)()
```

<a id="sym-2068467"></a>

## absl::BitGenRef::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/bit_gen_ref.h, строка 143 · function

```
result_type absl::BitGenRef::operator ()()
```

Возвращает результат generate_impl_fn_ с аргументами t_erased_gen_ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает generate_impl_fn_(t_erased_gen_ptr_)
```

<a id="sym-2068468"></a>

## absl::BitGenRef::ImplFn

Source/ThirdParty/abseil/20240722.0/include/absl/random/bit_gen_ref.h, строка 151 · function

```
result_type absl::BitGenRef::ImplFn(uintptr_t ptr)
```

AST · строки 151–156

```
154 Объявляет — absl::random_internal::FastUniformBits<result_type> fast_uniform_bits;
155 Возвращает fast_uniform_bits(*reinterpret_cast<URBG*>(ptr))
```

<a id="sym-2068469"></a>

## absl::BitGenRef::MockCall

Source/ThirdParty/abseil/20240722.0/include/absl/random/bit_gen_ref.h, строка 160 · function

```
bool absl::BitGenRef::MockCall(uintptr_t gen_ptr,base_internal::FastTypeIdType type,void * result,void * arg_tuple)
```

AST · строки 160–164

```
162 Возвращает reinterpret_cast<URBG*>(gen_ptr)->InvokeMock(type, result, arg_tuple)
```

<a id="sym-2068470"></a>

## absl::BitGenRef::NotAMock

Source/ThirdParty/abseil/20240722.0/include/absl/random/bit_gen_ref.h, строка 165 · function

```
bool absl::BitGenRef::NotAMock(uintptr_t,base_internal::FastTypeIdType,void *,void *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 165–167

```
166 Возвращает false
```

<a id="sym-2068471"></a>

## absl::BitGenRef::InvokeMock

Source/ThirdParty/abseil/20240722.0/include/absl/random/bit_gen_ref.h, строка 169 · function

```
bool absl::BitGenRef::InvokeMock(base_internal::FastTypeIdType type,void * args_tuple,void * result)
```

AST · строки 169–173

```
171 Если (mock_call_ == NotAMock)
171   Возвращает false
172 Возвращает mock_call_(t_erased_gen_ptr_, type, args_tuple, result)
```

<a id="sym-2068472"></a>

## absl::discrete_distribution::param_type::param_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 60 · function

```
absl::discrete_distribution::param_type::param_type()
```

Передаёт управление init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–60

```
60 Вызывает init()
```

<a id="sym-2068473"></a>

## absl::discrete_distribution::param_type::param_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 63 · function

```
absl::discrete_distribution::param_type::param_type(InputIterator begin,InputIterator end)
```

AST · строки 63–66

```
64 Инициализирует — : p_(begin, end)
65 Вызывает init()
```

<a id="sym-2068474"></a>

## absl::discrete_distribution::param_type::param_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 68 · function

```
absl::discrete_distribution::param_type::param_type(std::initializer_list<double> weights)
```

AST · строки 68–70

```
68 Инициализирует — : p_(weights)
69 Вызывает init()
```

<a id="sym-2068475"></a>

## absl::discrete_distribution::param_type::param_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 73 · function

```
absl::discrete_distribution::param_type::param_type(size_t nw,double xmin,double xmax,UnaryOperation fw)
```

AST · строки 73–85

```
75 Если (nw > 0)
76   Вызывает p_.reserve(nw)
77   Объявляет — double delta = (xmax - xmin) / static_cast<double>(nw);
78   Вызывает assert(delta > 0)
79   Объявляет — double t = delta * 0.5;
80   Цикл — for (size_t i = 0; i < nw; ++i)
81     Вызывает p_.push_back(fw(xmin + i * delta + t))
84 Вызывает init()
```

<a id="sym-2068476"></a>

## absl::discrete_distribution::param_type::probabilities

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 87 · function

```
const std::vector<double> & absl::discrete_distribution::param_type::probabilities() const
```

Границы Ctags · строки 87–87

```
87 Возвращает p_
```

<a id="sym-2068477"></a>

## absl::discrete_distribution::param_type::n

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 88 · function

```
size_t absl::discrete_distribution::param_type::n() const
```

AST · строки 88–88

```
88 Возвращает p_.size() - 1
```

<a id="sym-2068478"></a>

## absl::discrete_distribution::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 90 · function

```
bool absl::discrete_distribution::operator ==(const param_type & a,const param_type & b)
```

AST · строки 90–92

```
91 Возвращает a.probabilities() == b.probabilities()
```

<a id="sym-2068479"></a>

## absl::discrete_distribution::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 94 · function

```
bool absl::discrete_distribution::operator !=(const param_type & a,const param_type & b)
```

AST · строки 94–96

```
95 Возвращает !(a == b)
```

<a id="sym-2068480"></a>

## absl::discrete_distribution::param_type::init

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 101 · prototype

```
void absl::discrete_distribution::param_type::init()
```

[Разбор связанной реализации](symbols-2069.md#sym-2068497)

<a id="sym-2068481"></a>

## absl::discrete_distribution::discrete_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 111 · function

```
absl::discrete_distribution::discrete_distribution()
```

AST · строки 111–111

```
111 Инициализирует — : param_()
111 Пустое тело функции.
```

<a id="sym-2068482"></a>

## absl::discrete_distribution::discrete_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 113 · function

```
absl::discrete_distribution::discrete_distribution(const param_type & p)
```

AST · строки 113–113

```
113 Инициализирует — : param_(p)
113 Пустое тело функции.
```

<a id="sym-2068483"></a>

## absl::discrete_distribution::discrete_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 116 · function

```
absl::discrete_distribution::discrete_distribution(InputIterator begin,InputIterator end)
```

AST · строки 116–117

```
117 Инициализирует — : param_(begin, end)
117 Пустое тело функции.
```

<a id="sym-2068484"></a>

## absl::discrete_distribution::discrete_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 119 · function

```
absl::discrete_distribution::discrete_distribution(std::initializer_list<double> weights)
```

AST · строки 119–120

```
120 Инициализирует — : param_(weights)
120 Пустое тело функции.
```

<a id="sym-2068485"></a>

## absl::discrete_distribution::discrete_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 123 · function

```
absl::discrete_distribution::discrete_distribution(size_t nw,double xmin,double xmax,UnaryOperation fw)
```

AST · строки 123–125

```
125 Инициализирует — : param_(nw, xmin, xmax, std::move(fw))
125 Пустое тело функции.
```

<a id="sym-2068486"></a>

## absl::discrete_distribution::reset

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 127 · function

```
void absl::discrete_distribution::reset()
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-2068487"></a>

## absl::discrete_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 131 · function

```
result_type absl::discrete_distribution::operator ()(URBG & g)
```

AST · строки 131–133

```
132 Возвращает (*this)(g, param_)
```

<a id="sym-2068488"></a>

## absl::discrete_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 136 · prototype

```
result_type absl::discrete_distribution::operator ()(URBG & g,const param_type & p)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068498)

<a id="sym-2068489"></a>

## absl::discrete_distribution::param

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 139 · function

```
const param_type & absl::discrete_distribution::param() const
```

Границы Ctags · строки 139–139

```
139 Возвращает param_
```

<a id="sym-2068490"></a>

## absl::discrete_distribution::param

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 140 · function

```
void absl::discrete_distribution::param(const param_type & p)
```

Выполняет присваивание param_ из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–140

```
140 Записывает в param_ значение p
```

<a id="sym-2068491"></a>

## absl::discrete_distribution::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 142 · function

```
absl::discrete_distribution::result_type(min)
```

AST · строки 142–142

```
142 Возвращает 0
```

<a id="sym-2068492"></a>

## absl::discrete_distribution::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 143 · function

```
absl::discrete_distribution::result_type(max)
```

AST · строки 143–145

```
144 Возвращает static_cast<result_type>(param_.n())
```

<a id="sym-2068493"></a>

## absl::discrete_distribution::probabilities

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 149 · function

```
const std::vector<double> & absl::discrete_distribution::probabilities() const
```

Возвращает результат param_.probabilities без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 149–151

```
150 Возвращает param_.probabilities()
```

<a id="sym-2068494"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 153 · function

```
bool absl::operator ==(const discrete_distribution & a,const discrete_distribution & b)
```

Результат определяет оператор == для левого операнда a.param_ и правого операнда b.param_.

AST · строки 153–156

```
155 Возвращает a.param_ == b.param_
```

<a id="sym-2068495"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 157 · function

```
bool absl::operator !=(const discrete_distribution & a,const discrete_distribution & b)
```

Результат определяет оператор != для левого операнда a.param_ и правого операнда b.param_.

AST · строки 157–160

```
159 Возвращает a.param_ != b.param_
```

<a id="sym-2068496"></a>

## absl::random_internal::InitDiscreteDistribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 177 · prototype

```
std::vector<std::pair<double,size_t>> absl::random_internal::InitDiscreteDistribution(std::vector<double> * probabilities)
```

Комментарий исходника

```
Using the vector `*probabilities`, whose values are the weights or
probabilities of an element being selected, constructs the proportional
probabilities used by the discrete distribution.  `*probabilities` will be
scaled, if necessary, so that its entries sum to a value sufficiently close
to 1.0.
```

<a id="sym-2068497"></a>

## absl::discrete_distribution::param_type::init

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 183 · function

```
void absl::discrete_distribution::param_type::init()
```

Границы Ctags · строки 183–191

```
184 Если (p_.empty())
185   Вызывает p_.push_back(1.0)
186   Вызывает q_.emplace_back(1.0, 0)
187 Иначе
188   Вызывает assert(n() <= (std::numeric_limits<IntType>::max)())
189   Записывает в q_ значение random_internal::InitDiscreteDistribution(&p_)
```

<a id="sym-2068498"></a>

## absl::discrete_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 196 · function

```
discrete_distribution<IntType>::result_type absl::discrete_distribution::operator ()(URBG & g,const param_type & p)
```

AST · строки 196–203

```
199 Объявляет — const auto idx = absl::uniform_int_distribution<result_type>(0, p.n())(g);
200 Объявляет — const auto& q = p.q_[idx];
201 Объявляет — const bool selected = absl::bernoulli_distribution(q.first)(g);
202 Возвращает selected ? idx : static_cast<result_type>(q.second)
```

<a id="sym-2068499"></a>

## absl::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 206 · function

```
std::basic_ostream<CharT,Traits> & absl::operator <<(std::basic_ostream<CharT,Traits> & os,const discrete_distribution<IntType> & x)
```

Границы Ctags · строки 206–218

```
209 Объявляет — auto saver = random_internal::make_ostream_state_saver(os);
210 Объявляет — const auto& probabilities = x.param().probabilities();
211 Операция — os << probabilities.size()
213 Вызывает os.precision(random_internal::stream_precision_helper<double>::kPrecision)
214 Перебор — for (const auto& p : probabilities)
215   Операция — os << os.fill() << p
217 Возвращает os
```

<a id="sym-2068500"></a>

## absl::operator >>

Source/ThirdParty/abseil/20240722.0/include/absl/random/discrete_distribution.h, строка 221 · function

```
std::basic_istream<CharT,Traits> & absl::operator >>(std::basic_istream<CharT,Traits> & is,discrete_distribution<IntType> & x)
```

Границы Ctags · строки 221–242

```
224 Операция — using param_type = typename discrete_distribution<IntType>::param_type;
225 Объявляет — auto saver = random_internal::make_istream_state_saver(is);
227 Объявляет — size_t n;
228 Объявляет — std::vector<double> p;
230 Операция — is >> n
231 Если (is.fail())
231   Возвращает is
232 Если (n > 0)
233   Вызывает p.reserve(n)
234   Цикл — for (IntType i = 0; i < n && !is.fail(); ++i)
235     Объявляет — auto tmp = random_internal::read_floating_point<double>(is);
236     Если (is.fail())
236       Возвращает is
237     Вызывает p.push_back(tmp)
240 Вызывает x.param(param_type(p.begin(), p.end()))
241 Возвращает is
```

<a id="sym-2068501"></a>

## absl::Uniform

Source/ThirdParty/abseil/20240722.0/include/absl/random/distributions.h, строка 123 · function

```
absl::enable_if_t<!std::is_same<R,void>::value,R> absl::Uniform(TagType tag,URBG && urbg,R lo,R hi)
```

AST · строки 123–135

```
126 Операция — using gen_t = absl::decay_t<URBG>;
127 Операция — using distribution_t = random_internal::UniformDistributionWrapper<R>;
129 Объявляет — auto a = random_internal::uniform_lower_bound(tag, lo, hi);
130 Объявляет — auto b = random_internal::uniform_upper_bound(tag, lo, hi);
131 Если (!random_internal::is_uniform_range_valid(a, b))
131   Возвращает lo
133 Возвращает random_internal::DistributionCaller<gen_t>::template Call< distribution_t>(&urbg, tag, lo, hi)
```

<a id="sym-2068502"></a>

## absl::Uniform

Source/ThirdParty/abseil/20240722.0/include/absl/random/distributions.h, строка 143 · function

```
absl::enable_if_t<!std::is_same<R,void>::value,R> absl::Uniform(URBG && urbg,R lo,R hi)
```

AST · строки 143–155

```
145 Операция — using gen_t = absl::decay_t<URBG>;
146 Операция — using distribution_t = random_internal::UniformDistributionWrapper<R>;
147 Объявляет — constexpr auto tag = absl::IntervalClosedOpen;
149 Объявляет — auto a = random_internal::uniform_lower_bound(tag, lo, hi);
150 Объявляет — auto b = random_internal::uniform_upper_bound(tag, lo, hi);
151 Если (!random_internal::is_uniform_range_valid(a, b))
151   Возвращает lo
153 Возвращает random_internal::DistributionCaller<gen_t>::template Call< distribution_t>(&urbg, lo, hi)
```

<a id="sym-2068503"></a>

## absl::Uniform

Source/ThirdParty/abseil/20240722.0/include/absl/random/distributions.h, строка 166 · function

```
absl::enable_if_t<std::is_same<R,void>::value,random_internal::uniform_inferred_return_t<A,B>> absl::Uniform(TagType tag,URBG && urbg,A lo,B hi)
```

AST · строки 166–180

```
169 Операция — using gen_t = absl::decay_t<URBG>;
170 Операция — using return_t = typename random_internal::uniform_inferred_return_t<A, B>;
171 Операция — using distribution_t = random_internal::UniformDistributionWrapper<return_t>;
173 Объявляет — auto a = random_internal::uniform_lower_bound<return_t>(tag, lo, hi);
174 Объявляет — auto b = random_internal::uniform_upper_bound<return_t>(tag, lo, hi);
175 Если (!random_internal::is_uniform_range_valid(a, b))
175   Возвращает lo
177 Возвращает random_internal::DistributionCaller<gen_t>::template Call< distribution_t>(&urbg, tag, static_cast<return_t>(lo), static_cast<return_t>(hi))
```

<a id="sym-2068504"></a>

## absl::Uniform

Source/ThirdParty/abseil/20240722.0/include/absl/random/distributions.h, строка 190 · function

```
absl::enable_if_t<std::is_same<R,void>::value,random_internal::uniform_inferred_return_t<A,B>> absl::Uniform(URBG && urbg,A lo,B hi)
```

AST · строки 190–204

```
192 Операция — using gen_t = absl::decay_t<URBG>;
193 Операция — using return_t = typename random_internal::uniform_inferred_return_t<A, B>;
194 Операция — using distribution_t = random_internal::UniformDistributionWrapper<return_t>;
196 Объявляет — constexpr auto tag = absl::IntervalClosedOpen;
197 Объявляет — auto a = random_internal::uniform_lower_bound<return_t>(tag, lo, hi);
198 Объявляет — auto b = random_internal::uniform_upper_bound<return_t>(tag, lo, hi);
199 Если (!random_internal::is_uniform_range_valid(a, b))
199   Возвращает lo
201 Возвращает random_internal::DistributionCaller<gen_t>::template Call< distribution_t>(&urbg, static_cast<return_t>(lo), static_cast<return_t>(hi))
```

<a id="sym-2068505"></a>

## absl::Uniform

Source/ThirdParty/abseil/20240722.0/include/absl/random/distributions.h, строка 212 · function

```
absl::enable_if_t<!std::numeric_limits<R>::is_signed,R> absl::Uniform(URBG && urbg)
```

AST · строки 212–218

```
213 Операция — using gen_t = absl::decay_t<URBG>;
214 Операция — using distribution_t = random_internal::UniformDistributionWrapper<R>;
216 Возвращает random_internal::DistributionCaller<gen_t>::template Call< distribution_t>(&urbg)
```

<a id="sym-2068506"></a>

## absl::Bernoulli

Source/ThirdParty/abseil/20240722.0/include/absl/random/distributions.h, строка 241 · function

```
bool absl::Bernoulli(URBG && urbg,double p)
```

AST · строки 241–248

```
243 Операция — using gen_t = absl::decay_t<URBG>;
244 Операция — using distribution_t = absl::bernoulli_distribution;
246 Возвращает random_internal::DistributionCaller<gen_t>::template Call< distribution_t>(&urbg, p)
```

<a id="sym-2068507"></a>

## absl::Beta

Source/ThirdParty/abseil/20240722.0/include/absl/random/distributions.h, строка 268 · function

```
RealType absl::Beta(URBG && urbg,RealType alpha,RealType beta)
```

AST · строки 268–280

```
270 Операция — static_assert( std::is_floating_point<RealType>::value, "Template-argument 'RealType' must be a floating-point type, in " "absl::Beta<RealType, URBG>(...)");
275 Операция — using gen_t = absl::decay_t<URBG>;
276 Операция — using distribution_t = typename absl::beta_distribution<RealType>;
278 Возвращает random_internal::DistributionCaller<gen_t>::template Call< distribution_t>(&urbg, alpha, beta)
```

<a id="sym-2068508"></a>

## absl::Exponential

Source/ThirdParty/abseil/20240722.0/include/absl/random/distributions.h, строка 300 · function

```
RealType absl::Exponential(URBG && urbg,RealType lambda=1)
```

AST · строки 300–312

```
302 Операция — static_assert( std::is_floating_point<RealType>::value, "Template-argument 'RealType' must be a floating-point type, in " "absl::Exponential<RealType, URBG>(...)");
307 Операция — using gen_t = absl::decay_t<URBG>;
308 Операция — using distribution_t = typename absl::exponential_distribution<RealType>;
310 Возвращает random_internal::DistributionCaller<gen_t>::template Call< distribution_t>(&urbg, lambda)
```

<a id="sym-2068509"></a>

## absl::Gaussian

Source/ThirdParty/abseil/20240722.0/include/absl/random/distributions.h, строка 331 · function

```
RealType absl::Gaussian(URBG && urbg,RealType mean=0,RealType stddev=1)
```

AST · строки 331–343

```
333 Операция — static_assert( std::is_floating_point<RealType>::value, "Template-argument 'RealType' must be a floating-point type, in " "absl::Gaussian<RealType, URBG>(...)");
338 Операция — using gen_t = absl::decay_t<URBG>;
339 Операция — using distribution_t = typename absl::gaussian_distribution<RealType>;
341 Возвращает random_internal::DistributionCaller<gen_t>::template Call< distribution_t>(&urbg, mean, stddev)
```

<a id="sym-2068510"></a>

## absl::LogUniform

Source/ThirdParty/abseil/20240722.0/include/absl/random/distributions.h, строка 374 · function

```
IntType absl::LogUniform(URBG && urbg,IntType lo,IntType hi,IntType base=2)
```

AST · строки 374–385

```
376 Операция — static_assert(random_internal::IsIntegral<IntType>::value, "Template-argument 'IntType' must be an integral type, in " "absl::LogUniform<IntType, URBG>(...)");
380 Операция — using gen_t = absl::decay_t<URBG>;
381 Операция — using distribution_t = typename absl::log_uniform_int_distribution<IntType>;
383 Возвращает random_internal::DistributionCaller<gen_t>::template Call< distribution_t>(&urbg, lo, hi, base)
```

<a id="sym-2068511"></a>

## absl::Poisson

Source/ThirdParty/abseil/20240722.0/include/absl/random/distributions.h, строка 404 · function

```
IntType absl::Poisson(URBG && urbg,double mean=1.0)
```

AST · строки 404–415

```
406 Операция — static_assert(random_internal::IsIntegral<IntType>::value, "Template-argument 'IntType' must be an integral type, in " "absl::Poisson<IntType, URBG>(...)");
410 Операция — using gen_t = absl::decay_t<URBG>;
411 Операция — using distribution_t = typename absl::poisson_distribution<IntType>;
413 Возвращает random_internal::DistributionCaller<gen_t>::template Call< distribution_t>(&urbg, mean)
```

<a id="sym-2068512"></a>

## absl::Zipf

Source/ThirdParty/abseil/20240722.0/include/absl/random/distributions.h, строка 435 · function

```
IntType absl::Zipf(URBG && urbg,IntType hi=(std::numeric_limits<IntType>::max)(),double q=2.0,double v=1.0)
```

AST · строки 435–447

```
438 Операция — static_assert(random_internal::IsIntegral<IntType>::value, "Template-argument 'IntType' must be an integral type, in " "absl::Zipf<IntType, URBG>(...)");
442 Операция — using gen_t = absl::decay_t<URBG>;
443 Операция — using distribution_t = typename absl::zipf_distribution<IntType>;
445 Возвращает random_internal::DistributionCaller<gen_t>::template Call< distribution_t>(&urbg, hi, q, v)
```

<a id="sym-2068513"></a>

## absl::exponential_distribution::param_type::param_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/exponential_distribution.h, строка 44 · function

```
absl::exponential_distribution::param_type::param_type(result_type lambda=1)
```

AST · строки 44–47

```
44 Инициализирует — : lambda_(lambda)
45 Вызывает assert(lambda > 0)
46 Записывает в neg_inv_lambda_ значение -result_type(1) / lambda_
```

<a id="sym-2068514"></a>

## absl::exponential_distribution::param_type::lambda

Source/ThirdParty/abseil/20240722.0/include/absl/random/exponential_distribution.h, строка 49 · function

```
result_type absl::exponential_distribution::param_type::lambda() const
```

AST · строки 49–49

```
49 Возвращает lambda_
```

<a id="sym-2068515"></a>

## absl::exponential_distribution::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/random/exponential_distribution.h, строка 51 · function

```
bool absl::exponential_distribution::operator ==(const param_type & a,const param_type & b)
```

Результат определяет оператор == для левого операнда a.lambda_ и правого операнда b.lambda_.

AST · строки 51–53

```
52 Возвращает a.lambda_ == b.lambda_
```

<a id="sym-2068516"></a>

## absl::exponential_distribution::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/random/exponential_distribution.h, строка 55 · function

```
bool absl::exponential_distribution::operator !=(const param_type & a,const param_type & b)
```

AST · строки 55–57

```
56 Возвращает !(a == b)
```

<a id="sym-2068517"></a>

## absl::exponential_distribution::exponential_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/exponential_distribution.h, строка 71 · function

```
absl::exponential_distribution::exponential_distribution()
```

AST · строки 71–71

```
71 Инициализирует — : exponential_distribution(1)
71 Пустое тело функции.
```

<a id="sym-2068518"></a>

## absl::exponential_distribution::exponential_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/exponential_distribution.h, строка 73 · function

```
absl::exponential_distribution::exponential_distribution(result_type lambda)
```

AST · строки 73–73

```
73 Инициализирует — : param_(lambda)
73 Пустое тело функции.
```

<a id="sym-2068519"></a>

## absl::exponential_distribution::exponential_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/exponential_distribution.h, строка 75 · function

```
absl::exponential_distribution::exponential_distribution(const param_type & p)
```

AST · строки 75–75

```
75 Инициализирует — : param_(p)
75 Пустое тело функции.
```

<a id="sym-2068520"></a>

## absl::exponential_distribution::reset

Source/ThirdParty/abseil/20240722.0/include/absl/random/exponential_distribution.h, строка 77 · function

```
void absl::exponential_distribution::reset()
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-2068521"></a>

## absl::exponential_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/exponential_distribution.h, строка 81 · function

```
result_type absl::exponential_distribution::operator ()(URBG & g)
```

AST · строки 81–83

```
82 Возвращает (*this)(g, param_)
```

<a id="sym-2068522"></a>

## absl::exponential_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/exponential_distribution.h, строка 86 · prototype

```
result_type absl::exponential_distribution::operator ()(URBG & g,const param_type & p)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068530)

<a id="sym-2068523"></a>

## absl::exponential_distribution::param

Source/ThirdParty/abseil/20240722.0/include/absl/random/exponential_distribution.h, строка 89 · function

```
param_type absl::exponential_distribution::param() const
```

AST · строки 89–89

```
89 Возвращает param_
```

<a id="sym-2068524"></a>

## absl::exponential_distribution::param

Source/ThirdParty/abseil/20240722.0/include/absl/random/exponential_distribution.h, строка 90 · function

```
void absl::exponential_distribution::param(const param_type & p)
```

Выполняет присваивание param_ из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–90

```
90 Записывает в param_ значение p
```

<a id="sym-2068525"></a>

## absl::exponential_distribution::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/exponential_distribution.h, строка 92 · function

```
absl::exponential_distribution::result_type(min)
```

AST · строки 92–92

```
92 Возвращает 0
```

<a id="sym-2068526"></a>

## absl::exponential_distribution::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/exponential_distribution.h, строка 93 · function

```
absl::exponential_distribution::result_type(max)
```

AST · строки 93–95

```
94 Возвращает std::numeric_limits<result_type>::infinity()
```

<a id="sym-2068527"></a>

## absl::exponential_distribution::lambda

Source/ThirdParty/abseil/20240722.0/include/absl/random/exponential_distribution.h, строка 97 · function

```
result_type absl::exponential_distribution::lambda() const
```

Возвращает результат param_.lambda без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает param_.lambda()
```

<a id="sym-2068528"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/random/exponential_distribution.h, строка 99 · function

```
bool absl::operator ==(const exponential_distribution & a,const exponential_distribution & b)
```

Результат определяет оператор == для левого операнда a.param_ и правого операнда b.param_.

AST · строки 99–102

```
101 Возвращает a.param_ == b.param_
```

<a id="sym-2068529"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/random/exponential_distribution.h, строка 103 · function

```
bool absl::operator !=(const exponential_distribution & a,const exponential_distribution & b)
```

Результат определяет оператор != для левого операнда a.param_ и правого операнда b.param_.

AST · строки 103–106

```
105 Возвращает a.param_ != b.param_
```

<a id="sym-2068530"></a>

## absl::exponential_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/exponential_distribution.h, строка 120 · function

```
exponential_distribution<RealType>::result_type absl::exponential_distribution::operator ()(URBG & g,const param_type & p)
```

AST · строки 120–134

```
123 Объявляет — using random_internal::GenerateNegativeTag;
124 Объявляет — using random_internal::GenerateRealFromBits;
125 Операция — using real_type = absl::conditional_t<std::is_same<RealType, float>::value, float, double>;
128 Объявляет — const result_type u = GenerateRealFromBits<real_type, GenerateNegativeTag, false>(fast_u64_(g));
133 Возвращает p.neg_inv_lambda_ * std::log1p(u)
```

<a id="sym-2068531"></a>

## absl::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/random/exponential_distribution.h, строка 137 · function

```
std::basic_ostream<CharT,Traits> & absl::operator <<(std::basic_ostream<CharT,Traits> & os,const exponential_distribution<RealType> & x)
```

Границы Ctags · строки 137–144

```
140 Объявляет — auto saver = random_internal::make_ostream_state_saver(os);
141 Вызывает os.precision(random_internal::stream_precision_helper<RealType>::kPrecision)
142 Операция — os << x.lambda()
143 Возвращает os
```

<a id="sym-2068532"></a>

## absl::operator >>

Source/ThirdParty/abseil/20240722.0/include/absl/random/exponential_distribution.h, строка 147 · function

```
std::basic_istream<CharT,Traits> & absl::operator >>(std::basic_istream<CharT,Traits> & is,exponential_distribution<RealType> & x)
```

Границы Ctags · строки 147–160

```
150 Операция — using result_type = typename exponential_distribution<RealType>::result_type;
151 Операция — using param_type = typename exponential_distribution<RealType>::param_type;
152 Объявляет — result_type lambda;
154 Объявляет — auto saver = random_internal::make_istream_state_saver(is);
155 Записывает в lambda значение random_internal::read_floating_point<result_type>(is)
156 Если (!is.fail())
157   Вызывает x.param(param_type(lambda))
159 Возвращает is
```

<a id="sym-2068533"></a>

## absl::random_internal::gaussian_distribution_base::zignor

Source/ThirdParty/abseil/20240722.0/include/absl/random/gaussian_distribution.h, строка 50 · prototype

```
double absl::random_internal::gaussian_distribution_base::zignor(URBG & g)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068558)

<a id="sym-2068534"></a>

## absl::random_internal::gaussian_distribution_base::zignor_fallback

Source/ThirdParty/abseil/20240722.0/include/absl/random/gaussian_distribution.h, строка 56 · prototype

```
double absl::random_internal::gaussian_distribution_base::zignor_fallback(URBG & g,bool neg)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068557)

<a id="sym-2068535"></a>

## absl::gaussian_distribution::param_type::param_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/gaussian_distribution.h, строка 95 · function

```
absl::gaussian_distribution::param_type::param_type(result_type mean=0,result_type stddev=1)
```

AST · строки 95–96

```
96 Инициализирует — : mean_(mean), stddev_(stddev)
96 Пустое тело функции.
```

<a id="sym-2068536"></a>

## absl::gaussian_distribution::param_type::mean

Source/ThirdParty/abseil/20240722.0/include/absl/random/gaussian_distribution.h, строка 100 · function

```
result_type absl::gaussian_distribution::param_type::mean() const
```

AST · строки 100–100

```
100 Возвращает mean_
```

<a id="sym-2068537"></a>

## absl::gaussian_distribution::param_type::stddev

Source/ThirdParty/abseil/20240722.0/include/absl/random/gaussian_distribution.h, строка 103 · function

```
result_type absl::gaussian_distribution::param_type::stddev() const
```

AST · строки 103–103

```
103 Возвращает stddev_
```

<a id="sym-2068538"></a>

## absl::gaussian_distribution::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/random/gaussian_distribution.h, строка 105 · function

```
bool absl::gaussian_distribution::operator ==(const param_type & a,const param_type & b)
```

AST · строки 105–107

```
106 Возвращает a.mean_ == b.mean_ && a.stddev_ == b.stddev_
```

<a id="sym-2068539"></a>

## absl::gaussian_distribution::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/random/gaussian_distribution.h, строка 109 · function

```
bool absl::gaussian_distribution::operator !=(const param_type & a,const param_type & b)
```

AST · строки 109–111

```
110 Возвращает !(a == b)
```

<a id="sym-2068540"></a>

## absl::gaussian_distribution::gaussian_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/gaussian_distribution.h, строка 123 · function

```
absl::gaussian_distribution::gaussian_distribution()
```

AST · строки 123–123

```
123 Инициализирует — : gaussian_distribution(0)
123 Пустое тело функции.
```

<a id="sym-2068541"></a>

## absl::gaussian_distribution::gaussian_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/gaussian_distribution.h, строка 125 · function

```
absl::gaussian_distribution::gaussian_distribution(result_type mean,result_type stddev=1)
```

AST · строки 125–126

```
126 Инициализирует — : param_(mean, stddev)
126 Пустое тело функции.
```

<a id="sym-2068542"></a>

## absl::gaussian_distribution::gaussian_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/gaussian_distribution.h, строка 128 · function

```
absl::gaussian_distribution::gaussian_distribution(const param_type & p)
```

AST · строки 128–128

```
128 Инициализирует — : param_(p)
128 Пустое тело функции.
```

<a id="sym-2068543"></a>

## absl::gaussian_distribution::reset

Source/ThirdParty/abseil/20240722.0/include/absl/random/gaussian_distribution.h, строка 130 · function

```
void absl::gaussian_distribution::reset()
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-2068544"></a>

## absl::gaussian_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/gaussian_distribution.h, строка 134 · function

```
result_type absl::gaussian_distribution::operator ()(URBG & g)
```

AST · строки 134–136

```
135 Возвращает (*this)(g, param_)
```

<a id="sym-2068545"></a>

## absl::gaussian_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/gaussian_distribution.h, строка 139 · prototype

```
result_type absl::gaussian_distribution::operator ()(URBG & g,const param_type & p)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068554)

<a id="sym-2068546"></a>

## absl::gaussian_distribution::param

Source/ThirdParty/abseil/20240722.0/include/absl/random/gaussian_distribution.h, строка 142 · function

```
param_type absl::gaussian_distribution::param() const
```

AST · строки 142–142

```
142 Возвращает param_
```

<a id="sym-2068547"></a>

## absl::gaussian_distribution::param

Source/ThirdParty/abseil/20240722.0/include/absl/random/gaussian_distribution.h, строка 143 · function

```
void absl::gaussian_distribution::param(const param_type & p)
```

Выполняет присваивание param_ из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 143–143

```
143 Записывает в param_ значение p
```

<a id="sym-2068548"></a>

## absl::gaussian_distribution::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/gaussian_distribution.h, строка 145 · function

```
absl::gaussian_distribution::result_type(min)
```

AST · строки 145–147

```
146 Возвращает -std::numeric_limits<result_type>::infinity()
```

<a id="sym-2068549"></a>

## absl::gaussian_distribution::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/gaussian_distribution.h, строка 148 · function

```
absl::gaussian_distribution::result_type(max)
```

AST · строки 148–150

```
149 Возвращает std::numeric_limits<result_type>::infinity()
```

<a id="sym-2068550"></a>

## absl::gaussian_distribution::mean

Source/ThirdParty/abseil/20240722.0/include/absl/random/gaussian_distribution.h, строка 152 · function

```
result_type absl::gaussian_distribution::mean() const
```

Возвращает результат param_.mean без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает param_.mean()
```

<a id="sym-2068551"></a>

## absl::gaussian_distribution::stddev

Source/ThirdParty/abseil/20240722.0/include/absl/random/gaussian_distribution.h, строка 153 · function

```
result_type absl::gaussian_distribution::stddev() const
```

Возвращает результат param_.stddev без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает param_.stddev()
```

<a id="sym-2068552"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/random/gaussian_distribution.h, строка 155 · function

```
bool absl::operator ==(const gaussian_distribution & a,const gaussian_distribution & b)
```

Результат определяет оператор == для левого операнда a.param_ и правого операнда b.param_.

AST · строки 155–158

```
157 Возвращает a.param_ == b.param_
```

<a id="sym-2068553"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/random/gaussian_distribution.h, строка 159 · function

```
bool absl::operator !=(const gaussian_distribution & a,const gaussian_distribution & b)
```

Результат определяет оператор != для левого операнда a.param_ и правого операнда b.param_.

AST · строки 159–162

```
161 Возвращает a.param_ != b.param_
```

<a id="sym-2068554"></a>

## absl::gaussian_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/gaussian_distribution.h, строка 175 · function

```
gaussian_distribution<RealType>::result_type absl::gaussian_distribution::operator ()(URBG & g,const param_type & p)
```

AST · строки 175–179

```
178 Возвращает p.mean() + p.stddev() * static_cast<result_type>(zignor(g))
```

<a id="sym-2068555"></a>

## absl::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/random/gaussian_distribution.h, строка 182 · function

```
std::basic_ostream<CharT,Traits> & absl::operator <<(std::basic_ostream<CharT,Traits> & os,const gaussian_distribution<RealType> & x)
```

Границы Ctags · строки 182–189

```
185 Объявляет — auto saver = random_internal::make_ostream_state_saver(os);
186 Вызывает os.precision(random_internal::stream_precision_helper<RealType>::kPrecision)
187 Операция — os << x.mean() << os.fill() << x.stddev()
188 Возвращает os
```

<a id="sym-2068556"></a>

## absl::operator >>

Source/ThirdParty/abseil/20240722.0/include/absl/random/gaussian_distribution.h, строка 192 · function

```
std::basic_istream<CharT,Traits> & absl::operator >>(std::basic_istream<CharT,Traits> & is,gaussian_distribution<RealType> & x)
```

Границы Ctags · строки 192–206

```
195 Операция — using result_type = typename gaussian_distribution<RealType>::result_type;
196 Операция — using param_type = typename gaussian_distribution<RealType>::param_type;
198 Объявляет — auto saver = random_internal::make_istream_state_saver(is);
199 Объявляет — auto mean = random_internal::read_floating_point<result_type>(is);
200 Если (is.fail())
200   Возвращает is
201 Объявляет — auto stddev = random_internal::read_floating_point<result_type>(is);
202 Если (!is.fail())
203   Вызывает x.param(param_type(mean, stddev))
205 Возвращает is
```

<a id="sym-2068557"></a>

## absl::random_internal::gaussian_distribution_base::zignor_fallback

Source/ThirdParty/abseil/20240722.0/include/absl/random/gaussian_distribution.h, строка 211 · function

```
double absl::random_internal::gaussian_distribution_base::zignor_fallback(URBG & g,bool neg)
```

AST · строки 211–226

```
212 Объявляет — using random_internal::GeneratePositiveTag;
213 Объявляет — using random_internal::GenerateRealFromBits;
216 Объявляет — double x, y;
217 Тело цикла — do
219   Записывает в x значение kRInv * std::log(GenerateRealFromBits<double, GeneratePositiveTag, false>( fast_u64_(g)))
222   Записывает в y значение -std::log( GenerateRealFromBits<double, GeneratePositiveTag, false>(fast_u64_(g)))
217 Условие продолжения — ((y + y) < (x * x))
225 Возвращает neg ? (x - kR) : (kR - x)
```

<a id="sym-2068558"></a>

## absl::random_internal::gaussian_distribution_base::zignor

Source/ThirdParty/abseil/20240722.0/include/absl/random/gaussian_distribution.h, строка 229 · function

```
double absl::random_internal::gaussian_distribution_base::zignor(URBG & g)
```

AST · строки 229–269

```
231 Объявляет — using random_internal::GeneratePositiveTag;
232 Объявляет — using random_internal::GenerateRealFromBits;
233 Объявляет — using random_internal::GenerateSignedTag;
235 Цикл с условием — while (true)
240   Объявляет — uint64_t bits = fast_u64_(g);
241   Объявляет — int i = static_cast<int>(bits & kMask);
242   Объявляет — double j = GenerateRealFromBits<double, GenerateSignedTag, false>( bits);
244   Объявляет — const double x = j * zg_.x[i];
249   Если (std::abs(x) < zg_.x[i + 1])
250     Возвращает x
254   Если (i == 0)
256     Возвращает zignor_fallback(g, j < 0)
260   Объявляет — double v = GenerateRealFromBits<double, GeneratePositiveTag, false>( fast_u64_(g));
262   Если ((zg_.f[i + 1] + v * (zg_.f[i] - zg_.f[i + 1])) < std::exp(-0.5 * x * x))
264     Возвращает x
```

<a id="sym-2068559"></a>

## absl::random_internal::ChiSquareWithExpected

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/chi_square.h, строка 40 · function

```
double absl::random_internal::ChiSquareWithExpected(Iterator begin,Iterator end,double expected)
```

AST · строки 40–50

```
42 Вызывает assert(expected >= 10)
43 Объявляет — double chi_square = 0;
44 Цикл — for (auto it = begin; it != end; it++)
45   Объявляет — double d = static_cast<double>(*it) - expected;
46   Обновляет chi_square операцией += с d * d
48 Записывает в chi_square значение chi_square / expected
49 Возвращает chi_square
```

<a id="sym-2068560"></a>

## absl::random_internal::ChiSquare

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/chi_square.h, строка 56 · function

```
double absl::random_internal::ChiSquare(Iterator it,Iterator end,Expected eit,Expected eend)
```

AST · строки 56–71

```
57 Объявляет — double chi_square = 0;
58 Цикл — for (; it != end && eit != eend; ++it, ++eit)
59   Если (*it > 0)
60     Вызывает assert(*eit > 0)
62   Объявляет — double e = static_cast<double>(*eit);
63   Объявляет — double d = static_cast<double>(*it - *eit);
64   Если (d != 0)
65     Вызывает assert(e > 0)
66     Обновляет chi_square операцией += с (d * d) / e
69 Вызывает assert(it == end && eit == eend)
70 Возвращает chi_square
```

<a id="sym-2068561"></a>

## absl::random_internal::ChiSquareValue

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/chi_square.h, строка 80 · prototype

```
double absl::random_internal::ChiSquareValue(int dof,double p)
```

Комментарий исходника

```
Calculates critical chi-square values to produce the given p-value using a
bisection search for a value within epsilon, relying on the monotonicity of
ChiSquarePValue().
```

<a id="sym-2068562"></a>

## absl::random_internal::ChiSquarePValue

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/chi_square.h, строка 83 · prototype

```
double absl::random_internal::ChiSquarePValue(double chi_square,int dof)
```

Комментарий исходника

```
Calculates the p-value (probability) of a given chi-square value.
```

<a id="sym-2068563"></a>

## absl::random_internal::DistributionCaller::Impl

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/distribution_caller.h, строка 58 · function

```
DistrT::result_type absl::random_internal::DistributionCaller::Impl(std::false_type,URBG * urbg,Args &&...args)
```

AST · строки 58–62

```
60 Объявляет — DistrT dist(std::forward<Args>(args)...);
61 Возвращает dist(*urbg)
```

<a id="sym-2068564"></a>

## absl::random_internal::DistributionCaller::Impl

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/distribution_caller.h, строка 67 · function

```
DistrT::result_type absl::random_internal::DistributionCaller::Impl(std::true_type,URBG * urbg,Args &&...args)
```

AST · строки 67–81

```
69 Операция — using ResultT = typename DistrT::result_type;
70 Операция — using ArgTupleT = std::tuple<absl::decay_t<Args>...>;
71 Операция — using KeyT = ResultT(DistrT, ArgTupleT);
73 Объявляет — ArgTupleT arg_tuple(std::forward<Args>(args)...);
74 Объявляет — ResultT result;
75 Если (!urbg->InvokeMock(::absl::base_internal::FastTypeId<KeyT>(), &arg_tuple, &result))
77   Объявляет — auto dist = absl::make_from_tuple<DistrT>(arg_tuple);
78   Записывает в result значение dist(*urbg)
80 Возвращает result
```

<a id="sym-2068565"></a>

## absl::random_internal::DistributionCaller::Call

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/distribution_caller.h, строка 85 · function

```
DistrT::result_type absl::random_internal::DistributionCaller::Call(URBG * urbg,Args &&...args)
```

AST · строки 85–88

```
86 Возвращает Impl<DistrT, Args...>(HasInvokeMock{}, urbg, std::forward<Args>(args)...)
```

<a id="sym-2068566"></a>

## absl::random_internal::ComputeDistributionMoments

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/distribution_test_util.h, строка 44 · prototype

```
DistributionMoments absl::random_internal::ComputeDistributionMoments(absl::Span<const double> data_points)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068567"></a>

## absl::random_internal::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/distribution_test_util.h, строка 47 · prototype

```
std::ostream & absl::random_internal::operator <<(std::ostream & os,const DistributionMoments & moments)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068568"></a>

## absl::random_internal::ZScore

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/distribution_test_util.h, строка 51 · prototype

```
double absl::random_internal::ZScore(double expected_mean,const DistributionMoments & moments)
```

Комментарий исходника

```
Computes the Z-score for a set of data with the given distribution moments
compared against `expected_mean`.
```

<a id="sym-2068569"></a>

## absl::random_internal::RequiredSuccessProbability

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/distribution_test_util.h, строка 56 · prototype

```
double absl::random_internal::RequiredSuccessProbability(double p_fail,int num_trials)
```

Комментарий исходника

```
Returns the probability of success required for a single trial to ensure that
after `num_trials` trials, the probability of at least one failure is no more
than `p_fail`.
```

<a id="sym-2068570"></a>

## absl::random_internal::MaxErrorTolerance

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/distribution_test_util.h, строка 67 · prototype

```
double absl::random_internal::MaxErrorTolerance(double acceptance_probability)
```

Комментарий исходника

```
Computes the maximum distance from the mean tolerable, for Z-Tests that are
expected to pass with `acceptance_probability`. Will terminate if the
resulting tolerance is zero (due to passing in 0.0 for
`acceptance_probability` or rounding errors).

For example,
MaxErrorTolerance(0.001) = 0.0
MaxErrorTolerance(0.5) = ~0.47
MaxErrorTolerance(1.0) = inf
```

<a id="sym-2068571"></a>

## absl::random_internal::erfinv

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/distribution_test_util.h, строка 71 · prototype

```
double absl::random_internal::erfinv(double x)
```

Комментарий исходника

```
Approximation to inverse of the Error Function in double precision.
(http://people.maths.ox.ac.uk/gilesm/files/gems_erfinv.pdf)
```

<a id="sym-2068572"></a>

## absl::random_internal::beta

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/distribution_test_util.h, строка 74 · prototype

```
double absl::random_internal::beta(double p,double q)
```

Комментарий исходника

```
Beta(p, q) = Gamma(p) * Gamma(q) / Gamma(p+q)
```

<a id="sym-2068573"></a>

## absl::random_internal::InverseNormalSurvival

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/distribution_test_util.h, строка 77 · prototype

```
double absl::random_internal::InverseNormalSurvival(double x)
```

Комментарий исходника

```
The inverse of the normal survival function.
```

<a id="sym-2068574"></a>

## absl::random_internal::Near

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/distribution_test_util.h, строка 80 · prototype

```
bool absl::random_internal::Near(absl::string_view msg,double actual,double expected,double bound)
```

Комментарий исходника

```
Returns whether actual is "near" expected, based on the bound.
```

<a id="sym-2068575"></a>

## absl::random_internal::BetaIncomplete

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/distribution_test_util.h, строка 92 · prototype

```
double absl::random_internal::BetaIncomplete(double x,double p,double q)
```

Комментарий исходника

```
Implements the incomplete regularized beta function, AS63, BETAIN.
https://www.jstor.org/stable/2346797

BetaIncomplete(x, p, q), where
`x` is the value of the upper limit
`p` is beta parameter p, `q` is beta parameter q.

NOTE: This is a test-only function which is only accurate to within, at most,
1e-13 of the actual value.
```

<a id="sym-2068576"></a>

## absl::random_internal::BetaIncompleteInv

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/distribution_test_util.h, строка 107 · prototype

```
double absl::random_internal::BetaIncompleteInv(double p,double q,double alpha)
```

Комментарий исходника

```
Implements the inverse of the incomplete regularized beta function, AS109,
XINBTA.
https://www.jstor.org/stable/2346798
https://www.jstor.org/stable/2346887

BetaIncompleteInv(p, q, beta, alhpa)
`p` is beta parameter p, `q` is beta parameter q.
`alpha` is the value of the lower tail area.

NOTE: This is a test-only function and, when successful, is only accurate to
within ~1e-6 of the actual value; there are some cases where it diverges from
the actual value by much more than that.  The function uses Newton's method,
and thus the runtime is highly variable.
```

<a id="sym-2068577"></a>

## absl::random_internal::ExplicitSeedSeq::ExplicitSeedSeq

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/explicit_seed_seq.h, строка 48 · function

```
absl::random_internal::ExplicitSeedSeq::ExplicitSeedSeq()
```

AST · строки 48–48

```
48 Инициализирует — : state_()
48 Пустое тело функции.
```

<a id="sym-2068578"></a>

## absl::random_internal::ExplicitSeedSeq::ExplicitSeedSeq

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/explicit_seed_seq.h, строка 51 · prototype

```
absl::random_internal::ExplicitSeedSeq::ExplicitSeedSeq(const ExplicitSeedSeq & other)
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068579"></a>

## absl::random_internal::ExplicitSeedSeq::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/explicit_seed_seq.h, строка 52 · prototype

```
ExplicitSeedSeq & absl::random_internal::ExplicitSeedSeq::operator =(const ExplicitSeedSeq & other)
```

Явное объявление · строки 52–52

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2068580"></a>

## absl::random_internal::ExplicitSeedSeq::ExplicitSeedSeq

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/explicit_seed_seq.h, строка 53 · prototype

```
absl::random_internal::ExplicitSeedSeq::ExplicitSeedSeq(ExplicitSeedSeq && other)
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068581"></a>

## absl::random_internal::ExplicitSeedSeq::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/explicit_seed_seq.h, строка 54 · prototype

```
ExplicitSeedSeq & absl::random_internal::ExplicitSeedSeq::operator =(ExplicitSeedSeq && other)
```

Явное объявление · строки 54–54

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2068582"></a>

## absl::random_internal::ExplicitSeedSeq::ExplicitSeedSeq

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/explicit_seed_seq.h, строка 57 · function

```
absl::random_internal::ExplicitSeedSeq::ExplicitSeedSeq(Iterator begin,Iterator end)
```

AST · строки 57–61

```
58 Цикл — for (auto it = begin; it != end; it++)
59   Вызывает state_.push_back(*it & 0xffffffff)
```

<a id="sym-2068583"></a>

## absl::random_internal::ExplicitSeedSeq::ExplicitSeedSeq

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/explicit_seed_seq.h, строка 64 · function

```
absl::random_internal::ExplicitSeedSeq::ExplicitSeedSeq(std::initializer_list<T> il)
```

AST · строки 64–65

```
65 Инициализирует — : ExplicitSeedSeq(il.begin(), il.end())
65 Пустое тело функции.
```

<a id="sym-2068584"></a>

## absl::random_internal::ExplicitSeedSeq::size

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/explicit_seed_seq.h, строка 67 · function

```
size_t absl::random_internal::ExplicitSeedSeq::size() const
```

Возвращает результат state_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает state_.size()
```

<a id="sym-2068585"></a>

## absl::random_internal::ExplicitSeedSeq::param

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/explicit_seed_seq.h, строка 70 · function

```
void absl::random_internal::ExplicitSeedSeq::param(OutIterator out) const
```

AST · строки 70–72

```
71 Вызывает std::copy(std::begin(state_), std::end(state_), out)
```

<a id="sym-2068586"></a>

## absl::random_internal::ExplicitSeedSeq::generate

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/explicit_seed_seq.h, строка 75 · function

```
void absl::random_internal::ExplicitSeedSeq::generate(OutIterator begin,OutIterator end)
```

AST · строки 75–82

```
76 Цикл — for (size_t index = 0; begin != end; begin++)
77   Записывает в *begin значение state_.empty() ? 0 : state_[index++]
78   Если (index >= state_.size())
79     Записывает в index значение 0
```

<a id="sym-2068587"></a>

## absl::random_internal::IsPowerOfTwoOrZero

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/fast_uniform_bits.h, строка 33 · function

```
bool absl::random_internal::IsPowerOfTwoOrZero(UIntType n)
```

AST · строки 33–35

```
34 Возвращает (n == 0) || ((n & (n - 1)) == 0)
```

<a id="sym-2068588"></a>

## absl::random_internal::RangeSize

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/fast_uniform_bits.h, строка 41 · function

```
URBG::result_type absl::random_internal::RangeSize()
```

AST · строки 41–48

```
42 Операция — using result_type = typename URBG::result_type;
43 Операция — static_assert((URBG::max)() != (URBG::min)(), "URBG range cannot be 0.");
44 Возвращает ((URBG::max)() == (std::numeric_limits<result_type>::max)() && (URBG::min)() == std::numeric_limits<result_type>::lowest()) ? result_type{0} : ((URBG::max)() - (URBG::min)() + result_type{1})
```

<a id="sym-2068589"></a>

## absl::random_internal::IntegerLog2

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/fast_uniform_bits.h, строка 52 · function

```
UIntType absl::random_internal::IntegerLog2(UIntType n)
```

AST · строки 52–54

```
53 Возвращает (n <= 1) ? 0 : 1 + IntegerLog2(n >> 1)
```

<a id="sym-2068590"></a>

## absl::random_internal::NumBits

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/fast_uniform_bits.h, строка 59 · function

```
size_t absl::random_internal::NumBits()
```

AST · строки 59–64

```
60 Возвращает static_cast<size_t>( RangeSize<URBG>() == 0 ? std::numeric_limits<typename URBG::result_type>::digits : IntegerLog2(RangeSize<URBG>()))
```

<a id="sym-2068591"></a>

## absl::random_internal::MaskFromShift

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/fast_uniform_bits.h, строка 69 · function

```
UIntType absl::random_internal::MaskFromShift(size_t n)
```

AST · строки 69–73

```
70 Возвращает ((n % std::numeric_limits<UIntType>::digits) == 0) ? ~UIntType{0} : (UIntType{1} << n) - UIntType{1}
```

<a id="sym-2068592"></a>

## absl::random_internal::FastUniformBits::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/fast_uniform_bits.h, строка 94 · function

```
absl::random_internal::FastUniformBits::result_type(min)
```

AST · строки 94–94

```
94 Возвращает 0
```

<a id="sym-2068593"></a>

## absl::random_internal::FastUniformBits::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/fast_uniform_bits.h, строка 95 · function

```
absl::random_internal::FastUniformBits::result_type(max)
```

AST · строки 95–97

```
96 Возвращает (std::numeric_limits<result_type>::max)()
```

<a id="sym-2068594"></a>

## absl::random_internal::FastUniformBits::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/fast_uniform_bits.h, строка 100 · prototype

```
result_type absl::random_internal::FastUniformBits::operator ()(URBG & g)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068597)

<a id="sym-2068595"></a>

## absl::random_internal::FastUniformBits::Generate

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/fast_uniform_bits.h, строка 111 · prototype

```
result_type absl::random_internal::FastUniformBits::Generate(URBG & g,SimplifiedLoopTag)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068598)

Комментарий исходника

```
Generate() generates a random value, dispatched on whether
the underlying URBG must use rejection sampling to generate a value,
or whether a simplified loop will suffice.
```

<a id="sym-2068596"></a>

## absl::random_internal::FastUniformBits::Generate

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/fast_uniform_bits.h, строка 115 · prototype

```
result_type absl::random_internal::FastUniformBits::Generate(URBG & g,RejectionLoopTag)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068599)

<a id="sym-2068597"></a>

## absl::random_internal::FastUniformBits::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/fast_uniform_bits.h, строка 122 · function

```
FastUniformBits<UIntType>::result_type absl::random_internal::FastUniformBits::operator ()(URBG & g)
```

AST · строки 122–132

```
126 Операция — static_assert((URBG::max)() > (URBG::min)(), "URBG::max and URBG::min may not be equal.");
129 Операция — using tag = absl::conditional_t<IsPowerOfTwoOrZero(RangeSize<URBG>()), SimplifiedLoopTag, RejectionLoopTag>;
131 Возвращает Generate(g, tag{})
```

<a id="sym-2068598"></a>

## absl::random_internal::FastUniformBits::Generate

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/fast_uniform_bits.h, строка 137 · function

```
FastUniformBits<UIntType>::result_type absl::random_internal::FastUniformBits::Generate(URBG & g,SimplifiedLoopTag)
```

AST · строки 137–159

```
142 Операция — static_assert(IsPowerOfTwoOrZero(RangeSize<URBG>()), "incorrect Generate tag for URBG instance");
145 Объявляет — static constexpr size_t kResultBits = std::numeric_limits<result_type>::digits;
147 Объявляет — static constexpr size_t kUrbgBits = NumBits<URBG>();
148 Объявляет — static constexpr size_t kIters = (kResultBits / kUrbgBits) + (kResultBits % kUrbgBits != 0);
150 Объявляет — static constexpr size_t kShift = (kIters == 1) ? 0 : kUrbgBits;
151 Объявляет — static constexpr auto kMin = (URBG::min)();
153 Объявляет — result_type r = static_cast<result_type>(g() - kMin);
154 Цикл — for (size_t n = 1; n < kIters; ++n)
155   Записывает в r значение static_cast<result_type>(r << kShift) + static_cast<result_type>(g() - kMin)
158 Возвращает r
```

<a id="sym-2068599"></a>

## absl::random_internal::FastUniformBits::Generate

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/fast_uniform_bits.h, строка 164 · function

```
FastUniformBits<UIntType>::result_type absl::random_internal::FastUniformBits::Generate(URBG & g,RejectionLoopTag)
```

AST · строки 164–265

```
166 Операция — static_assert(!IsPowerOfTwoOrZero(RangeSize<URBG>()), "incorrect Generate tag for URBG instance");
168 Операция — using urbg_result_type = typename URBG::result_type;
187 Объявляет — static constexpr size_t kResultBits = std::numeric_limits<result_type>::digits;
189 Объявляет — static constexpr urbg_result_type kUrbgRange = RangeSize<URBG>();
190 Объявляет — static constexpr size_t kUrbgBits = NumBits<URBG>();
194 Объявляет — static constexpr size_t kA = // ceil(w/m) (kResultBits / kUrbgBits) + ((kResultBits % kUrbgBits) != 0);
197 Объявляет — static constexpr size_t kABits = kResultBits / kA;
198 Объявляет — static constexpr urbg_result_type kARejection = ((kUrbgRange >> kABits) << kABits);
202 Объявляет — static constexpr size_t kTotalIters = ((kUrbgRange - kARejection) <= (kARejection / kA)) ? kA : (kA + 1);
206 Объявляет — static constexpr size_t kSmallIters = kTotalIters - (kResultBits % kTotalIters);
208 Объявляет — static constexpr size_t kSmallBits = kResultBits / kTotalIters;
209 Объявляет — static constexpr urbg_result_type kSmallRejection = ((kUrbgRange >> kSmallBits) << kSmallBits);
212 Объявляет — static constexpr size_t kLargeBits = kSmallBits + 1;
213 Объявляет — static constexpr urbg_result_type kLargeRejection = ((kUrbgRange >> kLargeBits) << kLargeBits);
230 Операция — static_assert(kResultBits == kSmallIters * kSmallBits + (kTotalIters - kSmallIters) * kLargeBits, "Error in looping constant calculations.");
237 Объявляет — static constexpr size_t kSmallShift = kSmallBits % kResultBits;
238 Объявляет — static constexpr auto kSmallMask = MaskFromShift<urbg_result_type>(kSmallShift);
240 Объявляет — static constexpr size_t kLargeShift = kLargeBits % kResultBits;
241 Объявляет — static constexpr auto kLargeMask = MaskFromShift<urbg_result_type>(kLargeShift);
244 Объявляет — static constexpr auto kMin = (URBG::min)();
246 Объявляет — result_type s = 0;
247 Цикл — for (size_t n = 0; n < kSmallIters; ++n)
248   Объявляет — urbg_result_type v;
249   Тело цикла — do
250     Записывает в v значение g() - kMin
249   Условие продолжения — (v >= kSmallRejection)
253   Записывает в s значение (s << kSmallShift) + static_cast<result_type>(v & kSmallMask)
256 Цикл — for (size_t n = kSmallIters; n < kTotalIters; ++n)
257   Объявляет — urbg_result_type v;
258   Тело цикла — do
259     Записывает в v значение g() - kMin
258   Условие продолжения — (v >= kLargeRejection)
262   Записывает в s значение (s << kLargeShift) + static_cast<result_type>(v & kLargeMask)
264 Возвращает s
```

<a id="sym-2068600"></a>

## absl::random_internal::IntLog2Floor

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/fastmath.h, строка 36 · function

```
int absl::random_internal::IntLog2Floor(uint64_t n)
```

AST · строки 36–38

```
37 Возвращает (n <= 1) ? 0 : (63 - countl_zero(n))
```

<a id="sym-2068601"></a>

## absl::random_internal::IntLog2Ceil

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/fastmath.h, строка 39 · function

```
int absl::random_internal::IntLog2Ceil(uint64_t n)
```

AST · строки 39–41

```
40 Возвращает (n <= 1) ? 0 : (64 - countl_zero(n - 1))
```

<a id="sym-2068602"></a>

## absl::random_internal::StirlingLogFactorial

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/fastmath.h, строка 43 · function

```
double absl::random_internal::StirlingLogFactorial(double n)
```

AST · строки 43–51

```
44 Вызывает assert(n >= 1)
46 Объявляет — constexpr double kLog2PI = 1.83787706640934548356;
47 Объявляет — const double logn = std::log(n);
48 Объявляет — const double ninv = 1.0 / static_cast<double>(n);
49 Возвращает n * logn - n + 0.5 * (kLog2PI + logn) + (1.0 / 12.0) * ninv - (1.0 / 360.0) * ninv * ninv * ninv
```

<a id="sym-2068603"></a>

## absl::random_internal::GenerateRealFromBits

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/generate_real.h, строка 70 · function

```
RealType absl::random_internal::GenerateRealFromBits(uint64_t bits,int exp_bias=0)
```

AST · строки 70–138

```
71 Операция — using real_type = RealType;
72 Операция — using uint_type = absl::conditional_t<std::is_same<real_type, float>::value, uint32_t, uint64_t>;
75 Операция — static_assert( (std::is_same<double, real_type>::value || std::is_same<float, real_type>::value), "GenerateRealFromBits must be parameterized by either float or double.");
80 Операция — static_assert(sizeof(uint_type) == sizeof(real_type), "Mismatched unsigned and real types.");
83 Операция — static_assert((std::numeric_limits<real_type>::is_iec559 && std::numeric_limits<real_type>::radix == 2), "RealType representation is not IEEE 754 binary.");
87 Операция — static_assert((std::is_same<SignedTag, GeneratePositiveTag>::value || std::is_same<SignedTag, GenerateNegativeTag>::value || std::is_same<SignedTag, GenerateSignedTag>::value), "");
92 Объявляет — static constexpr int kExp = std::numeric_limits<real_type>::digits - 1;
93 Объявляет — static constexpr uint_type kMask = (static_cast<uint_type>(1) << kExp) - 1u;
94 Объявляет — static constexpr int kUintBits = sizeof(uint_type) * 8;
96 Объявляет — int exp = exp_bias + int{std::numeric_limits<real_type>::max_exponent - 2};
101 Объявляет — uint_type sign = std::is_same<SignedTag, GenerateNegativeTag>::value ? (static_cast<uint_type>(1) << (kUintBits - 1)) : 0;
104 Если (std::is_same<SignedTag, GenerateSignedTag>::value)
105   Если (std::is_same<uint_type, uint64_t>::value)
106     Записывает в sign значение bits & uint64_t{0x8000000000000000}
108   Если (std::is_same<uint_type, uint32_t>::value)
109     Объявляет — const uint64_t tmp = bits & uint64_t{0x8000000000000000};
110     Записывает в sign значение static_cast<uint32_t>(tmp >> 32)
114   Записывает в bits значение bits & uint64_t{0x7FFFFFFFFFFFFFFF}
115   Операция — exp++
117 Если (IncludeZero)
118   Если (bits == 0u)
118     Возвращает 0
123 Объявляет — int clz = countl_zero(bits);
124 Обновляет bits операцией <<= с (IncludeZero ? clz : (clz & 63))
125 Обновляет exp операцией -= с clz
126 Обновляет bits операцией >>= с (63 - kExp)
130 Объявляет — uint_type val = sign | (static_cast<uint_type>(exp) << kExp) | (static_cast<uint_type>(bits) & kMask);
134 Объявляет — real_type result;
135 Вызывает memcpy(static_cast<void*>(&result), static_cast<const void*>(&val), sizeof(result))
137 Возвращает result
```

<a id="sym-2068604"></a>

## absl::random_internal::null_state_saver::null_state_saver

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/iostream_state_saver.h, строка 37 · function

```
absl::random_internal::null_state_saver::null_state_saver(T &,flags_type)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-2068605"></a>

## absl::random_internal::null_state_saver::~null_state_saver

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/iostream_state_saver.h, строка 38 · function

```
absl::random_internal::null_state_saver::~null_state_saver()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-2068606"></a>

## absl::random_internal::ostream_state_saver::ostream_state_saver

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/iostream_state_saver.h, строка 52 · function

```
absl::random_internal::ostream_state_saver::ostream_state_saver(ostream_type & os,flags_type flags,fill_type fill)
```

AST · строки 52–59

```
54 Инициализирует — : os_(os), flags_(os.flags(flags)), fill_(os.fill(fill)), precision_(os.precision())
57 Пустое тело функции.
```

<a id="sym-2068607"></a>

## absl::random_internal::ostream_state_saver::~ostream_state_saver

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/iostream_state_saver.h, строка 61 · function

```
absl::random_internal::ostream_state_saver::~ostream_state_saver()
```

AST · строки 61–66

```
63 Вызывает os_.precision(precision_)
64 Вызывает os_.fill(fill_)
65 Вызывает os_.flags(flags_)
```

<a id="sym-2068608"></a>

## absl::random_internal::make_ostream_state_saver

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/iostream_state_saver.h, строка 82 · function

```
ostream_state_saver<std::basic_ostream<CharT,Traits>> absl::random_internal::make_ostream_state_saver(std::basic_ostream<CharT,Traits> & os,std::ios_base::fmtflags flags=std::ios_base::dec|std::ios_base::left|std::ios_base::fixed|std::ios_base::scientific)
```

AST · строки 82–91

```
89 Операция — using result_type = ostream_state_saver<std::basic_ostream<CharT, Traits>>;
90 Возвращает result_type(os, flags, os.widen(' '))
```

<a id="sym-2068609"></a>

## absl::random_internal::make_ostream_state_saver

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/iostream_state_saver.h, строка 96 · function

```
absl::enable_if_t<!std::is_base_of<std::ios_base,T>::value,null_state_saver<T>> absl::random_internal::make_ostream_state_saver(T & is,std::ios_base::fmtflags flags=std::ios_base::dec)
```

AST · строки 96–101

```
98 Операция — std::cerr << "null_state_saver"
99 Операция — using result_type = null_state_saver<T>;
100 Возвращает result_type(is, flags)
```

<a id="sym-2068610"></a>

## absl::random_internal::istream_state_saver::istream_state_saver

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/iostream_state_saver.h, строка 137 · function

```
absl::random_internal::istream_state_saver::istream_state_saver(istream_type & is,flags_type flags)
```

AST · строки 137–139

```
139 Инициализирует — : is_(is), flags_(is.flags(flags))
139 Пустое тело функции.
```

<a id="sym-2068611"></a>

## absl::random_internal::istream_state_saver::~istream_state_saver

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/iostream_state_saver.h, строка 141 · function

```
absl::random_internal::istream_state_saver::~istream_state_saver()
```

Передаёт управление is_.flags с аргументами flags_. Сам вызов записан как отдельная инструкция.

AST · строки 141–141

```
141 Вызывает is_.flags(flags_)
```

<a id="sym-2068612"></a>

## absl::random_internal::make_istream_state_saver

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/iostream_state_saver.h, строка 149 · function

```
istream_state_saver<std::basic_istream<CharT,Traits>> absl::random_internal::make_istream_state_saver(std::basic_istream<CharT,Traits> & is,std::ios_base::fmtflags flags=std::ios_base::dec|std::ios_base::scientific|std::ios_base::skipws)
```

AST · строки 149–156

```
154 Операция — using result_type = istream_state_saver<std::basic_istream<CharT, Traits>>;
155 Возвращает result_type(is, flags)
```

<a id="sym-2068613"></a>

## absl::random_internal::make_istream_state_saver

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/iostream_state_saver.h, строка 161 · function

```
absl::enable_if_t<!std::is_base_of<std::ios_base,T>::value,null_state_saver<T>> absl::random_internal::make_istream_state_saver(T & is,std::ios_base::fmtflags flags=std::ios_base::dec)
```

AST · строки 161–165

```
163 Операция — using result_type = null_state_saver<T>;
164 Возвращает result_type(is, flags)
```

<a id="sym-2068614"></a>

## absl::random_internal::stream_u128_helper::read

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/iostream_state_saver.h, строка 186 · function

```
absl::uint128 absl::random_internal::stream_u128_helper::read(IStream & in)
```

AST · строки 186–191

```
187 Объявляет — uint64_t h = 0;
188 Объявляет — uint64_t l = 0;
189 Операция — in >> h >> l
190 Возвращает absl::MakeUint128(h, l)
```

<a id="sym-2068615"></a>

## absl::random_internal::stream_u128_helper::write

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/iostream_state_saver.h, строка 194 · function

```
void absl::random_internal::stream_u128_helper::write(absl::uint128 val,OStream & out)
```

AST · строки 194–198

```
195 Объявляет — uint64_t h = absl::Uint128High64(val);
196 Объявляет — uint64_t l = absl::Uint128Low64(val);
197 Операция — out << h << out.fill() << l
```

<a id="sym-2068616"></a>

## absl::random_internal::stream_u128_helper::read

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/iostream_state_saver.h, строка 205 · function

```
__uint128_t absl::random_internal::stream_u128_helper::read(IStream & in)
```

AST · строки 205–210

```
206 Объявляет — uint64_t h = 0;
207 Объявляет — uint64_t l = 0;
208 Операция — in >> h >> l
209 Возвращает (static_cast<__uint128_t>(h) << 64) | l
```

<a id="sym-2068617"></a>

## absl::random_internal::stream_u128_helper::write

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/iostream_state_saver.h, строка 213 · function

```
void absl::random_internal::stream_u128_helper::write(__uint128_t val,OStream & out)
```

AST · строки 213–217

```
214 Объявляет — uint64_t h = static_cast<uint64_t>(val >> 64u);
215 Объявляет — uint64_t l = static_cast<uint64_t>(val);
216 Операция — out << h << out.fill() << l
```

<a id="sym-2068618"></a>

## absl::random_internal::read_floating_point

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/iostream_state_saver.h, строка 222 · function

```
FloatType absl::random_internal::read_floating_point(IStream & is)
```

AST · строки 222–239

```
223 Операция — static_assert(std::is_floating_point<FloatType>::value, "");
224 Объявляет — FloatType dest;
225 Операция — is >> dest
233 Если (is.fail() && (std::fabs(dest) == (std::numeric_limits<FloatType>::min)() || std::fpclassify(dest) == FP_SUBNORMAL))
236   Вызывает is.clear(is.rdstate() & (~std::ios_base::failbit))
238 Возвращает dest
```

<a id="sym-2068619"></a>

## absl::random_internal::NoOpValidator::Validate

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/mock_helpers.h, строка 36 · function

```
void absl::random_internal::NoOpValidator::Validate(ResultT,Args &&...)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-2068620"></a>

## absl::random_internal::MockHelpers::InvokeMockImpl

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/mock_helpers.h, строка 74 · function

```
absl::optional<ReturnT> absl::random_internal::MockHelpers::InvokeMockImpl(char,URBG *,Args &&...)
```

AST · строки 74–76

```
75 Возвращает absl::nullopt
```

<a id="sym-2068621"></a>

## absl::random_internal::MockHelpers::InvokeMockImpl

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/mock_helpers.h, строка 81 · function

```
absl::optional<ReturnT> absl::random_internal::MockHelpers::InvokeMockImpl(int,URBG * urbg,Args &&...args)
```

AST · строки 81–90

```
83 Объявляет — ArgTupleT arg_tuple(std::forward<Args>(args)...);
84 Объявляет — ReturnT result;
85 Если (urbg->InvokeMock(::absl::base_internal::FastTypeId<KeyT>(), &arg_tuple, &result))
87   Возвращает result
89 Возвращает absl::nullopt
```

<a id="sym-2068622"></a>

## absl::random_internal::MockHelpers::PrivateInvokeMock

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/mock_helpers.h, строка 95 · function

```
bool absl::random_internal::MockHelpers::PrivateInvokeMock(URBG * urbg,IdType type,void * args_tuple,void * result)
```

Возвращает результат urbg->InvokeMock с аргументами type, args_tuple, result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает urbg->InvokeMock(type, args_tuple, result)
```

<a id="sym-2068623"></a>

## absl::random_internal::MockHelpers::MaybeInvokeMock

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/mock_helpers.h, строка 111 · function

```
absl::optional<typename KeySignature<KeyT>::result_type> absl::random_internal::MockHelpers::MaybeInvokeMock(URBG * urbg,Args &&...args)
```

AST · строки 111–119

```
116 Возвращает InvokeMockImpl<KeyT, typename KeySignature<KeyT>::result_type, typename KeySignature<KeyT>::arg_tuple_type, URBG>( 0, urbg, std::forward<Args>(args)...)
```

<a id="sym-2068624"></a>

## absl::random_internal::MockHelpers::MockFor

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/mock_helpers.h, строка 134 · function

```
decltype(m.template RegisterMock<typename KeySignature<KeyT>::result_type,typename KeySignature<KeyT>::arg_tuple_type> (m,std::declval<IdType> (),ValidatorT ())) absl::random_internal::MockHelpers::MockFor(MockURBG & m,ValidatorT)
```

AST · строки 134–142

```
139 Возвращает m.template RegisterMock<typename KeySignature<KeyT>::result_type, typename KeySignature<KeyT>::arg_tuple_type>( m, ::absl::base_internal::FastTypeId<KeyT>(), ValidatorT())
```

<a id="sym-2068625"></a>

## absl::random_internal::MockHelpers::MockFor

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/mock_helpers.h, строка 152 · function

```
decltype(auto) absl::random_internal::MockHelpers::MockFor(MockURBG & m)
```

AST · строки 152–154

```
153 Возвращает MockFor<KeyT>(m, NoOpValidator())
```

<a id="sym-2068626"></a>

## absl::random_internal::MockSingleOverload::gmock_Call

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/mock_overload_set.h, строка 51 · function

```
decltype(MockHelpers::MockFor<KeyT> (gen,ValidatorT ()).gmock_Call (matchers...)) absl::random_internal::MockSingleOverload::gmock_Call(MockURBG & gen,const::testing::Matcher<Args> &...matchers)
```

AST · строки 51–60

```
54 Операция — static_assert( std::is_base_of<MockingBitGenImpl<true>, MockURBG>::value || std::is_base_of<MockingBitGenImpl<false>, MockURBG>::value, "Mocking requires an absl::MockingBitGen");
58 Возвращает MockHelpers::MockFor<KeyT>(gen, ValidatorT()) .gmock_Call(matchers...)
```

<a id="sym-2068627"></a>

## absl::random_internal::MockSingleOverload::gmock_Call

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/mock_overload_set.h, строка 73 · function

```
decltype(MockHelpers::MockFor<KeyT> (gen,ValidatorT ()).gmock_Call (matcher,matchers...)) absl::random_internal::MockSingleOverload::gmock_Call(const::testing::Matcher<Arg> & matcher,MockURBG & gen,const::testing::Matcher<Args> &...matchers)
```

AST · строки 73–83

```
77 Операция — static_assert( std::is_base_of<MockingBitGenImpl<true>, MockURBG>::value || std::is_base_of<MockingBitGenImpl<false>, MockURBG>::value, "Mocking requires an absl::MockingBitGen");
81 Возвращает MockHelpers::MockFor<KeyT>(gen, ValidatorT()) .gmock_Call(matcher, matchers...)
```

<a id="sym-2068628"></a>

## absl::random_internal::UniformDistributionValidator::Validate

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/mock_validators.h, строка 36 · function

```
void absl::random_internal::UniformDistributionValidator::Validate(NumType x,TagType tag,NumType lo,NumType hi)
```

AST · строки 36–41

```
38 Если (x == lo && lo == hi)
38   Завершает вызов без значения
40 Вызывает ValidateImpl(std::is_floating_point<NumType>{}, x, tag, lo, hi)
```

<a id="sym-2068629"></a>

## absl::random_internal::UniformDistributionValidator::Validate

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/mock_validators.h, строка 44 · function

```
void absl::random_internal::UniformDistributionValidator::Validate(NumType x,NumType lo,NumType hi)
```

AST · строки 44–46

```
45 Вызывает Validate(x, IntervalClosedOpenTag(), lo, hi)
```

<a id="sym-2068630"></a>

## absl::random_internal::UniformDistributionValidator::Validate

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/mock_validators.h, строка 49 · function

```
void absl::random_internal::UniformDistributionValidator::Validate(NumType)
```

AST · строки 49–53

```
49 Пустое тело функции.
```

<a id="sym-2068631"></a>

## absl::random_internal::UniformDistributionValidator::TagLbBound

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/mock_validators.h, строка 56 · function

```
absl::string_view absl::random_internal::UniformDistributionValidator::TagLbBound(IntervalClosedOpenTag)
```

AST · строки 56–56

```
56 Возвращает "["
```

<a id="sym-2068632"></a>

## absl::random_internal::UniformDistributionValidator::TagLbBound

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/mock_validators.h, строка 57 · function

```
absl::string_view absl::random_internal::UniformDistributionValidator::TagLbBound(IntervalOpenOpenTag)
```

AST · строки 57–57

```
57 Возвращает "("
```

<a id="sym-2068633"></a>

## absl::random_internal::UniformDistributionValidator::TagLbBound

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/mock_validators.h, строка 58 · function

```
absl::string_view absl::random_internal::UniformDistributionValidator::TagLbBound(IntervalClosedClosedTag)
```

AST · строки 58–58

```
58 Возвращает "["
```

<a id="sym-2068634"></a>

## absl::random_internal::UniformDistributionValidator::TagLbBound

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/mock_validators.h, строка 59 · function

```
absl::string_view absl::random_internal::UniformDistributionValidator::TagLbBound(IntervalOpenClosedTag)
```

AST · строки 59–59

```
59 Возвращает "("
```

<a id="sym-2068635"></a>

## absl::random_internal::UniformDistributionValidator::TagUbBound

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/mock_validators.h, строка 60 · function

```
absl::string_view absl::random_internal::UniformDistributionValidator::TagUbBound(IntervalClosedOpenTag)
```

AST · строки 60–60

```
60 Возвращает ")"
```

<a id="sym-2068636"></a>

## absl::random_internal::UniformDistributionValidator::TagUbBound

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/mock_validators.h, строка 61 · function

```
absl::string_view absl::random_internal::UniformDistributionValidator::TagUbBound(IntervalOpenOpenTag)
```

AST · строки 61–61

```
61 Возвращает ")"
```

<a id="sym-2068637"></a>

## absl::random_internal::UniformDistributionValidator::TagUbBound

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/mock_validators.h, строка 62 · function

```
absl::string_view absl::random_internal::UniformDistributionValidator::TagUbBound(IntervalClosedClosedTag)
```

AST · строки 62–62

```
62 Возвращает "]"
```

<a id="sym-2068638"></a>

## absl::random_internal::UniformDistributionValidator::TagUbBound

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/mock_validators.h, строка 63 · function

```
absl::string_view absl::random_internal::UniformDistributionValidator::TagUbBound(IntervalOpenClosedTag)
```

AST · строки 63–63

```
63 Возвращает "]"
```

<a id="sym-2068639"></a>

## absl::random_internal::UniformDistributionValidator::ValidateImpl

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/mock_validators.h, строка 66 · function

```
void absl::random_internal::UniformDistributionValidator::ValidateImpl(std::true_type,NumType x,TagType tag,NumType lo,NumType hi)
```

AST · строки 66–76

```
68 Объявляет — UniformDistributionWrapper<NumType> dist(tag, lo, hi);
69 Объявляет — NumType lb = dist.a();
70 Объявляет — NumType ub = dist.b();
73 Вызывает ABSL_INTERNAL_CHECK(lb <= x && x < ub, absl::StrCat(x, " is not in ", TagLbBound(tag), lo, ", ", hi, TagUbBound(tag)))
```

<a id="sym-2068640"></a>

## absl::random_internal::UniformDistributionValidator::ValidateImpl

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/mock_validators.h, строка 79 · function

```
void absl::random_internal::UniformDistributionValidator::ValidateImpl(std::false_type,NumType x,TagType tag,NumType lo,NumType hi)
```

AST · строки 79–91

```
81 Операция — using stream_type = typename random_internal::stream_format_type<NumType>::type;
84 Объявляет — UniformDistributionWrapper<NumType> dist(tag, lo, hi);
85 Объявляет — NumType lb = dist.a();
86 Объявляет — NumType ub = dist.b();
87 Вызывает ABSL_INTERNAL_CHECK( lb <= x && x <= ub, absl::StrCat(stream_type{x}, " is not in ", TagLbBound(tag), stream_type{lo}, ", ", stream_type{hi}, TagUbBound(tag)))
```

<a id="sym-2068641"></a>

## absl::random_internal_nanobenchmark::PinThreadToCPU

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/nanobenchmark.h, строка 127 · prototype

```
void absl::random_internal_nanobenchmark::PinThreadToCPU(const int cpu=-1)
```

Комментарий исходника

```
Ensures the thread is running on the specified cpu, and no others.
Reduces noise due to desynchronized socket RDTSC and context switches.
If "cpu" is negative, pin to the currently running core.
```

<a id="sym-2068642"></a>

## absl::random_internal_nanobenchmark::InvariantTicksPerSecond

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/nanobenchmark.h, строка 132 · prototype

```
double absl::random_internal_nanobenchmark::InvariantTicksPerSecond()
```

Комментарий исходника

```
Returns tick rate, useful for converting measurements to seconds. Invariant
means the tick counter frequency is independent of CPU throttling or sleep.
This call may be expensive, callers should cache the result.
```

<a id="sym-2068643"></a>

## absl::random_internal_nanobenchmark::Measure

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/nanobenchmark.h, строка 146 · prototype

```
size_t absl::random_internal_nanobenchmark::Measure(const Func func,const void * arg,const FuncInput * inputs,const size_t num_inputs,Result * results,const Params & p=Params ())
```

Комментарий исходника

```
Precisely measures the number of ticks elapsed when calling "func" with the
given inputs, shuffled to ensure realistic branch prediction hit rates.

"func" returns a 'proof of work' to ensure its computations are not elided.
"arg" is passed to Func, or reserved for internal use by MeasureClosure.
"inputs" is an array of "num_inputs" (not necessarily unique) arguments to
"func". The values should be chosen to maximize coverage of "func". This
represents a distribution, so a value's frequency should reflect its
probability in the real application. Order does not matter; for example, a
uniform distribution over [0, 4) could be represented as {3,0,2,1}.
Returns how many Result were written to "results": one per unique input, or
zero if the measurement failed (an error message goes to stderr).
```

<a id="sym-2068644"></a>

## absl::random_internal_nanobenchmark::CallClosure

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/nanobenchmark.h, строка 152 · function

```
FuncOutput absl::random_internal_nanobenchmark::CallClosure(const void * f,const FuncInput input)
```

AST · строки 152–154

```
153 Возвращает (*reinterpret_cast<const Closure*>(f))(input)
```

<a id="sym-2068645"></a>

## absl::random_internal_nanobenchmark::MeasureClosure

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/nanobenchmark.h, строка 159 · function

```
size_t absl::random_internal_nanobenchmark::MeasureClosure(const Closure & closure,const FuncInput * inputs,const size_t num_inputs,Result * results,const Params & p=Params ())
```

AST · строки 159–166

```
163 Возвращает Measure(reinterpret_cast<Func>(&CallClosure<Closure>), reinterpret_cast<const void*>(&closure), inputs, num_inputs, results, p)
```

<a id="sym-2068646"></a>

## absl::random_internal::RandenPoolSeedSeq::generate_impl

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/nonsecure_base.h, строка 46 · function

```
void absl::random_internal::RandenPoolSeedSeq::generate_impl(ContiguousTag,Contiguous begin,Contiguous end)
```

AST · строки 46–51

```
47 Объявляет — const size_t n = static_cast<size_t>(std::distance(begin, end));
48 Объявляет — auto* a = &(*begin);
49 Вызывает RandenPool<uint8_t>::Fill( absl::MakeSpan(reinterpret_cast<uint8_t*>(a), sizeof(*a) * n))
```

<a id="sym-2068647"></a>

## absl::random_internal::RandenPoolSeedSeq::generate_impl

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/nonsecure_base.h, строка 56 · function

```
void absl::random_internal::RandenPoolSeedSeq::generate_impl(BufferTag,RandomAccessIterator begin,RandomAccessIterator end)
```

AST · строки 56–62

```
58 Объявляет — const size_t n = std::distance(begin, end);
59 Объявляет — absl::InlinedVector<uint32_t, 8> data(n, 0);
60 Вызывает RandenPool<uint32_t>::Fill(absl::MakeSpan(data.begin(), data.end()))
61 Вызывает std::copy(std::begin(data), std::end(data), begin)
```

<a id="sym-2068648"></a>

## absl::random_internal::RandenPoolSeedSeq::size

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/nonsecure_base.h, строка 67 · function

```
size_t absl::random_internal::RandenPoolSeedSeq::size()
```

AST · строки 67–67

```
67 Возвращает 0
```

<a id="sym-2068649"></a>

## absl::random_internal::RandenPoolSeedSeq::param

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/nonsecure_base.h, строка 70 · function

```
void absl::random_internal::RandenPoolSeedSeq::param(OutIterator) const
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-2068650"></a>

## absl::random_internal::RandenPoolSeedSeq::generate

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/nonsecure_base.h, строка 73 · function

```
void absl::random_internal::RandenPoolSeedSeq::generate(RandomAccessIterator begin,RandomAccessIterator end)
```

AST · строки 73–90

```
75 Если (begin != end)
76   Операция — using U = typename std::iterator_traits<RandomAccessIterator>::value_type;
82   Операция — using TagType = absl::conditional_t< (std::is_pointer<RandomAccessIterator>::value || std::is_same<RandomAccessIterator, typename std::vector<U>::iterator>::value), ContiguousTag, BufferTag>;
88   Вызывает generate_impl(TagType{}, begin, end)
```

<a id="sym-2068651"></a>

## absl::random_internal::NonsecureURBGBase::NonsecureURBGBase

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/nonsecure_base.h, строка 101 · function

```
absl::random_internal::NonsecureURBGBase::NonsecureURBGBase()
```

AST · строки 101–101

```
101 Инициализирует — : urbg_(ConstructURBG())
101 Пустое тело функции.
```

<a id="sym-2068652"></a>

## absl::random_internal::NonsecureURBGBase::NonsecureURBGBase

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/nonsecure_base.h, строка 104 · prototype

```
absl::random_internal::NonsecureURBGBase::NonsecureURBGBase(const NonsecureURBGBase &)
```

Явное объявление · строки 104–104

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2068653"></a>

## absl::random_internal::NonsecureURBGBase::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/nonsecure_base.h, строка 105 · prototype

```
NonsecureURBGBase & absl::random_internal::NonsecureURBGBase::operator =(const NonsecureURBGBase &)
```

Явное объявление · строки 105–105

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2068654"></a>

## absl::random_internal::NonsecureURBGBase::NonsecureURBGBase

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/nonsecure_base.h, строка 106 · prototype

```
absl::random_internal::NonsecureURBGBase::NonsecureURBGBase(NonsecureURBGBase &&)
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068655"></a>

## absl::random_internal::NonsecureURBGBase::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/nonsecure_base.h, строка 107 · prototype

```
NonsecureURBGBase & absl::random_internal::NonsecureURBGBase::operator =(NonsecureURBGBase &&)
```

Явное объявление · строки 107–107

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2068656"></a>

## absl::random_internal::NonsecureURBGBase::NonsecureURBGBase

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/nonsecure_base.h, строка 112 · function

```
absl::random_internal::NonsecureURBGBase::NonsecureURBGBase(SSeq && seq)
```

AST · строки 112–113

```
113 Инициализирует — : urbg_(ConstructURBG(std::forward<SSeq>(seq)))
113 Пустое тело функции.
```

<a id="sym-2068657"></a>

## absl::random_internal::NonsecureURBGBase::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/nonsecure_base.h, строка 120 · function

```
absl::random_internal::NonsecureURBGBase::result_type(min)
```

AST · строки 120–120

```
120 Возвращает (URBG::min)()
```

<a id="sym-2068658"></a>

## absl::random_internal::NonsecureURBGBase::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/nonsecure_base.h, строка 123 · function

```
absl::random_internal::NonsecureURBGBase::result_type(max)
```

AST · строки 123–123

```
123 Возвращает (URBG::max)()
```

<a id="sym-2068659"></a>

## absl::random_internal::NonsecureURBGBase::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/nonsecure_base.h, строка 126 · function

```
result_type absl::random_internal::NonsecureURBGBase::operator ()()
```

Возвращает результат urbg_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает urbg_()
```

<a id="sym-2068660"></a>

## absl::random_internal::NonsecureURBGBase::discard

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/nonsecure_base.h, строка 129 · function

```
void absl::random_internal::NonsecureURBGBase::discard(unsigned long long values)
```

Передаёт управление urbg_.discard с аргументами values. Сам вызов записан как отдельная инструкция.

AST · строки 129–131

```
130 Вызывает urbg_.discard(values)
```

<a id="sym-2068661"></a>

## absl::random_internal::NonsecureURBGBase::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/nonsecure_base.h, строка 133 · function

```
bool absl::random_internal::NonsecureURBGBase::operator ==(const NonsecureURBGBase & other) const
```

Результат определяет оператор == для левого операнда urbg_ и правого операнда other.urbg_.

AST · строки 133–135

```
134 Возвращает urbg_ == other.urbg_
```

<a id="sym-2068662"></a>

## absl::random_internal::NonsecureURBGBase::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/nonsecure_base.h, строка 137 · function

```
bool absl::random_internal::NonsecureURBGBase::operator !=(const NonsecureURBGBase & other) const
```

AST · строки 137–139

```
138 Возвращает !(urbg_ == other.urbg_)
```

<a id="sym-2068663"></a>

## absl::random_internal::NonsecureURBGBase::ConstructURBG

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/nonsecure_base.h, строка 142 · function

```
URBG absl::random_internal::NonsecureURBGBase::ConstructURBG()
```

AST · строки 142–145

```
143 Объявляет — Seeder seeder;
144 Возвращает URBG(seeder)
```

<a id="sym-2068664"></a>

## absl::random_internal::NonsecureURBGBase::ConstructURBG

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/nonsecure_base.h, строка 148 · function

```
URBG absl::random_internal::NonsecureURBGBase::ConstructURBG(SSeq && seq)
```

AST · строки 148–152

```
149 Объявляет — auto salted_seq = random_internal::MakeSaltedSeedSeq(std::forward<SSeq>(seq));
151 Возвращает URBG(salted_seq)
```

<a id="sym-2068665"></a>

## absl::random_internal::pcg_engine::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 59 · function

```
absl::random_internal::pcg_engine::result_type(min)
```

AST · строки 59–61

```
60 Возвращает (std::numeric_limits<result_type>::min)()
```

<a id="sym-2068666"></a>

## absl::random_internal::pcg_engine::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 63 · function

```
absl::random_internal::pcg_engine::result_type(max)
```

AST · строки 63–65

```
64 Возвращает (std::numeric_limits<result_type>::max)()
```

<a id="sym-2068667"></a>

## absl::random_internal::pcg_engine::pcg_engine

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 67 · function

```
absl::random_internal::pcg_engine::pcg_engine(uint64_t seed_value=0)
```

Передаёт управление seed с аргументами seed_value. Сам вызов записан как отдельная инструкция.

AST · строки 67–67

```
67 Вызывает seed(seed_value)
```

<a id="sym-2068668"></a>

## absl::random_internal::pcg_engine::pcg_engine

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 72 · function

```
absl::random_internal::pcg_engine::pcg_engine(SeedSequence && seq)
```

Передаёт управление seed с аргументами seq. Сам вызов записан как отдельная инструкция.

AST · строки 72–74

```
73 Вызывает seed(seq)
```

<a id="sym-2068669"></a>

## absl::random_internal::pcg_engine::pcg_engine

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 76 · prototype

```
absl::random_internal::pcg_engine::pcg_engine(const pcg_engine &)
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068670"></a>

## absl::random_internal::pcg_engine::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 77 · prototype

```
pcg_engine & absl::random_internal::pcg_engine::operator =(const pcg_engine &)
```

Явное объявление · строки 77–77

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2068671"></a>

## absl::random_internal::pcg_engine::pcg_engine

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 78 · prototype

```
absl::random_internal::pcg_engine::pcg_engine(pcg_engine &&)
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068672"></a>

## absl::random_internal::pcg_engine::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 79 · prototype

```
pcg_engine & absl::random_internal::pcg_engine::operator =(pcg_engine &&)
```

Явное объявление · строки 79–79

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2068673"></a>

## absl::random_internal::pcg_engine::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 81 · function

```
result_type absl::random_internal::pcg_engine::operator ()()
```

AST · строки 81–85

```
83 Записывает в state_ значение lcg(state_)
84 Возвращает Mix{}(state_)
```

<a id="sym-2068674"></a>

## absl::random_internal::pcg_engine::seed

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 87 · function

```
void absl::random_internal::pcg_engine::seed(uint64_t seed_value=0)
```

AST · строки 87–90

```
88 Объявляет — state_type tmp = seed_value;
89 Записывает в state_ значение lcg(tmp + Params::increment())
```

<a id="sym-2068675"></a>

## absl::random_internal::pcg_engine::seed

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 95 · function

```
absl::enable_if_t<!std::is_convertible<SeedSequence,uint64_t>::value,void> absl::random_internal::pcg_engine::seed(SeedSequence && seq)
```

Передаёт управление reseed с аргументами seq. Сам вызов записан как отдельная инструкция.

AST · строки 95–97

```
96 Вызывает reseed(seq)
```

<a id="sym-2068676"></a>

## absl::random_internal::pcg_engine::discard

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 99 · function

```
void absl::random_internal::pcg_engine::discard(uint64_t count)
```

AST · строки 99–99

```
99 Записывает в state_ значение advance(state_, count)
```

<a id="sym-2068677"></a>

## absl::random_internal::pcg_engine::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 101 · function

```
bool absl::random_internal::pcg_engine::operator ==(const pcg_engine & other) const
```

Результат определяет оператор == для левого операнда state_ и правого операнда other.state_.

AST · строки 101–103

```
102 Возвращает state_ == other.state_
```

<a id="sym-2068678"></a>

## absl::random_internal::pcg_engine::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 105 · function

```
bool absl::random_internal::pcg_engine::operator !=(const pcg_engine & other) const
```

AST · строки 105–105

```
105 Возвращает !(*this == other)
```

<a id="sym-2068679"></a>

## absl::random_internal::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 110 · function

```
absl::enable_if_t<(sizeof (state_type)==16),std::basic_ostream<CharT,Traits> &> absl::random_internal::operator <<(std::basic_ostream<CharT,Traits> & os,const pcg_engine & engine)
```

AST · строки 110–121

```
113 Объявляет — auto saver = random_internal::make_ostream_state_saver(os);
114 Объявляет — random_internal::stream_u128_helper<state_type> helper;
115 Вызывает helper.write(pcg_engine::params_type::multiplier(), os)
116 Операция — os << os.fill()
117 Вызывает helper.write(pcg_engine::params_type::increment(), os)
118 Операция — os << os.fill()
119 Вызывает helper.write(engine.state_, os)
120 Возвращает os
```

<a id="sym-2068680"></a>

## absl::random_internal::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 126 · function

```
absl::enable_if_t<(sizeof (state_type)<=8),std::basic_ostream<CharT,Traits> &> absl::random_internal::operator <<(std::basic_ostream<CharT,Traits> & os,const pcg_engine & engine)
```

AST · строки 126–134

```
129 Объявляет — auto saver = random_internal::make_ostream_state_saver(os);
130 Операция — os << pcg_engine::params_type::multiplier() << os.fill()
131 Операция — os << pcg_engine::params_type::increment() << os.fill()
132 Операция — os << engine.state_
133 Возвращает os
```

<a id="sym-2068681"></a>

## absl::random_internal::operator >>

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 139 · function

```
absl::enable_if_t<(sizeof (state_type)==16),std::basic_istream<CharT,Traits> &> absl::random_internal::operator >>(std::basic_istream<CharT,Traits> & is,pcg_engine & engine)
```

AST · строки 139–155

```
142 Объявляет — random_internal::stream_u128_helper<state_type> helper;
143 Объявляет — auto mult = helper.read(is);
144 Объявляет — auto inc = helper.read(is);
145 Объявляет — auto tmp = helper.read(is);
146 Если (mult != pcg_engine::params_type::multiplier() || inc != pcg_engine::params_type::increment())
149   Вызывает is.setstate(is.rdstate() | std::ios_base::failbit)
151 Если (!is.fail())
152   Записывает в engine.state_ значение tmp
154 Возвращает is
```

<a id="sym-2068682"></a>

## absl::random_internal::operator >>

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 160 · function

```
absl::enable_if_t<(sizeof (state_type)<=8),std::basic_istream<CharT,Traits> &> absl::random_internal::operator >>(std::basic_istream<CharT,Traits> & is,pcg_engine & engine)
```

AST · строки 160–174

```
163 Объявляет — state_type mult{}, inc{}, tmp{};
164 Операция — is >> mult >> inc >> tmp
165 Если (mult != pcg_engine::params_type::multiplier() || inc != pcg_engine::params_type::increment())
168   Вызывает is.setstate(is.rdstate() | std::ios_base::failbit)
170 Если (!is.fail())
171   Записывает в engine.state_ значение tmp
173 Возвращает is
```

<a id="sym-2068683"></a>

## absl::random_internal::pcg_engine::lcg

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 180 · function

```
state_type absl::random_internal::pcg_engine::lcg(state_type s)
```

AST · строки 180–182

```
181 Возвращает s * Params::multiplier() + Params::increment()
```

<a id="sym-2068684"></a>

## absl::random_internal::pcg_engine::advance

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 185 · function

```
state_type absl::random_internal::pcg_engine::advance(state_type s,uint64_t n) const
```

AST · строки 185–200

```
186 Объявляет — state_type mult = Params::multiplier();
187 Объявляет — state_type inc = Params::increment();
188 Объявляет — state_type m = 1;
189 Объявляет — state_type i = 0;
190 Цикл с условием — while (n > 0)
191   Если (n & 1)
192     Обновляет m операцией *= с mult
193     Записывает в i значение i * mult + inc
195   Записывает в inc значение (mult + 1) * inc
196   Обновляет mult операцией *= с mult
197   Обновляет n операцией >>= с 1
199 Возвращает m * s + i
```

<a id="sym-2068685"></a>

## absl::random_internal::pcg_engine::reseed

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 203 · function

```
void absl::random_internal::pcg_engine::reseed(SeedSequence & seq)
```

AST · строки 203–216

```
204 Операция — using sequence_result_type = typename SeedSequence::result_type;
205 Объявляет — constexpr size_t kBufferSize = sizeof(state_type) / sizeof(sequence_result_type);
207 Объявляет — sequence_result_type buffer[kBufferSize];
208 Вызывает seq.generate(std::begin(buffer), std::end(buffer))
210 Объявляет — state_type tmp = buffer[0];
211 Цикл — for (size_t i = 1; i < kBufferSize; i++)
212   Обновляет tmp операцией <<= с (sizeof(sequence_result_type) * 8)
213   Обновляет tmp операцией |= с buffer[i]
215 Записывает в state_ значение lcg(tmp + params_type::increment())
```

<a id="sym-2068686"></a>

## absl::random_internal::pcg128_params::multiplier

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 225 · function

```
state_type absl::random_internal::pcg128_params::multiplier()
```

Возвращает результат absl::MakeUint128 с аргументами kMultA, kMultB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–227

```
226 Возвращает absl::MakeUint128(kMultA, kMultB)
```

<a id="sym-2068687"></a>

## absl::random_internal::pcg128_params::increment

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 228 · function

```
state_type absl::random_internal::pcg128_params::increment()
```

Возвращает результат absl::MakeUint128 с аргументами kIncA, kIncB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–230

```
229 Возвращает absl::MakeUint128(kIncA, kIncB)
```

<a id="sym-2068688"></a>

## absl::random_internal::pcg_xsl_rr_128_64::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 239 · function

```
uint64_t absl::random_internal::pcg_xsl_rr_128_64::operator ()(state_type state)
```

AST · строки 239–245

```
241 Объявляет — uint64_t rotate = static_cast<uint64_t>(state >> 122u);
242 Обновляет state операцией ^= с state >> 64
243 Объявляет — uint64_t s = static_cast<uint64_t>(state);
244 Возвращает rotr(s, static_cast<int>(rotate))
```

<a id="sym-2068689"></a>

## absl::random_internal::pcg64_params::multiplier

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 254 · function

```
state_type absl::random_internal::pcg64_params::multiplier()
```

AST · строки 254–254

```
254 Возвращает kMult
```

<a id="sym-2068690"></a>

## absl::random_internal::pcg64_params::increment

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 255 · function

```
state_type absl::random_internal::pcg64_params::increment()
```

AST · строки 255–255

```
255 Возвращает kInc
```

<a id="sym-2068691"></a>

## absl::random_internal::pcg_xsh_rr_64_32::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pcg_engine.h, строка 263 · function

```
uint32_t absl::random_internal::pcg_xsh_rr_64_32::operator ()(uint64_t state)
```

AST · строки 263–266

```
264 Возвращает rotr(static_cast<uint32_t>(((state >> 18) ^ state) >> 27), state >> 59)
```

<a id="sym-2068692"></a>

## absl::random_internal::RandenPool::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pool_urbg.h, строка 40 · function

```
absl::random_internal::RandenPool::result_type(min)
```

AST · строки 40–42

```
41 Возвращает (std::numeric_limits<result_type>::min)()
```

<a id="sym-2068693"></a>

## absl::random_internal::RandenPool::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pool_urbg.h, строка 44 · function

```
absl::random_internal::RandenPool::result_type(max)
```

AST · строки 44–46

```
45 Возвращает (std::numeric_limits<result_type>::max)()
```

<a id="sym-2068694"></a>

## absl::random_internal::RandenPool::RandenPool

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pool_urbg.h, строка 48 · function

```
absl::random_internal::RandenPool::RandenPool()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-2068695"></a>

## absl::random_internal::RandenPool::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pool_urbg.h, строка 51 · function

```
result_type absl::random_internal::RandenPool::operator ()()
```

Возвращает результат Generate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает Generate()
```

<a id="sym-2068696"></a>

## absl::random_internal::RandenPool::Fill

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pool_urbg.h, строка 54 · prototype

```
void absl::random_internal::RandenPool::Fill(absl::Span<result_type> data)
```

Комментарий исходника

```
Fill data with random values.
```

<a id="sym-2068697"></a>

## absl::random_internal::RandenPool::Generate

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pool_urbg.h, строка 58 · prototype

```
result_type absl::random_internal::RandenPool::Generate()
```

Комментарий исходника

```
Generate returns a single value.
```

<a id="sym-2068698"></a>

## absl::random_internal::PoolURBG::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pool_urbg.h, строка 91 · function

```
absl::random_internal::PoolURBG::result_type(min)
```

AST · строки 91–93

```
92 Возвращает (std::numeric_limits<result_type>::min)()
```

<a id="sym-2068699"></a>

## absl::random_internal::PoolURBG::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pool_urbg.h, строка 95 · function

```
absl::random_internal::PoolURBG::result_type(max)
```

AST · строки 95–97

```
96 Возвращает (std::numeric_limits<result_type>::max)()
```

<a id="sym-2068700"></a>

## absl::random_internal::PoolURBG::PoolURBG

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pool_urbg.h, строка 99 · function

```
absl::random_internal::PoolURBG::PoolURBG()
```

AST · строки 99–99

```
99 Инициализирует — : next_(kInitialBuffer)
99 Пустое тело функции.
```

<a id="sym-2068701"></a>

## absl::random_internal::PoolURBG::PoolURBG

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pool_urbg.h, строка 102 · function

```
absl::random_internal::PoolURBG::PoolURBG(const PoolURBG &)
```

AST · строки 102–102

```
102 Инициализирует — : next_(kInitialBuffer)
102 Пустое тело функции.
```

<a id="sym-2068702"></a>

## absl::random_internal::PoolURBG::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pool_urbg.h, строка 103 · function

```
const PoolURBG & absl::random_internal::PoolURBG::operator =(const PoolURBG &)
```

Границы Ctags · строки 103–106

```
104 Записывает в next_ значение kInitialBuffer
105 Возвращает *this
```

<a id="sym-2068703"></a>

## absl::random_internal::PoolURBG::PoolURBG

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pool_urbg.h, строка 109 · prototype

```
absl::random_internal::PoolURBG::PoolURBG(PoolURBG &&)
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068704"></a>

## absl::random_internal::PoolURBG::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pool_urbg.h, строка 110 · prototype

```
PoolURBG & absl::random_internal::PoolURBG::operator =(PoolURBG &&)
```

Явное объявление · строки 110–110

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2068705"></a>

## absl::random_internal::PoolURBG::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/pool_urbg.h, строка 112 · function

```
result_type absl::random_internal::PoolURBG::operator ()()
```

AST · строки 112–119

```
113 Если (next_ >= kBufferSize)
114   Записывает в next_ значение (kBufferSize > 2 && next_ > kBufferSize) ? kHalfBuffer : 0
115   Вызывает PoolType::Fill(SpanType(reinterpret_cast<unsigned_type*>(state_ + next_), kBufferSize - next_))
118 Возвращает state_[next_++]
```

<a id="sym-2068706"></a>

## absl::random_internal::Randen::~Randen

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen.h, строка 40 · prototype

```
absl::random_internal::Randen::~Randen()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068707"></a>

## absl::random_internal::Randen::Randen

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen.h, строка 42 · prototype

```
absl::random_internal::Randen::Randen()
```

Реализация для этой записи пока не установлена.

<a id="sym-2068708"></a>

## absl::random_internal::Randen::Generate

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen.h, строка 47 · function

```
void absl::random_internal::Randen::Generate(void * state) const
```

AST · строки 47–62

```
48 Ветка препроцессора — #if ABSL_RANDOM_INTERNAL_AES_DISPATCH
50   Если (has_crypto_)
51     Вызывает RandenHwAes::Generate(keys_, state)
52   Иначе
53     Вызывает RandenSlow::Generate(keys_, state)
55   Ветка препроцессора — #elif ABSL_HAVE_ACCELERATED_AES
57     Вызывает RandenHwAes::Generate(keys_, state)
58     Ветка препроцессора — #else
60       Вызывает RandenSlow::Generate(keys_, state)
```

<a id="sym-2068709"></a>

## absl::random_internal::Randen::Absorb

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen.h, строка 68 · function

```
void absl::random_internal::Randen::Absorb(const void * seed,void * state) const
```

AST · строки 68–83

```
69 Ветка препроцессора — #if ABSL_RANDOM_INTERNAL_AES_DISPATCH
71   Если (has_crypto_)
72     Вызывает RandenHwAes::Absorb(seed, state)
73   Иначе
74     Вызывает RandenSlow::Absorb(seed, state)
76   Ветка препроцессора — #elif ABSL_HAVE_ACCELERATED_AES
78     Вызывает RandenHwAes::Absorb(seed, state)
79     Ветка препроцессора — #else
81       Вызывает RandenSlow::Absorb(seed, state)
```

<a id="sym-2068710"></a>

## absl::random_internal::CPUSupportsRandenHwAes

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen_detect.h, строка 27 · prototype

```
bool absl::random_internal::CPUSupportsRandenHwAes()
```

Комментарий исходника

```
Returns whether the current CPU supports RandenHwAes implementation.
This typically involves supporting cryptographic extensions on whichever
platform is currently running.
```

<a id="sym-2068711"></a>

## absl::random_internal::randen_engine::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen_engine.h, строка 53 · function

```
absl::random_internal::randen_engine::result_type(min)
```

AST · строки 53–55

```
54 Возвращает (std::numeric_limits<result_type>::min)()
```

<a id="sym-2068712"></a>

## absl::random_internal::randen_engine::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen_engine.h, строка 57 · function

```
absl::random_internal::randen_engine::result_type(max)
```

AST · строки 57–59

```
58 Возвращает (std::numeric_limits<result_type>::max)()
```

<a id="sym-2068713"></a>

## absl::random_internal::randen_engine::randen_engine

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen_engine.h, строка 61 · function

```
absl::random_internal::randen_engine::randen_engine()
```

AST · строки 61–61

```
61 Инициализирует — : randen_engine(0)
61 Пустое тело функции.
```

<a id="sym-2068714"></a>

## absl::random_internal::randen_engine::randen_engine

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen_engine.h, строка 62 · function

```
absl::random_internal::randen_engine::randen_engine(result_type seed_value)
```

Передаёт управление seed с аргументами seed_value. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает seed(seed_value)
```

<a id="sym-2068715"></a>

## absl::random_internal::randen_engine::randen_engine

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen_engine.h, строка 67 · function

```
absl::random_internal::randen_engine::randen_engine(SeedSequence && seq)
```

Передаёт управление seed с аргументами seq. Сам вызов записан как отдельная инструкция.

AST · строки 67–69

```
68 Вызывает seed(seq)
```

<a id="sym-2068716"></a>

## absl::random_internal::randen_engine::randen_engine

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen_engine.h, строка 72 · function

```
absl::random_internal::randen_engine::randen_engine(const randen_engine & other)
```

AST · строки 72–75

```
73 Инициализирует — : next_(other.next_), impl_(other.impl_)
74 Вызывает std::memcpy(state(), other.state(), kStateSizeT * sizeof(result_type))
```

<a id="sym-2068717"></a>

## absl::random_internal::randen_engine::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen_engine.h, строка 76 · function

```
randen_engine & absl::random_internal::randen_engine::operator =(const randen_engine & other)
```

Границы Ctags · строки 76–81

```
77 Записывает в next_ значение other.next_
78 Записывает в impl_ значение other.impl_
79 Вызывает std::memcpy(state(), other.state(), kStateSizeT * sizeof(result_type))
80 Возвращает *this
```

<a id="sym-2068718"></a>

## absl::random_internal::randen_engine::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen_engine.h, строка 84 · function

```
result_type absl::random_internal::randen_engine::operator ()()
```

AST · строки 84–92

```
86 Объявляет — auto* begin = state();
87 Если (next_ >= kStateSizeT)
88   Записывает в next_ значение kCapacityT
89   Вызывает impl_.Generate(begin)
91 Возвращает little_endian::ToHost(begin[next_++])
```

<a id="sym-2068719"></a>

## absl::random_internal::randen_engine::seed

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen_engine.h, строка 97 · function

```
absl::enable_if_t<!std::is_convertible<SeedSequence,result_type>::value> absl::random_internal::randen_engine::seed(SeedSequence && seq)
```

AST · строки 97–101

```
99 Вызывает seed()
100 Вызывает reseed(seq)
```

<a id="sym-2068720"></a>

## absl::random_internal::randen_engine::seed

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen_engine.h, строка 103 · function

```
void absl::random_internal::randen_engine::seed(result_type seed_value=0)
```

AST · строки 103–110

```
104 Записывает в next_ значение kStateSizeT
107 Объявляет — auto* begin = state();
108 Вызывает std::fill(begin, begin + kCapacityT, 0)
109 Вызывает std::fill(begin + kCapacityT, begin + kStateSizeT, seed_value)
```

<a id="sym-2068721"></a>

## absl::random_internal::randen_engine::reseed

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen_engine.h, строка 116 · function

```
void absl::random_internal::randen_engine::reseed(SeedSequence & seq)
```

AST · строки 116–166

```
117 Операция — using sequence_result_type = typename SeedSequence::result_type;
118 Операция — static_assert(sizeof(sequence_result_type) == 4, "SeedSequence::result_type must be 32-bit");
120 Объявляет — constexpr size_t kBufferSize = Randen::kSeedBytes / sizeof(sequence_result_type);
122 Объявляет — alignas(16) sequence_result_type buffer[kBufferSize];
129 Объявляет — const size_t entropy_size = seq.size();
130 Если (entropy_size < kBufferSize)
132   Объявляет — const size_t requested_entropy = (entropy_size == 0) ? 8u : entropy_size;
133   Вызывает std::fill(buffer + requested_entropy, buffer + kBufferSize, 0)
134   Вызывает seq.generate(buffer, buffer + requested_entropy)
135   Ветка препроцессора — #ifdef ABSL_IS_BIG_ENDIAN
138     Перебор — for (sequence_result_type& e : buffer)
139       Записывает в e значение absl::little_endian::FromHost(e)
148   Объявляет — size_t dst = kBufferSize;
149   Цикл с условием — while (dst > 7)
151     Обновляет dst операцией -= с 4
152     Объявляет — size_t src = dst >> 1;
154     Вызывает std::swap(buffer[--dst], buffer[--src])
155     Вызывает std::swap(buffer[--dst], buffer[--src])
156     Вызывает std::swap(buffer[--dst], buffer[--src])
157     Вызывает std::swap(buffer[--dst], buffer[--src])
159 Иначе
160   Вызывает seq.generate(buffer, buffer + kBufferSize)
162 Вызывает impl_.Absorb(buffer, state())
165 Записывает в next_ значение kStateSizeT
```

<a id="sym-2068722"></a>

## absl::random_internal::randen_engine::discard

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen_engine.h, строка 168 · function

```
void absl::random_internal::randen_engine::discard(uint64_t count)
```

AST · строки 168–181

```
169 Объявляет — uint64_t step = std::min<uint64_t>(kStateSizeT - next_, count);
170 Обновляет count операцией -= с step
172 Объявляет — constexpr uint64_t kRateT = kStateSizeT - kCapacityT;
173 Объявляет — auto* begin = state();
174 Цикл с условием — while (count > 0)
175   Записывает в next_ значение kCapacityT
176   Вызывает impl_.Generate(*reinterpret_cast<result_type(*)[kStateSizeT]>(begin))
177   Записывает в step значение std::min<uint64_t>(kRateT, count)
178   Обновляет count операцией -= с step
180 Обновляет next_ операцией += с step
```

<a id="sym-2068723"></a>

## absl::random_internal::randen_engine::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen_engine.h, строка 183 · function

```
bool absl::random_internal::randen_engine::operator ==(const randen_engine & other) const
```

AST · строки 183–187

```
184 Объявляет — const auto* begin = state();
185 Возвращает next_ == other.next_ && std::equal(begin, begin + kStateSizeT, other.state())
```

<a id="sym-2068724"></a>

## absl::random_internal::randen_engine::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen_engine.h, строка 189 · function

```
bool absl::random_internal::randen_engine::operator !=(const randen_engine & other) const
```

AST · строки 189–191

```
190 Возвращает !(*this == other)
```

<a id="sym-2068725"></a>

## absl::random_internal::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen_engine.h, строка 194 · function

```
std::basic_ostream<CharT,Traits> & absl::random_internal::operator <<(std::basic_ostream<CharT,Traits> & os,const randen_engine<T> & engine)
```

AST · строки 194–210

```
197 Операция — using numeric_type = typename random_internal::stream_format_type<result_type>::type;
199 Объявляет — auto saver = random_internal::make_ostream_state_saver(os);
200 Объявляет — auto* it = engine.state();
201 Цикл — for (auto* end = it + kStateSizeT; it < end; ++it)
205   Операция — os << static_cast<numeric_type>(little_endian::FromHost(*it)) << os.fill()
208 Операция — os << engine.next_
209 Возвращает os
```

<a id="sym-2068726"></a>

## absl::random_internal::operator >>

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen_engine.h, строка 213 · function

```
std::basic_istream<CharT,Traits> & absl::random_internal::operator >>(std::basic_istream<CharT,Traits> & is,randen_engine<T> & engine)
```

AST · строки 213–234

```
216 Операция — using numeric_type = typename random_internal::stream_format_type<result_type>::type;
218 Объявляет — result_type state[kStateSizeT];
219 Объявляет — size_t next;
220 Перебор — for (auto& elem : state)
223   Объявляет — numeric_type value;
224   Операция — is >> value
225   Записывает в elem значение little_endian::ToHost(static_cast<result_type>(value))
227 Операция — is >> next
228 Если (is.fail())
229   Возвращает is
231 Вызывает std::memcpy(engine.state(), state, sizeof(state))
232 Записывает в engine.next_ значение next
233 Возвращает is
```

<a id="sym-2068727"></a>

## absl::random_internal::randen_engine::state

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen_engine.h, строка 244 · function

```
result_type * absl::random_internal::randen_engine::state()
```

AST · строки 244–248

```
245 Возвращает reinterpret_cast<result_type*>( (reinterpret_cast<uintptr_t>(&raw_state_) & 0xf) ? (raw_state_ + 8) : raw_state_)
```

<a id="sym-2068728"></a>

## absl::random_internal::randen_engine::state

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen_engine.h, строка 249 · function

```
const result_type * absl::random_internal::randen_engine::state() const
```

AST · строки 249–251

```
250 Возвращает const_cast<randen_engine*>(this)->state()
```

<a id="sym-2068729"></a>

## absl::random_internal::RandenHwAes::Generate

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen_hwaes.h, строка 36 · prototype

```
void absl::random_internal::RandenHwAes::Generate(const void * keys,void * state_void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068730"></a>

## absl::random_internal::RandenHwAes::Absorb

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen_hwaes.h, строка 37 · prototype

```
void absl::random_internal::RandenHwAes::Absorb(const void * seed_void,void * state_void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068731"></a>

## absl::random_internal::RandenHwAes::GetKeys

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen_hwaes.h, строка 38 · prototype

```
const void * absl::random_internal::RandenHwAes::GetKeys()
```

Реализация для этой записи пока не установлена.

<a id="sym-2068732"></a>

## absl::random_internal::HasRandenHwAesImplementation

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen_hwaes.h, строка 44 · prototype

```
bool absl::random_internal::HasRandenHwAesImplementation()
```

Комментарий исходника

```
HasRandenHwAesImplementation returns true when there is an accelerated
implementation, and false otherwise.  If there is no implementation,
then attempting to use it will abort the program.
```

<a id="sym-2068733"></a>

## absl::random_internal::RandenSlow::Generate

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen_slow.h, строка 31 · prototype

```
void absl::random_internal::RandenSlow::Generate(const void * keys,void * state_void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068734"></a>

## absl::random_internal::RandenSlow::Absorb

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen_slow.h, строка 32 · prototype

```
void absl::random_internal::RandenSlow::Absorb(const void * seed_void,void * state_void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068735"></a>

## absl::random_internal::RandenSlow::GetKeys

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/randen_slow.h, строка 33 · prototype

```
const void * absl::random_internal::RandenSlow::GetKeys()
```

Реализация для этой записи пока не установлена.

<a id="sym-2068736"></a>

## absl::random_internal::SaltedSeedSeq::SaltedSeedSeq

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/salted_seed_seq.h, строка 51 · function

```
absl::random_internal::SaltedSeedSeq::SaltedSeedSeq()
```

AST · строки 51–51

```
51 Инициализирует — : seq_(absl::make_unique<SSeq>())
51 Пустое тело функции.
```

<a id="sym-2068737"></a>

## absl::random_internal::SaltedSeedSeq::SaltedSeedSeq

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/salted_seed_seq.h, строка 54 · function

```
absl::random_internal::SaltedSeedSeq::SaltedSeedSeq(Iterator begin,Iterator end)
```

AST · строки 54–55

```
55 Инициализирует — : seq_(absl::make_unique<SSeq>(begin, end))
55 Пустое тело функции.
```

<a id="sym-2068738"></a>

## absl::random_internal::SaltedSeedSeq::SaltedSeedSeq

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/salted_seed_seq.h, строка 58 · function

```
absl::random_internal::SaltedSeedSeq::SaltedSeedSeq(std::initializer_list<T> il)
```

AST · строки 58–59

```
59 Инициализирует — : SaltedSeedSeq(il.begin(), il.end())
59 Пустое тело функции.
```

<a id="sym-2068739"></a>

## absl::random_internal::SaltedSeedSeq::SaltedSeedSeq

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/salted_seed_seq.h, строка 61 · prototype

```
absl::random_internal::SaltedSeedSeq::SaltedSeedSeq(const SaltedSeedSeq &)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2068740"></a>

## absl::random_internal::SaltedSeedSeq::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/salted_seed_seq.h, строка 62 · prototype

```
SaltedSeedSeq & absl::random_internal::SaltedSeedSeq::operator =(const SaltedSeedSeq &)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2068741"></a>

## absl::random_internal::SaltedSeedSeq::SaltedSeedSeq

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/salted_seed_seq.h, строка 64 · prototype

```
absl::random_internal::SaltedSeedSeq::SaltedSeedSeq(SaltedSeedSeq &&)
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068742"></a>

## absl::random_internal::SaltedSeedSeq::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/salted_seed_seq.h, строка 65 · prototype

```
SaltedSeedSeq & absl::random_internal::SaltedSeedSeq::operator =(SaltedSeedSeq &&)
```

Явное объявление · строки 65–65

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2068743"></a>

## absl::random_internal::SaltedSeedSeq::generate

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/salted_seed_seq.h, строка 68 · function

```
void absl::random_internal::SaltedSeedSeq::generate(RandomAccessIterator begin,RandomAccessIterator end)
```

AST · строки 68–83

```
69 Операция — using U = typename std::iterator_traits<RandomAccessIterator>::value_type;
74 Операция — using TagType = absl::conditional_t< (std::is_same<U, uint32_t>::value && (std::is_pointer<RandomAccessIterator>::value || std::is_same<RandomAccessIterator, typename std::vector<U>::iterator>::value)), ContiguousAndUint32Tag, DefaultTag>;
80 Если (begin != end)
81   Вызывает generate_impl(TagType{}, begin, end, std::distance(begin, end))
```

<a id="sym-2068744"></a>

## absl::random_internal::SaltedSeedSeq::param

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/salted_seed_seq.h, строка 86 · function

```
void absl::random_internal::SaltedSeedSeq::param(OutIterator out) const
```

Передаёт управление seq_->param с аргументами out. Сам вызов записан как отдельная инструкция.

AST · строки 86–88

```
87 Вызывает seq_->param(out)
```

<a id="sym-2068745"></a>

## absl::random_internal::SaltedSeedSeq::size

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/salted_seed_seq.h, строка 90 · function

```
size_t absl::random_internal::SaltedSeedSeq::size() const
```

Возвращает результат seq_->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает seq_->size()
```

<a id="sym-2068746"></a>

## absl::random_internal::SaltedSeedSeq::generate_impl

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/salted_seed_seq.h, строка 100 · function

```
void absl::random_internal::SaltedSeedSeq::generate_impl(ContiguousAndUint32Tag,Contiguous begin,Contiguous end,size_t n)
```

AST · строки 100–106

```
102 Вызывает seq_->generate(begin, end)
103 Объявляет — const uint32_t salt = absl::random_internal::GetSaltMaterial().value_or(0);
104 Объявляет — auto span = absl::Span<uint32_t>(&*begin, n);
105 Вызывает MixIntoSeedMaterial(absl::MakeConstSpan(&salt, 1), span)
```

<a id="sym-2068747"></a>

## absl::random_internal::SaltedSeedSeq::generate_impl

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/salted_seed_seq.h, строка 113 · function

```
void absl::random_internal::SaltedSeedSeq::generate_impl(DefaultTag,RandomAccessIterator begin,RandomAccessIterator,size_t n)
```

AST · строки 113–120

```
117 Объявляет — absl::InlinedVector<uint32_t, 8> data(n, 0);
118 Вызывает generate_impl(ContiguousAndUint32Tag{}, data.begin(), data.end(), n)
119 Вызывает std::copy(data.begin(), data.end(), begin)
```

<a id="sym-2068748"></a>

## absl::random_internal::MakeSaltedSeedSeq

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/salted_seed_seq.h, строка 152 · function

```
SaltedSeedSeq<typename std::decay<SSeq>::type> absl::random_internal::MakeSaltedSeedSeq(SSeq && seq)
```

AST · строки 152–159

```
153 Операция — using sseq_type = typename std::decay<SSeq>::type;
154 Операция — using result_type = typename sseq_type::result_type;
156 Объявляет — absl::InlinedVector<result_type, 8> data;
157 Вызывает seq.param(std::back_inserter(data))
158 Возвращает SaltedSeedSeq<sseq_type>(data.begin(), data.end())
```

<a id="sym-2068749"></a>

## absl::random_internal::SeedBitsToBlocks

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/seed_material.h, строка 35 · function

```
size_t absl::random_internal::SeedBitsToBlocks(size_t seed_size)
```

AST · строки 35–37

```
36 Возвращает (seed_size + 31) / 32
```

<a id="sym-2068750"></a>

## absl::random_internal::ReadSeedMaterialFromOSEntropy

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/seed_material.h, строка 58 · prototype

```
ABSL_MUST_USE_RESULT bool absl::random_internal::ReadSeedMaterialFromOSEntropy(absl::Span<uint32_t> values)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068751"></a>

## absl::random_internal::ReadSeedMaterialFromURBG

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/seed_material.h, строка 68 · function

```
ABSL_MUST_USE_RESULT bool absl::random_internal::ReadSeedMaterialFromURBG(URBG * urbg,absl::Span<uint32_t> values)
```

AST · строки 68–81

```
70 Объявляет — random_internal::FastUniformBits<uint32_t> distr;
72 Вызывает assert(urbg != nullptr && values.data() != nullptr)
73 Если (urbg == nullptr || values.data() == nullptr)
74   Возвращает false
77 Перебор — for (uint32_t& seed_value : values)
78   Записывает в seed_value значение distr(*urbg)
80 Возвращает true
```

<a id="sym-2068752"></a>

## absl::random_internal::MixIntoSeedMaterial

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/seed_material.h, строка 90 · prototype

```
void absl::random_internal::MixIntoSeedMaterial(absl::Span<const uint32_t> sequence,absl::Span<uint32_t> seed_material)
```

Комментарий исходника

```
Mixes given sequence of values with into given sequence of seed material.
Time complexity of this function is O(sequence.size() *
seed_material.size()).

Algorithm is based on code available at
https://gist.github.com/imneme/540829265469e673d045
by Melissa O'Neill.
```

<a id="sym-2068753"></a>

## absl::random_internal::GetSaltMaterial

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/seed_material.h, строка 98 · prototype

```
absl::optional<uint32_t> absl::random_internal::GetSaltMaterial()
```

Комментарий исходника

```
Returns salt value.

Salt is obtained only once and stored in static variable.

May return empty value if optaining the salt was not possible.
```

<a id="sym-2068754"></a>

## absl::random_internal::sequence_urbg::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/sequence_urbg.h, строка 37 · function

```
absl::random_internal::sequence_urbg::result_type(min)
```

AST · строки 37–39

```
38 Возвращает (std::numeric_limits<result_type>::min)()
```

<a id="sym-2068755"></a>

## absl::random_internal::sequence_urbg::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/sequence_urbg.h, строка 40 · function

```
absl::random_internal::sequence_urbg::result_type(max)
```

AST · строки 40–42

```
41 Возвращает (std::numeric_limits<result_type>::max)()
```

<a id="sym-2068756"></a>

## absl::random_internal::sequence_urbg::sequence_urbg

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/sequence_urbg.h, строка 44 · function

```
absl::random_internal::sequence_urbg::sequence_urbg(std::initializer_list<result_type> data)
```

AST · строки 44–44

```
44 Инициализирует — : i_(0), data_(data)
44 Пустое тело функции.
```

<a id="sym-2068757"></a>

## absl::random_internal::sequence_urbg::reset

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/sequence_urbg.h, строка 45 · function

```
void absl::random_internal::sequence_urbg::reset()
```

Выполняет присваивание i_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–45

```
45 Записывает в i_ значение 0
```

<a id="sym-2068758"></a>

## absl::random_internal::sequence_urbg::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/sequence_urbg.h, строка 47 · function

```
result_type absl::random_internal::sequence_urbg::operator ()()
```

AST · строки 47–47

```
47 Возвращает data_[i_++ % data_.size()]
```

<a id="sym-2068759"></a>

## absl::random_internal::sequence_urbg::invocations

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/sequence_urbg.h, строка 49 · function

```
size_t absl::random_internal::sequence_urbg::invocations() const
```

AST · строки 49–49

```
49 Возвращает i_
```

<a id="sym-2068760"></a>

## absl::random_internal::is_widening_convertible::rank

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/traits.h, строка 50 · function

```
int absl::random_internal::is_widening_convertible::rank()
```

AST · строки 50–53

```
51 Возвращает !std::numeric_limits<T>::is_integer + std::numeric_limits<T>::is_signed
```

<a id="sym-2068761"></a>

## absl::random_internal::BitWidth

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/traits.h, строка 133 · function

```
int absl::random_internal::BitWidth(T v)
```

AST · строки 133–143

```
137 Объявляет — constexpr int half_bits = sizeof(T) * 8 / 2;
138 Если (sizeof(T) == 16 && (v >> half_bits) != 0)
139   Возвращает bit_width(static_cast<uint64_t>(v >> half_bits)) + half_bits
140 Иначе
141   Возвращает bit_width(static_cast<uint64_t>(v))
```

<a id="sym-2068762"></a>

## absl::random_internal::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/uniform_helper.h, строка 43 · function

```
bool absl::random_internal::operator ==(TagTypeCompare<T>,TagTypeCompare<T>)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–46

```
45 Возвращает true
```

<a id="sym-2068763"></a>

## absl::random_internal::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/uniform_helper.h, строка 48 · function

```
bool absl::random_internal::operator !=(TagTypeCompare<T>,TagTypeCompare<T>)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–50

```
49 Возвращает false
```

<a id="sym-2068764"></a>

## absl::random_internal::uniform_lower_bound

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/uniform_helper.h, строка 107 · function

```
absl::random_internal::uniform_lower_bound(Tag,IntType a,IntType)
```

AST · строки 107–109

```
108 Возвращает a < (std::numeric_limits<IntType>::max)() ? (a + 1) : a
```

<a id="sym-2068765"></a>

## absl::random_internal::uniform_lower_bound

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/uniform_helper.h, строка 118 · function

```
absl::random_internal::uniform_lower_bound(Tag,FloatType a,FloatType b)
```

Возвращает результат std::nextafter с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–120

```
119 Возвращает std::nextafter(a, b)
```

<a id="sym-2068766"></a>

## absl::random_internal::uniform_lower_bound

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/uniform_helper.h, строка 127 · function

```
absl::random_internal::uniform_lower_bound(Tag,NumType a,NumType)
```

AST · строки 127–129

```
128 Возвращает a
```

<a id="sym-2068767"></a>

## absl::random_internal::uniform_upper_bound

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/uniform_helper.h, строка 138 · function

```
absl::random_internal::uniform_upper_bound(Tag,IntType,IntType b)
```

AST · строки 138–140

```
139 Возвращает b > (std::numeric_limits<IntType>::min)() ? (b - 1) : b
```

<a id="sym-2068768"></a>

## absl::random_internal::uniform_upper_bound

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/uniform_helper.h, строка 149 · function

```
absl::random_internal::uniform_upper_bound(Tag,FloatType,FloatType b)
```

AST · строки 149–151

```
150 Возвращает b
```

<a id="sym-2068769"></a>

## absl::random_internal::uniform_upper_bound

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/uniform_helper.h, строка 160 · function

```
absl::random_internal::uniform_upper_bound(Tag,IntType,IntType b)
```

AST · строки 160–162

```
161 Возвращает b
```

<a id="sym-2068770"></a>

## absl::random_internal::uniform_upper_bound

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/uniform_helper.h, строка 171 · function

```
absl::random_internal::uniform_upper_bound(Tag,FloatType,FloatType b)
```

AST · строки 171–173

```
172 Возвращает std::nextafter(b, (std::numeric_limits<FloatType>::max)())
```

<a id="sym-2068771"></a>

## absl::random_internal::is_uniform_range_valid

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/uniform_helper.h, строка 199 · function

```
absl::enable_if_t<std::is_floating_point<FloatType>::value,bool> absl::random_internal::is_uniform_range_valid(FloatType a,FloatType b)
```

AST · строки 199–201

```
200 Возвращает a <= b && std::isfinite(b - a)
```

<a id="sym-2068772"></a>

## absl::random_internal::is_uniform_range_valid

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/uniform_helper.h, строка 205 · function

```
absl::enable_if_t<IsIntegral<IntType>::value,bool> absl::random_internal::is_uniform_range_valid(IntType a,IntType b)
```

Результат определяет оператор <= для левого операнда a и правого операнда b.

AST · строки 205–207

```
206 Возвращает a <= b
```

<a id="sym-2068773"></a>

## absl::random_internal::UniformDistributionWrapper::UniformDistributionWrapper

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/uniform_helper.h, строка 225 · function

```
absl::random_internal::UniformDistributionWrapper::UniformDistributionWrapper(TagType,NumType lo,NumType hi)
```

AST · строки 225–228

```
226 Инициализирует — : UniformDistribution<NumType>( uniform_lower_bound<NumType>(TagType{}, lo, hi), uniform_upper_bound<NumType>(TagType{}, lo, hi))
228 Пустое тело функции.
```

<a id="sym-2068774"></a>

## absl::random_internal::UniformDistributionWrapper::UniformDistributionWrapper

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/uniform_helper.h, строка 230 · function

```
absl::random_internal::UniformDistributionWrapper::UniformDistributionWrapper(NumType lo,NumType hi)
```

AST · строки 230–233

```
231 Инициализирует — : UniformDistribution<NumType>( uniform_lower_bound<NumType>(IntervalClosedOpenTag(), lo, hi), uniform_upper_bound<NumType>(IntervalClosedOpenTag(), lo, hi))
233 Пустое тело функции.
```

<a id="sym-2068775"></a>

## absl::random_internal::UniformDistributionWrapper::UniformDistributionWrapper

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/uniform_helper.h, строка 235 · function

```
absl::random_internal::UniformDistributionWrapper::UniformDistributionWrapper()
```

AST · строки 235–237

```
236 Инициализирует — : UniformDistribution<NumType>(std::numeric_limits<NumType>::lowest(), (std::numeric_limits<NumType>::max)())
237 Пустое тело функции.
```

<a id="sym-2068776"></a>

## absl::random_internal::wide_multiply::multiply

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/wide_multiply.h, строка 44 · function

```
result_type absl::random_internal::wide_multiply::multiply(input_type a,input_type b)
```

AST · строки 44–46

```
45 Возвращает static_cast<result_type>(a) * b
```

<a id="sym-2068777"></a>

## absl::random_internal::wide_multiply::hi

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/wide_multiply.h, строка 48 · function

```
input_type absl::random_internal::wide_multiply::hi(result_type r)
```

AST · строки 48–50

```
49 Возвращает static_cast<input_type>(r >> kN)
```

<a id="sym-2068778"></a>

## absl::random_internal::wide_multiply::lo

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/wide_multiply.h, строка 51 · function

```
input_type absl::random_internal::wide_multiply::lo(result_type r)
```

AST · строки 51–51

```
51 Возвращает static_cast<input_type>(r)
```

<a id="sym-2068779"></a>

## absl::random_internal::MultiplyU128ToU256

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/wide_multiply.h, строка 58 · function

```
U256 absl::random_internal::MultiplyU128ToU256(uint128 a,uint128 b)
```

AST · строки 58–76

```
59 Объявляет — const uint128 a00 = static_cast<uint64_t>(a);
60 Объявляет — const uint128 a64 = a >> 64;
61 Объявляет — const uint128 b00 = static_cast<uint64_t>(b);
62 Объявляет — const uint128 b64 = b >> 64;
64 Объявляет — const uint128 c00 = a00 * b00;
65 Объявляет — const uint128 c64a = a00 * b64;
66 Объявляет — const uint128 c64b = a64 * b00;
67 Объявляет — const uint128 c128 = a64 * b64;
69 Объявляет — const uint64_t carry = static_cast<uint64_t>(((c00 >> 64) + static_cast<uint64_t>(c64a) + static_cast<uint64_t>(c64b)) >> 64);
74 Возвращает {c128 + (c64a >> 64) + (c64b >> 64) + carry, c00 + (c64a << 64) + (c64b << 64)}
```

<a id="sym-2068780"></a>

## absl::random_internal::wide_multiply::multiply

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/wide_multiply.h, строка 84 · function

```
result_type absl::random_internal::wide_multiply::multiply(input_type a,input_type b)
```

Возвращает результат MultiplyU128ToU256 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–86

```
85 Возвращает MultiplyU128ToU256(a, b)
```

<a id="sym-2068781"></a>

## absl::random_internal::wide_multiply::hi

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/wide_multiply.h, строка 88 · function

```
input_type absl::random_internal::wide_multiply::hi(result_type r)
```

AST · строки 88–88

```
88 Возвращает r.hi
```

<a id="sym-2068782"></a>

## absl::random_internal::wide_multiply::lo

Source/ThirdParty/abseil/20240722.0/include/absl/random/internal/wide_multiply.h, строка 89 · function

```
input_type absl::random_internal::wide_multiply::lo(result_type r)
```

AST · строки 89–89

```
89 Возвращает r.lo
```

<a id="sym-2068783"></a>

## absl::log_uniform_int_distribution::param_type::param_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/log_uniform_int_distribution.h, строка 56 · function

```
absl::log_uniform_int_distribution::param_type::param_type(result_type min=0,result_type max=(std::numeric_limits<result_type>::max)(),result_type base=2)
```

AST · строки 56–88

```
60 Инициализирует — : min_(min), max_(max), base_(base), range_(static_cast<unsigned_type>(max_) - static_cast<unsigned_type>(min_)), log_range_(0)
66 Вызывает assert(max_ >= min_)
67 Вызывает assert(base_ > 1)
69 Если (base_ == 2)
72   Записывает в log_range_ значение (std::min)(random_internal::BitWidth(range()), std::numeric_limits<unsigned_type>::digits)
74 Иначе
84   Объявляет — const double inv_log_base = 1.0 / std::log(static_cast<double>(base_));
85   Объявляет — const double log_range = std::log(static_cast<double>(range()) + 0.5);
86   Записывает в log_range_ значение static_cast<int>(std::ceil(inv_log_base * log_range))
```

<a id="sym-2068784"></a>

## absl::log_uniform_int_distribution::param_type::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/log_uniform_int_distribution.h, строка 90 · function

```
absl::log_uniform_int_distribution::param_type::result_type(min)
```

AST · строки 90–90

```
90 Возвращает min_
```

<a id="sym-2068785"></a>

## absl::log_uniform_int_distribution::param_type::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/log_uniform_int_distribution.h, строка 91 · function

```
absl::log_uniform_int_distribution::param_type::result_type(max)
```

AST · строки 91–91

```
91 Возвращает max_
```

<a id="sym-2068786"></a>

## absl::log_uniform_int_distribution::param_type::base

Source/ThirdParty/abseil/20240722.0/include/absl/random/log_uniform_int_distribution.h, строка 92 · function

```
result_type absl::log_uniform_int_distribution::param_type::base() const
```

AST · строки 92–92

```
92 Возвращает base_
```

<a id="sym-2068787"></a>

## absl::log_uniform_int_distribution::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/random/log_uniform_int_distribution.h, строка 94 · function

```
bool absl::log_uniform_int_distribution::operator ==(const param_type & a,const param_type & b)
```

AST · строки 94–96

```
95 Возвращает a.min_ == b.min_ && a.max_ == b.max_ && a.base_ == b.base_
```

<a id="sym-2068788"></a>

## absl::log_uniform_int_distribution::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/random/log_uniform_int_distribution.h, строка 98 · function

```
bool absl::log_uniform_int_distribution::operator !=(const param_type & a,const param_type & b)
```

AST · строки 98–100

```
99 Возвращает !(a == b)
```

<a id="sym-2068789"></a>

## absl::log_uniform_int_distribution::param_type::log_range

Source/ThirdParty/abseil/20240722.0/include/absl/random/log_uniform_int_distribution.h, строка 105 · function

```
int absl::log_uniform_int_distribution::param_type::log_range() const
```

AST · строки 105–105

```
105 Возвращает log_range_
```

<a id="sym-2068790"></a>

## absl::log_uniform_int_distribution::param_type::range

Source/ThirdParty/abseil/20240722.0/include/absl/random/log_uniform_int_distribution.h, строка 106 · function

```
unsigned_type absl::log_uniform_int_distribution::param_type::range() const
```

AST · строки 106–106

```
106 Возвращает range_
```

<a id="sym-2068791"></a>

## absl::log_uniform_int_distribution::log_uniform_int_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/log_uniform_int_distribution.h, строка 119 · function

```
absl::log_uniform_int_distribution::log_uniform_int_distribution()
```

AST · строки 119–119

```
119 Инициализирует — : log_uniform_int_distribution(0)
119 Пустое тело функции.
```

<a id="sym-2068792"></a>

## absl::log_uniform_int_distribution::log_uniform_int_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/log_uniform_int_distribution.h, строка 121 · function

```
absl::log_uniform_int_distribution::log_uniform_int_distribution(result_type min,result_type max=(std::numeric_limits<result_type>::max)(),result_type base=2)
```

AST · строки 121–125

```
125 Инициализирует — : param_(min, max, base)
125 Пустое тело функции.
```

<a id="sym-2068793"></a>

## absl::log_uniform_int_distribution::log_uniform_int_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/log_uniform_int_distribution.h, строка 127 · function

```
absl::log_uniform_int_distribution::log_uniform_int_distribution(const param_type & p)
```

AST · строки 127–127

```
127 Инициализирует — : param_(p)
127 Пустое тело функции.
```

<a id="sym-2068794"></a>

## absl::log_uniform_int_distribution::reset

Source/ThirdParty/abseil/20240722.0/include/absl/random/log_uniform_int_distribution.h, строка 129 · function

```
void absl::log_uniform_int_distribution::reset()
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-2068795"></a>

## absl::log_uniform_int_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/log_uniform_int_distribution.h, строка 133 · function

```
result_type absl::log_uniform_int_distribution::operator ()(URBG & g)
```

AST · строки 133–135

```
134 Возвращает (*this)(g, param_)
```

<a id="sym-2068796"></a>

## absl::log_uniform_int_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/log_uniform_int_distribution.h, строка 138 · function

```
result_type absl::log_uniform_int_distribution::operator ()(URBG & g,const param_type & p)
```

AST · строки 138–141

```
140 Возвращает static_cast<result_type>((p.min)() + Generate(g, p))
```

<a id="sym-2068797"></a>

## absl::log_uniform_int_distribution::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/log_uniform_int_distribution.h, строка 143 · function

```
absl::log_uniform_int_distribution::result_type(min)
```

AST · строки 143–143

```
143 Возвращает (param_.min)()
```

<a id="sym-2068798"></a>

## absl::log_uniform_int_distribution::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/log_uniform_int_distribution.h, строка 144 · function

```
absl::log_uniform_int_distribution::result_type(max)
```

AST · строки 144–144

```
144 Возвращает (param_.max)()
```

<a id="sym-2068799"></a>

## absl::log_uniform_int_distribution::base

Source/ThirdParty/abseil/20240722.0/include/absl/random/log_uniform_int_distribution.h, строка 145 · function

```
result_type absl::log_uniform_int_distribution::base() const
```

Возвращает результат param_.base без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает param_.base()
```

<a id="sym-2068800"></a>

## absl::log_uniform_int_distribution::param

Source/ThirdParty/abseil/20240722.0/include/absl/random/log_uniform_int_distribution.h, строка 147 · function

```
param_type absl::log_uniform_int_distribution::param() const
```

AST · строки 147–147

```
147 Возвращает param_
```

<a id="sym-2068801"></a>

## absl::log_uniform_int_distribution::param

Source/ThirdParty/abseil/20240722.0/include/absl/random/log_uniform_int_distribution.h, строка 148 · function

```
void absl::log_uniform_int_distribution::param(const param_type & p)
```

Выполняет присваивание param_ из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 148–148

```
148 Записывает в param_ значение p
```

<a id="sym-2068802"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/random/log_uniform_int_distribution.h, строка 150 · function

```
bool absl::operator ==(const log_uniform_int_distribution & a,const log_uniform_int_distribution & b)
```

Результат определяет оператор == для левого операнда a.param_ и правого операнда b.param_.

AST · строки 150–153

```
152 Возвращает a.param_ == b.param_
```

<a id="sym-2068803"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/random/log_uniform_int_distribution.h, строка 154 · function

```
bool absl::operator !=(const log_uniform_int_distribution & a,const log_uniform_int_distribution & b)
```

Результат определяет оператор != для левого операнда a.param_ и правого операнда b.param_.

AST · строки 154–157

```
156 Возвращает a.param_ != b.param_
```

<a id="sym-2068804"></a>

## absl::log_uniform_int_distribution::Generate

Source/ThirdParty/abseil/20240722.0/include/absl/random/log_uniform_int_distribution.h, строка 163 · prototype

```
unsigned_type absl::log_uniform_int_distribution::Generate(URNG & g,const param_type & p)
```

Комментарий исходника

```
Returns a log-uniform variate in the range [0, p.range()]. The caller
should add min() to shift the result to the correct range.
```

<a id="sym-2068805"></a>

## absl::log_uniform_int_distribution::Generate

Source/ThirdParty/abseil/20240722.0/include/absl/random/log_uniform_int_distribution.h, строка 172 · function

```
log_uniform_int_distribution<IntType>::unsigned_type absl::log_uniform_int_distribution::Generate(URBG & g,const param_type & p)
```

AST · строки 172–214

```
180 Объявляет — const int e = absl::uniform_int_distribution<int>(0, p.log_range())(g);
181 Если (e == 0)
182   Возвращает 0
184 Объявляет — const int d = e - 1;
186 Объявляет — unsigned_type base_e, top_e;
187 Если (p.base() == 2)
188   Записывает в base_e значение static_cast<unsigned_type>(1) << d
190   Записывает в top_e значение (e >= std::numeric_limits<unsigned_type>::digits) ? (std::numeric_limits<unsigned_type>::max)() : (static_cast<unsigned_type>(1) << e) - 1
193 Иначе
194   Объявляет — const double r = std::pow(static_cast<double>(p.base()), d);
195   Объявляет — const double s = (r * static_cast<double>(p.base())) - 1.0;
197   Записывает в base_e значение (r > static_cast<double>((std::numeric_limits<unsigned_type>::max)())) ? (std::numeric_limits<unsigned_type>::max)() : static_cast<unsigned_type>(r)
202   Записывает в top_e значение (s > static_cast<double>((std::numeric_limits<unsigned_type>::max)())) ? (std::numeric_limits<unsigned_type>::max)() : static_cast<unsigned_type>(s)
208 Объявляет — const unsigned_type lo = (base_e >= p.range()) ? p.range() : base_e;
209 Объявляет — const unsigned_type hi = (top_e >= p.range()) ? p.range() : top_e;
212 Возвращает absl::uniform_int_distribution<result_type>( static_cast<result_type>(lo), static_cast<result_type>(hi))(g)
```

<a id="sym-2068806"></a>

## absl::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/random/log_uniform_int_distribution.h, строка 217 · function

```
std::basic_ostream<CharT,Traits> & absl::operator <<(std::basic_ostream<CharT,Traits> & os,const log_uniform_int_distribution<IntType> & x)
```

Границы Ctags · строки 217–227

```
220 Операция — using stream_type = typename random_internal::stream_format_type<IntType>::type;
222 Объявляет — auto saver = random_internal::make_ostream_state_saver(os);
223 Операция — os << static_cast<stream_type>((x.min)()) << os.fill() << static_cast<stream_type>((x.max)()) << os.fill() << static_cast<stream_type>(x.base())
226 Возвращает os
```

<a id="sym-2068807"></a>

## absl::operator >>

Source/ThirdParty/abseil/20240722.0/include/absl/random/log_uniform_int_distribution.h, строка 230 · function

```
std::basic_istream<CharT,Traits> & absl::operator >>(std::basic_istream<CharT,Traits> & is,log_uniform_int_distribution<IntType> & x)
```

Границы Ctags · строки 230–251

```
233 Операция — using param_type = typename log_uniform_int_distribution<IntType>::param_type;
234 Операция — using result_type = typename log_uniform_int_distribution<IntType>::result_type;
236 Операция — using stream_type = typename random_internal::stream_format_type<IntType>::type;
239 Объявляет — stream_type min;
240 Объявляет — stream_type max;
241 Объявляет — stream_type base;
243 Объявляет — auto saver = random_internal::make_istream_state_saver(is);
244 Операция — is >> min >> max >> base
245 Если (!is.fail())
246   Вызывает x.param(param_type(static_cast<result_type>(min), static_cast<result_type>(max), static_cast<result_type>(base)))
250 Возвращает is
```

<a id="sym-2068808"></a>

## absl::random_internal::MockingBitGenImpl::MockingBitGenImpl

Source/ThirdParty/abseil/20240722.0/include/absl/random/mocking_bit_gen.h, строка 60 · prototype

```
absl::random_internal::MockingBitGenImpl::MockingBitGenImpl()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068809"></a>

## absl::random_internal::MockingBitGenImpl::~MockingBitGenImpl

Source/ThirdParty/abseil/20240722.0/include/absl/random/mocking_bit_gen.h, строка 61 · prototype

```
absl::random_internal::MockingBitGenImpl::~MockingBitGenImpl()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068810"></a>

## absl::random_internal::MockingBitGenImpl::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/mocking_bit_gen.h, строка 66 · function

```
absl::random_internal::MockingBitGenImpl::result_type(min)
```

AST · строки 66–66

```
66 Возвращает (absl::BitGen::min)()
```

<a id="sym-2068811"></a>

## absl::random_internal::MockingBitGenImpl::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/mocking_bit_gen.h, строка 67 · function

```
absl::random_internal::MockingBitGenImpl::result_type(max)
```

AST · строки 67–67

```
67 Возвращает (absl::BitGen::max)()
```

<a id="sym-2068812"></a>

## absl::random_internal::MockingBitGenImpl::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/mocking_bit_gen.h, строка 68 · function

```
result_type absl::random_internal::MockingBitGenImpl::operator ()()
```

Возвращает результат gen_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает gen_()
```

<a id="sym-2068813"></a>

## absl::random_internal::MockingBitGenImpl::GetMockFnType

Source/ThirdParty/abseil/20240722.0/include/absl/random/mocking_bit_gen.h, строка 74 · prototype

```
::testing::MockFunction<ResultT (Args...)> absl::random_internal::MockingBitGenImpl::GetMockFnType(ResultT,std::tuple<Args...>)
```

Комментарий исходника

```
GetMockFnType returns the testing::MockFunction for a result and tuple.
This method only exists for type deduction and is otherwise unimplemented.
```

<a id="sym-2068814"></a>

## absl::random_internal::MockingBitGenImpl::MockFnCaller::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/mocking_bit_gen.h, строка 91 · function

```
ResultT absl::random_internal::MockingBitGenImpl::MockFnCaller::operator ()(Args...args)
```

AST · строки 91–95

```
92 Объявляет — ResultT result = fn->Call(args...);
93 Вызывает ValidatorT::Validate(result, args...)
94 Возвращает result
```

<a id="sym-2068815"></a>

## absl::random_internal::MockingBitGenImpl::FunctionHolder::~FunctionHolder

Source/ThirdParty/abseil/20240722.0/include/absl/random/mocking_bit_gen.h, строка 103 · prototype

```
absl::random_internal::MockingBitGenImpl::FunctionHolder::~FunctionHolder()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068816"></a>

## absl::random_internal::MockingBitGenImpl::FunctionHolder::Apply

Source/ThirdParty/abseil/20240722.0/include/absl/random/mocking_bit_gen.h, строка 107 · prototype

```
void absl::random_internal::MockingBitGenImpl::FunctionHolder::Apply(void * args_tuple,void * result)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2068817"></a>

## absl::random_internal::MockingBitGenImpl::FunctionHolderImpl::Apply

Source/ThirdParty/abseil/20240722.0/include/absl/random/mocking_bit_gen.h, строка 115 · function

```
void absl::random_internal::MockingBitGenImpl::FunctionHolderImpl::Apply(void * args_tuple,void * result)
```

AST · строки 115–122

```
119 Записывает в *static_cast<ResultT*>(result) значение absl::apply( MockFnCaller<MockFnType, ValidatorT, ResultT, ArgTupleT>{&mock_fn_}, *static_cast<ArgTupleT*>(args_tuple))
```

<a id="sym-2068818"></a>

## absl::random_internal::MockingBitGenImpl::RegisterMock

Source/ThirdParty/abseil/20240722.0/include/absl/random/mocking_bit_gen.h, строка 139 · function

```
decltype(GetMockFnType (std::declval<ResultT> (),std::declval<ArgTupleT> ())) & absl::random_internal::MockingBitGenImpl::RegisterMock(SelfT &,base_internal::FastTypeIdType type,ValidatorT)
```

AST · строки 139–165

```
142 Операция — using ActualValidatorT = std::conditional_t<EnableValidation, ValidatorT, NoOpValidator>;
144 Операция — using MockFnType = decltype(GetMockFnType(std::declval<ResultT>(), std::declval<ArgTupleT>()));
147 Операция — using WrappedFnType = absl::conditional_t< std::is_same<SelfT, ::testing::NiceMock<MockingBitGenImpl>>::value, ::testing::NiceMock<MockFnType>, absl::conditional_t< std::is_same<SelfT, ::testing::NaggyMock<MockingBitGenImpl>>::value, ::testing::NaggyMock<MockFnType>, absl::conditional_t< std::is_same<SelfT, ::testing::StrictMock<MockingBitGenImpl>>::value, ::testing::StrictMock<MockFnType>, MockFnType>>>;
158 Операция — using ImplT = FunctionHolderImpl<WrappedFnType, ActualValidatorT, ResultT, ArgTupleT>;
160 Объявляет — auto& mock = mocks_[type];
161 Если (!mock)
162   Записывает в mock значение absl::make_unique<ImplT>()
164 Возвращает static_cast<ImplT*>(mock.get())->mock_fn_
```

<a id="sym-2068819"></a>

## absl::random_internal::MockingBitGenImpl::InvokeMock

Source/ThirdParty/abseil/20240722.0/include/absl/random/mocking_bit_gen.h, строка 178 · function

```
bool absl::random_internal::MockingBitGenImpl::InvokeMock(base_internal::FastTypeIdType type,void * args_tuple,void * result)
```

AST · строки 178–185

```
181 Объявляет — auto it = mocks_.find(type);
182 Если (it == mocks_.end())
182   Возвращает false
183 Вызывает it->second->Apply(args_tuple, result)
184 Возвращает true
```

<a id="sym-2068820"></a>

## absl::poisson_distribution::param_type::param_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/poisson_distribution.h, строка 62 · prototype

```
absl::poisson_distribution::param_type::param_type(double mean=1.0)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068837)

<a id="sym-2068821"></a>

## absl::poisson_distribution::param_type::mean

Source/ThirdParty/abseil/20240722.0/include/absl/random/poisson_distribution.h, строка 64 · function

```
double absl::poisson_distribution::param_type::mean() const
```

AST · строки 64–64

```
64 Возвращает mean_
```

<a id="sym-2068822"></a>

## absl::poisson_distribution::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/random/poisson_distribution.h, строка 66 · function

```
bool absl::poisson_distribution::operator ==(const param_type & a,const param_type & b)
```

Результат определяет оператор == для левого операнда a.mean_ и правого операнда b.mean_.

AST · строки 66–68

```
67 Возвращает a.mean_ == b.mean_
```

<a id="sym-2068823"></a>

## absl::poisson_distribution::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/random/poisson_distribution.h, строка 70 · function

```
bool absl::poisson_distribution::operator !=(const param_type & a,const param_type & b)
```

AST · строки 70–72

```
71 Возвращает !(a == b)
```

<a id="sym-2068824"></a>

## absl::poisson_distribution::poisson_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/poisson_distribution.h, строка 89 · function

```
absl::poisson_distribution::poisson_distribution()
```

AST · строки 89–89

```
89 Инициализирует — : poisson_distribution(1.0)
89 Пустое тело функции.
```

<a id="sym-2068825"></a>

## absl::poisson_distribution::poisson_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/poisson_distribution.h, строка 91 · function

```
absl::poisson_distribution::poisson_distribution(double mean)
```

AST · строки 91–91

```
91 Инициализирует — : param_(mean)
91 Пустое тело функции.
```

<a id="sym-2068826"></a>

## absl::poisson_distribution::poisson_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/poisson_distribution.h, строка 93 · function

```
absl::poisson_distribution::poisson_distribution(const param_type & p)
```

AST · строки 93–93

```
93 Инициализирует — : param_(p)
93 Пустое тело функции.
```

<a id="sym-2068827"></a>

## absl::poisson_distribution::reset

Source/ThirdParty/abseil/20240722.0/include/absl/random/poisson_distribution.h, строка 95 · function

```
void absl::poisson_distribution::reset()
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-2068828"></a>

## absl::poisson_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/poisson_distribution.h, строка 99 · function

```
result_type absl::poisson_distribution::operator ()(URBG & g)
```

AST · строки 99–101

```
100 Возвращает (*this)(g, param_)
```

<a id="sym-2068829"></a>

## absl::poisson_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/poisson_distribution.h, строка 104 · prototype

```
result_type absl::poisson_distribution::operator ()(URBG & g,const param_type & p)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068838)

<a id="sym-2068830"></a>

## absl::poisson_distribution::param

Source/ThirdParty/abseil/20240722.0/include/absl/random/poisson_distribution.h, строка 107 · function

```
param_type absl::poisson_distribution::param() const
```

AST · строки 107–107

```
107 Возвращает param_
```

<a id="sym-2068831"></a>

## absl::poisson_distribution::param

Source/ThirdParty/abseil/20240722.0/include/absl/random/poisson_distribution.h, строка 108 · function

```
void absl::poisson_distribution::param(const param_type & p)
```

Выполняет присваивание param_ из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–108

```
108 Записывает в param_ значение p
```

<a id="sym-2068832"></a>

## absl::poisson_distribution::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/poisson_distribution.h, строка 110 · function

```
absl::poisson_distribution::result_type(min)
```

AST · строки 110–110

```
110 Возвращает 0
```

<a id="sym-2068833"></a>

## absl::poisson_distribution::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/poisson_distribution.h, строка 111 · function

```
absl::poisson_distribution::result_type(max)
```

AST · строки 111–111

```
111 Возвращает (std::numeric_limits<result_type>::max)()
```

<a id="sym-2068834"></a>

## absl::poisson_distribution::mean

Source/ThirdParty/abseil/20240722.0/include/absl/random/poisson_distribution.h, строка 113 · function

```
double absl::poisson_distribution::mean() const
```

Возвращает результат param_.mean без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает param_.mean()
```

<a id="sym-2068835"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/random/poisson_distribution.h, строка 115 · function

```
bool absl::operator ==(const poisson_distribution & a,const poisson_distribution & b)
```

Результат определяет оператор == для левого операнда a.param_ и правого операнда b.param_.

AST · строки 115–118

```
117 Возвращает a.param_ == b.param_
```

<a id="sym-2068836"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/random/poisson_distribution.h, строка 119 · function

```
bool absl::operator !=(const poisson_distribution & a,const poisson_distribution & b)
```

Результат определяет оператор != для левого операнда a.param_ и правого операнда b.param_.

AST · строки 119–122

```
121 Возвращает a.param_ != b.param_
```

<a id="sym-2068837"></a>

## absl::poisson_distribution::param_type::param_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/poisson_distribution.h, строка 134 · function

```
absl::poisson_distribution::param_type::param_type(double mean)
```

Границы Ctags · строки 134–162

```
136 Вызывает assert(mean >= 0)
137 Вызывает assert(mean <= static_cast<double>((std::numeric_limits<result_type>::max)()))
142 Вызывает assert(mean <= 1e10)
143 Если (mean_ < 10)
145   Записывает в split_ значение 1
146   Записывает в emu_ значение std::exp(-mean_)
147 Иначе
147   Если (mean_ <= 50)
149     Записывает в split_ значение 1 + static_cast<int>(mean_ / 10.0)
150     Записывает в emu_ значение std::exp(-mean_ / static_cast<double>(split_))
151   Иначе
153     Объявляет — constexpr double k2E = 0.7357588823428846;
154     Объявляет — constexpr double kSA = 0.4494580810294493;
156     Записывает в lmu_ значение std::log(mean_)
157     Объявляет — double a = mean_ + 0.5;
158     Записывает в s_ значение kSA + std::sqrt(k2E * a)
159     Объявляет — const double mode = std::ceil(mean_) - 1;
160     Записывает в log_k_ значение lmu_ * mode - absl::random_internal::StirlingLogFactorial(mode)
```

<a id="sym-2068838"></a>

## absl::poisson_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/poisson_distribution.h, строка 167 · function

```
poisson_distribution<IntType>::result_type absl::poisson_distribution::operator ()(URBG & g,const param_type & p)
```

AST · строки 167–232

```
170 Объявляет — using random_internal::GeneratePositiveTag;
171 Объявляет — using random_internal::GenerateRealFromBits;
172 Объявляет — using random_internal::GenerateSignedTag;
174 Если (p.split_ != 0)
188   Объявляет — result_type n = 0;
189   Цикл — for (int split = p.split_; split > 0; --split)
190     Объявляет — double r = 1.0;
191     Тело цикла — do
192       Обновляет r операцией *= с GenerateRealFromBits<double, GeneratePositiveTag, true>( fast_u64_(g))
194       Операция — ++n
191     Условие продолжения — (r > p.emu_)
196     Операция — --n
198   Возвращает n
210 Объявляет — const double a = p.mean_ + 0.5;
211 Цикл — for (;;)
212   Объявляет — const double u = GenerateRealFromBits<double, GeneratePositiveTag, false>( fast_u64_(g));
214   Объявляет — const double v = GenerateRealFromBits<double, GenerateSignedTag, false>( fast_u64_(g));
217   Объявляет — const double x = std::floor(p.s_ * v / u + a);
218   Если (x < 0)
218     Переходит к следующей итерации — continue;
219   Объявляет — const double rhs = x * p.lmu_;
221   Объявляет — double s = (x <= 1.0) ? 0.0 : (x == 2.0) ? 0.693147180559945 : absl::random_internal::StirlingLogFactorial(x);
225   Объявляет — const double lhs = 2.0 * std::log(u) + p.log_k_ + s;
226   Если (lhs < rhs)
227     Возвращает x > static_cast<double>((max)()) ? (max)() : static_cast<result_type>(x)
```

<a id="sym-2068839"></a>

## absl::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/random/poisson_distribution.h, строка 235 · function

```
std::basic_ostream<CharT,Traits> & absl::operator <<(std::basic_ostream<CharT,Traits> & os,const poisson_distribution<IntType> & x)
```

Границы Ctags · строки 235–242

```
238 Объявляет — auto saver = random_internal::make_ostream_state_saver(os);
239 Вызывает os.precision(random_internal::stream_precision_helper<double>::kPrecision)
240 Операция — os << x.mean()
241 Возвращает os
```

<a id="sym-2068840"></a>

## absl::operator >>

Source/ThirdParty/abseil/20240722.0/include/absl/random/poisson_distribution.h, строка 245 · function

```
std::basic_istream<CharT,Traits> & absl::operator >>(std::basic_istream<CharT,Traits> & is,poisson_distribution<IntType> & x)
```

Границы Ctags · строки 245–256

```
248 Операция — using param_type = typename poisson_distribution<IntType>::param_type;
250 Объявляет — auto saver = random_internal::make_istream_state_saver(is);
251 Объявляет — double mean = random_internal::read_floating_point<double>(is);
252 Если (!is.fail())
253   Вызывает x.param(param_type(mean))
255 Возвращает is
```

<a id="sym-2068841"></a>

## absl::SeedGenException::SeedGenException

Source/ThirdParty/abseil/20240722.0/include/absl/random/seed_gen_exception.h, строка 41 · prototype

```
absl::SeedGenException::SeedGenException()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068842"></a>

## absl::SeedGenException::what

Source/ThirdParty/abseil/20240722.0/include/absl/random/seed_gen_exception.h, строка 43 · prototype

```
const char * absl::SeedGenException::what() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2068843"></a>

## absl::random_internal::ThrowSeedGenException

Source/ThirdParty/abseil/20240722.0/include/absl/random/seed_gen_exception.h, строка 49 · prototype

```
void absl::random_internal::ThrowSeedGenException()
```

Комментарий исходника

```
throw delegator
```

<a id="sym-2068844"></a>

## absl::CreateSeedSeqFrom

Source/ThirdParty/abseil/20240722.0/include/absl/random/seed_sequences.h, строка 82 · function

```
SeedSeq absl::CreateSeedSeqFrom(URBG * urbg)
```

AST · строки 82–91

```
83 Объявляет — SeedSeq::result_type seed_material[random_internal::kEntropyBlocksNeeded];
86 Если (!random_internal::ReadSeedMaterialFromURBG( urbg, absl::MakeSpan(seed_material)))
88   Вызывает random_internal::ThrowSeedGenException()
90 Возвращает SeedSeq(std::begin(seed_material), std::end(seed_material))
```

<a id="sym-2068845"></a>

## absl::MakeSeedSeq

Source/ThirdParty/abseil/20240722.0/include/absl/random/seed_sequences.h, строка 108 · prototype

```
SeedSeq absl::MakeSeedSeq()
```

Комментарий исходника

```
-----------------------------------------------------------------------------
absl::MakeSeedSeq()
-----------------------------------------------------------------------------

Constructs an `absl::SeedSeq` salting the generated values using
implementation-defined entropy. The returned sequence can be used to create
equivalent bit generators correlated using this sequence.

Example:

auto my_seed_seq = absl::MakeSeedSeq();
std::mt19937 rng1(my_seed_seq);
std::mt19937 rng2(my_seed_seq);
EXPECT_EQ(rng1(), rng2());
```

<a id="sym-2068846"></a>

## absl::uniform_int_distribution::param_type::param_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_int_distribution.h, строка 70 · function

```
absl::uniform_int_distribution::param_type::param_type(result_type lo=0,result_type hi=(std::numeric_limits<result_type>::max)())
```

AST · строки 70–78

```
73 Инициализирует — : lo_(lo), range_(static_cast<unsigned_type>(hi) - static_cast<unsigned_type>(lo))
77 Вызывает assert(lo <= hi)
```

<a id="sym-2068847"></a>

## absl::uniform_int_distribution::param_type::a

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_int_distribution.h, строка 80 · function

```
result_type absl::uniform_int_distribution::param_type::a() const
```

AST · строки 80–80

```
80 Возвращает lo_
```

<a id="sym-2068848"></a>

## absl::uniform_int_distribution::param_type::b

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_int_distribution.h, строка 81 · function

```
result_type absl::uniform_int_distribution::param_type::b() const
```

AST · строки 81–83

```
82 Возвращает static_cast<result_type>(static_cast<unsigned_type>(lo_) + range_)
```

<a id="sym-2068849"></a>

## absl::uniform_int_distribution::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_int_distribution.h, строка 85 · function

```
bool absl::uniform_int_distribution::operator ==(const param_type & a,const param_type & b)
```

AST · строки 85–87

```
86 Возвращает a.lo_ == b.lo_ && a.range_ == b.range_
```

<a id="sym-2068850"></a>

## absl::uniform_int_distribution::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_int_distribution.h, строка 89 · function

```
bool absl::uniform_int_distribution::operator !=(const param_type & a,const param_type & b)
```

AST · строки 89–91

```
90 Возвращает !(a == b)
```

<a id="sym-2068851"></a>

## absl::uniform_int_distribution::param_type::range

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_int_distribution.h, строка 95 · function

```
unsigned_type absl::uniform_int_distribution::param_type::range() const
```

AST · строки 95–95

```
95 Возвращает range_
```

<a id="sym-2068852"></a>

## absl::uniform_int_distribution::uniform_int_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_int_distribution.h, строка 105 · function

```
absl::uniform_int_distribution::uniform_int_distribution()
```

AST · строки 105–105

```
105 Инициализирует — : uniform_int_distribution(0)
105 Пустое тело функции.
```

<a id="sym-2068853"></a>

## absl::uniform_int_distribution::uniform_int_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_int_distribution.h, строка 107 · function

```
absl::uniform_int_distribution::uniform_int_distribution(result_type lo,result_type hi=(std::numeric_limits<result_type>::max)())
```

AST · строки 107–110

```
110 Инициализирует — : param_(lo, hi)
110 Пустое тело функции.
```

<a id="sym-2068854"></a>

## absl::uniform_int_distribution::uniform_int_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_int_distribution.h, строка 112 · function

```
absl::uniform_int_distribution::uniform_int_distribution(const param_type & param)
```

AST · строки 112–112

```
112 Инициализирует — : param_(param)
112 Пустое тело функции.
```

<a id="sym-2068855"></a>

## absl::uniform_int_distribution::reset

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_int_distribution.h, строка 118 · function

```
void absl::uniform_int_distribution::reset()
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-2068856"></a>

## absl::uniform_int_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_int_distribution.h, строка 121 · function

```
result_type absl::uniform_int_distribution::operator ()(URBG & gen)
```

AST · строки 121–123

```
122 Возвращает (*this)(gen, param())
```

<a id="sym-2068857"></a>

## absl::uniform_int_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_int_distribution.h, строка 126 · function

```
result_type absl::uniform_int_distribution::operator ()(URBG & gen,const param_type & param)
```

AST · строки 126–129

```
128 Возвращает static_cast<result_type>(param.a() + Generate(gen, param.range()))
```

<a id="sym-2068858"></a>

## absl::uniform_int_distribution::a

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_int_distribution.h, строка 131 · function

```
result_type absl::uniform_int_distribution::a() const
```

Возвращает результат param_.a без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает param_.a()
```

<a id="sym-2068859"></a>

## absl::uniform_int_distribution::b

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_int_distribution.h, строка 132 · function

```
result_type absl::uniform_int_distribution::b() const
```

Возвращает результат param_.b без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает param_.b()
```

<a id="sym-2068860"></a>

## absl::uniform_int_distribution::param

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_int_distribution.h, строка 134 · function

```
param_type absl::uniform_int_distribution::param() const
```

AST · строки 134–134

```
134 Возвращает param_
```

<a id="sym-2068861"></a>

## absl::uniform_int_distribution::param

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_int_distribution.h, строка 135 · function

```
void absl::uniform_int_distribution::param(const param_type & params)
```

Выполняет присваивание param_ из params. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–135

```
135 Записывает в param_ значение params
```

<a id="sym-2068862"></a>

## absl::uniform_int_distribution::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_int_distribution.h, строка 137 · function

```
absl::uniform_int_distribution::result_type(min)
```

Возвращает результат a без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает a()
```

<a id="sym-2068863"></a>

## absl::uniform_int_distribution::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_int_distribution.h, строка 138 · function

```
absl::uniform_int_distribution::result_type(max)
```

Возвращает результат b без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает b()
```

<a id="sym-2068864"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_int_distribution.h, строка 140 · function

```
bool absl::operator ==(const uniform_int_distribution & a,const uniform_int_distribution & b)
```

Результат определяет оператор == для левого операнда a.param_ и правого операнда b.param_.

AST · строки 140–143

```
142 Возвращает a.param_ == b.param_
```

<a id="sym-2068865"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_int_distribution.h, строка 144 · function

```
bool absl::operator !=(const uniform_int_distribution & a,const uniform_int_distribution & b)
```

AST · строки 144–147

```
146 Возвращает !(a == b)
```

<a id="sym-2068866"></a>

## absl::uniform_int_distribution::Generate

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_int_distribution.h, строка 152 · prototype

```
unsigned_type absl::uniform_int_distribution::Generate(URBG & g,unsigned_type R)
```

Комментарий исходника

```
Generates a value in the *closed* interval [0, R]
```

<a id="sym-2068867"></a>

## absl::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_int_distribution.h, строка 161 · function

```
std::basic_ostream<CharT,Traits> & absl::operator <<(std::basic_ostream<CharT,Traits> & os,const uniform_int_distribution<IntType> & x)
```

Границы Ctags · строки 161–170

```
164 Операция — using stream_type = typename random_internal::stream_format_type<IntType>::type;
166 Объявляет — auto saver = random_internal::make_ostream_state_saver(os);
167 Операция — os << static_cast<stream_type>(x.a()) << os.fill() << static_cast<stream_type>(x.b())
169 Возвращает os
```

<a id="sym-2068868"></a>

## absl::operator >>

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_int_distribution.h, строка 173 · function

```
std::basic_istream<CharT,Traits> & absl::operator >>(std::basic_istream<CharT,Traits> & is,uniform_int_distribution<IntType> & x)
```

Границы Ctags · строки 173–191

```
176 Операция — using param_type = typename uniform_int_distribution<IntType>::param_type;
177 Операция — using result_type = typename uniform_int_distribution<IntType>::result_type;
178 Операция — using stream_type = typename random_internal::stream_format_type<IntType>::type;
181 Объявляет — stream_type a;
182 Объявляет — stream_type b;
184 Объявляет — auto saver = random_internal::make_istream_state_saver(is);
185 Операция — is >> a >> b
186 Если (!is.fail())
187   Вызывает x.param( param_type(static_cast<result_type>(a), static_cast<result_type>(b)))
190 Возвращает is
```

<a id="sym-2068869"></a>

## absl::uniform_int_distribution::Generate

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_int_distribution.h, строка 196 · function

```
random_internal::make_unsigned_bits<IntType>::type absl::uniform_int_distribution::Generate(URBG & g,typename random_internal::make_unsigned_bits<IntType>::type R)
```

AST · строки 196–270

```
199 Объявляет — random_internal::FastUniformBits<unsigned_type> fast_bits;
200 Объявляет — unsigned_type bits = fast_bits(g);
201 Объявляет — const unsigned_type Lim = R + 1;
202 Если ((R & Lim) == 0)
204   Возвращает bits & R
247 Операция — using helper = random_internal::wide_multiply<unsigned_type>;
248 Объявляет — auto product = helper::multiply(bits, Lim);
255 Если (ABSL_PREDICT_FALSE(helper::lo(product) < Lim))
261   Объявляет — const unsigned_type threshold = ((std::numeric_limits<unsigned_type>::max)() - Lim + 1) % Lim;
263   Цикл с условием — while (helper::lo(product) < threshold)
264     Записывает в bits значение fast_bits(g)
265     Записывает в product значение helper::multiply(bits, Lim)
269 Возвращает helper::hi(product)
```

<a id="sym-2068870"></a>

## absl::uniform_real_distribution::param_type::param_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_real_distribution.h, строка 72 · function

```
absl::uniform_real_distribution::param_type::param_type(result_type lo=0,result_type hi=1)
```

AST · строки 72–82

```
73 Инициализирует — : lo_(lo), hi_(hi), range_(hi - lo)
75 Вызывает assert(lo <= hi)
81 Вызывает assert(range_ <= (std::numeric_limits<result_type>::max)())
```

<a id="sym-2068871"></a>

## absl::uniform_real_distribution::param_type::a

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_real_distribution.h, строка 84 · function

```
result_type absl::uniform_real_distribution::param_type::a() const
```

AST · строки 84–84

```
84 Возвращает lo_
```

<a id="sym-2068872"></a>

## absl::uniform_real_distribution::param_type::b

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_real_distribution.h, строка 85 · function

```
result_type absl::uniform_real_distribution::param_type::b() const
```

AST · строки 85–85

```
85 Возвращает hi_
```

<a id="sym-2068873"></a>

## absl::uniform_real_distribution::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_real_distribution.h, строка 87 · function

```
bool absl::uniform_real_distribution::operator ==(const param_type & a,const param_type & b)
```

AST · строки 87–89

```
88 Возвращает a.lo_ == b.lo_ && a.hi_ == b.hi_
```

<a id="sym-2068874"></a>

## absl::uniform_real_distribution::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_real_distribution.h, строка 91 · function

```
bool absl::uniform_real_distribution::operator !=(const param_type & a,const param_type & b)
```

AST · строки 91–93

```
92 Возвращает !(a == b)
```

<a id="sym-2068875"></a>

## absl::uniform_real_distribution::uniform_real_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_real_distribution.h, строка 104 · function

```
absl::uniform_real_distribution::uniform_real_distribution()
```

AST · строки 104–104

```
104 Инициализирует — : uniform_real_distribution(0)
104 Пустое тело функции.
```

<a id="sym-2068876"></a>

## absl::uniform_real_distribution::uniform_real_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_real_distribution.h, строка 106 · function

```
absl::uniform_real_distribution::uniform_real_distribution(result_type lo,result_type hi=1)
```

AST · строки 106–107

```
107 Инициализирует — : param_(lo, hi)
107 Пустое тело функции.
```

<a id="sym-2068877"></a>

## absl::uniform_real_distribution::uniform_real_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_real_distribution.h, строка 109 · function

```
absl::uniform_real_distribution::uniform_real_distribution(const param_type & param)
```

AST · строки 109–109

```
109 Инициализирует — : param_(param)
109 Пустое тело функции.
```

<a id="sym-2068878"></a>

## absl::uniform_real_distribution::reset

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_real_distribution.h, строка 115 · function

```
void absl::uniform_real_distribution::reset()
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-2068879"></a>

## absl::uniform_real_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_real_distribution.h, строка 118 · function

```
result_type absl::uniform_real_distribution::operator ()(URBG & gen)
```

AST · строки 118–120

```
119 Возвращает operator()(gen, param_)
```

<a id="sym-2068880"></a>

## absl::uniform_real_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_real_distribution.h, строка 123 · prototype

```
result_type absl::uniform_real_distribution::operator ()(URBG & gen,const param_type & p)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068889)

<a id="sym-2068881"></a>

## absl::uniform_real_distribution::a

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_real_distribution.h, строка 126 · function

```
result_type absl::uniform_real_distribution::a() const
```

Возвращает результат param_.a без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает param_.a()
```

<a id="sym-2068882"></a>

## absl::uniform_real_distribution::b

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_real_distribution.h, строка 127 · function

```
result_type absl::uniform_real_distribution::b() const
```

Возвращает результат param_.b без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает param_.b()
```

<a id="sym-2068883"></a>

## absl::uniform_real_distribution::param

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_real_distribution.h, строка 129 · function

```
param_type absl::uniform_real_distribution::param() const
```

AST · строки 129–129

```
129 Возвращает param_
```

<a id="sym-2068884"></a>

## absl::uniform_real_distribution::param

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_real_distribution.h, строка 130 · function

```
void absl::uniform_real_distribution::param(const param_type & params)
```

Выполняет присваивание param_ из params. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 130–130

```
130 Записывает в param_ значение params
```

<a id="sym-2068885"></a>

## absl::uniform_real_distribution::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_real_distribution.h, строка 132 · function

```
absl::uniform_real_distribution::result_type(min)
```

Возвращает результат a без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает a()
```

<a id="sym-2068886"></a>

## absl::uniform_real_distribution::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_real_distribution.h, строка 133 · function

```
absl::uniform_real_distribution::result_type(max)
```

Возвращает результат b без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает b()
```

<a id="sym-2068887"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_real_distribution.h, строка 135 · function

```
bool absl::operator ==(const uniform_real_distribution & a,const uniform_real_distribution & b)
```

Результат определяет оператор == для левого операнда a.param_ и правого операнда b.param_.

AST · строки 135–138

```
137 Возвращает a.param_ == b.param_
```

<a id="sym-2068888"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_real_distribution.h, строка 139 · function

```
bool absl::operator !=(const uniform_real_distribution & a,const uniform_real_distribution & b)
```

Результат определяет оператор != для левого операнда a.param_ и правого операнда b.param_.

AST · строки 139–142

```
141 Возвращает a.param_ != b.param_
```

<a id="sym-2068889"></a>

## absl::uniform_real_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_real_distribution.h, строка 155 · function

```
uniform_real_distribution<RealType>::result_type absl::uniform_real_distribution::operator ()(URBG & gen,const param_type & p)
```

AST · строки 155–172

```
157 Объявляет — using random_internal::GeneratePositiveTag;
158 Объявляет — using random_internal::GenerateRealFromBits;
159 Операция — using real_type = absl::conditional_t<std::is_same<RealType, float>::value, float, double>;
162 Цикл с условием — while (true)
163   Объявляет — const result_type sample = GenerateRealFromBits<real_type, GeneratePositiveTag, true>( fast_u64_(gen));
166   Объявляет — const result_type res = p.a() + (sample * p.range_);
167   Если (res < p.b() || p.range_ <= 0 || !std::isfinite(p.range_))
168     Возвращает res
```

<a id="sym-2068890"></a>

## absl::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_real_distribution.h, строка 175 · function

```
std::basic_ostream<CharT,Traits> & absl::operator <<(std::basic_ostream<CharT,Traits> & os,const uniform_real_distribution<RealType> & x)
```

Границы Ctags · строки 175–182

```
178 Объявляет — auto saver = random_internal::make_ostream_state_saver(os);
179 Вызывает os.precision(random_internal::stream_precision_helper<RealType>::kPrecision)
180 Операция — os << x.a() << os.fill() << x.b()
181 Возвращает os
```

<a id="sym-2068891"></a>

## absl::operator >>

Source/ThirdParty/abseil/20240722.0/include/absl/random/uniform_real_distribution.h, строка 185 · function

```
std::basic_istream<CharT,Traits> & absl::operator >>(std::basic_istream<CharT,Traits> & is,uniform_real_distribution<RealType> & x)
```

Границы Ctags · строки 185–198

```
188 Операция — using param_type = typename uniform_real_distribution<RealType>::param_type;
189 Операция — using result_type = typename uniform_real_distribution<RealType>::result_type;
190 Объявляет — auto saver = random_internal::make_istream_state_saver(is);
191 Объявляет — auto a = random_internal::read_floating_point<result_type>(is);
192 Если (is.fail())
192   Возвращает is
193 Объявляет — auto b = random_internal::read_floating_point<result_type>(is);
194 Если (!is.fail())
195   Вызывает x.param(param_type(a, b))
197 Возвращает is
```

<a id="sym-2068892"></a>

## absl::zipf_distribution::param_type::param_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 65 · prototype

```
absl::zipf_distribution::param_type::param_type(result_type k=(std::numeric_limits<IntType>::max)(),double q=2.0,double v=1.0)
```

Комментарий исходника

```
Preconditions: k > 0, v > 0, q > 1
The precondidtions are validated when NDEBUG is not defined via
a pair of assert() directives.
If NDEBUG is defined and either or both of these parameters take invalid
values, the behavior of the class is undefined.
```

<a id="sym-2068893"></a>

## absl::zipf_distribution::param_type::k

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 68 · function

```
result_type absl::zipf_distribution::param_type::k() const
```

AST · строки 68–68

```
68 Возвращает k_
```

<a id="sym-2068894"></a>

## absl::zipf_distribution::param_type::q

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 69 · function

```
double absl::zipf_distribution::param_type::q() const
```

AST · строки 69–69

```
69 Возвращает q_
```

<a id="sym-2068895"></a>

## absl::zipf_distribution::param_type::v

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 70 · function

```
double absl::zipf_distribution::param_type::v() const
```

AST · строки 70–70

```
70 Возвращает v_
```

<a id="sym-2068896"></a>

## absl::zipf_distribution::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 72 · function

```
bool absl::zipf_distribution::operator ==(const param_type & a,const param_type & b)
```

AST · строки 72–74

```
73 Возвращает a.k_ == b.k_ && a.q_ == b.q_ && a.v_ == b.v_
```

<a id="sym-2068897"></a>

## absl::zipf_distribution::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 75 · function

```
bool absl::zipf_distribution::operator !=(const param_type & a,const param_type & b)
```

AST · строки 75–77

```
76 Возвращает !(a == b)
```

<a id="sym-2068898"></a>

## absl::zipf_distribution::param_type::h

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 81 · prototype

```
double absl::zipf_distribution::param_type::h(double x) const
```

[Разбор связанной реализации](symbols-2069.md#sym-2068918)

<a id="sym-2068899"></a>

## absl::zipf_distribution::param_type::hinv

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 82 · prototype

```
double absl::zipf_distribution::param_type::hinv(double x) const
```

[Разбор связанной реализации](symbols-2069.md#sym-2068919)

<a id="sym-2068900"></a>

## absl::zipf_distribution::param_type::compute_s

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 83 · prototype

```
double absl::zipf_distribution::param_type::compute_s() const
```

[Разбор связанной реализации](symbols-2069.md#sym-2068920)

<a id="sym-2068901"></a>

## absl::zipf_distribution::param_type::pow_negative_q

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 84 · prototype

```
double absl::zipf_distribution::param_type::pow_negative_q(double x) const
```

[Разбор связанной реализации](symbols-2069.md#sym-2068921)

<a id="sym-2068902"></a>

## absl::zipf_distribution::zipf_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 103 · function

```
absl::zipf_distribution::zipf_distribution()
```

AST · строки 103–104

```
104 Инициализирует — : zipf_distribution((std::numeric_limits<IntType>::max)())
104 Пустое тело функции.
```

<a id="sym-2068903"></a>

## absl::zipf_distribution::zipf_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 106 · function

```
absl::zipf_distribution::zipf_distribution(result_type k,double q=2.0,double v=1.0)
```

AST · строки 106–107

```
107 Инициализирует — : param_(k, q, v)
107 Пустое тело функции.
```

<a id="sym-2068904"></a>

## absl::zipf_distribution::zipf_distribution

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 109 · function

```
absl::zipf_distribution::zipf_distribution(const param_type & p)
```

AST · строки 109–109

```
109 Инициализирует — : param_(p)
109 Пустое тело функции.
```

<a id="sym-2068905"></a>

## absl::zipf_distribution::reset

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 111 · function

```
void absl::zipf_distribution::reset()
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-2068906"></a>

## absl::zipf_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 114 · function

```
result_type absl::zipf_distribution::operator ()(URBG & g)
```

AST · строки 114–116

```
115 Возвращает (*this)(g, param_)
```

<a id="sym-2068907"></a>

## absl::zipf_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 119 · prototype

```
result_type absl::zipf_distribution::operator ()(URBG & g,const param_type & p)
```

[Разбор связанной реализации](symbols-2069.md#sym-2068922)

<a id="sym-2068908"></a>

## absl::zipf_distribution::k

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 122 · function

```
result_type absl::zipf_distribution::k() const
```

Возвращает результат param_.k без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает param_.k()
```

<a id="sym-2068909"></a>

## absl::zipf_distribution::q

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 123 · function

```
double absl::zipf_distribution::q() const
```

Возвращает результат param_.q без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает param_.q()
```

<a id="sym-2068910"></a>

## absl::zipf_distribution::v

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 124 · function

```
double absl::zipf_distribution::v() const
```

Возвращает результат param_.v без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает param_.v()
```

<a id="sym-2068911"></a>

## absl::zipf_distribution::param

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 126 · function

```
param_type absl::zipf_distribution::param() const
```

AST · строки 126–126

```
126 Возвращает param_
```

<a id="sym-2068912"></a>

## absl::zipf_distribution::param

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 127 · function

```
void absl::zipf_distribution::param(const param_type & p)
```

Выполняет присваивание param_ из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–127

```
127 Записывает в param_ значение p
```

<a id="sym-2068913"></a>

## absl::zipf_distribution::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 129 · function

```
absl::zipf_distribution::result_type(min)
```

AST · строки 129–129

```
129 Возвращает 0
```

<a id="sym-2068914"></a>

## absl::zipf_distribution::result_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 130 · function

```
absl::zipf_distribution::result_type(max)
```

Возвращает результат k без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает k()
```

<a id="sym-2068915"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 132 · function

```
bool absl::operator ==(const zipf_distribution & a,const zipf_distribution & b)
```

Результат определяет оператор == для левого операнда a.param_ и правого операнда b.param_.

AST · строки 132–135

```
134 Возвращает a.param_ == b.param_
```

<a id="sym-2068916"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 136 · function

```
bool absl::operator !=(const zipf_distribution & a,const zipf_distribution & b)
```

Результат определяет оператор != для левого операнда a.param_ и правого операнда b.param_.

AST · строки 136–139

```
138 Возвращает a.param_ != b.param_
```

<a id="sym-2068917"></a>

## absl::zipf_distribution::param_type::param_type

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 150 · function

```
absl::zipf_distribution::param_type::param_type(typename zipf_distribution<IntType>::result_type k,double q,double v)
```

Границы Ctags · строки 150–182

```
153 Вызывает assert(q > 1)
154 Вызывает assert(v > 0)
155 Вызывает assert(k > 0)
156 Записывает в one_minus_q_inv_ значение 1 / one_minus_q_
160 Объявляет — constexpr double kMax = 18446744073709549568.0;
161 Объявляет — double kd = static_cast<double>(k);
164 Если (kd > kMax)
167   Записывает в kd значение kMax
169 Записывает в hxm_ значение h(kd + 0.5)
172 Объявляет — const bool use_precomputed = (v == 1.0 && q == 2.0);
173 Объявляет — const double h0x5 = use_precomputed ? (-1.0 / 1.5) // exp(-log(1.5)) : h(0.5);
175 Объявляет — const double elogv_q = (v_ == 1.0) ? 1 : pow_negative_q(v_);
178 Записывает в hx0_minus_hxm_ значение (h0x5 - elogv_q) - hxm_
181 Записывает в s_ значение use_precomputed ? 0.46153846153846123 : compute_s()
```

<a id="sym-2068918"></a>

## absl::zipf_distribution::param_type::h

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 185 · function

```
double absl::zipf_distribution::param_type::h(double x) const
```

Границы Ctags · строки 185–191

```
187 Обновляет x операцией += с v_
188 Возвращает (one_minus_q_ == -1.0) ? (-1.0 / x) // -exp(-log(x)) : (std::exp(std::log(x) * one_minus_q_) * one_minus_q_inv_)
```

<a id="sym-2068919"></a>

## absl::zipf_distribution::param_type::hinv

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 194 · function

```
double absl::zipf_distribution::param_type::hinv(double x) const
```

Границы Ctags · строки 194–199

```
196 Возвращает -v_ + ((one_minus_q_ == -1.0) ? (-1.0 / x) // exp(-log(-x)) : std::exp(one_minus_q_inv_ * std::log(one_minus_q_ * x)))
```

<a id="sym-2068920"></a>

## absl::zipf_distribution::param_type::compute_s

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 202 · function

```
double absl::zipf_distribution::param_type::compute_s() const
```

Границы Ctags · строки 202–205

```
204 Возвращает 1.0 - hinv(h(1.5) - pow_negative_q(v_ + 1.0))
```

<a id="sym-2068921"></a>

## absl::zipf_distribution::param_type::pow_negative_q

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 208 · function

```
double absl::zipf_distribution::param_type::pow_negative_q(double x) const
```

Границы Ctags · строки 208–211

```
210 Возвращает q_ == 2.0 ? (1.0 / (x * x)) : std::exp(std::log(x) * -q_)
```

<a id="sym-2068922"></a>

## absl::zipf_distribution::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 216 · function

```
zipf_distribution<IntType>::result_type absl::zipf_distribution::operator ()(URBG & g,const param_type & p)
```

AST · строки 216–234

```
218 Объявляет — absl::uniform_real_distribution<double> uniform_double;
219 Объявляет — double k;
220 Цикл — for (;;)
221   Объявляет — const double v = uniform_double(g);
222   Объявляет — const double u = p.hxm_ + v * p.hx0_minus_hxm_;
223   Объявляет — const double x = p.hinv(u);
224   Записывает в k значение rint(x)
225   Если (k > static_cast<double>(p.k()))
225     Переходит к следующей итерации — continue;
226   Если (k - x <= p.s_)
226     Выходит из ближайшего цикла или switch — break;
227   Объявляет — const double h = p.h(k + 0.5);
228   Объявляет — const double r = p.pow_negative_q(p.v_ + k);
229   Если (u >= h - r)
229     Выходит из ближайшего цикла или switch — break;
231 Объявляет — IntType ki = static_cast<IntType>(k);
232 Вызывает assert(ki <= p.k_)
233 Возвращает ki
```

<a id="sym-2068923"></a>

## absl::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 237 · function

```
std::basic_ostream<CharT,Traits> & absl::operator <<(std::basic_ostream<CharT,Traits> & os,const zipf_distribution<IntType> & x)
```

Границы Ctags · строки 237–247

```
240 Операция — using stream_type = typename random_internal::stream_format_type<IntType>::type;
242 Объявляет — auto saver = random_internal::make_ostream_state_saver(os);
243 Вызывает os.precision(random_internal::stream_precision_helper<double>::kPrecision)
244 Операция — os << static_cast<stream_type>(x.k()) << os.fill() << x.q() << os.fill() << x.v()
246 Возвращает os
```

<a id="sym-2068924"></a>

## absl::operator >>

Source/ThirdParty/abseil/20240722.0/include/absl/random/zipf_distribution.h, строка 250 · function

```
std::basic_istream<CharT,Traits> & absl::operator >>(std::basic_istream<CharT,Traits> & is,zipf_distribution<IntType> & x)
```

Границы Ctags · строки 250–267

```
253 Операция — using result_type = typename zipf_distribution<IntType>::result_type;
254 Операция — using param_type = typename zipf_distribution<IntType>::param_type;
255 Операция — using stream_type = typename random_internal::stream_format_type<IntType>::type;
257 Объявляет — stream_type k;
258 Объявляет — double q;
259 Объявляет — double v;
261 Объявляет — auto saver = random_internal::make_istream_state_saver(is);
262 Операция — is >> k >> q >> v
263 Если (!is.fail())
264   Вызывает x.param(param_type(static_cast<result_type>(k), q, v))
266 Возвращает is
```

<a id="sym-2068925"></a>

## absl::status_internal::StatusRep::StatusRep

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_internal.h, строка 68 · function

```
absl::status_internal::StatusRep::StatusRep(absl::StatusCode code_arg,absl::string_view message_arg,std::unique_ptr<status_internal::Payloads> payloads_arg)
```

AST · строки 68–73

```
70 Инициализирует — : ref_(int32_t{1}), code_(code_arg), message_(message_arg), payloads_(std::move(payloads_arg))
73 Пустое тело функции.
```

<a id="sym-2068926"></a>

## absl::status_internal::StatusRep::code

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_internal.h, строка 75 · function

```
absl::StatusCode absl::status_internal::StatusRep::code() const
```

AST · строки 75–75

```
75 Возвращает code_
```

<a id="sym-2068927"></a>

## absl::status_internal::StatusRep::message

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_internal.h, строка 76 · function

```
const std::string & absl::status_internal::StatusRep::message() const
```

Границы Ctags · строки 76–76

```
76 Возвращает message_
```

<a id="sym-2068928"></a>

## absl::status_internal::StatusRep::Ref

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_internal.h, строка 80 · function

```
void absl::status_internal::StatusRep::Ref() const
```

Передаёт управление ref_.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 80–80

```
80 Вызывает ref_.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-2068929"></a>

## absl::status_internal::StatusRep::Unref

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_internal.h, строка 81 · prototype

```
void absl::status_internal::StatusRep::Unref() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2068930"></a>

## absl::status_internal::StatusRep::GetPayload

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_internal.h, строка 84 · prototype

```
absl::optional<absl::Cord> absl::status_internal::StatusRep::GetPayload(absl::string_view type_url) const
```

Комментарий исходника

```
Payload methods correspond to the same methods in absl::Status.
```

<a id="sym-2068931"></a>

## absl::status_internal::StatusRep::SetPayload

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_internal.h, строка 85 · prototype

```
void absl::status_internal::StatusRep::SetPayload(absl::string_view type_url,absl::Cord payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068932"></a>

## absl::status_internal::StatusRep::ErasePayload

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_internal.h, строка 90 · prototype

```
EraseResult absl::status_internal::StatusRep::ErasePayload(absl::string_view type_url)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068933"></a>

## absl::status_internal::StatusRep::ForEachPayload

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_internal.h, строка 91 · prototype

```
void absl::status_internal::StatusRep::ForEachPayload(absl::FunctionRef<void (absl::string_view,const absl::Cord &)> visitor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2068934"></a>

## absl::status_internal::StatusRep::ToString

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_internal.h, строка 95 · prototype

```
std::string absl::status_internal::StatusRep::ToString(StatusToStringMode mode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2068935"></a>

## absl::status_internal::StatusRep::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_internal.h, строка 97 · prototype

```
bool absl::status_internal::StatusRep::operator ==(const StatusRep & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2068936"></a>

## absl::status_internal::StatusRep::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_internal.h, строка 98 · function

```
bool absl::status_internal::StatusRep::operator !=(const StatusRep & other) const
```

AST · строки 98–98

```
98 Возвращает !(*this == other)
```

<a id="sym-2068937"></a>

## absl::status_internal::StatusRep::CloneAndUnref

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_internal.h, строка 103 · prototype

```
absl::Nonnull<StatusRep * > absl::status_internal::StatusRep::CloneAndUnref() const
```

Комментарий исходника

```
Returns an equivalent heap allocated StatusRep with refcount 1.

`this` is not safe to be used after calling as it may have been deleted.
```

<a id="sym-2068938"></a>

## absl::status_internal::MapToLocalCode

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_internal.h, строка 116 · prototype

```
absl::StatusCode absl::status_internal::MapToLocalCode(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068939"></a>

## absl::status_internal::MakeCheckFailString

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_internal.h, строка 123 · prototype

```
ABSL_ATTRIBUTE_PURE_FUNCTION absl::Nonnull<std::string * > absl::status_internal::MakeCheckFailString(absl::Nonnull<const absl::Status * > status,absl::Nonnull<const char * > prefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068940"></a>

## absl_testing::status_internal::GetStatus

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 33 · function

```
const absl::Status & absl_testing::status_internal::GetStatus(const absl::Status & status)
```

Границы Ctags · строки 33–35

```
34 Возвращает status
```

<a id="sym-2068941"></a>

## absl_testing::status_internal::GetStatus

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 38 · function

```
const absl::Status & absl_testing::status_internal::GetStatus(const absl::StatusOr<T> & status)
```

Возвращает результат status.status без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 38–40

```
39 Возвращает status.status()
```

<a id="sym-2068942"></a>

## absl_testing::status_internal::IsOkAndHoldsMatcherImpl::IsOkAndHoldsMatcherImpl

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 55 · function

```
absl_testing::status_internal::IsOkAndHoldsMatcherImpl::IsOkAndHoldsMatcherImpl(InnerMatcher && inner_matcher)
```

AST · строки 55–57

```
56 Инициализирует — : inner_matcher_(::testing::SafeMatcherCast<const value_type&>( std::forward<InnerMatcher>(inner_matcher)))
57 Пустое тело функции.
```

<a id="sym-2068943"></a>

## absl_testing::status_internal::IsOkAndHoldsMatcherImpl::DescribeTo

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 59 · function

```
void absl_testing::status_internal::IsOkAndHoldsMatcherImpl::DescribeTo(std::ostream * os) const
```

AST · строки 59–62

```
60 Операция — *os << "is OK and has a value that "
61 Вызывает inner_matcher_.DescribeTo(os)
```

<a id="sym-2068944"></a>

## absl_testing::status_internal::IsOkAndHoldsMatcherImpl::DescribeNegationTo

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 64 · function

```
void absl_testing::status_internal::IsOkAndHoldsMatcherImpl::DescribeNegationTo(std::ostream * os) const
```

AST · строки 64–67

```
65 Операция — *os << "isn't OK or has a value that "
66 Вызывает inner_matcher_.DescribeNegationTo(os)
```

<a id="sym-2068945"></a>

## absl_testing::status_internal::IsOkAndHoldsMatcherImpl::MatchAndExplain

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 69 · function

```
bool absl_testing::status_internal::IsOkAndHoldsMatcherImpl::MatchAndExplain(StatusOrType actual_value,::testing::MatchResultListener * result_listener) const
```

AST · строки 69–79

```
72 Если (!GetStatus(actual_value).ok())
73   Операция — *result_listener << "which has status " << GetStatus(actual_value)
74   Возвращает false
78 Возвращает inner_matcher_.MatchAndExplain(*actual_value, result_listener)
```

<a id="sym-2068946"></a>

## absl_testing::status_internal::IsOkAndHoldsMatcher::IsOkAndHoldsMatcher

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 89 · function

```
absl_testing::status_internal::IsOkAndHoldsMatcher::IsOkAndHoldsMatcher(InnerMatcher inner_matcher)
```

AST · строки 89–90

```
90 Инициализирует — : inner_matcher_(std::forward<InnerMatcher>(inner_matcher))
90 Пустое тело функции.
```

<a id="sym-2068947"></a>

## absl_testing::status_internal::IsOkAndHoldsMatcher::operator ::testing::Matcher<StatusOrType>

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 96 · function

```
absl_testing::status_internal::IsOkAndHoldsMatcher::operator ::testing::Matcher<StatusOrType>() const
```

Границы Ctags · строки 96–99

```
97 Возвращает ::testing::Matcher<StatusOrType>( new IsOkAndHoldsMatcherImpl<const StatusOrType&>(inner_matcher_))
```

<a id="sym-2068948"></a>

## absl_testing::status_internal::StatusCode::StatusCode

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 120 · function

```
absl_testing::status_internal::StatusCode::StatusCode(int code)
```

AST · строки 120–121

```
121 Инициализирует — : code_(static_cast<::absl::StatusCode>(code))
121 Пустое тело функции.
```

<a id="sym-2068949"></a>

## absl_testing::status_internal::StatusCode::StatusCode

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 122 · function

```
absl_testing::status_internal::StatusCode::StatusCode(::absl::StatusCode code)
```

AST · строки 122–122

```
122 Инициализирует — : code_(code)
122 Пустое тело функции.
```

<a id="sym-2068950"></a>

## absl_testing::status_internal::StatusCode::operator int

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 124 · function

```
absl_testing::status_internal::StatusCode::operator int() const
```

Границы Ctags · строки 124–124

```
124 Возвращает static_cast<int>(code_)
```

<a id="sym-2068951"></a>

## absl_testing::status_internal::PrintTo

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 126 · function

```
void absl_testing::status_internal::PrintTo(const StatusCode & code,std::ostream * os)
```

AST · строки 126–129

```
128 Операция — *os << static_cast<int>(code)
```

<a id="sym-2068952"></a>

## absl_testing::status_internal::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 136 · function

```
bool absl_testing::status_internal::operator ==(const StatusCode & lhs,const StatusCode & rhs)
```

AST · строки 136–138

```
137 Возвращает static_cast<int>(lhs) == static_cast<int>(rhs)
```

<a id="sym-2068953"></a>

## absl_testing::status_internal::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 139 · function

```
bool absl_testing::status_internal::operator !=(const StatusCode & lhs,const StatusCode & rhs)
```

AST · строки 139–141

```
140 Возвращает static_cast<int>(lhs) != static_cast<int>(rhs)
```

<a id="sym-2068954"></a>

## absl_testing::status_internal::StatusIsMatcherCommonImpl::StatusIsMatcherCommonImpl

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 148 · function

```
absl_testing::status_internal::StatusIsMatcherCommonImpl::StatusIsMatcherCommonImpl(::testing::Matcher<StatusCode> code_matcher,::testing::Matcher<absl::string_view> message_matcher)
```

AST · строки 148–152

```
151 Инициализирует — : code_matcher_(std::move(code_matcher)), message_matcher_(std::move(message_matcher))
152 Пустое тело функции.
```

<a id="sym-2068955"></a>

## absl_testing::status_internal::StatusIsMatcherCommonImpl::DescribeTo

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 154 · prototype

```
void absl_testing::status_internal::StatusIsMatcherCommonImpl::DescribeTo(std::ostream * os) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2068956"></a>

## absl_testing::status_internal::StatusIsMatcherCommonImpl::DescribeNegationTo

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 156 · prototype

```
void absl_testing::status_internal::StatusIsMatcherCommonImpl::DescribeNegationTo(std::ostream * os) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2068957"></a>

## absl_testing::status_internal::StatusIsMatcherCommonImpl::MatchAndExplain

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 158 · prototype

```
bool absl_testing::status_internal::StatusIsMatcherCommonImpl::MatchAndExplain(const absl::Status & status,::testing::MatchResultListener * result_listener) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2068958"></a>

## absl_testing::status_internal::MonoStatusIsMatcherImpl::MonoStatusIsMatcherImpl

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 171 · function

```
absl_testing::status_internal::MonoStatusIsMatcherImpl::MonoStatusIsMatcherImpl(StatusIsMatcherCommonImpl common_impl)
```

AST · строки 171–172

```
172 Инициализирует — : common_impl_(std::move(common_impl))
172 Пустое тело функции.
```

<a id="sym-2068959"></a>

## absl_testing::status_internal::MonoStatusIsMatcherImpl::DescribeTo

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 174 · function

```
void absl_testing::status_internal::MonoStatusIsMatcherImpl::DescribeTo(std::ostream * os) const
```

Передаёт управление common_impl_.DescribeTo с аргументами os. Сам вызов записан как отдельная инструкция.

AST · строки 174–176

```
175 Вызывает common_impl_.DescribeTo(os)
```

<a id="sym-2068960"></a>

## absl_testing::status_internal::MonoStatusIsMatcherImpl::DescribeNegationTo

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 178 · function

```
void absl_testing::status_internal::MonoStatusIsMatcherImpl::DescribeNegationTo(std::ostream * os) const
```

Передаёт управление common_impl_.DescribeNegationTo с аргументами os. Сам вызов записан как отдельная инструкция.

AST · строки 178–180

```
179 Вызывает common_impl_.DescribeNegationTo(os)
```

<a id="sym-2068961"></a>

## absl_testing::status_internal::MonoStatusIsMatcherImpl::MatchAndExplain

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 182 · function

```
bool absl_testing::status_internal::MonoStatusIsMatcherImpl::MatchAndExplain(T actual_value,::testing::MatchResultListener * result_listener) const
```

AST · строки 182–187

```
185 Возвращает common_impl_.MatchAndExplain(GetStatus(actual_value), result_listener)
```

<a id="sym-2068962"></a>

## absl_testing::status_internal::StatusIsMatcher::StatusIsMatcher

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 197 · function

```
absl_testing::status_internal::StatusIsMatcher::StatusIsMatcher(StatusCodeMatcher && code_matcher,StatusMessageMatcher && message_matcher)
```

AST · строки 197–203

```
199 Инициализирует — : common_impl_(::testing::MatcherCast<StatusCode>( std::forward<StatusCodeMatcher>(code_matcher)), ::testing::MatcherCast<absl::string_view>( std::forward<StatusMessageMatcher>(message_matcher)))
202 Пустое тело функции.
```

<a id="sym-2068963"></a>

## absl_testing::status_internal::StatusIsMatcher::operator ::testing::Matcher<T>

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 209 · function

```
absl_testing::status_internal::StatusIsMatcher::operator ::testing::Matcher<T>() const
```

Границы Ctags · строки 209–212

```
210 Возвращает ::testing::Matcher<T>( new MonoStatusIsMatcherImpl<const T&>(common_impl_))
```

<a id="sym-2068964"></a>

## absl_testing::status_internal::MonoIsOkMatcherImpl::DescribeTo

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 223 · function

```
void absl_testing::status_internal::MonoIsOkMatcherImpl::DescribeTo(std::ostream * os) const
```

AST · строки 223–223

```
223 Операция — *os << "is OK"
```

<a id="sym-2068965"></a>

## absl_testing::status_internal::MonoIsOkMatcherImpl::DescribeNegationTo

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 224 · function

```
void absl_testing::status_internal::MonoIsOkMatcherImpl::DescribeNegationTo(std::ostream * os) const
```

AST · строки 224–226

```
225 Операция — *os << "is not OK"
```

<a id="sym-2068966"></a>

## absl_testing::status_internal::MonoIsOkMatcherImpl::MatchAndExplain

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 227 · function

```
bool absl_testing::status_internal::MonoIsOkMatcherImpl::MatchAndExplain(T actual_value,::testing::MatchResultListener *) const
```

AST · строки 227–230

```
229 Возвращает GetStatus(actual_value).ok()
```

<a id="sym-2068967"></a>

## absl_testing::status_internal::IsOkMatcher::operator ::testing::Matcher<T>

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/status_matchers.h, строка 237 · function

```
absl_testing::status_internal::IsOkMatcher::operator ::testing::Matcher<T>() const
```

Границы Ctags · строки 237–239

```
238 Возвращает ::testing::Matcher<T>(new MonoIsOkMatcherImpl<const T&>())
```

<a id="sym-2068968"></a>

## absl::internal_statusor::test

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 42 · prototype

```
void absl::internal_statusor::test(char (*)[sizeof (std::declval<U> ().operator absl::StatusOr<T> ())])
```

Реализация для этой записи пока не установлена.

<a id="sym-2068969"></a>

## absl::internal_statusor::Helper::HandleInvalidStatusCtorArg

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 188 · prototype

```
void absl::internal_statusor::Helper::HandleInvalidStatusCtorArg(absl::Nonnull<Status * >)
```

Комментарий исходника

```
Move type-agnostic error handling to the .cc.
```

<a id="sym-2068970"></a>

## absl::internal_statusor::Helper::Crash

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 189 · prototype

```
void absl::internal_statusor::Helper::Crash(const absl::Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2068971"></a>

## absl::internal_statusor::PlacementNew

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 197 · function

```
ABSL_ATTRIBUTE_NONNULL (1)void absl::internal_statusor::PlacementNew(absl::Nonnull<void * > p,Args &&...args)
```

AST · строки 197–199

```
198 Операция — new (p) T(std::forward<Args>(args)...)
```

<a id="sym-2068972"></a>

## absl::internal_statusor::StatusOrData::StatusOrData

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 210 · prototype

```
absl::internal_statusor::StatusOrData::StatusOrData()
```

Явное объявление · строки 210–210

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2068973"></a>

## absl::internal_statusor::StatusOrData::StatusOrData

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 212 · function

```
absl::internal_statusor::StatusOrData::StatusOrData(const StatusOrData & other)
```

AST · строки 212–219

```
213 Если (other.ok())
214   Вызывает MakeValue(other.data_)
215   Вызывает MakeStatus()
216 Иначе
217   Вызывает MakeStatus(other.status_)
```

<a id="sym-2068974"></a>

## absl::internal_statusor::StatusOrData::StatusOrData

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 221 · function

```
absl::internal_statusor::StatusOrData::StatusOrData(StatusOrData && other)
```

AST · строки 221–228

```
222 Если (other.ok())
223   Вызывает MakeValue(std::move(other.data_))
224   Вызывает MakeStatus()
225 Иначе
226   Вызывает MakeStatus(std::move(other.status_))
```

<a id="sym-2068975"></a>

## absl::internal_statusor::StatusOrData::StatusOrData

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 231 · function

```
absl::internal_statusor::StatusOrData::StatusOrData(const StatusOrData<U> & other)
```

AST · строки 231–238

```
232 Если (other.ok())
233   Вызывает MakeValue(other.data_)
234   Вызывает MakeStatus()
235 Иначе
236   Вызывает MakeStatus(other.status_)
```

<a id="sym-2068976"></a>

## absl::internal_statusor::StatusOrData::StatusOrData

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 241 · function

```
absl::internal_statusor::StatusOrData::StatusOrData(StatusOrData<U> && other)
```

AST · строки 241–248

```
242 Если (other.ok())
243   Вызывает MakeValue(std::move(other.data_))
244   Вызывает MakeStatus()
245 Иначе
246   Вызывает MakeStatus(std::move(other.status_))
```

<a id="sym-2068977"></a>

## absl::internal_statusor::StatusOrData::StatusOrData

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 251 · function

```
absl::internal_statusor::StatusOrData::StatusOrData(absl::in_place_t,Args &&...args)
```

AST · строки 251–254

```
252 Инициализирует — : data_(std::forward<Args>(args)...)
253 Вызывает MakeStatus()
```

<a id="sym-2068978"></a>

## absl::internal_statusor::StatusOrData::StatusOrData

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 256 · function

```
absl::internal_statusor::StatusOrData::StatusOrData(const T & value)
```

AST · строки 256–258

```
256 Инициализирует — : data_(value)
257 Вызывает MakeStatus()
```

<a id="sym-2068979"></a>

## absl::internal_statusor::StatusOrData::StatusOrData

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 259 · function

```
absl::internal_statusor::StatusOrData::StatusOrData(T && value)
```

AST · строки 259–261

```
259 Инициализирует — : data_(std::move(value))
260 Вызывает MakeStatus()
```

<a id="sym-2068980"></a>

## absl::internal_statusor::StatusOrData::StatusOrData

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 266 · function

```
absl::internal_statusor::StatusOrData::StatusOrData(U && v)
```

AST · строки 266–268

```
266 Инициализирует — : status_(std::forward<U>(v))
267 Вызывает EnsureNotOk()
```

<a id="sym-2068981"></a>

## absl::internal_statusor::StatusOrData::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 270 · function

```
StatusOrData & absl::internal_statusor::StatusOrData::operator =(const StatusOrData & other)
```

Границы Ctags · строки 270–277

```
271 Если (this == &other)
271   Возвращает *this
272 Если (other.ok())
273   Вызывает Assign(other.data_)
274 Иначе
275   Вызывает AssignStatus(other.status_)
276 Возвращает *this
```

<a id="sym-2068982"></a>

## absl::internal_statusor::StatusOrData::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 279 · function

```
StatusOrData & absl::internal_statusor::StatusOrData::operator =(StatusOrData && other)
```

Границы Ctags · строки 279–286

```
280 Если (this == &other)
280   Возвращает *this
281 Если (other.ok())
282   Вызывает Assign(std::move(other.data_))
283 Иначе
284   Вызывает AssignStatus(std::move(other.status_))
285 Возвращает *this
```

<a id="sym-2068983"></a>

## absl::internal_statusor::StatusOrData::~StatusOrData

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 288 · function

```
absl::internal_statusor::StatusOrData::~StatusOrData()
```

AST · строки 288–295

```
289 Если (ok())
290   Вызывает status_.~Status()
291   Вызывает data_.~T()
292 Иначе
293   Вызывает status_.~Status()
```

<a id="sym-2068984"></a>

## absl::internal_statusor::StatusOrData::Assign

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 298 · function

```
void absl::internal_statusor::StatusOrData::Assign(U && value)
```

AST · строки 298–305

```
299 Если (ok())
300   Записывает в data_ значение std::forward<U>(value)
301 Иначе
302   Вызывает MakeValue(std::forward<U>(value))
303   Записывает в status_ значение OkStatus()
```

<a id="sym-2068985"></a>

## absl::internal_statusor::StatusOrData::AssignStatus

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 308 · function

```
void absl::internal_statusor::StatusOrData::AssignStatus(U && v)
```

AST · строки 308–312

```
309 Вызывает Clear()
310 Записывает в status_ значение static_cast<absl::Status>(std::forward<U>(v))
311 Вызывает EnsureNotOk()
```

<a id="sym-2068986"></a>

## absl::internal_statusor::StatusOrData::ok

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 314 · function

```
bool absl::internal_statusor::StatusOrData::ok() const
```

Возвращает результат status_.ok без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–314

```
314 Возвращает status_.ok()
```

<a id="sym-2068987"></a>

## absl::internal_statusor::StatusOrData::Clear

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 335 · function

```
void absl::internal_statusor::StatusOrData::Clear()
```

AST · строки 335–337

```
336 Если (ok())
336   Вызывает data_.~T()
```

<a id="sym-2068988"></a>

## absl::internal_statusor::StatusOrData::EnsureOk

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 339 · function

```
void absl::internal_statusor::StatusOrData::EnsureOk() const
```

AST · строки 339–341

```
340 Если (ABSL_PREDICT_FALSE(!ok()))
340   Вызывает Helper::Crash(status_)
```

<a id="sym-2068989"></a>

## absl::internal_statusor::StatusOrData::EnsureNotOk

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 343 · function

```
void absl::internal_statusor::StatusOrData::EnsureNotOk()
```

AST · строки 343–345

```
344 Если (ABSL_PREDICT_FALSE(ok()))
344   Вызывает Helper::HandleInvalidStatusCtorArg(&status_)
```

<a id="sym-2068990"></a>

## absl::internal_statusor::StatusOrData::MakeValue

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 350 · function

```
void absl::internal_statusor::StatusOrData::MakeValue(Arg &&...arg)
```

AST · строки 350–352

```
351 Вызывает internal_statusor::PlacementNew<T>(&dummy_, std::forward<Arg>(arg)...)
```

<a id="sym-2068991"></a>

## absl::internal_statusor::StatusOrData::MakeStatus

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 357 · function

```
void absl::internal_statusor::StatusOrData::MakeStatus(Args &&...args)
```

AST · строки 357–360

```
358 Вызывает internal_statusor::PlacementNew<Status>(&status_, std::forward<Args>(args)...)
```

<a id="sym-2068992"></a>

## absl::internal_statusor::CopyCtorBase::CopyCtorBase

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 369 · prototype

```
absl::internal_statusor::CopyCtorBase::CopyCtorBase()
```

Явное объявление · строки 369–369

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068993"></a>

## absl::internal_statusor::CopyCtorBase::CopyCtorBase

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 370 · prototype

```
absl::internal_statusor::CopyCtorBase::CopyCtorBase(const CopyCtorBase &)
```

Явное объявление · строки 370–370

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068994"></a>

## absl::internal_statusor::CopyCtorBase::CopyCtorBase

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 371 · prototype

```
absl::internal_statusor::CopyCtorBase::CopyCtorBase(CopyCtorBase &&)
```

Явное объявление · строки 371–371

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068995"></a>

## absl::internal_statusor::CopyCtorBase::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 372 · prototype

```
CopyCtorBase & absl::internal_statusor::CopyCtorBase::operator =(const CopyCtorBase &)
```

Явное объявление · строки 372–372

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2068996"></a>

## absl::internal_statusor::CopyCtorBase::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 373 · prototype

```
CopyCtorBase & absl::internal_statusor::CopyCtorBase::operator =(CopyCtorBase &&)
```

Явное объявление · строки 373–373

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2068997"></a>

## absl::internal_statusor::CopyCtorBase::CopyCtorBase

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 378 · prototype

```
absl::internal_statusor::CopyCtorBase::CopyCtorBase()
```

Явное объявление · строки 378–378

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2068998"></a>

## absl::internal_statusor::CopyCtorBase::CopyCtorBase

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 379 · prototype

```
absl::internal_statusor::CopyCtorBase::CopyCtorBase(const CopyCtorBase &)
```

Явное объявление · строки 379–379

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2068999"></a>

## absl::internal_statusor::CopyCtorBase::CopyCtorBase

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 380 · prototype

```
absl::internal_statusor::CopyCtorBase::CopyCtorBase(CopyCtorBase &&)
```

Явное объявление · строки 380–380

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2069000"></a>

## absl::internal_statusor::CopyCtorBase::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/status/internal/statusor_internal.h, строка 381 · prototype

```
CopyCtorBase & absl::internal_statusor::CopyCtorBase::operator =(const CopyCtorBase &)
```

Явное объявление · строки 381–381

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

