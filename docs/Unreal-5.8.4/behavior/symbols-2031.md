# Записи 2030001–2031000

[По модулям](README.md) · [Предыдущий том](symbols-2030.md) · [Следующий том](symbols-2032.md)

<a id="sym-2030001"></a>

## absl::log_internal::GetReferenceableValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 356 · function

```
char absl::log_internal::GetReferenceableValue(char t)
```

AST · строки 356–356

```
356 Возвращает t
```

<a id="sym-2030002"></a>

## absl::log_internal::GetReferenceableValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 357 · function

```
unsigned char absl::log_internal::GetReferenceableValue(unsigned char t)
```

AST · строки 357–359

```
358 Возвращает t
```

<a id="sym-2030003"></a>

## absl::log_internal::GetReferenceableValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 360 · function

```
signed char absl::log_internal::GetReferenceableValue(signed char t)
```

AST · строки 360–360

```
360 Возвращает t
```

<a id="sym-2030004"></a>

## absl::log_internal::GetReferenceableValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 361 · function

```
short absl::log_internal::GetReferenceableValue(short t)
```

AST · строки 361–361

```
361 Возвращает t
```

<a id="sym-2030005"></a>

## absl::log_internal::GetReferenceableValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 362 · function

```
unsigned short absl::log_internal::GetReferenceableValue(unsigned short t)
```

AST · строки 362–365

```
364 Возвращает t
```

<a id="sym-2030006"></a>

## absl::log_internal::GetReferenceableValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 366 · function

```
int absl::log_internal::GetReferenceableValue(int t)
```

AST · строки 366–366

```
366 Возвращает t
```

<a id="sym-2030007"></a>

## absl::log_internal::GetReferenceableValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 367 · function

```
unsigned int absl::log_internal::GetReferenceableValue(unsigned int t)
```

AST · строки 367–367

```
367 Возвращает t
```

<a id="sym-2030008"></a>

## absl::log_internal::GetReferenceableValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 368 · function

```
long absl::log_internal::GetReferenceableValue(long t)
```

AST · строки 368–368

```
368 Возвращает t
```

<a id="sym-2030009"></a>

## absl::log_internal::GetReferenceableValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 369 · function

```
unsigned long absl::log_internal::GetReferenceableValue(unsigned long t)
```

AST · строки 369–372

```
371 Возвращает t
```

<a id="sym-2030010"></a>

## absl::log_internal::GetReferenceableValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 373 · function

```
long long absl::log_internal::GetReferenceableValue(long long t)
```

AST · строки 373–375

```
374 Возвращает t
```

<a id="sym-2030011"></a>

## absl::log_internal::GetReferenceableValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 376 · function

```
unsigned long long absl::log_internal::GetReferenceableValue(unsigned long long t)
```

AST · строки 376–379

```
378 Возвращает t
```

<a id="sym-2030012"></a>

## absl::log_internal::LogEveryNState::ShouldLog

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/conditions.h, строка 178 · prototype

```
bool absl::log_internal::LogEveryNState::ShouldLog(int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030013"></a>

## absl::log_internal::LogEveryNState::counter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/conditions.h, строка 179 · function

```
uint32_t absl::log_internal::LogEveryNState::counter()
```

Возвращает результат counter_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает counter_.load(std::memory_order_relaxed)
```

<a id="sym-2030014"></a>

## absl::log_internal::LogFirstNState::ShouldLog

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/conditions.h, строка 187 · prototype

```
bool absl::log_internal::LogFirstNState::ShouldLog(int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030015"></a>

## absl::log_internal::LogFirstNState::counter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/conditions.h, строка 188 · function

```
uint32_t absl::log_internal::LogFirstNState::counter()
```

Возвращает результат counter_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает counter_.load(std::memory_order_relaxed)
```

<a id="sym-2030016"></a>

## absl::log_internal::LogEveryPow2State::ShouldLog

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/conditions.h, строка 196 · prototype

```
bool absl::log_internal::LogEveryPow2State::ShouldLog()
```

Реализация для этой записи пока не установлена.

<a id="sym-2030017"></a>

## absl::log_internal::LogEveryPow2State::counter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/conditions.h, строка 197 · function

```
uint32_t absl::log_internal::LogEveryPow2State::counter()
```

Возвращает результат counter_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает counter_.load(std::memory_order_relaxed)
```

<a id="sym-2030018"></a>

## absl::log_internal::LogEveryNSecState::ShouldLog

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/conditions.h, строка 205 · prototype

```
bool absl::log_internal::LogEveryNSecState::ShouldLog(double seconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030019"></a>

## absl::log_internal::LogEveryNSecState::counter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/conditions.h, строка 206 · function

```
uint32_t absl::log_internal::LogEveryNSecState::counter()
```

Возвращает результат counter_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает counter_.load(std::memory_order_relaxed)
```

<a id="sym-2030020"></a>

## absl::log_internal::AbortQuietly

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/conditions.h, строка 216 · function

```
ABSL_ATTRIBUTE_NORETURN void absl::log_internal::AbortQuietly()
```

Передаёт управление abort без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 216–216

```
216 Вызывает abort()
```

<a id="sym-2030021"></a>

## absl::log_internal::ExitQuietly

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/conditions.h, строка 217 · function

```
ABSL_ATTRIBUTE_NORETURN void absl::log_internal::ExitQuietly()
```

Передаёт управление _exit с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 217–217

```
217 Вызывает _exit(1)
```

<a id="sym-2030022"></a>

## ABSL_DECLARE_FLAG

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/flags.h, строка 38 · prototype

```
ABSL_DECLARE_FLAG(int,stderrthreshold)
```

[Одноимённые определения макроса](macros.md#macro-5)

Комментарий исходника

```
Log messages at this severity or above are sent to stderr in *addition* to
logfiles.  Defaults to `ERROR`.  See log_severity.h for numeric values of
severity levels.
```

<a id="sym-2030023"></a>

## ABSL_DECLARE_FLAG

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/flags.h, строка 43 · prototype

```
ABSL_DECLARE_FLAG(int,minloglevel)
```

[Одноимённые определения макроса](macros.md#macro-5)

Комментарий исходника

```
Log messages at this severity or above are logged; others are discarded.
Defaults to `INFO`, i.e. log all severities.  See log_severity.h for numeric
values of severity levels.
```

<a id="sym-2030024"></a>

## ABSL_DECLARE_FLAG

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/flags.h, строка 47 · prototype

```
ABSL_DECLARE_FLAG(std::string,log_backtrace_at)
```

[Одноимённые определения макроса](macros.md#macro-5)

Комментарий исходника

```
If specified in the form file:linenum, any messages logged from a matching
location will also include a backtrace.
```

<a id="sym-2030025"></a>

## ABSL_DECLARE_FLAG

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/flags.h, строка 51 · prototype

```
ABSL_DECLARE_FLAG(bool,log_prefix)
```

[Одноимённые определения макроса](macros.md#macro-5)

Комментарий исходника

```
If true, the log prefix (severity, date, time, PID, etc.) is prepended to
each message logged. Defaults to true.
```

<a id="sym-2030026"></a>

## absl::log_internal::IsInitialized

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/globals.h, строка 36 · prototype

```
bool absl::log_internal::IsInitialized()
```

Комментарий исходника

```
IsInitialized returns true if the logging library is initialized.
This function is async-signal-safe
```

<a id="sym-2030027"></a>

## absl::log_internal::SetInitialized

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/globals.h, строка 39 · prototype

```
void absl::log_internal::SetInitialized()
```

Комментарий исходника

```
SetLoggingInitialized is called once after logging initialization is done.
```

<a id="sym-2030028"></a>

## absl::log_internal::WriteToStderr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/globals.h, строка 43 · prototype

```
void absl::log_internal::WriteToStderr(absl::string_view message,absl::LogSeverity severity)
```

Комментарий исходника

```
Unconditionally write a `message` to stderr. If `severity` exceeds kInfo
we also flush the stderr stream.
```

<a id="sym-2030029"></a>

## absl::log_internal::SetTimeZone

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/globals.h, строка 47 · prototype

```
void absl::log_internal::SetTimeZone(absl::TimeZone tz)
```

Комментарий исходника

```
Set the TimeZone used for human-friendly times (for example, the log message
prefix) printed by the logging library. This may only be called once.
```

<a id="sym-2030030"></a>

## absl::log_internal::TimeZone

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/globals.h, строка 52 · prototype

```
const absl::TimeZone * absl::log_internal::TimeZone()
```

Комментарий исходника

```
Returns the TimeZone used for human-friendly times (for example, the log
message prefix) printed by the logging library Returns nullptr prior to
initialization.
```

<a id="sym-2030031"></a>

## absl::log_internal::ShouldSymbolizeLogStackTrace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/globals.h, строка 56 · prototype

```
bool absl::log_internal::ShouldSymbolizeLogStackTrace()
```

Комментарий исходника

```
Returns true if stack traces emitted by the logging library should be
symbolized. This function is async-signal-safe.
```

<a id="sym-2030032"></a>

## absl::log_internal::EnableSymbolizeLogStackTrace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/globals.h, строка 60 · prototype

```
void absl::log_internal::EnableSymbolizeLogStackTrace(bool on_off)
```

Комментарий исходника

```
Enables or disables symbolization of stack traces emitted by the
logging library. This function is async-signal-safe.
```

<a id="sym-2030033"></a>

## absl::log_internal::MaxFramesInLogStackTrace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/globals.h, строка 64 · prototype

```
int absl::log_internal::MaxFramesInLogStackTrace()
```

Комментарий исходника

```
Returns the maximum number of frames that appear in stack traces
emitted by the logging library. This function is async-signal-safe.
```

<a id="sym-2030034"></a>

## absl::log_internal::SetMaxFramesInLogStackTrace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/globals.h, строка 68 · prototype

```
void absl::log_internal::SetMaxFramesInLogStackTrace(int max_num_frames)
```

Комментарий исходника

```
Sets the maximum number of frames that appear in stack traces emitted by
the logging library. This function is async-signal-safe.
```

<a id="sym-2030035"></a>

## absl::log_internal::ExitOnDFatal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/globals.h, строка 83 · prototype

```
bool absl::log_internal::ExitOnDFatal()
```

Комментарий исходника

```
Determines whether we exit the program for a LOG(DFATAL) message in
debug mode.  It does this by skipping the call to Fail/FailQuietly.
This is intended for testing only.

This can have some effects on LOG(FATAL) as well. Failure messages
are always allocated (rather than sharing a buffer), the crash
reason is not recorded, the "gwq" status message is not updated,
and the stack trace is not recorded.  The LOG(FATAL) *will* still
exit the program. Since this function is used only in testing,
these differences are acceptable.

Additionally, LOG(LEVEL(FATAL)) is indistinguishable from LOG(DFATAL) and
will not terminate the program if SetExitOnDFatal(false) has been called.
```

<a id="sym-2030036"></a>

## absl::log_internal::SetExitOnDFatal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/globals.h, строка 86 · prototype

```
void absl::log_internal::SetExitOnDFatal(bool on_off)
```

Комментарий исходника

```
SetExitOnDFatal() sets the ExitOnDFatal() status
```

<a id="sym-2030037"></a>

## absl::log_internal::SuppressSigabortTrace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/globals.h, строка 92 · prototype

```
bool absl::log_internal::SuppressSigabortTrace()
```

Комментарий исходника

```
Determines if the logging library should suppress logging of stacktraces in
the `SIGABRT` handler, typically because we just logged a stacktrace as part
of `LOG(FATAL)` and are about to send ourselves a `SIGABRT` to end the
program.
```

<a id="sym-2030038"></a>

## absl::log_internal::SetSuppressSigabortTrace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/globals.h, строка 95 · prototype

```
bool absl::log_internal::SetSuppressSigabortTrace(bool on_off)
```

Комментарий исходника

```
Sets the SuppressSigabortTrace() status and returns the previous state.
```

<a id="sym-2030039"></a>

## absl::log_internal::FormatLogMessage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_format.h, строка 42 · prototype

```
std::string absl::log_internal::FormatLogMessage(absl::LogSeverity severity,absl::CivilSecond civil_second,absl::Duration subsecond,log_internal::Tid tid,absl::string_view basename,int line,absl::string_view message)
```

Комментарий исходника

```
Formats log message based on provided data.
```

<a id="sym-2030040"></a>

## absl::log_internal::FormatLogPrefix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_format.h, строка 65 · prototype

```
size_t absl::log_internal::FormatLogPrefix(absl::LogSeverity severity,absl::Time timestamp,log_internal::Tid tid,absl::string_view basename,int line,absl::Span<char> & buf)
```

Комментарий исходника

```
Formats various entry metadata into a text string meant for use as a
prefix on a log message string.  Writes into `buf`, advances `buf` to point
at the remainder of the buffer (i.e. past any written bytes), and returns the
number of bytes written.

In addition to calling `buf->remove_prefix()` (or the equivalent), this
function may also do `buf->remove_suffix(buf->size())` in cases where no more
bytes (i.e. no message data) should be written into the buffer.  For example,
if the prefix ought to be:
I0926 09:00:00.000000 1234567 foo.cc:123]
`buf` is too small, the function might fill the whole buffer:
I0926 09:00:00.000000 1234
(note the apparrently incorrect thread ID), or it might write less:
I0926 09:00:00.000000
In this case, it might also empty `buf` prior to returning to prevent
message data from being written into the space where a reader would expect to
see a thread ID.
```

<a id="sym-2030041"></a>

## absl::log_internal::LogMessage::LogMessage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 56 · prototype

```
absl::log_internal::LogMessage::LogMessage(const char * file,int line,absl::LogSeverity severity)
```

Комментарий исходника

```
Used for `LOG`.
```

<a id="sym-2030042"></a>

## absl::log_internal::LogMessage::LogMessage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 58 · prototype

```
absl::log_internal::LogMessage::LogMessage(const LogMessage &)
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2030043"></a>

## absl::log_internal::LogMessage::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 59 · prototype

```
LogMessage & absl::log_internal::LogMessage::operator =(const LogMessage &)
```

Явное объявление · строки 59–59

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2030044"></a>

## absl::log_internal::LogMessage::AtLocation

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 64 · prototype

```
LogMessage & absl::log_internal::LogMessage::AtLocation(absl::string_view file,int line)
```

Комментарий исходника

```
Overrides the location inferred from the callsite.  The string pointed to
by `file` must be valid until the end of the statement.
```

<a id="sym-2030045"></a>

## absl::log_internal::LogMessage::NoPrefix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 67 · prototype

```
LogMessage & absl::log_internal::LogMessage::NoPrefix()
```

Комментарий исходника

```
Omits the prefix from this line.  The prefix includes metadata about the
logged data such as source code location and timestamp.
```

<a id="sym-2030046"></a>

## absl::log_internal::LogMessage::WithVerbosity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 75 · prototype

```
LogMessage & absl::log_internal::LogMessage::WithVerbosity(int verbose_level)
```

Комментарий исходника

```
Sets the verbosity field of the logged message as if it was logged by
`VLOG(verbose_level)`.  Unlike `VLOG`, this method does not affect
evaluation of the statement when the specified `verbose_level` has been
disabled.  The only effect is on `absl::LogSink` implementations which
make use of the `absl::LogSink::verbosity()` value.  The value
`absl::LogEntry::kNoVerbosityLevel` can be specified to mark the message
not verbose.
```

<a id="sym-2030047"></a>

## absl::log_internal::LogMessage::WithTimestamp

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 77 · prototype

```
LogMessage & absl::log_internal::LogMessage::WithTimestamp(absl::Time timestamp)
```

Комментарий исходника

```
Uses the specified timestamp instead of one collected in the constructor.
```

<a id="sym-2030048"></a>

## absl::log_internal::LogMessage::WithThreadID

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 79 · prototype

```
LogMessage & absl::log_internal::LogMessage::WithThreadID(absl::LogEntry::tid_t tid)
```

Комментарий исходника

```
Uses the specified thread ID instead of one collected in the constructor.
```

<a id="sym-2030049"></a>

## absl::log_internal::LogMessage::WithMetadataFrom

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 81 · prototype

```
LogMessage & absl::log_internal::LogMessage::WithMetadataFrom(const absl::LogEntry & entry)
```

Комментарий исходника

```
Copies all metadata (but no data) from the specified `absl::LogEntry`.
```

<a id="sym-2030050"></a>

## absl::log_internal::LogMessage::WithPerror

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 85 · prototype

```
LogMessage & absl::log_internal::LogMessage::WithPerror()
```

Комментарий исходника

```
Appends to the logged message a colon, a space, a textual description of
the current value of `errno` (as by strerror(3)), and the numerical value
of `errno`.
```

<a id="sym-2030051"></a>

## absl::log_internal::LogMessage::ToSinkAlso

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 88 · prototype

```
LogMessage & absl::log_internal::LogMessage::ToSinkAlso(absl::LogSink * sink)
```

Комментарий исходника

```
Sends this message to `*sink` in addition to whatever other sinks it would
otherwise have been sent to.  `sink` must not be null.
```

<a id="sym-2030052"></a>

## absl::log_internal::LogMessage::ToSinkOnly

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 90 · prototype

```
LogMessage & absl::log_internal::LogMessage::ToSinkOnly(absl::LogSink * sink)
```

Комментарий исходника

```
Sends this message to `*sink` and no others.  `sink` must not be null.
```

<a id="sym-2030053"></a>

## absl::log_internal::LogMessage::InternalStream

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 93 · function

```
LogMessage & absl::log_internal::LogMessage::InternalStream()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 93–93

```
93 Возвращает *this
```

<a id="sym-2030054"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 99 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(char v)
```

Границы Ctags с фрагментами · строки 99–99

```
99 Возвращает operator<< <char>(v)
```

<a id="sym-2030055"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 100 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(signed char v)
```

Границы Ctags с фрагментами · строки 100–100

```
100 Возвращает operator<< <signed char>(v)
```

<a id="sym-2030056"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 101 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(unsigned char v)
```

Границы Ctags с фрагментами · строки 101–103

```
102 Возвращает operator<< <unsigned char>(v)
```

<a id="sym-2030057"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 104 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(signed short v)
```

Границы Ctags с фрагментами · строки 104–106

```
105 Возвращает operator<< <signed short>(v)
```

<a id="sym-2030058"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 107 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(signed int v)
```

Границы Ctags с фрагментами · строки 107–107

```
107 Возвращает operator<< <signed int>(v)
```

<a id="sym-2030059"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 108 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(signed long v)
```

Границы Ctags с фрагментами · строки 108–110

```
109 Возвращает operator<< <signed long>(v)
```

<a id="sym-2030060"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 111 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(signed long long v)
```

Границы Ctags с фрагментами · строки 111–113

```
112 Возвращает operator<< <signed long long>(v)
```

<a id="sym-2030061"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 114 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(unsigned short v)
```

Границы Ctags с фрагментами · строки 114–116

```
115 Возвращает operator<< <unsigned short>(v)
```

<a id="sym-2030062"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 117 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(unsigned int v)
```

Границы Ctags с фрагментами · строки 117–119

```
118 Возвращает operator<< <unsigned int>(v)
```

<a id="sym-2030063"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 120 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(unsigned long v)
```

Границы Ctags с фрагментами · строки 120–122

```
121 Возвращает operator<< <unsigned long>(v)
```

<a id="sym-2030064"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 123 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(unsigned long long v)
```

Границы Ctags с фрагментами · строки 123–125

```
124 Возвращает operator<< <unsigned long long>(v)
```

<a id="sym-2030065"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 126 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(void * v)
```

Границы Ctags с фрагментами · строки 126–126

```
126 Возвращает operator<< <void*>(v)
```

<a id="sym-2030066"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 127 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(const void * v)
```

Границы Ctags с фрагментами · строки 127–127

```
127 Возвращает operator<< <const void*>(v)
```

<a id="sym-2030067"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 128 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(float v)
```

Границы Ctags с фрагментами · строки 128–128

```
128 Возвращает operator<< <float>(v)
```

<a id="sym-2030068"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 129 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(double v)
```

Границы Ctags с фрагментами · строки 129–129

```
129 Возвращает operator<< <double>(v)
```

<a id="sym-2030069"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 130 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(bool v)
```

Границы Ctags с фрагментами · строки 130–130

```
130 Возвращает operator<< <bool>(v)
```

<a id="sym-2030070"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 134 · prototype

```
LogMessage & absl::log_internal::LogMessage::operator <<(std::ostream & (* m)(std::ostream & os))
```

[Разбор связанной реализации](symbols-2031.md#sym-2030085)

Комментарий исходника

```
Handle stream manipulators e.g. std::endl.
```

<a id="sym-2030071"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 135 · prototype

```
LogMessage & absl::log_internal::LogMessage::operator <<(std::ios_base & (* m)(std::ios_base & os))
```

[Разбор связанной реализации](symbols-2031.md#sym-2030086)

<a id="sym-2030072"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 150 · prototype

```
LogMessage & absl::log_internal::LogMessage::operator <<(const char (& buf)[SIZE])
```

[Разбор связанной реализации](symbols-2031.md#sym-2030087)

Комментарий исходника

```
Literal strings.  This allows us to record C string literals as literals in
the logging.proto.Value.

Allow this overload to be inlined to prevent generating instantiations of
this template for every value of `SIZE` encountered in each source code
file. That significantly increases linker input sizes. Inlining is cheap
because the argument to this overload is almost always a string literal so
the call to `strlen` can be replaced at compile time. The overload for
`char[]` below should not be inlined. The compiler typically does not have
the string at compile time and cannot replace the call to `strlen` so
inlining it increases the binary size. See the discussion on
cl/107527369.
```

<a id="sym-2030073"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 154 · prototype

```
LogMessage & absl::log_internal::LogMessage::operator <<(char (& buf)[SIZE])
```

[Разбор связанной реализации](symbols-2031.md#sym-2030088)

Комментарий исходника

```
This prevents non-const `char[]` arrays from looking like literals.
```

<a id="sym-2030074"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 158 · prototype

```
LogMessage & absl::log_internal::LogMessage::operator <<(const T & v)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030084)

Комментарий исходника

```
Default: uses `ostream` logging to convert `v` to a string.
```

<a id="sym-2030075"></a>

## absl::log_internal::LogMessage::FailWithoutStackTrace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 166 · prototype

```
ABSL_ATTRIBUTE_NORETURN void absl::log_internal::LogMessage::FailWithoutStackTrace()
```

Комментарий исходника

```
Call `abort()` or similar to perform `LOG(FATAL)` crash.  It is assumed
that the caller has already generated and written the trace as appropriate.
```

<a id="sym-2030076"></a>

## absl::log_internal::LogMessage::FailQuietly

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 170 · prototype

```
ABSL_ATTRIBUTE_NORETURN void absl::log_internal::LogMessage::FailQuietly()
```

Комментарий исходника

```
Similar to `FailWithoutStackTrace()`, but without `abort()`.  Terminates
the process with an error exit code.
```

<a id="sym-2030077"></a>

## absl::log_internal::LogMessage::Flush

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 175 · prototype

```
void absl::log_internal::LogMessage::Flush()
```

Комментарий исходника

```
Dispatches the completed `absl::LogEntry` to applicable `absl::LogSink`s.
This might as well be inlined into `~LogMessage` except that
`~LogMessageFatal` needs to call it early.
```

<a id="sym-2030078"></a>

## absl::log_internal::LogMessage::SetFailQuietly

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 179 · prototype

```
void absl::log_internal::LogMessage::SetFailQuietly()
```

Комментарий исходника

```
After this is called, failures are done as quiet as possible for this log
message.
```

<a id="sym-2030079"></a>

## absl::log_internal::LogMessage::IsFatal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 185 · prototype

```
bool absl::log_internal::LogMessage::IsFatal() const
```

Комментарий исходника

```
Returns `true` if the message is fatal or enabled debug-fatal.
```

<a id="sym-2030080"></a>

## absl::log_internal::LogMessage::PrepareToDie

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 188 · prototype

```
void absl::log_internal::LogMessage::PrepareToDie()
```

Комментарий исходника

```
Records some tombstone-type data in anticipation of `Die`.
```

<a id="sym-2030081"></a>

## absl::log_internal::LogMessage::Die

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 189 · prototype

```
void absl::log_internal::LogMessage::Die()
```

Реализация для этой записи пока не установлена.

<a id="sym-2030082"></a>

## absl::log_internal::LogMessage::SendToLog

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 191 · prototype

```
void absl::log_internal::LogMessage::SendToLog()
```

Реализация для этой записи пока не установлена.

<a id="sym-2030083"></a>

## absl::log_internal::LogMessage::LogBacktraceIfNeeded

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 194 · prototype

```
void absl::log_internal::LogMessage::LogBacktraceIfNeeded()
```

Комментарий исходника

```
Checks `FLAGS_log_backtrace_at` and appends a backtrace if appropriate.
```

<a id="sym-2030084"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 210 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(const T & v)
```

Границы Ctags · строки 210–213

```
211 Операция — stream_ << log_internal::NullGuard<T>().Guard(v)
212 Возвращает *this
```

<a id="sym-2030085"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 214 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(std::ostream & (* m)(std::ostream & os))
```

Границы Ctags · строки 214–218

```
216 Операция — stream_ << m
217 Возвращает *this
```

<a id="sym-2030086"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 219 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(std::ios_base & (* m)(std::ios_base & os))
```

Границы Ctags · строки 219–223

```
221 Операция — stream_ << m
222 Возвращает *this
```

<a id="sym-2030087"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 225 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(const char (& buf)[SIZE])
```

Границы Ctags · строки 225–228

```
226 Операция — stream_ << buf
227 Возвращает *this
```

<a id="sym-2030088"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 231 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(char (& buf)[SIZE])
```

Границы Ctags · строки 231–234

```
232 Операция — stream_ << buf
233 Возвращает *this
```

<a id="sym-2030089"></a>

## absl::log_internal::LogMessageFatal::LogMessageFatal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 266 · prototype

```
absl::log_internal::LogMessageFatal::LogMessageFatal(const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030090"></a>

## absl::log_internal::LogMessageFatal::LogMessageFatal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 267 · prototype

```
absl::log_internal::LogMessageFatal::LogMessageFatal(const char * file,int line,absl::string_view failure_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030091"></a>

## absl::log_internal::LogMessageFatal::~LogMessageFatal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 269 · prototype

```
ABSL_ATTRIBUTE_NORETURN absl::log_internal::LogMessageFatal::~LogMessageFatal()
```

Реализация для этой записи пока не установлена.

<a id="sym-2030092"></a>

## absl::log_internal::LogMessageQuietlyFatal::LogMessageQuietlyFatal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 274 · prototype

```
absl::log_internal::LogMessageQuietlyFatal::LogMessageQuietlyFatal(const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030093"></a>

## absl::log_internal::LogMessageQuietlyFatal::LogMessageQuietlyFatal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 275 · prototype

```
absl::log_internal::LogMessageQuietlyFatal::LogMessageQuietlyFatal(const char * file,int line,absl::string_view failure_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030094"></a>

## absl::log_internal::LogMessageQuietlyFatal::~LogMessageQuietlyFatal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 277 · prototype

```
ABSL_ATTRIBUTE_NORETURN absl::log_internal::LogMessageQuietlyFatal::~LogMessageQuietlyFatal()
```

Реализация для этой записи пока не установлена.

<a id="sym-2030095"></a>

## ABSL_INTERNAL_C_SYMBOL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_message.h, строка 284 · prototype

```
ABSL_ATTRIBUTE_WEAK void ABSL_INTERNAL_C_SYMBOL(AbslInternalOnFatalLogMessage)
```

[Одноимённые определения макроса](macros.md#macro-9)

<a id="sym-2030096"></a>

## absl::log_internal::ThreadIsLoggingToLogSink

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_sink_set.h, строка 33 · prototype

```
bool absl::log_internal::ThreadIsLoggingToLogSink()
```

Комментарий исходника

```
Returns true if a globally-registered `LogSink`'s `Send()` is currently
being invoked on this thread.
```

<a id="sym-2030097"></a>

## absl::log_internal::LogToSinks

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_sink_set.h, строка 42 · prototype

```
void absl::log_internal::LogToSinks(const absl::LogEntry & entry,absl::Span<absl::LogSink * > extra_sinks,bool extra_sinks_only)
```

Комментарий исходника

```
This function may log to two sets of sinks:

* If `extra_sinks_only` is true, it will dispatch only to `extra_sinks`.
`LogMessage::ToSinkAlso` and `LogMessage::ToSinkOnly` are used to attach
extra sinks to the entry.
* Otherwise it will also log to the global sinks set. This set is managed
by `absl::AddLogSink` and `absl::RemoveLogSink`.
```

<a id="sym-2030098"></a>

## absl::log_internal::AddLogSink

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_sink_set.h, строка 46 · prototype

```
void absl::log_internal::AddLogSink(absl::LogSink * sink)
```

Комментарий исходника

```
Implementation for operations with log sink set.
```

<a id="sym-2030099"></a>

## absl::log_internal::RemoveLogSink

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_sink_set.h, строка 47 · prototype

```
void absl::log_internal::RemoveLogSink(absl::LogSink * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030100"></a>

## absl::log_internal::FlushLogSinks

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/log_sink_set.h, строка 48 · prototype

```
void absl::log_internal::FlushLogSinks()
```

Реализация для этой записи пока не установлена.

<a id="sym-2030101"></a>

## absl::log_internal::NullGuard::Guard

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/nullguard.h, строка 37 · function

```
const T & absl::log_internal::NullGuard::Guard(const T & v)
```

Границы Ctags · строки 37–37

```
37 Возвращает v
```

<a id="sym-2030102"></a>

## absl::log_internal::NullGuard::Guard

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/nullguard.h, строка 41 · function

```
const char * absl::log_internal::NullGuard::Guard(const char * v)
```

AST · строки 41–41

```
41 Возвращает v ? v : "(null)"
```

<a id="sym-2030103"></a>

## absl::log_internal::NullGuard::Guard

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/nullguard.h, строка 45 · function

```
const char * absl::log_internal::NullGuard::Guard(const char * v)
```

AST · строки 45–45

```
45 Возвращает v ? v : "(null)"
```

<a id="sym-2030104"></a>

## absl::log_internal::NullGuard::Guard

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/nullguard.h, строка 49 · function

```
const char * absl::log_internal::NullGuard::Guard(const std::nullptr_t &)
```

AST · строки 49–49

```
49 Возвращает "(null)"
```

<a id="sym-2030105"></a>

## absl::log_internal::NullStream::AtLocation

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/nullstream.h, строка 49 · function

```
NullStream & absl::log_internal::NullStream::AtLocation(absl::string_view,int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 49–49

```
49 Возвращает *this
```

<a id="sym-2030106"></a>

## absl::log_internal::NullStream::AtLocation

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/nullstream.h, строка 51 · function

```
NullStream & absl::log_internal::NullStream::AtLocation(SourceLocationType)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 51–53

```
52 Возвращает *this
```

<a id="sym-2030107"></a>

## absl::log_internal::NullStream::NoPrefix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/nullstream.h, строка 54 · function

```
NullStream & absl::log_internal::NullStream::NoPrefix()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 54–54

```
54 Возвращает *this
```

<a id="sym-2030108"></a>

## absl::log_internal::NullStream::WithVerbosity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/nullstream.h, строка 55 · function

```
NullStream & absl::log_internal::NullStream::WithVerbosity(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 55–55

```
55 Возвращает *this
```

<a id="sym-2030109"></a>

## absl::log_internal::NullStream::WithTimestamp

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/nullstream.h, строка 57 · function

```
NullStream & absl::log_internal::NullStream::WithTimestamp(TimeType)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 57–59

```
58 Возвращает *this
```

<a id="sym-2030110"></a>

## absl::log_internal::NullStream::WithThreadID

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/nullstream.h, строка 61 · function

```
NullStream & absl::log_internal::NullStream::WithThreadID(Tid)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 61–63

```
62 Возвращает *this
```

<a id="sym-2030111"></a>

## absl::log_internal::NullStream::WithMetadataFrom

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/nullstream.h, строка 65 · function

```
NullStream & absl::log_internal::NullStream::WithMetadataFrom(const LogEntryType &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 65–67

```
66 Возвращает *this
```

<a id="sym-2030112"></a>

## absl::log_internal::NullStream::WithPerror

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/nullstream.h, строка 68 · function

```
NullStream & absl::log_internal::NullStream::WithPerror()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 68–68

```
68 Возвращает *this
```

<a id="sym-2030113"></a>

## absl::log_internal::NullStream::ToSinkAlso

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/nullstream.h, строка 70 · function

```
NullStream & absl::log_internal::NullStream::ToSinkAlso(LogSinkType *)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 70–72

```
71 Возвращает *this
```

<a id="sym-2030114"></a>

## absl::log_internal::NullStream::ToSinkOnly

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/nullstream.h, строка 74 · function

```
NullStream & absl::log_internal::NullStream::ToSinkOnly(LogSinkType *)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 74–76

```
75 Возвращает *this
```

<a id="sym-2030115"></a>

## absl::log_internal::NullStream::OutputToSink

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/nullstream.h, строка 78 · function

```
NullStream & absl::log_internal::NullStream::OutputToSink(LogSinkType *,bool)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 78–80

```
79 Возвращает *this
```

<a id="sym-2030116"></a>

## absl::log_internal::NullStream::InternalStream

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/nullstream.h, строка 81 · function

```
NullStream & absl::log_internal::NullStream::InternalStream()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 81–81

```
81 Возвращает *this
```

<a id="sym-2030117"></a>

## absl::log_internal::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/nullstream.h, строка 84 · function

```
NullStream & absl::log_internal::operator <<(NullStream & str,const T &)
```

Границы Ctags · строки 84–86

```
85 Возвращает str
```

<a id="sym-2030118"></a>

## absl::log_internal::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/nullstream.h, строка 87 · function

```
NullStream & absl::log_internal::operator <<(NullStream & str,std::ostream & (*)(std::ostream & os))
```

Границы Ctags · строки 87–90

```
89 Возвращает str
```

<a id="sym-2030119"></a>

## absl::log_internal::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/nullstream.h, строка 91 · function

```
NullStream & absl::log_internal::operator <<(NullStream & str,std::ios_base & (*)(std::ios_base & os))
```

Границы Ctags · строки 91–94

```
93 Возвращает str
```

<a id="sym-2030120"></a>

## absl::log_internal::NullStreamMaybeFatal::NullStreamMaybeFatal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/nullstream.h, строка 102 · function

```
absl::log_internal::NullStreamMaybeFatal::NullStreamMaybeFatal(absl::LogSeverity severity)
```

AST · строки 102–103

```
103 Инициализирует — : fatal_(severity == absl::LogSeverity::kFatal)
103 Пустое тело функции.
```

<a id="sym-2030121"></a>

## absl::log_internal::NullStreamMaybeFatal::~NullStreamMaybeFatal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/nullstream.h, строка 104 · function

```
absl::log_internal::NullStreamMaybeFatal::~NullStreamMaybeFatal()
```

AST · строки 104–106

```
105 Если (fatal_)
105   Вызывает _exit(1)
```

<a id="sym-2030122"></a>

## absl::log_internal::NullStreamFatal::NullStreamFatal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/nullstream.h, строка 117 · function

```
absl::log_internal::NullStreamFatal::NullStreamFatal()
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-2030123"></a>

## absl::log_internal::NullStreamFatal::~NullStreamFatal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/nullstream.h, строка 124 · function

```
ABSL_ATTRIBUTE_NORETURN absl::log_internal::NullStreamFatal::~NullStreamFatal()
```

Передаёт управление _exit с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 124–124

```
124 Вызывает _exit(1)
```

<a id="sym-2030124"></a>

## absl::log_internal::WriteToStderr::WriteToStderr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_actions.h, строка 45 · function

```
absl::log_internal::WriteToStderr::WriteToStderr(absl::string_view m)
```

AST · строки 45–45

```
45 Инициализирует — : message(m)
45 Пустое тело функции.
```

<a id="sym-2030125"></a>

## absl::log_internal::WriteToStderr::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_actions.h, строка 49 · function

```
void absl::log_internal::WriteToStderr::operator ()(const Args &...) const
```

AST · строки 49–51

```
50 Операция — std::cerr << message << std::endl
```

<a id="sym-2030126"></a>

## absl::log_internal::WriteToStderrWithFilename::WriteToStderrWithFilename

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_actions.h, строка 55 · function

```
absl::log_internal::WriteToStderrWithFilename::WriteToStderrWithFilename(absl::string_view m)
```

AST · строки 55–55

```
55 Инициализирует — : message(m)
55 Пустое тело функции.
```

<a id="sym-2030127"></a>

## absl::log_internal::WriteToStderrWithFilename::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_actions.h, строка 59 · prototype

```
void absl::log_internal::WriteToStderrWithFilename::operator ()(const absl::LogEntry & entry) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2030128"></a>

## absl::log_internal::WriteEntryToStderr::WriteEntryToStderr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_actions.h, строка 63 · function

```
absl::log_internal::WriteEntryToStderr::WriteEntryToStderr(absl::string_view m)
```

AST · строки 63–63

```
63 Инициализирует — : message(m)
63 Пустое тело функции.
```

<a id="sym-2030129"></a>

## absl::log_internal::WriteEntryToStderr::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_actions.h, строка 67 · prototype

```
void absl::log_internal::WriteEntryToStderr::operator ()(const absl::LogEntry & entry) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2030130"></a>

## absl::log_internal::WriteEntryToStderr::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_actions.h, строка 68 · prototype

```
void absl::log_internal::WriteEntryToStderr::operator ()(absl::LogSeverity,absl::string_view,absl::string_view) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2030131"></a>

## absl::log_internal::DeathTestExpectedLogging

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_actions.h, строка 76 · function

```
WriteEntryToStderr absl::log_internal::DeathTestExpectedLogging()
```

AST · строки 76–78

```
77 Возвращает WriteEntryToStderr{"Mock received expected entry:"}
```

<a id="sym-2030132"></a>

## absl::log_internal::DeathTestUnexpectedLogging

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_actions.h, строка 82 · function

```
WriteEntryToStderr absl::log_internal::DeathTestUnexpectedLogging()
```

AST · строки 82–84

```
83 Возвращает WriteEntryToStderr{"Mock received unexpected entry:"}
```

<a id="sym-2030133"></a>

## absl::log_internal::LoggingEnabledAt

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_helpers.h, строка 43 · prototype

```
bool absl::log_internal::LoggingEnabledAt(absl::LogSeverity severity)
```

Комментарий исходника

```
Returns false if the specified severity level is disabled by
`ABSL_MIN_LOG_LEVEL` or `absl::MinLogLevel()`.
```

<a id="sym-2030134"></a>

## absl::log_internal::DiedOfFatal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_helpers.h, строка 51 · prototype

```
bool absl::log_internal::DiedOfFatal(int exit_status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030135"></a>

## absl::log_internal::DiedOfQFatal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_helpers.h, строка 52 · prototype

```
bool absl::log_internal::DiedOfQFatal(int exit_status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030136"></a>

## absl::log_internal::LogTestEnvironment::~LogTestEnvironment

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_helpers.h, строка 62 · prototype

```
absl::log_internal::LogTestEnvironment::~LogTestEnvironment()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2030137"></a>

## absl::log_internal::LogTestEnvironment::SetUp

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_helpers.h, строка 64 · prototype

```
void absl::log_internal::LogTestEnvironment::SetUp()
```

Реализация для этой записи пока не установлена.

<a id="sym-2030138"></a>

## absl::log_internal::SourceFilename

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_matchers.h, строка 44 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::SourceFilename(const::testing::Matcher<absl::string_view> & source_filename)
```

Комментарий исходника

```
These matchers correspond to the components of `absl::LogEntry`.
```

<a id="sym-2030139"></a>

## absl::log_internal::SourceBasename

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_matchers.h, строка 46 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::SourceBasename(const::testing::Matcher<absl::string_view> & source_basename)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030140"></a>

## absl::log_internal::SourceLine

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_matchers.h, строка 52 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::SourceLine(const::testing::Matcher<int> & source_line)
```

Комментарий исходника

```
Be careful with this one; multi-line statements using `__LINE__` evaluate
differently on different platforms.  In particular, the MSVC implementation
of `EXPECT_DEATH` returns the line number of the macro expansion to all lines
within the code block that's expected to die.
```

<a id="sym-2030141"></a>

## absl::log_internal::Prefix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_matchers.h, строка 54 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::Prefix(const::testing::Matcher<bool> & prefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030142"></a>

## absl::log_internal::LogSeverity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_matchers.h, строка 56 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::LogSeverity(const::testing::Matcher<absl::LogSeverity> & log_severity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030143"></a>

## absl::log_internal::Timestamp

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_matchers.h, строка 58 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::Timestamp(const::testing::Matcher<absl::Time> & timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030144"></a>

## absl::log_internal::TimestampInMatchWindow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_matchers.h, строка 62 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::TimestampInMatchWindow()
```

Комментарий исходника

```
Matches if the `LogEntry`'s timestamp falls after the instantiation of this
matcher and before its execution, as is normal when used with EXPECT_CALL.
```

<a id="sym-2030145"></a>

## absl::log_internal::ThreadID

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_matchers.h, строка 63 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::ThreadID(const::testing::Matcher<absl::LogEntry::tid_t> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030146"></a>

## absl::log_internal::TextMessageWithPrefixAndNewline

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_matchers.h, строка 65 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::TextMessageWithPrefixAndNewline(const::testing::Matcher<absl::string_view> & text_message_with_prefix_and_newline)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030147"></a>

## absl::log_internal::TextMessageWithPrefix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_matchers.h, строка 68 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::TextMessageWithPrefix(const::testing::Matcher<absl::string_view> & text_message_with_prefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030148"></a>

## absl::log_internal::TextMessage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_matchers.h, строка 70 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::TextMessage(const::testing::Matcher<absl::string_view> & text_message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030149"></a>

## absl::log_internal::TextPrefix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_matchers.h, строка 72 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::TextPrefix(const::testing::Matcher<absl::string_view> & text_prefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030150"></a>

## absl::log_internal::Verbosity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_matchers.h, строка 74 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::Verbosity(const::testing::Matcher<int> & verbosity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030151"></a>

## absl::log_internal::Stacktrace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_matchers.h, строка 76 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::Stacktrace(const::testing::Matcher<absl::string_view> & stacktrace)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030152"></a>

## absl::log_internal::MatchesOstream

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_matchers.h, строка 79 · prototype

```
::testing::Matcher<absl::string_view> absl::log_internal::MatchesOstream(const std::ostringstream & stream)
```

Комментарий исходника

```
Behaves as `Eq(stream.str())`, but produces better failure messages.
```

<a id="sym-2030153"></a>

## absl::log_internal::DeathTestValidateExpectations

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/test_matchers.h, строка 81 · prototype

```
::testing::Matcher<const std::string &> absl::log_internal::DeathTestValidateExpectations()
```

Реализация для этой записи пока не установлена.

<a id="sym-2030154"></a>

## absl::log_internal::Voidify::operator &&

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/voidify.h, строка 37 · function

```
void absl::log_internal::Voidify::operator &&(const T &) const
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-2030155"></a>

## absl::LogEntry::LogEntry

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_entry.h, строка 63 · prototype

```
absl::LogEntry::LogEntry(const LogEntry &)
```

Явное объявление · строки 63–63

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2030156"></a>

## absl::LogEntry::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_entry.h, строка 64 · prototype

```
LogEntry & absl::LogEntry::operator =(const LogEntry &)
```

Явное объявление · строки 64–64

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2030157"></a>

## absl::LogEntry::source_filename

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_entry.h, строка 75 · function

```
absl::string_view absl::LogEntry::source_filename() const
```

Границы Ctags · строки 75–77

```
76 Возвращает full_filename_
```

<a id="sym-2030158"></a>

## absl::LogEntry::source_basename

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_entry.h, строка 78 · function

```
absl::string_view absl::LogEntry::source_basename() const
```

Границы Ctags · строки 78–80

```
79 Возвращает base_filename_
```

<a id="sym-2030159"></a>

## absl::LogEntry::source_line

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_entry.h, строка 81 · function

```
int absl::LogEntry::source_line() const
```

AST · строки 81–81

```
81 Возвращает line_
```

<a id="sym-2030160"></a>

## absl::LogEntry::prefix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_entry.h, строка 88 · function

```
bool absl::LogEntry::prefix() const
```

AST · строки 88–88

```
88 Возвращает prefix_
```

<a id="sym-2030161"></a>

## absl::LogEntry::log_severity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_entry.h, строка 94 · function

```
absl::LogSeverity absl::LogEntry::log_severity() const
```

AST · строки 94–94

```
94 Возвращает severity_
```

<a id="sym-2030162"></a>

## absl::LogEntry::verbosity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_entry.h, строка 100 · function

```
int absl::LogEntry::verbosity() const
```

AST · строки 100–100

```
100 Возвращает verbose_level_
```

<a id="sym-2030163"></a>

## absl::LogEntry::timestamp

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_entry.h, строка 111 · function

```
absl::Time absl::LogEntry::timestamp() const
```

AST · строки 111–111

```
111 Возвращает timestamp_
```

<a id="sym-2030164"></a>

## absl::LogEntry::tid

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_entry.h, строка 120 · function

```
tid_t absl::LogEntry::tid() const
```

AST · строки 120–120

```
120 Возвращает tid_
```

<a id="sym-2030165"></a>

## absl::LogEntry::text_message_with_prefix_and_newline

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_entry.h, строка 144 · function

```
absl::string_view absl::LogEntry::text_message_with_prefix_and_newline() const
```

AST · строки 144–149

```
146 Возвращает absl::string_view( text_message_with_prefix_and_newline_and_nul_.data(), text_message_with_prefix_and_newline_and_nul_.size() - 1)
```

<a id="sym-2030166"></a>

## absl::LogEntry::text_message_with_prefix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_entry.h, строка 150 · function

```
absl::string_view absl::LogEntry::text_message_with_prefix() const
```

AST · строки 150–155

```
152 Возвращает absl::string_view( text_message_with_prefix_and_newline_and_nul_.data(), text_message_with_prefix_and_newline_and_nul_.size() - 2)
```

<a id="sym-2030167"></a>

## absl::LogEntry::text_message_with_newline

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_entry.h, строка 156 · function

```
absl::string_view absl::LogEntry::text_message_with_newline() const
```

AST · строки 156–161

```
158 Возвращает absl::string_view( text_message_with_prefix_and_newline_and_nul_.data() + prefix_len_, text_message_with_prefix_and_newline_and_nul_.size() - prefix_len_ - 1)
```

<a id="sym-2030168"></a>

## absl::LogEntry::text_message

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_entry.h, строка 162 · function

```
absl::string_view absl::LogEntry::text_message() const
```

Границы Ctags · строки 162–166

```
163 Возвращает absl::string_view( text_message_with_prefix_and_newline_and_nul_.data() + prefix_len_, text_message_with_prefix_and_newline_and_nul_.size() - prefix_len_ - 2)
```

<a id="sym-2030169"></a>

## absl::LogEntry::text_message_with_prefix_and_newline_c_str

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_entry.h, строка 167 · function

```
const char * absl::LogEntry::text_message_with_prefix_and_newline_c_str() const
```

Возвращает результат text_message_with_prefix_and_newline_and_nul_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает text_message_with_prefix_and_newline_and_nul_.data()
```

<a id="sym-2030170"></a>

## absl::LogEntry::stacktrace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_entry.h, строка 184 · function

```
absl::string_view absl::LogEntry::stacktrace() const
```

Границы Ctags · строки 184–186

```
185 Возвращает stacktrace_
```

<a id="sym-2030171"></a>

## absl::LogEntry::LogEntry

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_entry.h, строка 189 · prototype

```
absl::LogEntry::LogEntry()
```

Явное объявление · строки 189–189

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2030172"></a>

## absl::LogSink::~LogSink

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_sink.h, строка 39 · prototype

```
absl::LogSink::~LogSink()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2030173"></a>

## absl::LogSink::Send

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_sink.h, строка 48 · prototype

```
void absl::LogSink::Send(const absl::LogEntry & entry)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2030174"></a>

## absl::LogSink::Flush

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_sink.h, строка 54 · function

```
void absl::LogSink::Flush()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-2030175"></a>

## absl::LogSink::KeyFunction

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_sink.h, строка 58 · prototype

```
void absl::LogSink::KeyFunction() const
```

Комментарий исходника

```
https://lld.llvm.org/missingkeyfunction.html#missing-key-function
```

<a id="sym-2030176"></a>

## absl::AddLogSink

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_sink_registry.h, строка 46 · function

```
ABSL_NAMESPACE_BEGIN void absl::AddLogSink(absl::LogSink * sink)
```

Передаёт управление log_internal::AddLogSink с аргументами sink. Сам вызов записан как отдельная инструкция.

AST · строки 46–46

```
46 Вызывает log_internal::AddLogSink(sink)
```

<a id="sym-2030177"></a>

## absl::RemoveLogSink

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_sink_registry.h, строка 47 · function

```
void absl::RemoveLogSink(absl::LogSink * sink)
```

Передаёт управление log_internal::RemoveLogSink с аргументами sink. Сам вызов записан как отдельная инструкция.

AST · строки 47–49

```
48 Вызывает log_internal::RemoveLogSink(sink)
```

<a id="sym-2030178"></a>

## absl::FlushLogSinks

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_sink_registry.h, строка 56 · function

```
void absl::FlushLogSinks()
```

Передаёт управление log_internal::FlushLogSinks без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–56

```
56 Вызывает log_internal::FlushLogSinks()
```

<a id="sym-2030179"></a>

## absl::LogStreamer::LogStreamer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_streamer.h, строка 80 · function

```
absl::LogStreamer::LogStreamer(absl::LogSeverity severity,absl::string_view file,int line)
```

AST · строки 80–88

```
82 Инициализирует — : severity_(severity), line_(line), file_(file), stream_(absl::in_place, &buf_)
87 Вызывает stream_->setf(std::ios_base::showbase | std::ios_base::boolalpha)
```

<a id="sym-2030180"></a>

## absl::LogStreamer::LogStreamer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_streamer.h, строка 92 · function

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

<a id="sym-2030181"></a>

## absl::LogStreamer::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_streamer.h, строка 101 · function

```
LogStreamer & absl::LogStreamer::operator =(LogStreamer && that)
```

Границы Ctags · строки 101–111

```
102 Операция — LOG_IF(LEVEL(severity_), stream_).AtLocation(file_, line_) << buf_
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

<a id="sym-2030182"></a>

## absl::LogStreamer::~LogStreamer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_streamer.h, строка 116 · function

```
absl::LogStreamer::~LogStreamer()
```

AST · строки 116–119

```
117 Операция — LOG_IF(LEVEL(severity_), stream_.has_value()).AtLocation(file_, line_) << buf_
```

<a id="sym-2030183"></a>

## absl::LogStreamer::stream

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_streamer.h, строка 125 · function

```
std::ostream & absl::LogStreamer::stream()
```

Границы Ctags · строки 125–125

```
125 Возвращает *stream_
```

<a id="sym-2030184"></a>

## absl::LogInfoStreamer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_streamer.h, строка 140 · function

```
LogStreamer absl::LogInfoStreamer(absl::string_view file,int line)
```

Возвращает результат absl::LogStreamer с аргументами absl::LogSeverity::kInfo, file, line. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–142

```
141 Возвращает absl::LogStreamer(absl::LogSeverity::kInfo, file, line)
```

<a id="sym-2030185"></a>

## absl::LogWarningStreamer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_streamer.h, строка 147 · function

```
LogStreamer absl::LogWarningStreamer(absl::string_view file,int line)
```

Возвращает результат absl::LogStreamer с аргументами absl::LogSeverity::kWarning, file, line. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–149

```
148 Возвращает absl::LogStreamer(absl::LogSeverity::kWarning, file, line)
```

<a id="sym-2030186"></a>

## absl::LogErrorStreamer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_streamer.h, строка 154 · function

```
LogStreamer absl::LogErrorStreamer(absl::string_view file,int line)
```

Возвращает результат absl::LogStreamer с аргументами absl::LogSeverity::kError, file, line. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–156

```
155 Возвращает absl::LogStreamer(absl::LogSeverity::kError, file, line)
```

<a id="sym-2030187"></a>

## absl::LogFatalStreamer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/log_streamer.h, строка 164 · function

```
LogStreamer absl::LogFatalStreamer(absl::string_view file,int line)
```

Возвращает результат absl::LogStreamer с аргументами absl::LogSeverity::kFatal, file, line. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–166

```
165 Возвращает absl::LogStreamer(absl::LogSeverity::kFatal, file, line)
```

<a id="sym-2030188"></a>

## absl::ScopedMockLog::ScopedMockLog

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/scoped_mock_log.h, строка 98 · prototype

```
absl::ScopedMockLog::ScopedMockLog(MockLogDefault default_exp=MockLogDefault::kIgnoreUnexpected)
```

Комментарий исходника

```
ScopedMockLog::ScopedMockLog()

Sets up the log and adds default expectations.
```

<a id="sym-2030189"></a>

## absl::ScopedMockLog::ScopedMockLog

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/scoped_mock_log.h, строка 100 · prototype

```
absl::ScopedMockLog::ScopedMockLog(const ScopedMockLog &)
```

Явное объявление · строки 100–100

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2030190"></a>

## absl::ScopedMockLog::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/scoped_mock_log.h, строка 101 · prototype

```
ScopedMockLog & absl::ScopedMockLog::operator =(const ScopedMockLog &)
```

Явное объявление · строки 101–101

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2030191"></a>

## absl::ScopedMockLog::~ScopedMockLog

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/scoped_mock_log.h, строка 106 · prototype

```
absl::ScopedMockLog::~ScopedMockLog()
```

Комментарий исходника

```
ScopedMockLog::~ScopedMockLog()

Stops intercepting logs and destroys this ScopedMockLog.
```

<a id="sym-2030192"></a>

## absl::ScopedMockLog::StartCapturingLogs

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/scoped_mock_log.h, строка 118 · prototype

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

<a id="sym-2030193"></a>

## absl::ScopedMockLog::StopCapturingLogs

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/scoped_mock_log.h, строка 129 · prototype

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

<a id="sym-2030194"></a>

## absl::ScopedMockLog::UseAsLocalSink

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/scoped_mock_log.h, строка 137 · prototype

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

<a id="sym-2030195"></a>

## absl::ScopedMockLog::ForwardingSink::ForwardingSink

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/scoped_mock_log.h, строка 176 · function

```
absl::ScopedMockLog::ForwardingSink::ForwardingSink(ScopedMockLog * sml)
```

AST · строки 176–176

```
176 Инициализирует — : sml_(sml)
176 Пустое тело функции.
```

<a id="sym-2030196"></a>

## absl::ScopedMockLog::ForwardingSink::ForwardingSink

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/scoped_mock_log.h, строка 177 · prototype

```
absl::ScopedMockLog::ForwardingSink::ForwardingSink(const ForwardingSink &)
```

Явное объявление · строки 177–177

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2030197"></a>

## absl::ScopedMockLog::ForwardingSink::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/scoped_mock_log.h, строка 178 · prototype

```
ForwardingSink & absl::ScopedMockLog::ForwardingSink::operator =(const ForwardingSink &)
```

Явное объявление · строки 178–178

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2030198"></a>

## absl::ScopedMockLog::ForwardingSink::Send

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/scoped_mock_log.h, строка 179 · function

```
void absl::ScopedMockLog::ForwardingSink::Send(const absl::LogEntry & entry)
```

Передаёт управление sml_->Send с аргументами entry. Сам вызов записан как отдельная инструкция.

AST · строки 179–179

```
179 Вызывает sml_->Send(entry)
```

<a id="sym-2030199"></a>

## absl::ScopedMockLog::ForwardingSink::Flush

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/scoped_mock_log.h, строка 180 · function

```
void absl::ScopedMockLog::ForwardingSink::Flush()
```

Передаёт управление sml_->Flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 180–180

```
180 Вызывает sml_->Flush()
```

<a id="sym-2030200"></a>

## absl::WrapUnique

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 72 · function

```
ABSL_NAMESPACE_BEGIN std::unique_ptr<T> absl::WrapUnique(T * ptr)
```

AST · строки 72–76

```
73 Операция — static_assert(!std::is_array<T>::value, "array types are unsupported");
74 Операция — static_assert(std::is_object<T>::value, "non-object types are unsupported");
75 Возвращает std::unique_ptr<T>(ptr)
```

<a id="sym-2030201"></a>

## absl::make_unique

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 168 · function

```
memory_internal::MakeUniqueResult<T>::scalar absl::make_unique(Args &&...args)
```

AST · строки 168–171

```
170 Возвращает std::unique_ptr<T>(new T(std::forward<Args>(args)...))
```

<a id="sym-2030202"></a>

## absl::make_unique

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 178 · function

```
memory_internal::MakeUniqueResult<T>::array absl::make_unique(size_t n)
```

AST · строки 178–180

```
179 Возвращает std::unique_ptr<T>(new typename absl::remove_extent_t<T>[n]())
```

<a id="sym-2030203"></a>

## absl::make_unique

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 185 · prototype

```
memory_internal::MakeUniqueResult<T>::invalid absl::make_unique(Args &&...)
```

Явное объявление · строки 185–185

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2030204"></a>

## absl::RawPtr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 197 · function

```
decltype(std::addressof (* ptr)) absl::RawPtr(T && ptr)
```

AST · строки 197–200

```
199 Возвращает (ptr != nullptr) ? std::addressof(*ptr) : nullptr
```

<a id="sym-2030205"></a>

## absl::RawPtr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 201 · function

```
std::nullptr_t absl::RawPtr(std::nullptr_t)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 201–201

```
201 Возвращает nullptr
```

<a id="sym-2030206"></a>

## absl::ShareUniquePtr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 227 · function

```
std::shared_ptr<T> absl::ShareUniquePtr(std::unique_ptr<T,D> && ptr)
```

AST · строки 227–229

```
228 Возвращает ptr ? std::shared_ptr<T>(std::move(ptr)) : std::shared_ptr<T>()
```

<a id="sym-2030207"></a>

## absl::WeakenPtr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 247 · function

```
std::weak_ptr<T> absl::WeakenPtr(const std::shared_ptr<T> & ptr)
```

AST · строки 247–249

```
248 Возвращает std::weak_ptr<T>(ptr)
```

<a id="sym-2030208"></a>

## absl::memory_internal::HasRebindAlloc

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 339 · function

```
bool absl::memory_internal::HasRebindAlloc(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 339–341

```
340 Возвращает false
```

<a id="sym-2030209"></a>

## absl::memory_internal::HasRebindAlloc

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 344 · function

```
bool absl::memory_internal::HasRebindAlloc(typename T::template rebind<U>::other *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 344–346

```
345 Возвращает true
```

<a id="sym-2030210"></a>

## absl::pointer_traits::pointer_to

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 394 · function

```
pointer absl::pointer_traits::pointer_to(element_type & r)
```

Возвращает результат Ptr::pointer_to с аргументами r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–396

```
395 Возвращает Ptr::pointer_to(r)
```

<a id="sym-2030211"></a>

## absl::pointer_traits::pointer_to

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 411 · function

```
pointer absl::pointer_traits::pointer_to(element_type & r)
```

Возвращает результат std::addressof с аргументами r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–414

```
413 Возвращает std::addressof(r)
```

<a id="sym-2030212"></a>

## absl::allocator_traits::allocate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 514 · function

```
pointer absl::allocator_traits::allocate(Alloc & a,size_type n)
```

Возвращает результат a.allocate с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 514–517

```
516 Возвращает a.allocate(n)
```

<a id="sym-2030213"></a>

## absl::allocator_traits::allocate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 522 · function

```
pointer absl::allocator_traits::allocate(Alloc & a,size_type n,const_void_pointer hint)
```

Возвращает результат allocate_impl с аргументами 0, a, n, hint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–525

```
524 Возвращает allocate_impl(0, a, n, hint)
```

<a id="sym-2030214"></a>

## absl::allocator_traits::deallocate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 529 · function

```
void absl::allocator_traits::deallocate(Alloc & a,pointer p,size_type n)
```

Передаёт управление a.deallocate с аргументами p, n. Сам вызов записан как отдельная инструкция.

AST · строки 529–532

```
531 Вызывает a.deallocate(p, n)
```

<a id="sym-2030215"></a>

## absl::allocator_traits::construct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 539 · function

```
void absl::allocator_traits::construct(Alloc & a,T * p,Args &&...args)
```

AST · строки 539–542

```
541 Вызывает construct_impl(0, a, p, std::forward<Args>(args)...)
```

<a id="sym-2030216"></a>

## absl::allocator_traits::destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 547 · function

```
void absl::allocator_traits::destroy(Alloc & a,T * p)
```

Передаёт управление destroy_impl с аргументами 0, a, p. Сам вызов записан как отдельная инструкция.

AST · строки 547–549

```
548 Вызывает destroy_impl(0, a, p)
```

<a id="sym-2030217"></a>

## absl::allocator_traits::max_size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 554 · function

```
size_type absl::allocator_traits::max_size(const Alloc & a)
```

Возвращает результат max_size_impl с аргументами 0, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 554–554

```
554 Возвращает max_size_impl(0, a)
```

<a id="sym-2030218"></a>

## absl::allocator_traits::select_on_container_copy_construction

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 559 · function

```
Alloc absl::allocator_traits::select_on_container_copy_construction(const Alloc & a)
```

Возвращает результат select_on_container_copy_construction_impl с аргументами 0, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 559–561

```
560 Возвращает select_on_container_copy_construction_impl(0, a)
```

<a id="sym-2030219"></a>

## absl::allocator_traits::allocate_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 565 · function

```
decltype(a.allocate (n,hint)) absl::allocator_traits::allocate_impl(int,A & a,size_type n,const_void_pointer hint)
```

Возвращает результат a.allocate с аргументами n, hint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 565–569

```
568 Возвращает a.allocate(n, hint)
```

<a id="sym-2030220"></a>

## absl::allocator_traits::allocate_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 570 · function

```
pointer absl::allocator_traits::allocate_impl(char,Alloc & a,size_type n,const_void_pointer)
```

Возвращает результат a.allocate с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 570–573

```
572 Возвращает a.allocate(n)
```

<a id="sym-2030221"></a>

## absl::allocator_traits::construct_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 576 · function

```
decltype(a.construct (std::forward<Args> (args)...)) absl::allocator_traits::construct_impl(int,A & a,Args &&...args)
```

AST · строки 576–580

```
579 Вызывает a.construct(std::forward<Args>(args)...)
```

<a id="sym-2030222"></a>

## absl::allocator_traits::construct_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 583 · function

```
void absl::allocator_traits::construct_impl(char,Alloc &,T * p,Args &&...args)
```

AST · строки 583–585

```
584 Операция — ::new (static_cast<void*>(p)) T(std::forward<Args>(args)...)
```

<a id="sym-2030223"></a>

## absl::allocator_traits::destroy_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 588 · function

```
decltype(a.destroy (p)) absl::allocator_traits::destroy_impl(int,A & a,T * p)
```

Передаёт управление a.destroy с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 588–591

```
590 Вызывает a.destroy(p)
```

<a id="sym-2030224"></a>

## absl::allocator_traits::destroy_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 593 · function

```
void absl::allocator_traits::destroy_impl(char,Alloc &,T * p)
```

AST · строки 593–595

```
594 Вызывает p->~T()
```

<a id="sym-2030225"></a>

## absl::allocator_traits::max_size_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 598 · function

```
decltype(a.max_size ()) absl::allocator_traits::max_size_impl(int,const A & a)
```

Возвращает результат a.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 598–600

```
599 Возвращает a.max_size()
```

<a id="sym-2030226"></a>

## absl::allocator_traits::max_size_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 601 · function

```
size_type absl::allocator_traits::max_size_impl(char,const Alloc &)
```

AST · строки 601–603

```
602 Возвращает (std::numeric_limits<size_type>::max)() / sizeof(value_type)
```

<a id="sym-2030227"></a>

## absl::allocator_traits::select_on_container_copy_construction_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 606 · function

```
decltype(a.select_on_container_copy_construction ()) absl::allocator_traits::select_on_container_copy_construction_impl(int,const A & a)
```

Возвращает результат a.select_on_container_copy_construction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 606–609

```
608 Возвращает a.select_on_container_copy_construction()
```

<a id="sym-2030228"></a>

## absl::allocator_traits::select_on_container_copy_construction_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 610 · function

```
Alloc absl::allocator_traits::select_on_container_copy_construction_impl(char,const Alloc & a)
```

AST · строки 610–613

```
612 Возвращает a
```

<a id="sym-2030229"></a>

## absl::memory_internal::ConstructRange

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 660 · function

```
void absl::memory_internal::ConstructRange(Allocator & alloc,Iterator first,Iterator last,const Args &...args)
```

AST с фрагментами · строки 660–675

```
662 Цикл — for (Iterator cur = first; cur != last; ++cur)
663   Операция — ABSL_INTERNAL_TRY { std::allocator_traits<Allocator>::construct(alloc, std::addressof(*cur), args...)
667 Фрагмент с неоднозначным синтаксисом — ABSL_INTERNAL_CATCH_ANY { while (cur != first) { --cur; std::allocator_traits<Allocator>::destroy(alloc, std::addressof(*cur)); } ABSL_INTERNAL_RETHROW; } }
```

<a id="sym-2030230"></a>

## absl::memory_internal::CopyRange

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/memory/memory.h, строка 678 · function

```
void absl::memory_internal::CopyRange(Allocator & alloc,Iterator destination,InputIterator first,InputIterator last)
```

AST с фрагментами · строки 678–694

```
680 Цикл — for (Iterator cur = destination; first != last; static_cast<void>(++cur), static_cast<void>(++first))
682   Операция — ABSL_INTERNAL_TRY { std::allocator_traits<Allocator>::construct(alloc, std::addressof(*cur), *first)
686 Фрагмент с неоднозначным синтаксисом — ABSL_INTERNAL_CATCH_ANY { while (cur != destination) { --cur; std::allocator_traits<Allocator>::destroy(alloc, std::addressof(*cur)); } ABSL_INTERNAL_RETHROW; } }
```

<a id="sym-2030231"></a>

## absl::type_traits_internal::AssertHashEnabledHelper::Sink

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/meta/type_traits.h, строка 748 · function

```
void absl::type_traits_internal::AssertHashEnabledHelper::Sink(...)
```

AST · строки 748–748

```
748 Пустое тело функции.
```

<a id="sym-2030232"></a>

## absl::type_traits_internal::AssertHashEnabledHelper::GetReturnType

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/meta/type_traits.h, строка 752 · prototype

```
decltype(std::declval<std::hash<Key>> ()(std::declval<Key const &> ())) absl::type_traits_internal::AssertHashEnabledHelper::GetReturnType(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030233"></a>

## absl::type_traits_internal::AssertHashEnabledHelper::GetReturnType

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/meta/type_traits.h, строка 755 · prototype

```
NAT absl::type_traits_internal::AssertHashEnabledHelper::GetReturnType(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030234"></a>

## absl::type_traits_internal::AssertHashEnabledHelper::DoIt

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/meta/type_traits.h, строка 758 · function

```
std::nullptr_t absl::type_traits_internal::AssertHashEnabledHelper::DoIt()
```

AST · строки 758–776

```
759 Операция — static_assert(IsHashable<Key>::value, "std::hash<Key> does not provide a call operator");
761 Операция — static_assert( std::is_default_constructible<std::hash<Key>>::value, "std::hash<Key> must be default constructible when it is enabled");
764 Операция — static_assert( std::is_copy_constructible<std::hash<Key>>::value, "std::hash<Key> must be copy constructible when it is enabled");
767 Операция — static_assert(absl::is_copy_assignable<std::hash<Key>>::value, "std::hash<Key> must be copy assignable when it is enabled");
771 Операция — using ReturnType = decltype(GetReturnType<Key>(0));
772 Операция — static_assert(std::is_same<ReturnType, NAT>::value || std::is_same<ReturnType, size_t>::value, "std::hash<Key> must return size_t");
775 Возвращает nullptr
```

<a id="sym-2030235"></a>

## absl::type_traits_internal::AssertHashEnabled

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/meta/type_traits.h, строка 783 · function

```
void absl::type_traits_internal::AssertHashEnabled()
```

AST · строки 783–786

```
784 Операция — using Helper = AssertHashEnabledHelper;
785 Вызывает Helper::Sink(Helper::DoIt<Ts>()...)
```

<a id="sym-2030236"></a>

## absl::swap_internal::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/meta/type_traits.h, строка 799 · prototype

```
void absl::swap_internal::swap()
```

Комментарий исходника

```
This declaration prevents global `swap` and `absl::swap` overloads from being
considered unless ADL picks them up.
```

<a id="sym-2030237"></a>

## absl::swap_internal::Swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/meta/type_traits.h, строка 831 · function

```
void absl::swap_internal::Swap(T & lhs,T & rhs)
```

Передаёт управление swap с аргументами lhs, rhs. Сам вызов записан как отдельная инструкция.

AST · строки 831–833

```
832 Вызывает swap(lhs, rhs)
```

<a id="sym-2030238"></a>

## absl::rotl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/bits.h, строка 58 · function

```
ABSL_NAMESPACE_BEGIN ABSL_MUST_USE_RESULT typename std::enable_if<std::is_unsigned<T>::value,T>::type absl::rotl(T x,int s)
```

Возвращает результат numeric_internal::RotateLeft с аргументами x, s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–60

```
59 Возвращает numeric_internal::RotateLeft(x, s)
```

<a id="sym-2030239"></a>

## absl::rotr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/bits.h, строка 65 · function

```
ABSL_MUST_USE_RESULT typename std::enable_if<std::is_unsigned<T>::value,T>::type absl::rotr(T x,int s)
```

Возвращает результат numeric_internal::RotateRight с аргументами x, s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–67

```
66 Возвращает numeric_internal::RotateRight(x, s)
```

<a id="sym-2030240"></a>

## absl::countl_zero

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/bits.h, строка 77 · function

```
ABSL_INTERNAL_CONSTEXPR_CLZ typename std::enable_if<std::is_unsigned<T>::value,int>::type absl::countl_zero(T x)
```

Возвращает результат numeric_internal::CountLeadingZeroes с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–79

```
78 Возвращает numeric_internal::CountLeadingZeroes(x)
```

<a id="sym-2030241"></a>

## absl::countl_one

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/bits.h, строка 84 · function

```
ABSL_INTERNAL_CONSTEXPR_CLZ typename std::enable_if<std::is_unsigned<T>::value,int>::type absl::countl_one(T x)
```

AST · строки 84–87

```
86 Возвращает countl_zero(static_cast<T>(~x))
```

<a id="sym-2030242"></a>

## absl::countr_zero

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/bits.h, строка 92 · function

```
ABSL_INTERNAL_CONSTEXPR_CTZ typename std::enable_if<std::is_unsigned<T>::value,int>::type absl::countr_zero(T x)
```

Возвращает результат numeric_internal::CountTrailingZeroes с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–94

```
93 Возвращает numeric_internal::CountTrailingZeroes(x)
```

<a id="sym-2030243"></a>

## absl::countr_one

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/bits.h, строка 99 · function

```
ABSL_INTERNAL_CONSTEXPR_CTZ typename std::enable_if<std::is_unsigned<T>::value,int>::type absl::countr_one(T x)
```

AST · строки 99–102

```
101 Возвращает countr_zero(static_cast<T>(~x))
```

<a id="sym-2030244"></a>

## absl::popcount

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/bits.h, строка 107 · function

```
ABSL_INTERNAL_CONSTEXPR_POPCOUNT typename std::enable_if<std::is_unsigned<T>::value,int>::type absl::popcount(T x)
```

Возвращает результат numeric_internal::Popcount с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–109

```
108 Возвращает numeric_internal::Popcount(x)
```

<a id="sym-2030245"></a>

## absl::has_single_bit

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/bits.h, строка 126 · function

```
std::enable_if<std::is_unsigned<T>::value,bool>::type absl::has_single_bit(T x)
```

AST · строки 126–128

```
127 Возвращает x != 0 && (x & (x - 1)) == 0
```

<a id="sym-2030246"></a>

## absl::bit_width

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/bits.h, строка 135 · function

```
ABSL_INTERNAL_CONSTEXPR_CLZ typename std::enable_if<std::is_unsigned<T>::value,int>::type absl::bit_width(T x)
```

AST · строки 135–137

```
136 Возвращает std::numeric_limits<T>::digits - countl_zero(x)
```

<a id="sym-2030247"></a>

## absl::bit_floor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/bits.h, строка 144 · function

```
ABSL_INTERNAL_CONSTEXPR_CLZ typename std::enable_if<std::is_unsigned<T>::value,T>::type absl::bit_floor(T x)
```

AST · строки 144–146

```
145 Возвращает x == 0 ? 0 : T{1} << (bit_width(x) - 1)
```

<a id="sym-2030248"></a>

## absl::bit_ceil

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/bits.h, строка 154 · function

```
ABSL_INTERNAL_CONSTEXPR_CLZ typename std::enable_if<std::is_unsigned<T>::value,T>::type absl::bit_ceil(T x)
```

AST · строки 154–164

```
162 Возвращает has_single_bit(x) ? T{1} << (bit_width(x) - 1) : numeric_internal::BitCeilNonPowerOf2(x)
```

<a id="sym-2030249"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 110 · prototype

```
absl::uint128::uint128()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2030250"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 113 · prototype

```
absl::uint128::uint128(int v)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2031.md#sym-2030413) · [вариант 2](symbols-2031.md#sym-2030423)

Комментарий исходника

```
Constructors from arithmetic types
```

<a id="sym-2030251"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 114 · prototype

```
absl::uint128::uint128(unsigned int v)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2031.md#sym-2030416) · [вариант 2](symbols-2031.md#sym-2030426)

<a id="sym-2030252"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 115 · prototype

```
absl::uint128::uint128(long v)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2031.md#sym-2030414) · [вариант 2](symbols-2031.md#sym-2030424)

<a id="sym-2030253"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 116 · prototype

```
absl::uint128::uint128(unsigned long v)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2031.md#sym-2030417) · [вариант 2](symbols-2031.md#sym-2030427)

<a id="sym-2030254"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 117 · prototype

```
absl::uint128::uint128(long long v)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2031.md#sym-2030415) · [вариант 2](symbols-2031.md#sym-2030425)

<a id="sym-2030255"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 118 · prototype

```
absl::uint128::uint128(unsigned long long v)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2031.md#sym-2030418) · [вариант 2](symbols-2031.md#sym-2030428)

<a id="sym-2030256"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 120 · prototype

```
absl::uint128::uint128(__int128 v)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2031.md#sym-2030419) · [вариант 2](symbols-2031.md#sym-2030429)

<a id="sym-2030257"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 121 · prototype

```
absl::uint128::uint128(unsigned __int128 v)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2031.md#sym-2030420) · [вариант 2](symbols-2031.md#sym-2030430)

<a id="sym-2030258"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 123 · prototype

```
absl::uint128::uint128(int128 v)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2031.md#sym-2030421) · [вариант 2](symbols-2031.md#sym-2030431)

<a id="sym-2030259"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 124 · prototype

```
absl::uint128::uint128(float v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030260"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 125 · prototype

```
absl::uint128::uint128(double v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030261"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 126 · prototype

```
absl::uint128::uint128(long double v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030262"></a>

## absl::uint128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 129 · prototype

```
uint128 & absl::uint128::operator =(int v)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030387)

Комментарий исходника

```
Assignment operators from arithmetic types
```

<a id="sym-2030263"></a>

## absl::uint128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 130 · prototype

```
uint128 & absl::uint128::operator =(unsigned int v)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030388)

<a id="sym-2030264"></a>

## absl::uint128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 131 · prototype

```
uint128 & absl::uint128::operator =(long v)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030389)

<a id="sym-2030265"></a>

## absl::uint128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 132 · prototype

```
uint128 & absl::uint128::operator =(unsigned long v)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030390)

<a id="sym-2030266"></a>

## absl::uint128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 133 · prototype

```
uint128 & absl::uint128::operator =(long long v)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030391)

<a id="sym-2030267"></a>

## absl::uint128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 134 · prototype

```
uint128 & absl::uint128::operator =(unsigned long long v)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030392)

<a id="sym-2030268"></a>

## absl::uint128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 136 · prototype

```
uint128 & absl::uint128::operator =(__int128 v)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030393)

<a id="sym-2030269"></a>

## absl::uint128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 137 · prototype

```
uint128 & absl::uint128::operator =(unsigned __int128 v)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030394)

<a id="sym-2030270"></a>

## absl::uint128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 139 · prototype

```
uint128 & absl::uint128::operator =(int128 v)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030395)

<a id="sym-2030271"></a>

## absl::uint128::operator bool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 142 · prototype

```
absl::uint128::operator bool() const
```

[Разбор связанной реализации](symbols-2031.md#sym-2030432)

Комментарий исходника

```
Conversion operators to other arithmetic types
```

<a id="sym-2030272"></a>

## absl::uint128::operator char

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 143 · prototype

```
absl::uint128::operator char() const
```

[Разбор связанной реализации](symbols-2031.md#sym-2030433)

<a id="sym-2030273"></a>

## absl::uint128::operator signed char

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 144 · prototype

```
absl::uint128::operator signed char() const
```

[Разбор связанной реализации](symbols-2031.md#sym-2030434)

<a id="sym-2030274"></a>

## absl::uint128::operator unsigned char

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 145 · prototype

```
absl::uint128::operator unsigned char() const
```

[Разбор связанной реализации](symbols-2031.md#sym-2030435)

<a id="sym-2030275"></a>

## absl::uint128::operator char16_t

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 146 · prototype

```
absl::uint128::operator char16_t() const
```

[Разбор связанной реализации](symbols-2031.md#sym-2030436)

<a id="sym-2030276"></a>

## absl::uint128::operator char32_t

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 147 · prototype

```
absl::uint128::operator char32_t() const
```

[Разбор связанной реализации](symbols-2031.md#sym-2030437)

<a id="sym-2030277"></a>

## absl::uint128::operator ABSL_INTERNAL_WCHAR_T

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 148 · prototype

```
absl::uint128::operator ABSL_INTERNAL_WCHAR_T() const
```

[Разбор связанной реализации](symbols-2031.md#sym-2030438)

<a id="sym-2030278"></a>

## absl::uint128::operator short

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 149 · prototype

```
absl::uint128::operator short() const
```

[Разбор связанной реализации](symbols-2031.md#sym-2030439)

<a id="sym-2030279"></a>

## absl::uint128::operator unsigned short

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 151 · prototype

```
absl::uint128::operator unsigned short() const
```

[Разбор связанной реализации](symbols-2031.md#sym-2030440)

Комментарий исходника

```
NOLINTNEXTLINE(runtime/int)
```

<a id="sym-2030280"></a>

## absl::uint128::operator int

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 152 · prototype

```
absl::uint128::operator int() const
```

[Разбор связанной реализации](symbols-2031.md#sym-2030441)

<a id="sym-2030281"></a>

## absl::uint128::operator unsigned int

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 153 · prototype

```
absl::uint128::operator unsigned int() const
```

[Разбор связанной реализации](symbols-2031.md#sym-2030442)

<a id="sym-2030282"></a>

## absl::uint128::operator long

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 154 · prototype

```
absl::uint128::operator long() const
```

[Разбор связанной реализации](symbols-2031.md#sym-2030443)

<a id="sym-2030283"></a>

## absl::uint128::operator unsigned long

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 156 · prototype

```
absl::uint128::operator unsigned long() const
```

[Разбор связанной реализации](symbols-2031.md#sym-2030444)

Комментарий исходника

```
NOLINTNEXTLINE(runtime/int)
```

<a id="sym-2030284"></a>

## absl::uint128::operator long long

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 158 · prototype

```
absl::uint128::operator long long() const
```

[Разбор связанной реализации](symbols-2031.md#sym-2030445)

Комментарий исходника

```
NOLINTNEXTLINE(runtime/int)
```

<a id="sym-2030285"></a>

## absl::uint128::operator unsigned long long

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 160 · prototype

```
absl::uint128::operator unsigned long long() const
```

[Разбор связанной реализации](symbols-2031.md#sym-2030446)

Комментарий исходника

```
NOLINTNEXTLINE(runtime/int)
```

<a id="sym-2030286"></a>

## absl::uint128::operator __int128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 162 · prototype

```
absl::uint128::operator __int128() const
```

[Разбор связанной реализации](symbols-2031.md#sym-2030447)

<a id="sym-2030287"></a>

## absl::uint128::operator unsigned __int128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 163 · prototype

```
absl::uint128::operator unsigned __int128() const
```

[Разбор связанной реализации](symbols-2031.md#sym-2030448)

<a id="sym-2030288"></a>

## absl::uint128::operator float

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 165 · prototype

```
absl::uint128::operator float() const
```

[Разбор связанной реализации](symbols-2031.md#sym-2030449)

<a id="sym-2030289"></a>

## absl::uint128::operator double

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 166 · prototype

```
absl::uint128::operator double() const
```

[Разбор связанной реализации](symbols-2031.md#sym-2030450)

<a id="sym-2030290"></a>

## absl::uint128::operator long double

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 167 · prototype

```
absl::uint128::operator long double() const
```

[Разбор связанной реализации](symbols-2031.md#sym-2030451)

<a id="sym-2030291"></a>

## absl::uint128::operator +=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 172 · prototype

```
uint128 & absl::uint128::operator +=(uint128 other)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030405)

Комментарий исходника

```
Arithmetic operators.
```

<a id="sym-2030292"></a>

## absl::uint128::operator -=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 173 · prototype

```
uint128 & absl::uint128::operator -=(uint128 other)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030406)

<a id="sym-2030293"></a>

## absl::uint128::operator *=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 174 · prototype

```
uint128 & absl::uint128::operator *=(uint128 other)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030407)

<a id="sym-2030294"></a>

## absl::uint128::operator /=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 176 · prototype

```
uint128 & absl::uint128::operator /=(uint128 other)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030408)

Комментарий исходника

```
Long division/modulo for uint128.
```

<a id="sym-2030295"></a>

## absl::uint128::operator %=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 177 · prototype

```
uint128 & absl::uint128::operator %=(uint128 other)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030409)

<a id="sym-2030296"></a>

## absl::uint128::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 178 · prototype

```
uint128 absl::uint128::operator ++(int)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030478)

<a id="sym-2030297"></a>

## absl::uint128::operator --

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 179 · prototype

```
uint128 absl::uint128::operator --(int)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030479)

<a id="sym-2030298"></a>

## absl::uint128::operator <<=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 180 · prototype

```
uint128 & absl::uint128::operator <<=(int)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030403)

<a id="sym-2030299"></a>

## absl::uint128::operator >>=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 181 · prototype

```
uint128 & absl::uint128::operator >>=(int)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030404)

<a id="sym-2030300"></a>

## absl::uint128::operator &=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 182 · prototype

```
uint128 & absl::uint128::operator &=(uint128 other)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030467)

<a id="sym-2030301"></a>

## absl::uint128::operator |=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 183 · prototype

```
uint128 & absl::uint128::operator |=(uint128 other)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030466)

<a id="sym-2030302"></a>

## absl::uint128::operator ^=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 184 · prototype

```
uint128 & absl::uint128::operator ^=(uint128 other)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030468)

<a id="sym-2030303"></a>

## absl::uint128::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 185 · prototype

```
uint128 & absl::uint128::operator ++()
```

[Разбор связанной реализации](symbols-2031.md#sym-2030480)

<a id="sym-2030304"></a>

## absl::uint128::operator --

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 186 · prototype

```
uint128 & absl::uint128::operator --()
```

[Разбор связанной реализации](symbols-2031.md#sym-2030481)

<a id="sym-2030305"></a>

## absl::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 216 · function

```
H absl::AbslHashValue(H h,uint128 v)
```

AST · строки 216–218

```
217 Возвращает H::combine(std::move(h), Uint128High64(v), Uint128Low64(v))
```

<a id="sym-2030306"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 221 · prototype

```
absl::uint128::uint128(uint64_t high,uint64_t low)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2031.md#sym-2030412) · [вариант 2](symbols-2031.md#sym-2030422)

<a id="sym-2030307"></a>

## absl::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 244 · prototype

```
std::ostream & absl::operator <<(std::ostream & os,uint128 v)
```

Комментарий исходника

```
allow uint128 to be logged
```

<a id="sym-2030308"></a>

## absl::Uint128Max

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 248 · function

```
uint128 absl::Uint128Max()
```

AST · строки 248–251

```
249 Возвращает uint128((std::numeric_limits<uint64_t>::max)(), (std::numeric_limits<uint64_t>::max)())
```

<a id="sym-2030309"></a>

## std::numeric_limits::absl::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 289 · function

```
std::numeric_limits::absl::uint128(min)
```

AST · строки 289–289

```
289 Возвращает 0
```

<a id="sym-2030310"></a>

## std::numeric_limits::lowest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 290 · function

```
absl::uint128 std::numeric_limits::lowest()
```

AST · строки 290–290

```
290 Возвращает 0
```

<a id="sym-2030311"></a>

## std::numeric_limits::absl::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 291 · function

```
std::numeric_limits::absl::uint128(max)
```

Возвращает результат absl::Uint128Max без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–291

```
291 Возвращает absl::Uint128Max()
```

<a id="sym-2030312"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 292 · function

```
absl::uint128 std::numeric_limits::epsilon()
```

AST · строки 292–292

```
292 Возвращает 0
```

<a id="sym-2030313"></a>

## std::numeric_limits::round_error

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 293 · function

```
absl::uint128 std::numeric_limits::round_error()
```

AST · строки 293–293

```
293 Возвращает 0
```

<a id="sym-2030314"></a>

## std::numeric_limits::infinity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 294 · function

```
absl::uint128 std::numeric_limits::infinity()
```

AST · строки 294–294

```
294 Возвращает 0
```

<a id="sym-2030315"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 295 · function

```
absl::uint128 std::numeric_limits::quiet_NaN()
```

AST · строки 295–295

```
295 Возвращает 0
```

<a id="sym-2030316"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 296 · function

```
absl::uint128 std::numeric_limits::signaling_NaN()
```

AST · строки 296–296

```
296 Возвращает 0
```

<a id="sym-2030317"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 297 · function

```
absl::uint128 std::numeric_limits::denorm_min()
```

AST · строки 297–297

```
297 Возвращает 0
```

<a id="sym-2030318"></a>

## absl::int128::int128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 340 · prototype

```
absl::int128::int128()
```

Явное объявление · строки 340–340

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2030319"></a>

## absl::int128::int128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 343 · prototype

```
absl::int128::int128(int v)
```

Комментарий исходника

```
Constructors from arithmetic types
```

<a id="sym-2030320"></a>

## absl::int128::int128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 344 · prototype

```
absl::int128::int128(unsigned int v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030321"></a>

## absl::int128::int128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 345 · prototype

```
absl::int128::int128(long v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030322"></a>

## absl::int128::int128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 346 · prototype

```
absl::int128::int128(unsigned long v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030323"></a>

## absl::int128::int128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 347 · prototype

```
absl::int128::int128(long long v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030324"></a>

## absl::int128::int128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 348 · prototype

```
absl::int128::int128(unsigned long long v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030325"></a>

## absl::int128::int128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 350 · prototype

```
absl::int128::int128(__int128 v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030326"></a>

## absl::int128::int128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 351 · prototype

```
absl::int128::int128(unsigned __int128 v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030327"></a>

## absl::int128::int128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 353 · prototype

```
absl::int128::int128(uint128 v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030328"></a>

## absl::int128::int128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 354 · prototype

```
absl::int128::int128(float v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030329"></a>

## absl::int128::int128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 355 · prototype

```
absl::int128::int128(double v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030330"></a>

## absl::int128::int128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 356 · prototype

```
absl::int128::int128(long double v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030331"></a>

## absl::int128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 359 · prototype

```
int128 & absl::int128::operator =(int v)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030483)

Комментарий исходника

```
Assignment operators from arithmetic types
```

<a id="sym-2030332"></a>

## absl::int128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 360 · prototype

```
int128 & absl::int128::operator =(unsigned int v)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030484)

<a id="sym-2030333"></a>

## absl::int128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 361 · prototype

```
int128 & absl::int128::operator =(long v)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030485)

<a id="sym-2030334"></a>

## absl::int128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 362 · prototype

```
int128 & absl::int128::operator =(unsigned long v)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030486)

<a id="sym-2030335"></a>

## absl::int128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 363 · prototype

```
int128 & absl::int128::operator =(long long v)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030487)

<a id="sym-2030336"></a>

## absl::int128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 364 · prototype

```
int128 & absl::int128::operator =(unsigned long long v)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030488)

<a id="sym-2030337"></a>

## absl::int128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 366 · prototype

```
int128 & absl::int128::operator =(__int128 v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030338"></a>

## absl::int128::operator bool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 370 · prototype

```
absl::int128::operator bool() const
```

Комментарий исходника

```
Conversion operators to other arithmetic types
```

<a id="sym-2030339"></a>

## absl::int128::operator char

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 371 · prototype

```
absl::int128::operator char() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2030340"></a>

## absl::int128::operator signed char

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 372 · prototype

```
absl::int128::operator signed char() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2030341"></a>

## absl::int128::operator unsigned char

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 373 · prototype

```
absl::int128::operator unsigned char() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2030342"></a>

## absl::int128::operator char16_t

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 374 · prototype

```
absl::int128::operator char16_t() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2030343"></a>

## absl::int128::operator char32_t

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 375 · prototype

```
absl::int128::operator char32_t() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2030344"></a>

## absl::int128::operator ABSL_INTERNAL_WCHAR_T

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 376 · prototype

```
absl::int128::operator ABSL_INTERNAL_WCHAR_T() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2030345"></a>

## absl::int128::operator short

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 377 · prototype

```
absl::int128::operator short() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2030346"></a>

## absl::int128::operator unsigned short

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 379 · prototype

```
absl::int128::operator unsigned short() const
```

Комментарий исходника

```
NOLINTNEXTLINE(runtime/int)
```

<a id="sym-2030347"></a>

## absl::int128::operator int

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 380 · prototype

```
absl::int128::operator int() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2030348"></a>

## absl::int128::operator unsigned int

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 381 · prototype

```
absl::int128::operator unsigned int() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2030349"></a>

## absl::int128::operator long

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 382 · prototype

```
absl::int128::operator long() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2030350"></a>

## absl::int128::operator unsigned long

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 384 · prototype

```
absl::int128::operator unsigned long() const
```

Комментарий исходника

```
NOLINTNEXTLINE(runtime/int)
```

<a id="sym-2030351"></a>

## absl::int128::operator long long

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 386 · prototype

```
absl::int128::operator long long() const
```

Комментарий исходника

```
NOLINTNEXTLINE(runtime/int)
```

<a id="sym-2030352"></a>

## absl::int128::operator unsigned long long

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 388 · prototype

```
absl::int128::operator unsigned long long() const
```

Комментарий исходника

```
NOLINTNEXTLINE(runtime/int)
```

<a id="sym-2030353"></a>

## absl::int128::operator __int128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 390 · prototype

```
absl::int128::operator __int128() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2030354"></a>

## absl::int128::operator unsigned __int128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 391 · prototype

```
absl::int128::operator unsigned __int128() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2030355"></a>

## absl::int128::operator float

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 393 · prototype

```
absl::int128::operator float() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2030356"></a>

## absl::int128::operator double

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 394 · prototype

```
absl::int128::operator double() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2030357"></a>

## absl::int128::operator long double

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 395 · prototype

```
absl::int128::operator long double() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2030358"></a>

## absl::int128::operator +=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 400 · prototype

```
int128 & absl::int128::operator +=(int128 other)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030500)

Комментарий исходника

```
Arithmetic operators
```

<a id="sym-2030359"></a>

## absl::int128::operator -=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 401 · prototype

```
int128 & absl::int128::operator -=(int128 other)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030501)

<a id="sym-2030360"></a>

## absl::int128::operator *=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 402 · prototype

```
int128 & absl::int128::operator *=(int128 other)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030502)

<a id="sym-2030361"></a>

## absl::int128::operator /=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 403 · prototype

```
int128 & absl::int128::operator /=(int128 other)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030503)

<a id="sym-2030362"></a>

## absl::int128::operator %=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 404 · prototype

```
int128 & absl::int128::operator %=(int128 other)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030504)

<a id="sym-2030363"></a>

## absl::int128::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 405 · prototype

```
int128 absl::int128::operator ++(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030364"></a>

## absl::int128::operator --

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 406 · prototype

```
int128 absl::int128::operator --(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030365"></a>

## absl::int128::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 407 · prototype

```
int128 & absl::int128::operator ++()
```

Реализация для этой записи пока не установлена.

<a id="sym-2030366"></a>

## absl::int128::operator --

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 408 · prototype

```
int128 & absl::int128::operator --()
```

Реализация для этой записи пока не установлена.

<a id="sym-2030367"></a>

## absl::int128::operator &=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 409 · prototype

```
int128 & absl::int128::operator &=(int128 other)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030506)

<a id="sym-2030368"></a>

## absl::int128::operator |=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 410 · prototype

```
int128 & absl::int128::operator |=(int128 other)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030505)

<a id="sym-2030369"></a>

## absl::int128::operator ^=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 411 · prototype

```
int128 & absl::int128::operator ^=(int128 other)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030507)

<a id="sym-2030370"></a>

## absl::int128::operator <<=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 412 · prototype

```
int128 & absl::int128::operator <<=(int amount)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030508)

<a id="sym-2030371"></a>

## absl::int128::operator >>=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 413 · prototype

```
int128 & absl::int128::operator >>=(int amount)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030509)

<a id="sym-2030372"></a>

## absl::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 453 · function

```
H absl::AbslHashValue(H h,int128 v)
```

AST · строки 453–455

```
454 Возвращает H::combine(std::move(h), Int128High64(v), Int128Low64(v))
```

<a id="sym-2030373"></a>

## absl::int128::int128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 458 · prototype

```
absl::int128::int128(int64_t high,uint64_t low)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030374"></a>

## absl::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 475 · prototype

```
std::ostream & absl::operator <<(std::ostream & os,int128 v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030375"></a>

## absl::Int128Max

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 479 · function

```
int128 absl::Int128Max()
```

AST · строки 479–482

```
480 Возвращает int128((std::numeric_limits<int64_t>::max)(), (std::numeric_limits<uint64_t>::max)())
```

<a id="sym-2030376"></a>

## absl::Int128Min

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 484 · function

```
int128 absl::Int128Min()
```

AST · строки 484–486

```
485 Возвращает int128((std::numeric_limits<int64_t>::min)(), 0)
```

<a id="sym-2030377"></a>

## std::numeric_limits::absl::int128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 524 · function

```
std::numeric_limits::absl::int128(min)
```

Возвращает результат absl::Int128Min без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 524–524

```
524 Возвращает absl::Int128Min()
```

<a id="sym-2030378"></a>

## std::numeric_limits::lowest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 525 · function

```
absl::int128 std::numeric_limits::lowest()
```

Возвращает результат absl::Int128Min без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 525–525

```
525 Возвращает absl::Int128Min()
```

<a id="sym-2030379"></a>

## std::numeric_limits::absl::int128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 526 · function

```
std::numeric_limits::absl::int128(max)
```

Возвращает результат absl::Int128Max без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 526–526

```
526 Возвращает absl::Int128Max()
```

<a id="sym-2030380"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 527 · function

```
absl::int128 std::numeric_limits::epsilon()
```

AST · строки 527–527

```
527 Возвращает 0
```

<a id="sym-2030381"></a>

## std::numeric_limits::round_error

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 528 · function

```
absl::int128 std::numeric_limits::round_error()
```

AST · строки 528–528

```
528 Возвращает 0
```

<a id="sym-2030382"></a>

## std::numeric_limits::infinity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 529 · function

```
absl::int128 std::numeric_limits::infinity()
```

AST · строки 529–529

```
529 Возвращает 0
```

<a id="sym-2030383"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 530 · function

```
absl::int128 std::numeric_limits::quiet_NaN()
```

AST · строки 530–530

```
530 Возвращает 0
```

<a id="sym-2030384"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 531 · function

```
absl::int128 std::numeric_limits::signaling_NaN()
```

AST · строки 531–531

```
531 Возвращает 0
```

<a id="sym-2030385"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 532 · function

```
absl::int128 std::numeric_limits::denorm_min()
```

AST · строки 532–532

```
532 Возвращает 0
```

<a id="sym-2030386"></a>

## absl::MakeUint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 542 · function

```
ABSL_NAMESPACE_BEGIN uint128 absl::MakeUint128(uint64_t high,uint64_t low)
```

Возвращает результат uint128 с аргументами high, low. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 542–544

```
543 Возвращает uint128(high, low)
```

<a id="sym-2030387"></a>

## absl::uint128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 548 · function

```
uint128 & absl::uint128::operator =(int v)
```

Границы Ctags · строки 548–548

```
548 Возвращает *this = uint128(v)
```

<a id="sym-2030388"></a>

## absl::uint128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 550 · function

```
uint128 & absl::uint128::operator =(unsigned int v)
```

Границы Ctags · строки 550–552

```
551 Возвращает *this = uint128(v)
```

<a id="sym-2030389"></a>

## absl::uint128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 554 · function

```
uint128 & absl::uint128::operator =(long v)
```

Границы Ctags · строки 554–556

```
555 Возвращает *this = uint128(v)
```

<a id="sym-2030390"></a>

## absl::uint128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 559 · function

```
uint128 & absl::uint128::operator =(unsigned long v)
```

Границы Ctags · строки 559–561

```
560 Возвращает *this = uint128(v)
```

<a id="sym-2030391"></a>

## absl::uint128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 564 · function

```
uint128 & absl::uint128::operator =(long long v)
```

Границы Ctags · строки 564–566

```
565 Возвращает *this = uint128(v)
```

<a id="sym-2030392"></a>

## absl::uint128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 569 · function

```
uint128 & absl::uint128::operator =(unsigned long long v)
```

Границы Ctags · строки 569–571

```
570 Возвращает *this = uint128(v)
```

<a id="sym-2030393"></a>

## absl::uint128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 574 · function

```
uint128 & absl::uint128::operator =(__int128 v)
```

Границы Ctags · строки 574–576

```
575 Возвращает *this = uint128(v)
```

<a id="sym-2030394"></a>

## absl::uint128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 578 · function

```
uint128 & absl::uint128::operator =(unsigned __int128 v)
```

Границы Ctags · строки 578–580

```
579 Возвращает *this = uint128(v)
```

<a id="sym-2030395"></a>

## absl::uint128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 583 · function

```
uint128 & absl::uint128::operator =(int128 v)
```

Границы Ctags · строки 583–585

```
584 Возвращает *this = uint128(v)
```

<a id="sym-2030396"></a>

## absl::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 589 · prototype

```
uint128 absl::operator <<(uint128 lhs,int amount)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030469)

<a id="sym-2030397"></a>

## absl::operator >>

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 590 · prototype

```
uint128 absl::operator >>(uint128 lhs,int amount)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030470)

<a id="sym-2030398"></a>

## absl::operator +

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 591 · prototype

```
uint128 absl::operator +(uint128 lhs,uint128 rhs)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030472)

<a id="sym-2030399"></a>

## absl::operator -

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 592 · prototype

```
uint128 absl::operator -(uint128 lhs,uint128 rhs)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030474)

<a id="sym-2030400"></a>

## absl::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 593 · prototype

```
uint128 absl::operator *(uint128 lhs,uint128 rhs)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030475)

<a id="sym-2030401"></a>

## absl::operator /

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 594 · prototype

```
uint128 absl::operator /(uint128 lhs,uint128 rhs)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030476)

<a id="sym-2030402"></a>

## absl::operator %

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 595 · prototype

```
uint128 absl::operator %(uint128 lhs,uint128 rhs)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030477)

<a id="sym-2030403"></a>

## absl::uint128::operator <<=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 597 · function

```
uint128 & absl::uint128::operator <<=(int amount)
```

Границы Ctags · строки 597–600

```
598 Записывает в *this значение *this << amount
599 Возвращает *this
```

<a id="sym-2030404"></a>

## absl::uint128::operator >>=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 602 · function

```
uint128 & absl::uint128::operator >>=(int amount)
```

Границы Ctags · строки 602–605

```
603 Записывает в *this значение *this >> amount
604 Возвращает *this
```

<a id="sym-2030405"></a>

## absl::uint128::operator +=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 607 · function

```
uint128 & absl::uint128::operator +=(uint128 other)
```

Границы Ctags · строки 607–610

```
608 Записывает в *this значение *this + other
609 Возвращает *this
```

<a id="sym-2030406"></a>

## absl::uint128::operator -=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 612 · function

```
uint128 & absl::uint128::operator -=(uint128 other)
```

Границы Ctags · строки 612–615

```
613 Записывает в *this значение *this - other
614 Возвращает *this
```

<a id="sym-2030407"></a>

## absl::uint128::operator *=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 617 · function

```
uint128 & absl::uint128::operator *=(uint128 other)
```

Границы Ctags · строки 617–620

```
618 Записывает в *this значение *this * other
619 Возвращает *this
```

<a id="sym-2030408"></a>

## absl::uint128::operator /=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 622 · function

```
uint128 & absl::uint128::operator /=(uint128 other)
```

Границы Ctags · строки 622–625

```
623 Записывает в *this значение *this / other
624 Возвращает *this
```

<a id="sym-2030409"></a>

## absl::uint128::operator %=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 627 · function

```
uint128 & absl::uint128::operator %=(uint128 other)
```

Границы Ctags · строки 627–630

```
628 Записывает в *this значение *this % other
629 Возвращает *this
```

<a id="sym-2030410"></a>

## absl::Uint128Low64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 632 · function

```
uint64_t absl::Uint128Low64(uint128 v)
```

AST · строки 632–632

```
632 Возвращает v.lo_
```

<a id="sym-2030411"></a>

## absl::Uint128High64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 634 · function

```
uint64_t absl::Uint128High64(uint128 v)
```

AST · строки 634–634

```
634 Возвращает v.hi_
```

<a id="sym-2030412"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 640 · function

```
absl::uint128::uint128(uint64_t high,uint64_t low)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN)
```

AST · строки 640–641

```
641 Инициализирует — : lo_{low}, hi_{high}
641 Пустое тело функции.
```

<a id="sym-2030413"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 643 · function

```
absl::uint128::uint128(int v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN)
```

AST · строки 643–645

```
644 Инициализирует — : lo_{static_cast<uint64_t>(v)}, hi_{v < 0 ? (std::numeric_limits<uint64_t>::max)() : 0}
645 Пустое тело функции.
```

<a id="sym-2030414"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 646 · function

```
absl::uint128::uint128(long v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN)
```

AST · строки 646–648

```
647 Инициализирует — : lo_{static_cast<uint64_t>(v)}, hi_{v < 0 ? (std::numeric_limits<uint64_t>::max)() : 0}
648 Пустое тело функции.
```

<a id="sym-2030415"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 649 · function

```
absl::uint128::uint128(long long v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN)
```

AST · строки 649–651

```
650 Инициализирует — : lo_{static_cast<uint64_t>(v)}, hi_{v < 0 ? (std::numeric_limits<uint64_t>::max)() : 0}
651 Пустое тело функции.
```

<a id="sym-2030416"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 653 · function

```
absl::uint128::uint128(unsigned int v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN)
```

AST · строки 653–653

```
653 Инициализирует — : lo_{v}, hi_{0}
653 Пустое тело функции.
```

<a id="sym-2030417"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 655 · function

```
absl::uint128::uint128(unsigned long v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN)
```

AST · строки 655–655

```
655 Инициализирует — : lo_{v}, hi_{0}
655 Пустое тело функции.
```

<a id="sym-2030418"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 657 · function

```
absl::uint128::uint128(unsigned long long v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN)
```

AST · строки 657–657

```
657 Инициализирует — : lo_{v}, hi_{0}
657 Пустое тело функции.
```

<a id="sym-2030419"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 660 · function

```
absl::uint128::uint128(__int128 v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN)
#ifdef ABSL_HAVE_INTRINSIC_INT128
```

AST · строки 660–662

```
661 Инициализирует — : lo_{static_cast<uint64_t>(v & ~uint64_t{0})}, hi_{static_cast<uint64_t>(static_cast<unsigned __int128>(v) >> 64)}
662 Пустое тело функции.
```

<a id="sym-2030420"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 663 · function

```
absl::uint128::uint128(unsigned __int128 v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN)
#ifdef ABSL_HAVE_INTRINSIC_INT128
```

AST · строки 663–665

```
664 Инициализирует — : lo_{static_cast<uint64_t>(v & ~uint64_t{0})}, hi_{static_cast<uint64_t>(v >> 64)}
665 Пустое тело функции.
```

<a id="sym-2030421"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 668 · function

```
absl::uint128::uint128(int128 v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN)
```

AST · строки 668–669

```
669 Инициализирует — : lo_{Int128Low64(v)}, hi_{static_cast<uint64_t>(Int128High64(v))}
669 Пустое тело функции.
```

<a id="sym-2030422"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 673 · function

```
absl::uint128::uint128(uint64_t high,uint64_t low)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN) → #elif defined(ABSL_IS_BIG_ENDIAN)
```

AST · строки 673–674

```
674 Инициализирует — : hi_{high}, lo_{low}
674 Пустое тело функции.
```

<a id="sym-2030423"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 676 · function

```
absl::uint128::uint128(int v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN) → #elif defined(ABSL_IS_BIG_ENDIAN)
```

AST · строки 676–678

```
677 Инициализирует — : hi_{v < 0 ? (std::numeric_limits<uint64_t>::max)() : 0}, lo_{static_cast<uint64_t>(v)}
678 Пустое тело функции.
```

<a id="sym-2030424"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 679 · function

```
absl::uint128::uint128(long v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN) → #elif defined(ABSL_IS_BIG_ENDIAN)
```

AST · строки 679–681

```
680 Инициализирует — : hi_{v < 0 ? (std::numeric_limits<uint64_t>::max)() : 0}, lo_{static_cast<uint64_t>(v)}
681 Пустое тело функции.
```

<a id="sym-2030425"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 682 · function

```
absl::uint128::uint128(long long v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN) → #elif defined(ABSL_IS_BIG_ENDIAN)
```

AST · строки 682–684

```
683 Инициализирует — : hi_{v < 0 ? (std::numeric_limits<uint64_t>::max)() : 0}, lo_{static_cast<uint64_t>(v)}
684 Пустое тело функции.
```

<a id="sym-2030426"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 686 · function

```
absl::uint128::uint128(unsigned int v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN) → #elif defined(ABSL_IS_BIG_ENDIAN)
```

AST · строки 686–686

```
686 Инициализирует — : hi_{0}, lo_{v}
686 Пустое тело функции.
```

<a id="sym-2030427"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 688 · function

```
absl::uint128::uint128(unsigned long v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN) → #elif defined(ABSL_IS_BIG_ENDIAN)
```

AST · строки 688–688

```
688 Инициализирует — : hi_{0}, lo_{v}
688 Пустое тело функции.
```

<a id="sym-2030428"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 690 · function

```
absl::uint128::uint128(unsigned long long v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN) → #elif defined(ABSL_IS_BIG_ENDIAN)
```

AST · строки 690–690

```
690 Инициализирует — : hi_{0}, lo_{v}
690 Пустое тело функции.
```

<a id="sym-2030429"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 693 · function

```
absl::uint128::uint128(__int128 v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN) → #elif defined(ABSL_IS_BIG_ENDIAN)
#ifdef ABSL_HAVE_INTRINSIC_INT128
```

AST · строки 693–695

```
694 Инициализирует — : hi_{static_cast<uint64_t>(static_cast<unsigned __int128>(v) >> 64)}, lo_{static_cast<uint64_t>(v & ~uint64_t{0})}
695 Пустое тело функции.
```

<a id="sym-2030430"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 696 · function

```
absl::uint128::uint128(unsigned __int128 v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN) → #elif defined(ABSL_IS_BIG_ENDIAN)
#ifdef ABSL_HAVE_INTRINSIC_INT128
```

AST · строки 696–698

```
697 Инициализирует — : hi_{static_cast<uint64_t>(v >> 64)}, lo_{static_cast<uint64_t>(v & ~uint64_t{0})}
698 Пустое тело функции.
```

<a id="sym-2030431"></a>

## absl::uint128::uint128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 701 · function

```
absl::uint128::uint128(int128 v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_NUMERIC_INT128_H_
#if defined(ABSL_IS_LITTLE_ENDIAN) → #elif defined(ABSL_IS_BIG_ENDIAN)
```

AST · строки 701–702

```
702 Инициализирует — : hi_{static_cast<uint64_t>(Int128High64(v))}, lo_{Int128Low64(v)}
702 Пустое тело функции.
```

<a id="sym-2030432"></a>

## absl::uint128::operator bool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 710 · function

```
absl::uint128::operator bool() const
```

Границы Ctags · строки 710–710

```
710 Возвращает lo_ || hi_
```

<a id="sym-2030433"></a>

## absl::uint128::operator char

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 712 · function

```
absl::uint128::operator char() const
```

Границы Ctags · строки 712–712

```
712 Возвращает static_cast<char>(lo_)
```

<a id="sym-2030434"></a>

## absl::uint128::operator signed char

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 714 · function

```
absl::uint128::operator signed char() const
```

Границы Ctags · строки 714–716

```
715 Возвращает static_cast<signed char>(lo_)
```

<a id="sym-2030435"></a>

## absl::uint128::operator unsigned char

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 718 · function

```
absl::uint128::operator unsigned char() const
```

Границы Ctags · строки 718–720

```
719 Возвращает static_cast<unsigned char>(lo_)
```

<a id="sym-2030436"></a>

## absl::uint128::operator char16_t

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 722 · function

```
absl::uint128::operator char16_t() const
```

Границы Ctags · строки 722–724

```
723 Возвращает static_cast<char16_t>(lo_)
```

<a id="sym-2030437"></a>

## absl::uint128::operator char32_t

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 726 · function

```
absl::uint128::operator char32_t() const
```

Границы Ctags · строки 726–728

```
727 Возвращает static_cast<char32_t>(lo_)
```

<a id="sym-2030438"></a>

## absl::uint128::operator ABSL_INTERNAL_WCHAR_T

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 730 · function

```
absl::uint128::operator ABSL_INTERNAL_WCHAR_T() const
```

Границы Ctags · строки 730–732

```
731 Возвращает static_cast<ABSL_INTERNAL_WCHAR_T>(lo_)
```

<a id="sym-2030439"></a>

## absl::uint128::operator short

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 735 · function

```
absl::uint128::operator short() const
```

Границы Ctags · строки 735–735

```
735 Возвращает static_cast<short>(lo_)
```

<a id="sym-2030440"></a>

## absl::uint128::operator unsigned short

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 737 · function

```
absl::uint128::operator unsigned short() const
```

Границы Ctags · строки 737–739

```
738 Возвращает static_cast<unsigned short>(lo_)
```

<a id="sym-2030441"></a>

## absl::uint128::operator int

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 741 · function

```
absl::uint128::operator int() const
```

Границы Ctags · строки 741–741

```
741 Возвращает static_cast<int>(lo_)
```

<a id="sym-2030442"></a>

## absl::uint128::operator unsigned int

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 743 · function

```
absl::uint128::operator unsigned int() const
```

Границы Ctags · строки 743–745

```
744 Возвращает static_cast<unsigned int>(lo_)
```

<a id="sym-2030443"></a>

## absl::uint128::operator long

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 748 · function

```
absl::uint128::operator long() const
```

Границы Ctags · строки 748–748

```
748 Возвращает static_cast<long>(lo_)
```

<a id="sym-2030444"></a>

## absl::uint128::operator unsigned long

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 750 · function

```
absl::uint128::operator unsigned long() const
```

Границы Ctags · строки 750–752

```
751 Возвращает static_cast<unsigned long>(lo_)
```

<a id="sym-2030445"></a>

## absl::uint128::operator long long

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 754 · function

```
absl::uint128::operator long long() const
```

Границы Ctags · строки 754–756

```
755 Возвращает static_cast<long long>(lo_)
```

<a id="sym-2030446"></a>

## absl::uint128::operator unsigned long long

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 758 · function

```
absl::uint128::operator unsigned long long() const
```

Границы Ctags · строки 758–760

```
759 Возвращает static_cast<unsigned long long>(lo_)
```

<a id="sym-2030447"></a>

## absl::uint128::operator __int128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 763 · function

```
absl::uint128::operator __int128() const
```

Границы Ctags · строки 763–765

```
764 Возвращает (static_cast<__int128>(hi_) << 64) + lo_
```

<a id="sym-2030448"></a>

## absl::uint128::operator unsigned __int128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 767 · function

```
absl::uint128::operator unsigned __int128() const
```

Границы Ctags · строки 767–769

```
768 Возвращает (static_cast<unsigned __int128>(hi_) << 64) + lo_
```

<a id="sym-2030449"></a>

## absl::uint128::operator float

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 774 · function

```
absl::uint128::operator float() const
```

Границы Ctags · строки 774–776

```
775 Возвращает static_cast<float>(lo_) + std::ldexp(static_cast<float>(hi_), 64)
```

<a id="sym-2030450"></a>

## absl::uint128::operator double

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 778 · function

```
absl::uint128::operator double() const
```

Границы Ctags · строки 778–780

```
779 Возвращает static_cast<double>(lo_) + std::ldexp(static_cast<double>(hi_), 64)
```

<a id="sym-2030451"></a>

## absl::uint128::operator long double

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 782 · function

```
absl::uint128::operator long double() const
```

Границы Ctags · строки 782–785

```
783 Возвращает static_cast<long double>(lo_) + std::ldexp(static_cast<long double>(hi_), 64)
```

<a id="sym-2030452"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 789 · function

```
bool absl::operator ==(uint128 lhs,uint128 rhs)
```

AST · строки 789–797

```
790 Ветка препроцессора — #if defined(ABSL_HAVE_INTRINSIC_INT128)
791   Возвращает static_cast<unsigned __int128>(lhs) == static_cast<unsigned __int128>(rhs)
793   Ветка препроцессора — #else
794     Возвращает (Uint128Low64(lhs) == Uint128Low64(rhs) && Uint128High64(lhs) == Uint128High64(rhs))
```

<a id="sym-2030453"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 799 · function

```
bool absl::operator !=(uint128 lhs,uint128 rhs)
```

AST · строки 799–799

```
799 Возвращает !(lhs == rhs)
```

<a id="sym-2030454"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 801 · function

```
bool absl::operator <(uint128 lhs,uint128 rhs)
```

AST · строки 801–810

```
802 Ветка препроцессора — #ifdef ABSL_HAVE_INTRINSIC_INT128
803   Возвращает static_cast<unsigned __int128>(lhs) < static_cast<unsigned __int128>(rhs)
805   Ветка препроцессора — #else
806     Возвращает (Uint128High64(lhs) == Uint128High64(rhs)) ? (Uint128Low64(lhs) < Uint128Low64(rhs)) : (Uint128High64(lhs) < Uint128High64(rhs))
```

<a id="sym-2030455"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 812 · function

```
bool absl::operator >(uint128 lhs,uint128 rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 812–812

```
812 Возвращает rhs < lhs
```

<a id="sym-2030456"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 814 · function

```
bool absl::operator <=(uint128 lhs,uint128 rhs)
```

AST · строки 814–814

```
814 Возвращает !(rhs < lhs)
```

<a id="sym-2030457"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 816 · function

```
bool absl::operator >=(uint128 lhs,uint128 rhs)
```

AST · строки 816–816

```
816 Возвращает !(lhs < rhs)
```

<a id="sym-2030458"></a>

## absl::operator +

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 820 · function

```
uint128 absl::operator +(uint128 val)
```

AST · строки 820–822

```
821 Возвращает val
```

<a id="sym-2030459"></a>

## absl::operator +

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 824 · function

```
int128 absl::operator +(int128 val)
```

AST · строки 824–826

```
825 Возвращает val
```

<a id="sym-2030460"></a>

## absl::operator -

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 828 · function

```
uint128 absl::operator -(uint128 val)
```

AST · строки 828–836

```
829 Ветка препроцессора — #if defined(ABSL_HAVE_INTRINSIC_INT128)
830   Возвращает -static_cast<unsigned __int128>(val)
831   Ветка препроцессора — #else
832     Возвращает MakeUint128( ~Uint128High64(val) + static_cast<unsigned long>(Uint128Low64(val) == 0), ~Uint128Low64(val) + 1)
```

<a id="sym-2030461"></a>

## absl::operator !

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 838 · function

```
bool absl::operator !(uint128 val)
```

AST · строки 838–844

```
839 Ветка препроцессора — #if defined(ABSL_HAVE_INTRINSIC_INT128)
840   Возвращает !static_cast<unsigned __int128>(val)
841   Ветка препроцессора — #else
842     Возвращает !Uint128High64(val) && !Uint128Low64(val)
```

<a id="sym-2030462"></a>

## absl::operator ~

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 848 · function

```
uint128 absl::operator ~(uint128 val)
```

AST · строки 848–854

```
849 Ветка препроцессора — #if defined(ABSL_HAVE_INTRINSIC_INT128)
850   Возвращает ~static_cast<unsigned __int128>(val)
851   Ветка препроцессора — #else
852     Возвращает MakeUint128(~Uint128High64(val), ~Uint128Low64(val))
```

<a id="sym-2030463"></a>

## absl::operator |

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 856 · function

```
uint128 absl::operator |(uint128 lhs,uint128 rhs)
```

AST · строки 856–864

```
857 Ветка препроцессора — #if defined(ABSL_HAVE_INTRINSIC_INT128)
858   Возвращает static_cast<unsigned __int128>(lhs) | static_cast<unsigned __int128>(rhs)
860   Ветка препроцессора — #else
861     Возвращает MakeUint128(Uint128High64(lhs) | Uint128High64(rhs), Uint128Low64(lhs) | Uint128Low64(rhs))
```

<a id="sym-2030464"></a>

## absl::operator &

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 866 · function

```
uint128 absl::operator &(uint128 lhs,uint128 rhs)
```

AST · строки 866–874

```
867 Ветка препроцессора — #if defined(ABSL_HAVE_INTRINSIC_INT128)
868   Возвращает static_cast<unsigned __int128>(lhs) & static_cast<unsigned __int128>(rhs)
870   Ветка препроцессора — #else
871     Возвращает MakeUint128(Uint128High64(lhs) & Uint128High64(rhs), Uint128Low64(lhs) & Uint128Low64(rhs))
```

<a id="sym-2030465"></a>

## absl::operator ^

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 876 · function

```
uint128 absl::operator ^(uint128 lhs,uint128 rhs)
```

AST · строки 876–884

```
877 Ветка препроцессора — #if defined(ABSL_HAVE_INTRINSIC_INT128)
878   Возвращает static_cast<unsigned __int128>(lhs) ^ static_cast<unsigned __int128>(rhs)
880   Ветка препроцессора — #else
881     Возвращает MakeUint128(Uint128High64(lhs) ^ Uint128High64(rhs), Uint128Low64(lhs) ^ Uint128Low64(rhs))
```

<a id="sym-2030466"></a>

## absl::uint128::operator |=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 886 · function

```
uint128 & absl::uint128::operator |=(uint128 other)
```

Границы Ctags · строки 886–889

```
887 Записывает в *this значение *this | other
888 Возвращает *this
```

<a id="sym-2030467"></a>

## absl::uint128::operator &=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 891 · function

```
uint128 & absl::uint128::operator &=(uint128 other)
```

Границы Ctags · строки 891–894

```
892 Записывает в *this значение *this & other
893 Возвращает *this
```

<a id="sym-2030468"></a>

## absl::uint128::operator ^=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 896 · function

```
uint128 & absl::uint128::operator ^=(uint128 other)
```

Границы Ctags · строки 896–899

```
897 Записывает в *this значение *this ^ other
898 Возвращает *this
```

<a id="sym-2030469"></a>

## absl::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 903 · function

```
uint128 absl::operator <<(uint128 lhs,int amount)
```

AST · строки 903–915

```
904 Ветка препроцессора — #ifdef ABSL_HAVE_INTRINSIC_INT128
905   Возвращает static_cast<unsigned __int128>(lhs) << amount
906   Ветка препроцессора — #else
909     Возвращает amount >= 64 ? MakeUint128(Uint128Low64(lhs) << (amount - 64), 0) : amount == 0 ? lhs : MakeUint128((Uint128High64(lhs) << amount) | (Uint128Low64(lhs) >> (64 - amount)), Uint128Low64(lhs) << amount)
```

<a id="sym-2030470"></a>

## absl::operator >>

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 917 · function

```
uint128 absl::operator >>(uint128 lhs,int amount)
```

AST · строки 917–929

```
918 Ветка препроцессора — #ifdef ABSL_HAVE_INTRINSIC_INT128
919   Возвращает static_cast<unsigned __int128>(lhs) >> amount
920   Ветка препроцессора — #else
923     Возвращает amount >= 64 ? MakeUint128(0, Uint128High64(lhs) >> (amount - 64)) : amount == 0 ? lhs : MakeUint128(Uint128High64(lhs) >> amount, (Uint128Low64(lhs) >> amount) | (Uint128High64(lhs) << (64 - amount)))
```

<a id="sym-2030471"></a>

## absl::int128_internal::AddResult

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 933 · function

```
uint128 absl::int128_internal::AddResult(uint128 result,uint128 lhs)
```

AST · строки 933–938

```
935 Возвращает (Uint128Low64(result) < Uint128Low64(lhs)) ? MakeUint128(Uint128High64(result) + 1, Uint128Low64(result)) : result
```

<a id="sym-2030472"></a>

## absl::operator +

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 942 · function

```
uint128 absl::operator +(uint128 lhs,uint128 rhs)
```

AST · строки 942–952

```
943 Ветка препроцессора — #if defined(ABSL_HAVE_INTRINSIC_INT128)
944   Возвращает static_cast<unsigned __int128>(lhs) + static_cast<unsigned __int128>(rhs)
946   Ветка препроцессора — #else
947     Возвращает int128_internal::AddResult( MakeUint128(Uint128High64(lhs) + Uint128High64(rhs), Uint128Low64(lhs) + Uint128Low64(rhs)), lhs)
```

<a id="sym-2030473"></a>

## absl::int128_internal::SubstructResult

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 956 · function

```
uint128 absl::int128_internal::SubstructResult(uint128 result,uint128 lhs,uint128 rhs)
```

AST · строки 956–961

```
958 Возвращает (Uint128Low64(lhs) < Uint128Low64(rhs)) ? MakeUint128(Uint128High64(result) - 1, Uint128Low64(result)) : result
```

<a id="sym-2030474"></a>

## absl::operator -

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 965 · function

```
uint128 absl::operator -(uint128 lhs,uint128 rhs)
```

AST · строки 965–975

```
966 Ветка препроцессора — #if defined(ABSL_HAVE_INTRINSIC_INT128)
967   Возвращает static_cast<unsigned __int128>(lhs) - static_cast<unsigned __int128>(rhs)
969   Ветка препроцессора — #else
970     Возвращает int128_internal::SubstructResult( MakeUint128(Uint128High64(lhs) - Uint128High64(rhs), Uint128Low64(lhs) - Uint128Low64(rhs)), lhs, rhs)
```

<a id="sym-2030475"></a>

## absl::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 977 · function

```
uint128 absl::operator *(uint128 lhs,uint128 rhs)
```

AST · строки 977–1002

```
978 Ветка препроцессора — #if defined(ABSL_HAVE_INTRINSIC_INT128)
981   Возвращает static_cast<unsigned __int128>(lhs) * static_cast<unsigned __int128>(rhs)
983   Ветка препроцессора — #elif defined(_MSC_VER) && defined(_M_X64) && !defined(_M_ARM64EC)
984     Объявляет — uint64_t carry;
985     Объявляет — uint64_t low = _umul128(Uint128Low64(lhs), Uint128Low64(rhs), &carry);
986     Возвращает MakeUint128(Uint128Low64(lhs) * Uint128High64(rhs) + Uint128High64(lhs) * Uint128Low64(rhs) + carry, low)
989     Ветка препроцессора — #else // ABSL_HAVE_INTRINSIC128
990       Объявляет — uint64_t a32 = Uint128Low64(lhs) >> 32;
991       Объявляет — uint64_t a00 = Uint128Low64(lhs) & 0xffffffff;
992       Объявляет — uint64_t b32 = Uint128Low64(rhs) >> 32;
993       Объявляет — uint64_t b00 = Uint128Low64(rhs) & 0xffffffff;
994       Объявляет — uint128 result = MakeUint128(Uint128High64(lhs) * Uint128Low64(rhs) + Uint128Low64(lhs) * Uint128High64(rhs) + a32 * b32, a00 * b00);
998       Обновляет result операцией += с uint128(a32 * b00) << 32
999       Обновляет result операцией += с uint128(a00 * b32) << 32
1000       Возвращает result
```

<a id="sym-2030476"></a>

## absl::operator /

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1005 · function

```
uint128 absl::operator /(uint128 lhs,uint128 rhs)
```

AST · строки 1005–1008

```
1006 Возвращает static_cast<unsigned __int128>(lhs) / static_cast<unsigned __int128>(rhs)
```

<a id="sym-2030477"></a>

## absl::operator %

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1010 · function

```
uint128 absl::operator %(uint128 lhs,uint128 rhs)
```

AST · строки 1010–1013

```
1011 Возвращает static_cast<unsigned __int128>(lhs) % static_cast<unsigned __int128>(rhs)
```

<a id="sym-2030478"></a>

## absl::uint128::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1018 · function

```
uint128 absl::uint128::operator ++(int)
```

AST · строки 1018–1022

```
1019 Объявляет — uint128 tmp(*this);
1020 Обновляет *this операцией += с 1
1021 Возвращает tmp
```

<a id="sym-2030479"></a>

## absl::uint128::operator --

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1024 · function

```
uint128 absl::uint128::operator --(int)
```

AST · строки 1024–1028

```
1025 Объявляет — uint128 tmp(*this);
1026 Обновляет *this операцией -= с 1
1027 Возвращает tmp
```

<a id="sym-2030480"></a>

## absl::uint128::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1030 · function

```
uint128 & absl::uint128::operator ++()
```

Границы Ctags · строки 1030–1033

```
1031 Обновляет *this операцией += с 1
1032 Возвращает *this
```

<a id="sym-2030481"></a>

## absl::uint128::operator --

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1035 · function

```
uint128 & absl::uint128::operator --()
```

Границы Ctags · строки 1035–1038

```
1036 Обновляет *this операцией -= с 1
1037 Возвращает *this
```

<a id="sym-2030482"></a>

## absl::MakeInt128

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1040 · function

```
int128 absl::MakeInt128(int64_t high,uint64_t low)
```

Возвращает результат int128 с аргументами high, low. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1040–1042

```
1041 Возвращает int128(high, low)
```

<a id="sym-2030483"></a>

## absl::int128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1045 · function

```
int128 & absl::int128::operator =(int v)
```

Границы Ctags · строки 1045–1047

```
1046 Возвращает *this = int128(v)
```

<a id="sym-2030484"></a>

## absl::int128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1049 · function

```
int128 & absl::int128::operator =(unsigned int v)
```

Границы Ctags · строки 1049–1051

```
1050 Возвращает *this = int128(v)
```

<a id="sym-2030485"></a>

## absl::int128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1053 · function

```
int128 & absl::int128::operator =(long v)
```

Границы Ctags · строки 1053–1055

```
1054 Возвращает *this = int128(v)
```

<a id="sym-2030486"></a>

## absl::int128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1058 · function

```
int128 & absl::int128::operator =(unsigned long v)
```

Границы Ctags · строки 1058–1060

```
1059 Возвращает *this = int128(v)
```

<a id="sym-2030487"></a>

## absl::int128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1063 · function

```
int128 & absl::int128::operator =(long long v)
```

Границы Ctags · строки 1063–1065

```
1064 Возвращает *this = int128(v)
```

<a id="sym-2030488"></a>

## absl::int128::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1068 · function

```
int128 & absl::int128::operator =(unsigned long long v)
```

Границы Ctags · строки 1068–1070

```
1069 Возвращает *this = int128(v)
```

<a id="sym-2030489"></a>

## absl::operator -

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1073 · prototype

```
int128 absl::operator -(int128 v)
```

Комментарий исходника

```
Arithmetic operators.
```

<a id="sym-2030490"></a>

## absl::operator +

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1074 · prototype

```
int128 absl::operator +(int128 lhs,int128 rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030491"></a>

## absl::operator -

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1075 · prototype

```
int128 absl::operator -(int128 lhs,int128 rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030492"></a>

## absl::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1076 · prototype

```
int128 absl::operator *(int128 lhs,int128 rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030493"></a>

## absl::operator /

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1077 · prototype

```
int128 absl::operator /(int128 lhs,int128 rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030494"></a>

## absl::operator %

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1078 · prototype

```
int128 absl::operator %(int128 lhs,int128 rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030495"></a>

## absl::operator |

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1079 · prototype

```
int128 absl::operator |(int128 lhs,int128 rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030496"></a>

## absl::operator &

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1080 · prototype

```
int128 absl::operator &(int128 lhs,int128 rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030497"></a>

## absl::operator ^

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1081 · prototype

```
int128 absl::operator ^(int128 lhs,int128 rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030498"></a>

## absl::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1082 · prototype

```
int128 absl::operator <<(int128 lhs,int amount)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030499"></a>

## absl::operator >>

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1083 · prototype

```
int128 absl::operator >>(int128 lhs,int amount)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030500"></a>

## absl::int128::operator +=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1085 · function

```
int128 & absl::int128::operator +=(int128 other)
```

Границы Ctags · строки 1085–1088

```
1086 Записывает в *this значение *this + other
1087 Возвращает *this
```

<a id="sym-2030501"></a>

## absl::int128::operator -=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1090 · function

```
int128 & absl::int128::operator -=(int128 other)
```

Границы Ctags · строки 1090–1093

```
1091 Записывает в *this значение *this - other
1092 Возвращает *this
```

<a id="sym-2030502"></a>

## absl::int128::operator *=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1095 · function

```
int128 & absl::int128::operator *=(int128 other)
```

Границы Ctags · строки 1095–1098

```
1096 Записывает в *this значение *this * other
1097 Возвращает *this
```

<a id="sym-2030503"></a>

## absl::int128::operator /=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1100 · function

```
int128 & absl::int128::operator /=(int128 other)
```

Границы Ctags · строки 1100–1103

```
1101 Записывает в *this значение *this / other
1102 Возвращает *this
```

<a id="sym-2030504"></a>

## absl::int128::operator %=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1105 · function

```
int128 & absl::int128::operator %=(int128 other)
```

Границы Ctags · строки 1105–1108

```
1106 Записывает в *this значение *this % other
1107 Возвращает *this
```

<a id="sym-2030505"></a>

## absl::int128::operator |=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1110 · function

```
int128 & absl::int128::operator |=(int128 other)
```

Границы Ctags · строки 1110–1113

```
1111 Записывает в *this значение *this | other
1112 Возвращает *this
```

<a id="sym-2030506"></a>

## absl::int128::operator &=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1115 · function

```
int128 & absl::int128::operator &=(int128 other)
```

Границы Ctags · строки 1115–1118

```
1116 Записывает в *this значение *this & other
1117 Возвращает *this
```

<a id="sym-2030507"></a>

## absl::int128::operator ^=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1120 · function

```
int128 & absl::int128::operator ^=(int128 other)
```

Границы Ctags · строки 1120–1123

```
1121 Записывает в *this значение *this ^ other
1122 Возвращает *this
```

<a id="sym-2030508"></a>

## absl::int128::operator <<=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1125 · function

```
int128 & absl::int128::operator <<=(int amount)
```

Границы Ctags · строки 1125–1128

```
1126 Записывает в *this значение *this << amount
1127 Возвращает *this
```

<a id="sym-2030509"></a>

## absl::int128::operator >>=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1130 · function

```
int128 & absl::int128::operator >>=(int amount)
```

Границы Ctags · строки 1130–1133

```
1131 Записывает в *this значение *this >> amount
1132 Возвращает *this
```

<a id="sym-2030510"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1136 · prototype

```
bool absl::operator !=(int128 lhs,int128 rhs)
```

Комментарий исходника

```
Forward declaration for comparison operators.
```

<a id="sym-2030511"></a>

## absl::int128_internal::BitCastToSigned

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/int128.h, строка 1142 · function

```
int64_t absl::int128_internal::BitCastToSigned(uint64_t v)
```

AST · строки 1142–1150

```
1148 Возвращает v & (uint64_t{1} << 63) ? ~static_cast<int64_t>(~v) : static_cast<int64_t>(v)
```

<a id="sym-2030512"></a>

## absl::numeric_internal::IsPowerOf2

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/internal/bits.h, строка 69 · function

```
bool absl::numeric_internal::IsPowerOf2(unsigned int x)
```

AST · строки 69–71

```
70 Возвращает x != 0 && (x & (x - 1)) == 0
```

<a id="sym-2030513"></a>

## absl::numeric_internal::RotateRight

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/internal/bits.h, строка 74 · function

```
ABSL_MUST_USE_RESULT ABSL_ATTRIBUTE_ALWAYS_INLINE T absl::numeric_internal::RotateRight(T x,int s)
```

AST · строки 74–82

```
76 Операция — static_assert(std::is_unsigned<T>::value, "T must be unsigned");
77 Операция — static_assert(IsPowerOf2(std::numeric_limits<T>::digits), "T must have a power-of-2 size");
80 Возвращает static_cast<T>(x >> (s & (std::numeric_limits<T>::digits - 1))) | static_cast<T>(x << ((-s) & (std::numeric_limits<T>::digits - 1)))
```

<a id="sym-2030514"></a>

## absl::numeric_internal::RotateLeft

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/internal/bits.h, строка 85 · function

```
ABSL_MUST_USE_RESULT ABSL_ATTRIBUTE_ALWAYS_INLINE T absl::numeric_internal::RotateLeft(T x,int s)
```

AST · строки 85–93

```
87 Операция — static_assert(std::is_unsigned<T>::value, "T must be unsigned");
88 Операция — static_assert(IsPowerOf2(std::numeric_limits<T>::digits), "T must have a power-of-2 size");
91 Возвращает static_cast<T>(x << (s & (std::numeric_limits<T>::digits - 1))) | static_cast<T>(x >> ((-s) & (std::numeric_limits<T>::digits - 1)))
```

<a id="sym-2030515"></a>

## absl::numeric_internal::Popcount32

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/internal/bits.h, строка 96 · function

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

<a id="sym-2030516"></a>

## absl::numeric_internal::Popcount64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/internal/bits.h, строка 109 · function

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

<a id="sym-2030517"></a>

## absl::numeric_internal::Popcount

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/internal/bits.h, строка 124 · function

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

<a id="sym-2030518"></a>

## absl::numeric_internal::CountLeadingZeroes32

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/internal/bits.h, строка 133 · function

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

<a id="sym-2030519"></a>

## absl::numeric_internal::CountLeadingZeroes16

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/internal/bits.h, строка 169 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE ABSL_INTERNAL_CONSTEXPR_CLZ int absl::numeric_internal::CountLeadingZeroes16(uint16_t x)
```

AST · строки 169–177

```
170 Ветка препроцессора — #if ABSL_HAVE_BUILTIN(__builtin_clzs)
171   Операция — static_assert(sizeof(unsigned short) == sizeof(x), // NOLINT(runtime/int) "__builtin_clzs does not take 16-bit arg");
173   Возвращает x == 0 ? 16 : __builtin_clzs(x)
174   Ветка препроцессора — #else
175     Возвращает CountLeadingZeroes32(x) - 16
```

<a id="sym-2030520"></a>

## absl::numeric_internal::CountLeadingZeroes64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/internal/bits.h, строка 180 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE ABSL_INTERNAL_CONSTEXPR_CLZ int absl::numeric_internal::CountLeadingZeroes64(uint64_t x)
```

AST · строки 180–230

```
181 Ветка препроцессора — #if ABSL_NUMERIC_INTERNAL_HAVE_BUILTIN_OR_GCC(__builtin_clzll)
186   Операция — static_assert(sizeof(unsigned long long) == sizeof(x), // NOLINT(runtime/int) "__builtin_clzll does not take 64-bit arg");
190   Возвращает x == 0 ? 64 : __builtin_clzll(x)
191   Ветка препроцессора — #elif defined(_MSC_VER) && !defined(__clang__) && \
194     Объявляет — unsigned long result = 0;
195     Если (_BitScanReverse64(&result, x))
196       Возвращает 63 - result
198     Возвращает 64
199     Ветка препроцессора — #elif defined(_MSC_VER) && !defined(__clang__)
201       Объявляет — unsigned long result = 0;
202       Если ((x >> 32) && _BitScanReverse(&result, static_cast<unsigned long>(x >> 32)))
204         Возвращает 31 - result
206       Если (_BitScanReverse(&result, static_cast<unsigned long>(x)))
207         Возвращает 63 - result
209       Возвращает 64
210       Ветка препроцессора — #else
211         Объявляет — int zeroes = 60;
212         Если (x >> 32)
213           Обновляет zeroes операцией -= с 32
214           Обновляет x операцией >>= с 32
216         Если (x >> 16)
217           Обновляет zeroes операцией -= с 16
218           Обновляет x операцией >>= с 16
220         Если (x >> 8)
221           Обновляет zeroes операцией -= с 8
222           Обновляет x операцией >>= с 8
224         Если (x >> 4)
225           Обновляет zeroes операцией -= с 4
226           Обновляет x операцией >>= с 4
228         Возвращает "\4\3\2\2\1\1\1\1\0\0\0\0\0\0\0"[x] + zeroes
```

<a id="sym-2030521"></a>

## absl::numeric_internal::CountLeadingZeroes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/internal/bits.h, строка 234 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE ABSL_INTERNAL_CONSTEXPR_CLZ int absl::numeric_internal::CountLeadingZeroes(T x)
```

AST · строки 234–248

```
235 Операция — static_assert(std::is_unsigned<T>::value, "T must be unsigned");
236 Операция — static_assert(IsPowerOf2(std::numeric_limits<T>::digits), "T must have a power-of-2 size");
238 Операция — static_assert(sizeof(T) <= sizeof(uint64_t), "T too large");
239 Возвращает sizeof(T) <= sizeof(uint16_t) ? CountLeadingZeroes16(static_cast<uint16_t>(x)) - (std::numeric_limits<uint16_t>::digits - std::numeric_limits<T>::digits) : (sizeof(T) <= sizeof(uint32_t) ? CountLeadingZeroes32(static_cast<uint32_t>(x)) - (std::numeric_limits<uint32_t>::digits - std::numeric_limits<T>::digits) : CountLeadingZeroes64(x))
```

<a id="sym-2030522"></a>

## absl::numeric_internal::CountTrailingZeroesNonzero32

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/internal/bits.h, строка 251 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE ABSL_INTERNAL_CONSTEXPR_CTZ int absl::numeric_internal::CountTrailingZeroesNonzero32(uint32_t x)
```

AST · строки 251–270

```
252 Ветка препроцессора — #if ABSL_NUMERIC_INTERNAL_HAVE_BUILTIN_OR_GCC(__builtin_ctz)
253   Операция — static_assert(sizeof(unsigned int) == sizeof(x), "__builtin_ctz does not take 32-bit arg");
255   Возвращает __builtin_ctz(x)
256   Ветка препроцессора — #elif defined(_MSC_VER) && !defined(__clang__)
257     Объявляет — unsigned long result = 0;
258     Вызывает _BitScanForward(&result, x)
259     Возвращает result
260     Ветка препроцессора — #else
261       Объявляет — int c = 31;
262       Обновляет x операцией &= с ~x + 1
263       Если (x & 0x0000FFFF)
263         Обновляет c операцией -= с 16
264       Если (x & 0x00FF00FF)
264         Обновляет c операцией -= с 8
265       Если (x & 0x0F0F0F0F)
265         Обновляет c операцией -= с 4
266       Если (x & 0x33333333)
266         Обновляет c операцией -= с 2
267       Если (x & 0x55555555)
267         Обновляет c операцией -= с 1
268       Возвращает c
```

<a id="sym-2030523"></a>

## absl::numeric_internal::CountTrailingZeroesNonzero64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/internal/bits.h, строка 273 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE ABSL_INTERNAL_CONSTEXPR_CTZ int absl::numeric_internal::CountTrailingZeroesNonzero64(uint64_t x)
```

AST · строки 273–302

```
274 Ветка препроцессора — #if ABSL_NUMERIC_INTERNAL_HAVE_BUILTIN_OR_GCC(__builtin_ctzll)
275   Операция — static_assert(sizeof(unsigned long long) == sizeof(x), // NOLINT(runtime/int) "__builtin_ctzll does not take 64-bit arg");
277   Возвращает __builtin_ctzll(x)
278   Ветка препроцессора — #elif defined(_MSC_VER) && !defined(__clang__) && \
280     Объявляет — unsigned long result = 0;
281     Вызывает _BitScanForward64(&result, x)
282     Возвращает result
283     Ветка препроцессора — #elif defined(_MSC_VER) && !defined(__clang__)
284       Объявляет — unsigned long result = 0;
285       Если (static_cast<uint32_t>(x) == 0)
286         Вызывает _BitScanForward(&result, static_cast<unsigned long>(x >> 32))
287         Возвращает result + 32
289       Вызывает _BitScanForward(&result, static_cast<unsigned long>(x))
290       Возвращает result
291       Ветка препроцессора — #else
292         Объявляет — int c = 63;
293         Обновляет x операцией &= с ~x + 1
294         Если (x & 0x00000000FFFFFFFF)
294           Обновляет c операцией -= с 32
295         Если (x & 0x0000FFFF0000FFFF)
295           Обновляет c операцией -= с 16
296         Если (x & 0x00FF00FF00FF00FF)
296           Обновляет c операцией -= с 8
297         Если (x & 0x0F0F0F0F0F0F0F0F)
297           Обновляет c операцией -= с 4
298         Если (x & 0x3333333333333333)
298           Обновляет c операцией -= с 2
299         Если (x & 0x5555555555555555)
299           Обновляет c операцией -= с 1
300         Возвращает c
```

<a id="sym-2030524"></a>

## absl::numeric_internal::CountTrailingZeroesNonzero16

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/internal/bits.h, строка 305 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE ABSL_INTERNAL_CONSTEXPR_CTZ int absl::numeric_internal::CountTrailingZeroesNonzero16(uint16_t x)
```

AST · строки 305–313

```
306 Ветка препроцессора — #if ABSL_HAVE_BUILTIN(__builtin_ctzs)
307   Операция — static_assert(sizeof(unsigned short) == sizeof(x), // NOLINT(runtime/int) "__builtin_ctzs does not take 16-bit arg");
309   Возвращает __builtin_ctzs(x)
310   Ветка препроцессора — #else
311     Возвращает CountTrailingZeroesNonzero32(x)
```

<a id="sym-2030525"></a>

## absl::numeric_internal::CountTrailingZeroes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/internal/bits.h, строка 317 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE ABSL_INTERNAL_CONSTEXPR_CTZ int absl::numeric_internal::CountTrailingZeroes(T x)
```

AST · строки 317–329

```
318 Операция — static_assert(std::is_unsigned<T>::value, "T must be unsigned");
319 Операция — static_assert(IsPowerOf2(std::numeric_limits<T>::digits), "T must have a power-of-2 size");
321 Операция — static_assert(sizeof(T) <= sizeof(uint64_t), "T too large");
322 Возвращает x == 0 ? std::numeric_limits<T>::digits : (sizeof(T) <= sizeof(uint16_t) ? CountTrailingZeroesNonzero16(static_cast<uint16_t>(x)) : (sizeof(T) <= sizeof(uint32_t) ? CountTrailingZeroesNonzero32( static_cast<uint32_t>(x)) : CountTrailingZeroesNonzero64(x)))
```

<a id="sym-2030526"></a>

## absl::numeric_internal::BitCeilPromotionHelper

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/internal/bits.h, строка 337 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE ABSL_INTERNAL_CONSTEXPR_CLZ typename std::enable_if<std::is_unsigned<T>::value,T>::type absl::numeric_internal::BitCeilPromotionHelper(T x,T promotion)
```

AST · строки 337–339

```
338 Возвращает (T{1} << (x + promotion)) >> promotion
```

<a id="sym-2030527"></a>

## absl::numeric_internal::BitCeilNonPowerOf2

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/internal/bits.h, строка 344 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE ABSL_INTERNAL_CONSTEXPR_CLZ typename std::enable_if<std::is_unsigned<T>::value,T>::type absl::numeric_internal::BitCeilNonPowerOf2(T x)
```

AST · строки 344–352

```
347 Возвращает BitCeilPromotionHelper( static_cast<T>(std::numeric_limits<T>::digits - CountLeadingZeroes(x)), T{sizeof(T) >= sizeof(unsigned) ? 0 : std::numeric_limits<unsigned>::digits - std::numeric_limits<T>::digits})
```

<a id="sym-2030528"></a>

## absl::numeric_internal::IsDoubleDouble

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/numeric/internal/representation.h, строка 28 · function

```
bool absl::numeric_internal::IsDoubleDouble()
```

AST · строки 28–49

```
47 Возвращает std::numeric_limits<long double>::digits == 2 * std::numeric_limits<double>::digits
```

<a id="sym-2030529"></a>

## absl::profiling_internal::ExponentialBiased::GetSkipCount

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/exponential_biased.h, строка 93 · prototype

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

<a id="sym-2030530"></a>

## absl::profiling_internal::ExponentialBiased::GetStride

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/exponential_biased.h, строка 99 · prototype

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

<a id="sym-2030531"></a>

## absl::profiling_internal::ExponentialBiased::NextRandom

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/exponential_biased.h, строка 104 · prototype

```
uint64_t absl::profiling_internal::ExponentialBiased::NextRandom(uint64_t rnd)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030533)

Комментарий исходника

```
Computes a random number in the range [0, 1<<(kPrngNumBits+1) - 1]

This is public to enable testing.
```

<a id="sym-2030532"></a>

## absl::profiling_internal::ExponentialBiased::Initialize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/exponential_biased.h, строка 107 · prototype

```
void absl::profiling_internal::ExponentialBiased::Initialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-2030533"></a>

## absl::profiling_internal::ExponentialBiased::NextRandom

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/exponential_biased.h, строка 117 · function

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

<a id="sym-2030534"></a>

## absl::profiling_internal::PeriodicSamplerBase::PeriodicSamplerBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/periodic_sampler.h, строка 39 · prototype

```
absl::profiling_internal::PeriodicSamplerBase::PeriodicSamplerBase()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2030535"></a>

## absl::profiling_internal::PeriodicSamplerBase::PeriodicSamplerBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/periodic_sampler.h, строка 40 · prototype

```
absl::profiling_internal::PeriodicSamplerBase::PeriodicSamplerBase(PeriodicSamplerBase &&)
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2030536"></a>

## absl::profiling_internal::PeriodicSamplerBase::PeriodicSamplerBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/periodic_sampler.h, строка 41 · prototype

```
absl::profiling_internal::PeriodicSamplerBase::PeriodicSamplerBase(const PeriodicSamplerBase &)
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2030537"></a>

## absl::profiling_internal::PeriodicSamplerBase::Sample

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/periodic_sampler.h, строка 47 · prototype

```
bool absl::profiling_internal::PeriodicSamplerBase::Sample()
```

[Разбор связанной реализации](symbols-2031.md#sym-2030544)

Комментарий исходника

```
Returns true roughly once every `period` calls. This is established by a
randomly picked `stride` that is counted down on each call to `Sample`.
This stride is picked such that the probability of `Sample()` returning
true is 1 in `period`.
```

<a id="sym-2030538"></a>

## absl::profiling_internal::PeriodicSamplerBase::SubtleMaybeSample

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/periodic_sampler.h, строка 98 · prototype

```
bool absl::profiling_internal::PeriodicSamplerBase::SubtleMaybeSample()
```

[Разбор связанной реализации](symbols-2031.md#sym-2030543)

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

<a id="sym-2030539"></a>

## absl::profiling_internal::PeriodicSamplerBase::SubtleConfirmSample

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/periodic_sampler.h, строка 99 · prototype

```
bool absl::profiling_internal::PeriodicSamplerBase::SubtleConfirmSample()
```

Реализация для этой записи пока не установлена.

<a id="sym-2030540"></a>

## absl::profiling_internal::PeriodicSamplerBase::~PeriodicSamplerBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/periodic_sampler.h, строка 105 · prototype

```
absl::profiling_internal::PeriodicSamplerBase::~PeriodicSamplerBase()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2030541"></a>

## absl::profiling_internal::PeriodicSamplerBase::GetExponentialBiased

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/periodic_sampler.h, строка 109 · prototype

```
int64_t absl::profiling_internal::PeriodicSamplerBase::GetExponentialBiased(int period)
```

Комментарий исходника

```
Returns the next stride for our sampler.
This function is virtual for testing purposes only.
```

<a id="sym-2030542"></a>

## absl::profiling_internal::PeriodicSamplerBase::period

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/periodic_sampler.h, строка 113 · prototype

```
int absl::profiling_internal::PeriodicSamplerBase::period() const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2030543"></a>

## absl::profiling_internal::PeriodicSamplerBase::SubtleMaybeSample

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/periodic_sampler.h, строка 155 · function

```
bool absl::profiling_internal::PeriodicSamplerBase::SubtleMaybeSample()
```

AST · строки 155–161

```
157 Если (ABSL_PREDICT_TRUE(static_cast<int64_t>(++stride_) < 0))
158   Возвращает false
160 Возвращает true
```

<a id="sym-2030544"></a>

## absl::profiling_internal::PeriodicSamplerBase::Sample

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/periodic_sampler.h, строка 163 · function

```
bool absl::profiling_internal::PeriodicSamplerBase::Sample()
```

AST · строки 163–166

```
164 Возвращает ABSL_PREDICT_FALSE(SubtleMaybeSample()) ? SubtleConfirmSample() : false
```

<a id="sym-2030545"></a>

## absl::profiling_internal::PeriodicSampler::~PeriodicSampler

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/periodic_sampler.h, строка 186 · prototype

```
absl::profiling_internal::PeriodicSampler::~PeriodicSampler()
```

Явное объявление · строки 186–186

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2030546"></a>

## absl::profiling_internal::PeriodicSampler::period

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/periodic_sampler.h, строка 188 · function

```
int absl::profiling_internal::PeriodicSampler::period() const
```

Возвращает результат period_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–190

```
189 Возвращает period_.load(std::memory_order_relaxed)
```

<a id="sym-2030547"></a>

## absl::profiling_internal::PeriodicSampler::SetGlobalPeriod

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/periodic_sampler.h, строка 196 · function

```
void absl::profiling_internal::PeriodicSampler::SetGlobalPeriod(int period)
```

Передаёт управление period_.store с аргументами period, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 196–198

```
197 Вызывает period_.store(period, std::memory_order_relaxed)
```

<a id="sym-2030548"></a>

## absl::profiling_internal::PeriodicSampler::period_

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/periodic_sampler.h, строка 205 · prototype

```
std::atomic<int> absl::profiling_internal::PeriodicSampler::period_(default_period)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030549"></a>

## absl::profiling_internal::Sample::ABSL_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/sample_recorder.h, строка 48 · prototype

```
T * dead absl::profiling_internal::Sample::ABSL_GUARDED_BY(init_mu)
```

[Одноимённые определения макроса](macros.md#macro-7)

<a id="sym-2030550"></a>

## absl::profiling_internal::SampleRecorder::SampleRecorder

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/sample_recorder.h, строка 59 · prototype

```
absl::profiling_internal::SampleRecorder::SampleRecorder()
```

[Разбор связанной реализации](symbols-2031.md#sym-2030562)

<a id="sym-2030551"></a>

## absl::profiling_internal::SampleRecorder::~SampleRecorder

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/sample_recorder.h, строка 60 · prototype

```
absl::profiling_internal::SampleRecorder::~SampleRecorder()
```

[Разбор связанной реализации](symbols-2031.md#sym-2030563)

<a id="sym-2030552"></a>

## absl::profiling_internal::SampleRecorder::Register

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/sample_recorder.h, строка 64 · prototype

```
T * absl::profiling_internal::SampleRecorder::Register(Targs &&...args)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030567)

Комментарий исходника

```
Registers for sampling.  Returns an opaque registration info.
```

<a id="sym-2030553"></a>

## absl::profiling_internal::SampleRecorder::Unregister

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/sample_recorder.h, строка 67 · prototype

```
void absl::profiling_internal::SampleRecorder::Unregister(T * sample)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030568)

Комментарий исходника

```
Unregisters the sample.
```

<a id="sym-2030554"></a>

## absl::profiling_internal::SampleRecorder::SetDisposeCallback

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/sample_recorder.h, строка 74 · prototype

```
DisposeCallback absl::profiling_internal::SampleRecorder::SetDisposeCallback(DisposeCallback f)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030561)

<a id="sym-2030555"></a>

## absl::profiling_internal::SampleRecorder::Iterate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/sample_recorder.h, строка 78 · prototype

```
int64_t absl::profiling_internal::SampleRecorder::Iterate(const std::function<void (const T & stack)> & f)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030569)

Комментарий исходника

```
Iterates over all the registered `StackInfo`s.  Returning the number of
samples that have been dropped.
```

<a id="sym-2030556"></a>

## absl::profiling_internal::SampleRecorder::GetMaxSamples

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/sample_recorder.h, строка 80 · prototype

```
size_t absl::profiling_internal::SampleRecorder::GetMaxSamples() const
```

[Разбор связанной реализации](symbols-2031.md#sym-2030571)

<a id="sym-2030557"></a>

## absl::profiling_internal::SampleRecorder::SetMaxSamples

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/sample_recorder.h, строка 81 · prototype

```
void absl::profiling_internal::SampleRecorder::SetMaxSamples(size_t max)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030570)

<a id="sym-2030558"></a>

## absl::profiling_internal::SampleRecorder::PushNew

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/sample_recorder.h, строка 84 · prototype

```
void absl::profiling_internal::SampleRecorder::PushNew(T * sample)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030564)

<a id="sym-2030559"></a>

## absl::profiling_internal::SampleRecorder::PushDead

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/sample_recorder.h, строка 85 · prototype

```
void absl::profiling_internal::SampleRecorder::PushDead(T * sample)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030565)

<a id="sym-2030560"></a>

## absl::profiling_internal::SampleRecorder::PopDead

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/sample_recorder.h, строка 87 · prototype

```
T * absl::profiling_internal::SampleRecorder::PopDead(Targs...args)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030566)

<a id="sym-2030561"></a>

## absl::profiling_internal::SampleRecorder::SetDisposeCallback

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/sample_recorder.h, строка 126 · function

```
SampleRecorder<T>::DisposeCallback absl::profiling_internal::SampleRecorder::SetDisposeCallback(DisposeCallback f)
```

Возвращает результат dispose_.exchange с аргументами f, std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–128

```
127 Возвращает dispose_.exchange(f, std::memory_order_relaxed)
```

<a id="sym-2030562"></a>

## absl::profiling_internal::SampleRecorder::SampleRecorder

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/sample_recorder.h, строка 131 · function

```
absl::profiling_internal::SampleRecorder::SampleRecorder()
```

AST · строки 131–135

```
132 Инициализирует — : dropped_samples_(0), size_estimate_(0), all_(nullptr), dispose_(nullptr)
133 Объявляет — absl::MutexLock l(&graveyard_.init_mu);
134 Записывает в graveyard_.dead значение &graveyard_
```

<a id="sym-2030563"></a>

## absl::profiling_internal::SampleRecorder::~SampleRecorder

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/sample_recorder.h, строка 138 · function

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

<a id="sym-2030564"></a>

## absl::profiling_internal::SampleRecorder::PushNew

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/sample_recorder.h, строка 148 · function

```
void absl::profiling_internal::SampleRecorder::PushNew(T * sample)
```

AST · строки 148–154

```
149 Записывает в sample->next значение all_.load(std::memory_order_relaxed)
150 Цикл с условием — while (!all_.compare_exchange_weak(sample->next, sample, std::memory_order_release, std::memory_order_relaxed))
```

<a id="sym-2030565"></a>

## absl::profiling_internal::SampleRecorder::PushDead

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/sample_recorder.h, строка 157 · function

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

<a id="sym-2030566"></a>

## absl::profiling_internal::SampleRecorder::PopDead

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/sample_recorder.h, строка 170 · function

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

<a id="sym-2030567"></a>

## absl::profiling_internal::SampleRecorder::Register

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/sample_recorder.h, строка 188 · function

```
T * absl::profiling_internal::SampleRecorder::Register(Targs &&...args)
```

AST · строки 188–208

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
202   Вызывает sample->PrepareForSampling(std::forward<Targs>(args)...)
204   Вызывает PushNew(sample)
207 Возвращает sample
```

<a id="sym-2030568"></a>

## absl::profiling_internal::SampleRecorder::Unregister

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/sample_recorder.h, строка 211 · function

```
void absl::profiling_internal::SampleRecorder::Unregister(T * sample)
```

AST · строки 211–214

```
212 Вызывает PushDead(sample)
213 Вызывает size_estimate_.fetch_sub(1, std::memory_order_relaxed)
```

<a id="sym-2030569"></a>

## absl::profiling_internal::SampleRecorder::Iterate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/sample_recorder.h, строка 217 · function

```
int64_t absl::profiling_internal::SampleRecorder::Iterate(const std::function<void (const T & stack)> & f)
```

AST · строки 217–229

```
219 Объявляет — T* s = all_.load(std::memory_order_acquire);
220 Цикл с условием — while (s != nullptr)
221   Объявляет — absl::MutexLock l(&s->init_mu);
222   Если (s->dead == nullptr)
223     Вызывает f(*s)
225   Записывает в s значение s->next
228 Возвращает dropped_samples_.load(std::memory_order_relaxed)
```

<a id="sym-2030570"></a>

## absl::profiling_internal::SampleRecorder::SetMaxSamples

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/sample_recorder.h, строка 232 · function

```
void absl::profiling_internal::SampleRecorder::SetMaxSamples(size_t max)
```

Передаёт управление max_samples_.store с аргументами max, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 232–234

```
233 Вызывает max_samples_.store(max, std::memory_order_release)
```

<a id="sym-2030571"></a>

## absl::profiling_internal::SampleRecorder::GetMaxSamples

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/profiling/internal/sample_recorder.h, строка 237 · function

```
size_t absl::profiling_internal::SampleRecorder::GetMaxSamples() const
```

Возвращает результат max_samples_.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–239

```
238 Возвращает max_samples_.load(std::memory_order_acquire)
```

<a id="sym-2030572"></a>

## absl::bernoulli_distribution::param_type::param_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bernoulli_distribution.h, строка 43 · function

```
absl::bernoulli_distribution::param_type::param_type(double p=0.5)
```

AST · строки 43–45

```
43 Инициализирует — : prob_(p)
44 Вызывает assert(p >= 0.0 && p <= 1.0)
```

<a id="sym-2030573"></a>

## absl::bernoulli_distribution::param_type::p

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bernoulli_distribution.h, строка 47 · function

```
double absl::bernoulli_distribution::param_type::p() const
```

AST · строки 47–47

```
47 Возвращает prob_
```

<a id="sym-2030574"></a>

## absl::bernoulli_distribution::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bernoulli_distribution.h, строка 49 · function

```
bool absl::bernoulli_distribution::operator ==(const param_type & p1,const param_type & p2)
```

AST · строки 49–51

```
50 Возвращает p1.p() == p2.p()
```

<a id="sym-2030575"></a>

## absl::bernoulli_distribution::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bernoulli_distribution.h, строка 52 · function

```
bool absl::bernoulli_distribution::operator !=(const param_type & p1,const param_type & p2)
```

AST · строки 52–54

```
53 Возвращает p1.p() != p2.p()
```

<a id="sym-2030576"></a>

## absl::bernoulli_distribution::bernoulli_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bernoulli_distribution.h, строка 60 · function

```
absl::bernoulli_distribution::bernoulli_distribution()
```

AST · строки 60–60

```
60 Инициализирует — : bernoulli_distribution(0.5)
60 Пустое тело функции.
```

<a id="sym-2030577"></a>

## absl::bernoulli_distribution::bernoulli_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bernoulli_distribution.h, строка 62 · function

```
absl::bernoulli_distribution::bernoulli_distribution(double p)
```

AST · строки 62–62

```
62 Инициализирует — : param_(p)
62 Пустое тело функции.
```

<a id="sym-2030578"></a>

## absl::bernoulli_distribution::bernoulli_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bernoulli_distribution.h, строка 64 · function

```
absl::bernoulli_distribution::bernoulli_distribution(param_type p)
```

AST · строки 64–64

```
64 Инициализирует — : param_(p)
64 Пустое тело функции.
```

<a id="sym-2030579"></a>

## absl::bernoulli_distribution::reset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bernoulli_distribution.h, строка 67 · function

```
void absl::bernoulli_distribution::reset()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-2030580"></a>

## absl::bernoulli_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bernoulli_distribution.h, строка 70 · function

```
bool absl::bernoulli_distribution::operator ()(URBG & g)
```

AST · строки 70–72

```
71 Возвращает Generate(param_.p(), g)
```

<a id="sym-2030581"></a>

## absl::bernoulli_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bernoulli_distribution.h, строка 75 · function

```
bool absl::bernoulli_distribution::operator ()(URBG & g,const param_type & param)
```

AST · строки 75–78

```
77 Возвращает Generate(param.p(), g)
```

<a id="sym-2030582"></a>

## absl::bernoulli_distribution::param

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bernoulli_distribution.h, строка 80 · function

```
param_type absl::bernoulli_distribution::param() const
```

AST · строки 80–80

```
80 Возвращает param_
```

<a id="sym-2030583"></a>

## absl::bernoulli_distribution::param

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bernoulli_distribution.h, строка 81 · function

```
void absl::bernoulli_distribution::param(const param_type & param)
```

Выполняет присваивание param_ из param. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–81

```
81 Записывает в param_ значение param
```

<a id="sym-2030584"></a>

## absl::bernoulli_distribution::p

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bernoulli_distribution.h, строка 83 · function

```
double absl::bernoulli_distribution::p() const
```

Возвращает результат param_.p без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает param_.p()
```

<a id="sym-2030585"></a>

## absl::bernoulli_distribution::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bernoulli_distribution.h, строка 85 · function

```
absl::bernoulli_distribution::result_type(min)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–85

```
85 Возвращает false
```

<a id="sym-2030586"></a>

## absl::bernoulli_distribution::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bernoulli_distribution.h, строка 86 · function

```
absl::bernoulli_distribution::result_type(max)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–86

```
86 Возвращает true
```

<a id="sym-2030587"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bernoulli_distribution.h, строка 88 · function

```
bool absl::operator ==(const bernoulli_distribution & d1,const bernoulli_distribution & d2)
```

Результат определяет оператор == для левого операнда d1.param_ и правого операнда d2.param_.

AST · строки 88–91

```
90 Возвращает d1.param_ == d2.param_
```

<a id="sym-2030588"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bernoulli_distribution.h, строка 93 · function

```
bool absl::operator !=(const bernoulli_distribution & d1,const bernoulli_distribution & d2)
```

Результат определяет оператор != для левого операнда d1.param_ и правого операнда d2.param_.

AST · строки 93–96

```
95 Возвращает d1.param_ != d2.param_
```

<a id="sym-2030589"></a>

## absl::bernoulli_distribution::Generate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bernoulli_distribution.h, строка 102 · prototype

```
bool absl::bernoulli_distribution::Generate(double p,URBG & g)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030592)

<a id="sym-2030590"></a>

## absl::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bernoulli_distribution.h, строка 108 · function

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

<a id="sym-2030591"></a>

## absl::operator >>

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bernoulli_distribution.h, строка 118 · function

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

<a id="sym-2030592"></a>

## absl::bernoulli_distribution::Generate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bernoulli_distribution.h, строка 130 · function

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

<a id="sym-2030593"></a>

## absl::beta_distribution::param_type::param_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 57 · function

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

<a id="sym-2030594"></a>

## absl::beta_distribution::param_type::alpha

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 120 · function

```
result_type absl::beta_distribution::param_type::alpha() const
```

AST · строки 120–120

```
120 Возвращает alpha_
```

<a id="sym-2030595"></a>

## absl::beta_distribution::param_type::beta

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 121 · function

```
result_type absl::beta_distribution::param_type::beta() const
```

AST · строки 121–121

```
121 Возвращает beta_
```

<a id="sym-2030596"></a>

## absl::beta_distribution::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 123 · function

```
bool absl::beta_distribution::operator ==(const param_type & a,const param_type & b)
```

AST · строки 123–125

```
124 Возвращает a.alpha_ == b.alpha_ && a.beta_ == b.beta_
```

<a id="sym-2030597"></a>

## absl::beta_distribution::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 127 · function

```
bool absl::beta_distribution::operator !=(const param_type & a,const param_type & b)
```

AST · строки 127–129

```
128 Возвращает !(a == b)
```

<a id="sym-2030598"></a>

## absl::beta_distribution::param_type::ThresholdForSmallA

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 145 · function

```
ABSL_RANDOM_INTERNAL_LOG_EXP_CONSTEXPR result_type absl::beta_distribution::param_type::ThresholdForSmallA()
```

AST · строки 145–148

```
146 Возвращает result_type(1) / std::log((std::numeric_limits<result_type>::max)())
```

<a id="sym-2030599"></a>

## absl::beta_distribution::param_type::ThresholdForLargeA

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 152 · function

```
ABSL_RANDOM_INTERNAL_LOG_EXP_CONSTEXPR result_type absl::beta_distribution::param_type::ThresholdForLargeA()
```

AST · строки 152–157

```
153 Возвращает std::exp( std::log((std::numeric_limits<result_type>::max)()) - std::log(std::log((std::numeric_limits<result_type>::max)())) - ThresholdPadding())
```

<a id="sym-2030600"></a>

## absl::beta_distribution::param_type::ThresholdPadding

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 163 · function

```
result_type absl::beta_distribution::param_type::ThresholdPadding()
```

AST · строки 163–163

```
163 Возвращает 0
```

<a id="sym-2030601"></a>

## absl::beta_distribution::beta_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 202 · function

```
absl::beta_distribution::beta_distribution()
```

AST · строки 202–202

```
202 Инициализирует — : beta_distribution(1)
202 Пустое тело функции.
```

<a id="sym-2030602"></a>

## absl::beta_distribution::beta_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 204 · function

```
absl::beta_distribution::beta_distribution(result_type alpha,result_type beta=1)
```

AST · строки 204–205

```
205 Инициализирует — : param_(alpha, beta)
205 Пустое тело функции.
```

<a id="sym-2030603"></a>

## absl::beta_distribution::beta_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 207 · function

```
absl::beta_distribution::beta_distribution(const param_type & p)
```

AST · строки 207–207

```
207 Инициализирует — : param_(p)
207 Пустое тело функции.
```

<a id="sym-2030604"></a>

## absl::beta_distribution::reset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 209 · function

```
void absl::beta_distribution::reset()
```

AST · строки 209–209

```
209 Пустое тело функции.
```

<a id="sym-2030605"></a>

## absl::beta_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 213 · function

```
result_type absl::beta_distribution::operator ()(URBG & g)
```

AST · строки 213–215

```
214 Возвращает (*this)(g, param_)
```

<a id="sym-2030606"></a>

## absl::beta_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 218 · prototype

```
result_type absl::beta_distribution::operator ()(URBG & g,const param_type & p)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030621)

<a id="sym-2030607"></a>

## absl::beta_distribution::param

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 221 · function

```
param_type absl::beta_distribution::param() const
```

AST · строки 221–221

```
221 Возвращает param_
```

<a id="sym-2030608"></a>

## absl::beta_distribution::param

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 222 · function

```
void absl::beta_distribution::param(const param_type & p)
```

Выполняет присваивание param_ из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 222–222

```
222 Записывает в param_ значение p
```

<a id="sym-2030609"></a>

## absl::beta_distribution::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 224 · function

```
absl::beta_distribution::result_type(min)
```

AST · строки 224–224

```
224 Возвращает 0
```

<a id="sym-2030610"></a>

## absl::beta_distribution::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 225 · function

```
absl::beta_distribution::result_type(max)
```

AST · строки 225–225

```
225 Возвращает 1
```

<a id="sym-2030611"></a>

## absl::beta_distribution::alpha

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 227 · function

```
result_type absl::beta_distribution::alpha() const
```

Возвращает результат param_.alpha без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–227

```
227 Возвращает param_.alpha()
```

<a id="sym-2030612"></a>

## absl::beta_distribution::beta

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 228 · function

```
result_type absl::beta_distribution::beta() const
```

Возвращает результат param_.beta без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает param_.beta()
```

<a id="sym-2030613"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 230 · function

```
bool absl::operator ==(const beta_distribution & a,const beta_distribution & b)
```

Результат определяет оператор == для левого операнда a.param_ и правого операнда b.param_.

AST · строки 230–233

```
232 Возвращает a.param_ == b.param_
```

<a id="sym-2030614"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 234 · function

```
bool absl::operator !=(const beta_distribution & a,const beta_distribution & b)
```

Результат определяет оператор != для левого операнда a.param_ и правого операнда b.param_.

AST · строки 234–237

```
236 Возвращает a.param_ != b.param_
```

<a id="sym-2030615"></a>

## absl::beta_distribution::AlgorithmJoehnk

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 241 · prototype

```
result_type absl::beta_distribution::AlgorithmJoehnk(URBG & g,const param_type & p)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030619)

<a id="sym-2030616"></a>

## absl::beta_distribution::AlgorithmCheng

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 245 · prototype

```
result_type absl::beta_distribution::AlgorithmCheng(URBG & g,const param_type & p)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030620)

<a id="sym-2030617"></a>

## absl::beta_distribution::DegenerateCase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 249 · function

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

<a id="sym-2030618"></a>

## absl::beta_distribution::param_type::ThresholdPadding

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 269 · function

```
long double absl::beta_distribution::param_type::ThresholdPadding()
```

Границы Ctags · строки 269–271

```
270 Возвращает 10
```

<a id="sym-2030619"></a>

## absl::beta_distribution::AlgorithmJoehnk

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 277 · function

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

<a id="sym-2030620"></a>

## absl::beta_distribution::AlgorithmCheng

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 335 · function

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

<a id="sym-2030621"></a>

## absl::beta_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 382 · function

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

<a id="sym-2030622"></a>

## absl::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 397 · function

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

<a id="sym-2030623"></a>

## absl::operator >>

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/beta_distribution.h, строка 407 · function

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

<a id="sym-2030624"></a>

## absl::BitGenRef::BitGenRef

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bit_gen_ref.h, строка 108 · prototype

```
absl::BitGenRef::BitGenRef(const BitGenRef &)
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2030625"></a>

## absl::BitGenRef::BitGenRef

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bit_gen_ref.h, строка 109 · prototype

```
absl::BitGenRef::BitGenRef(BitGenRef &&)
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2030626"></a>

## absl::BitGenRef::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bit_gen_ref.h, строка 110 · prototype

```
BitGenRef & absl::BitGenRef::operator =(const BitGenRef &)
```

Явное объявление · строки 110–110

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2030627"></a>

## absl::BitGenRef::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bit_gen_ref.h, строка 111 · prototype

```
BitGenRef & absl::BitGenRef::operator =(BitGenRef &&)
```

Явное объявление · строки 111–111

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2030628"></a>

## absl::BitGenRef::BitGenRef

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bit_gen_ref.h, строка 117 · function

```
absl::BitGenRef::BitGenRef(URBG & gen)
```

AST · строки 117–120

```
118 Инициализирует — : t_erased_gen_ptr_(reinterpret_cast<uintptr_t>(&gen)), mock_call_(NotAMock), generate_impl_fn_(ImplFn<URBG>)
120 Пустое тело функции.
```

<a id="sym-2030629"></a>

## absl::BitGenRef::BitGenRef

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bit_gen_ref.h, строка 126 · function

```
absl::BitGenRef::BitGenRef(URBG & gen)
```

AST · строки 126–129

```
127 Инициализирует — : t_erased_gen_ptr_(reinterpret_cast<uintptr_t>(&gen)), mock_call_(&MockCall<URBG>), generate_impl_fn_(ImplFn<URBG>)
129 Пустое тело функции.
```

<a id="sym-2030630"></a>

## absl::BitGenRef::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bit_gen_ref.h, строка 133 · function

```
absl::BitGenRef::result_type(min)
```

AST · строки 133–135

```
134 Возвращает (std::numeric_limits<result_type>::min)()
```

<a id="sym-2030631"></a>

## absl::BitGenRef::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bit_gen_ref.h, строка 137 · function

```
absl::BitGenRef::result_type(max)
```

AST · строки 137–139

```
138 Возвращает (std::numeric_limits<result_type>::max)()
```

<a id="sym-2030632"></a>

## absl::BitGenRef::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bit_gen_ref.h, строка 141 · function

```
result_type absl::BitGenRef::operator ()()
```

Возвращает результат generate_impl_fn_ с аргументами t_erased_gen_ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает generate_impl_fn_(t_erased_gen_ptr_)
```

<a id="sym-2030633"></a>

## absl::BitGenRef::ImplFn

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bit_gen_ref.h, строка 149 · function

```
result_type absl::BitGenRef::ImplFn(uintptr_t ptr)
```

AST · строки 149–154

```
152 Объявляет — absl::random_internal::FastUniformBits<result_type> fast_uniform_bits;
153 Возвращает fast_uniform_bits(*reinterpret_cast<URBG*>(ptr))
```

<a id="sym-2030634"></a>

## absl::BitGenRef::MockCall

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bit_gen_ref.h, строка 158 · function

```
bool absl::BitGenRef::MockCall(uintptr_t gen_ptr,base_internal::FastTypeIdType type,void * result,void * arg_tuple)
```

AST · строки 158–162

```
160 Возвращает reinterpret_cast<URBG*>(gen_ptr)->InvokeMock(type, result, arg_tuple)
```

<a id="sym-2030635"></a>

## absl::BitGenRef::NotAMock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bit_gen_ref.h, строка 163 · function

```
bool absl::BitGenRef::NotAMock(uintptr_t,base_internal::FastTypeIdType,void *,void *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 163–165

```
164 Возвращает false
```

<a id="sym-2030636"></a>

## absl::BitGenRef::InvokeMock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/bit_gen_ref.h, строка 167 · function

```
bool absl::BitGenRef::InvokeMock(base_internal::FastTypeIdType type,void * args_tuple,void * result)
```

AST · строки 167–171

```
169 Если (mock_call_ == NotAMock)
169   Возвращает false
170 Возвращает mock_call_(t_erased_gen_ptr_, type, args_tuple, result)
```

<a id="sym-2030637"></a>

## absl::discrete_distribution::param_type::param_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 60 · function

```
absl::discrete_distribution::param_type::param_type()
```

Передаёт управление init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–60

```
60 Вызывает init()
```

<a id="sym-2030638"></a>

## absl::discrete_distribution::param_type::param_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 63 · function

```
absl::discrete_distribution::param_type::param_type(InputIterator begin,InputIterator end)
```

AST · строки 63–66

```
64 Инициализирует — : p_(begin, end)
65 Вызывает init()
```

<a id="sym-2030639"></a>

## absl::discrete_distribution::param_type::param_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 68 · function

```
absl::discrete_distribution::param_type::param_type(std::initializer_list<double> weights)
```

AST · строки 68–70

```
68 Инициализирует — : p_(weights)
69 Вызывает init()
```

<a id="sym-2030640"></a>

## absl::discrete_distribution::param_type::param_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 73 · function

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

<a id="sym-2030641"></a>

## absl::discrete_distribution::param_type::probabilities

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 87 · function

```
const std::vector<double> & absl::discrete_distribution::param_type::probabilities() const
```

Границы Ctags · строки 87–87

```
87 Возвращает p_
```

<a id="sym-2030642"></a>

## absl::discrete_distribution::param_type::n

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 88 · function

```
size_t absl::discrete_distribution::param_type::n() const
```

AST · строки 88–88

```
88 Возвращает p_.size() - 1
```

<a id="sym-2030643"></a>

## absl::discrete_distribution::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 90 · function

```
bool absl::discrete_distribution::operator ==(const param_type & a,const param_type & b)
```

AST · строки 90–92

```
91 Возвращает a.probabilities() == b.probabilities()
```

<a id="sym-2030644"></a>

## absl::discrete_distribution::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 94 · function

```
bool absl::discrete_distribution::operator !=(const param_type & a,const param_type & b)
```

AST · строки 94–96

```
95 Возвращает !(a == b)
```

<a id="sym-2030645"></a>

## absl::discrete_distribution::param_type::init

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 101 · prototype

```
void absl::discrete_distribution::param_type::init()
```

[Разбор связанной реализации](symbols-2031.md#sym-2030662)

<a id="sym-2030646"></a>

## absl::discrete_distribution::discrete_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 111 · function

```
absl::discrete_distribution::discrete_distribution()
```

AST · строки 111–111

```
111 Инициализирует — : param_()
111 Пустое тело функции.
```

<a id="sym-2030647"></a>

## absl::discrete_distribution::discrete_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 113 · function

```
absl::discrete_distribution::discrete_distribution(const param_type & p)
```

AST · строки 113–113

```
113 Инициализирует — : param_(p)
113 Пустое тело функции.
```

<a id="sym-2030648"></a>

## absl::discrete_distribution::discrete_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 116 · function

```
absl::discrete_distribution::discrete_distribution(InputIterator begin,InputIterator end)
```

AST · строки 116–117

```
117 Инициализирует — : param_(begin, end)
117 Пустое тело функции.
```

<a id="sym-2030649"></a>

## absl::discrete_distribution::discrete_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 119 · function

```
absl::discrete_distribution::discrete_distribution(std::initializer_list<double> weights)
```

AST · строки 119–120

```
120 Инициализирует — : param_(weights)
120 Пустое тело функции.
```

<a id="sym-2030650"></a>

## absl::discrete_distribution::discrete_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 123 · function

```
absl::discrete_distribution::discrete_distribution(size_t nw,double xmin,double xmax,UnaryOperation fw)
```

AST · строки 123–125

```
125 Инициализирует — : param_(nw, xmin, xmax, std::move(fw))
125 Пустое тело функции.
```

<a id="sym-2030651"></a>

## absl::discrete_distribution::reset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 127 · function

```
void absl::discrete_distribution::reset()
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-2030652"></a>

## absl::discrete_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 131 · function

```
result_type absl::discrete_distribution::operator ()(URBG & g)
```

AST · строки 131–133

```
132 Возвращает (*this)(g, param_)
```

<a id="sym-2030653"></a>

## absl::discrete_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 136 · prototype

```
result_type absl::discrete_distribution::operator ()(URBG & g,const param_type & p)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030663)

<a id="sym-2030654"></a>

## absl::discrete_distribution::param

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 139 · function

```
const param_type & absl::discrete_distribution::param() const
```

Границы Ctags · строки 139–139

```
139 Возвращает param_
```

<a id="sym-2030655"></a>

## absl::discrete_distribution::param

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 140 · function

```
void absl::discrete_distribution::param(const param_type & p)
```

Выполняет присваивание param_ из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–140

```
140 Записывает в param_ значение p
```

<a id="sym-2030656"></a>

## absl::discrete_distribution::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 142 · function

```
absl::discrete_distribution::result_type(min)
```

AST · строки 142–142

```
142 Возвращает 0
```

<a id="sym-2030657"></a>

## absl::discrete_distribution::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 143 · function

```
absl::discrete_distribution::result_type(max)
```

AST · строки 143–145

```
144 Возвращает static_cast<result_type>(param_.n())
```

<a id="sym-2030658"></a>

## absl::discrete_distribution::probabilities

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 149 · function

```
const std::vector<double> & absl::discrete_distribution::probabilities() const
```

Возвращает результат param_.probabilities без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 149–151

```
150 Возвращает param_.probabilities()
```

<a id="sym-2030659"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 153 · function

```
bool absl::operator ==(const discrete_distribution & a,const discrete_distribution & b)
```

Результат определяет оператор == для левого операнда a.param_ и правого операнда b.param_.

AST · строки 153–156

```
155 Возвращает a.param_ == b.param_
```

<a id="sym-2030660"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 157 · function

```
bool absl::operator !=(const discrete_distribution & a,const discrete_distribution & b)
```

Результат определяет оператор != для левого операнда a.param_ и правого операнда b.param_.

AST · строки 157–160

```
159 Возвращает a.param_ != b.param_
```

<a id="sym-2030661"></a>

## absl::random_internal::InitDiscreteDistribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 177 · prototype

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

<a id="sym-2030662"></a>

## absl::discrete_distribution::param_type::init

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 183 · function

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

<a id="sym-2030663"></a>

## absl::discrete_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 196 · function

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

<a id="sym-2030664"></a>

## absl::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 206 · function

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

<a id="sym-2030665"></a>

## absl::operator >>

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/discrete_distribution.h, строка 221 · function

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

<a id="sym-2030666"></a>

## absl::Uniform

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/distributions.h, строка 123 · function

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

<a id="sym-2030667"></a>

## absl::Uniform

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/distributions.h, строка 143 · function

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

<a id="sym-2030668"></a>

## absl::Uniform

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/distributions.h, строка 166 · function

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

<a id="sym-2030669"></a>

## absl::Uniform

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/distributions.h, строка 190 · function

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

<a id="sym-2030670"></a>

## absl::Uniform

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/distributions.h, строка 212 · function

```
absl::enable_if_t<!std::is_signed<R>::value,R> absl::Uniform(URBG && urbg)
```

AST · строки 212–218

```
213 Операция — using gen_t = absl::decay_t<URBG>;
214 Операция — using distribution_t = random_internal::UniformDistributionWrapper<R>;
216 Возвращает random_internal::DistributionCaller<gen_t>::template Call< distribution_t>(&urbg)
```

<a id="sym-2030671"></a>

## absl::Bernoulli

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/distributions.h, строка 241 · function

```
bool absl::Bernoulli(URBG && urbg,double p)
```

AST · строки 241–248

```
243 Операция — using gen_t = absl::decay_t<URBG>;
244 Операция — using distribution_t = absl::bernoulli_distribution;
246 Возвращает random_internal::DistributionCaller<gen_t>::template Call< distribution_t>(&urbg, p)
```

<a id="sym-2030672"></a>

## absl::Beta

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/distributions.h, строка 268 · function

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

<a id="sym-2030673"></a>

## absl::Exponential

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/distributions.h, строка 300 · function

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

<a id="sym-2030674"></a>

## absl::Gaussian

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/distributions.h, строка 331 · function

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

<a id="sym-2030675"></a>

## absl::LogUniform

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/distributions.h, строка 374 · function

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

<a id="sym-2030676"></a>

## absl::Poisson

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/distributions.h, строка 404 · function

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

<a id="sym-2030677"></a>

## absl::Zipf

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/distributions.h, строка 435 · function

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

<a id="sym-2030678"></a>

## absl::exponential_distribution::param_type::param_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/exponential_distribution.h, строка 44 · function

```
absl::exponential_distribution::param_type::param_type(result_type lambda=1)
```

AST · строки 44–47

```
44 Инициализирует — : lambda_(lambda)
45 Вызывает assert(lambda > 0)
46 Записывает в neg_inv_lambda_ значение -result_type(1) / lambda_
```

<a id="sym-2030679"></a>

## absl::exponential_distribution::param_type::lambda

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/exponential_distribution.h, строка 49 · function

```
result_type absl::exponential_distribution::param_type::lambda() const
```

AST · строки 49–49

```
49 Возвращает lambda_
```

<a id="sym-2030680"></a>

## absl::exponential_distribution::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/exponential_distribution.h, строка 51 · function

```
bool absl::exponential_distribution::operator ==(const param_type & a,const param_type & b)
```

Результат определяет оператор == для левого операнда a.lambda_ и правого операнда b.lambda_.

AST · строки 51–53

```
52 Возвращает a.lambda_ == b.lambda_
```

<a id="sym-2030681"></a>

## absl::exponential_distribution::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/exponential_distribution.h, строка 55 · function

```
bool absl::exponential_distribution::operator !=(const param_type & a,const param_type & b)
```

AST · строки 55–57

```
56 Возвращает !(a == b)
```

<a id="sym-2030682"></a>

## absl::exponential_distribution::exponential_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/exponential_distribution.h, строка 71 · function

```
absl::exponential_distribution::exponential_distribution()
```

AST · строки 71–71

```
71 Инициализирует — : exponential_distribution(1)
71 Пустое тело функции.
```

<a id="sym-2030683"></a>

## absl::exponential_distribution::exponential_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/exponential_distribution.h, строка 73 · function

```
absl::exponential_distribution::exponential_distribution(result_type lambda)
```

AST · строки 73–73

```
73 Инициализирует — : param_(lambda)
73 Пустое тело функции.
```

<a id="sym-2030684"></a>

## absl::exponential_distribution::exponential_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/exponential_distribution.h, строка 75 · function

```
absl::exponential_distribution::exponential_distribution(const param_type & p)
```

AST · строки 75–75

```
75 Инициализирует — : param_(p)
75 Пустое тело функции.
```

<a id="sym-2030685"></a>

## absl::exponential_distribution::reset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/exponential_distribution.h, строка 77 · function

```
void absl::exponential_distribution::reset()
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-2030686"></a>

## absl::exponential_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/exponential_distribution.h, строка 81 · function

```
result_type absl::exponential_distribution::operator ()(URBG & g)
```

AST · строки 81–83

```
82 Возвращает (*this)(g, param_)
```

<a id="sym-2030687"></a>

## absl::exponential_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/exponential_distribution.h, строка 86 · prototype

```
result_type absl::exponential_distribution::operator ()(URBG & g,const param_type & p)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030695)

<a id="sym-2030688"></a>

## absl::exponential_distribution::param

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/exponential_distribution.h, строка 89 · function

```
param_type absl::exponential_distribution::param() const
```

AST · строки 89–89

```
89 Возвращает param_
```

<a id="sym-2030689"></a>

## absl::exponential_distribution::param

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/exponential_distribution.h, строка 90 · function

```
void absl::exponential_distribution::param(const param_type & p)
```

Выполняет присваивание param_ из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–90

```
90 Записывает в param_ значение p
```

<a id="sym-2030690"></a>

## absl::exponential_distribution::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/exponential_distribution.h, строка 92 · function

```
absl::exponential_distribution::result_type(min)
```

AST · строки 92–92

```
92 Возвращает 0
```

<a id="sym-2030691"></a>

## absl::exponential_distribution::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/exponential_distribution.h, строка 93 · function

```
absl::exponential_distribution::result_type(max)
```

AST · строки 93–95

```
94 Возвращает std::numeric_limits<result_type>::infinity()
```

<a id="sym-2030692"></a>

## absl::exponential_distribution::lambda

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/exponential_distribution.h, строка 97 · function

```
result_type absl::exponential_distribution::lambda() const
```

Возвращает результат param_.lambda без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает param_.lambda()
```

<a id="sym-2030693"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/exponential_distribution.h, строка 99 · function

```
bool absl::operator ==(const exponential_distribution & a,const exponential_distribution & b)
```

Результат определяет оператор == для левого операнда a.param_ и правого операнда b.param_.

AST · строки 99–102

```
101 Возвращает a.param_ == b.param_
```

<a id="sym-2030694"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/exponential_distribution.h, строка 103 · function

```
bool absl::operator !=(const exponential_distribution & a,const exponential_distribution & b)
```

Результат определяет оператор != для левого операнда a.param_ и правого операнда b.param_.

AST · строки 103–106

```
105 Возвращает a.param_ != b.param_
```

<a id="sym-2030695"></a>

## absl::exponential_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/exponential_distribution.h, строка 120 · function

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

<a id="sym-2030696"></a>

## absl::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/exponential_distribution.h, строка 137 · function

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

<a id="sym-2030697"></a>

## absl::operator >>

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/exponential_distribution.h, строка 147 · function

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

<a id="sym-2030698"></a>

## absl::random_internal::gaussian_distribution_base::zignor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/gaussian_distribution.h, строка 50 · prototype

```
double absl::random_internal::gaussian_distribution_base::zignor(URBG & g)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030723)

<a id="sym-2030699"></a>

## absl::random_internal::gaussian_distribution_base::zignor_fallback

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/gaussian_distribution.h, строка 56 · prototype

```
double absl::random_internal::gaussian_distribution_base::zignor_fallback(URBG & g,bool neg)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030722)

<a id="sym-2030700"></a>

## absl::gaussian_distribution::param_type::param_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/gaussian_distribution.h, строка 95 · function

```
absl::gaussian_distribution::param_type::param_type(result_type mean=0,result_type stddev=1)
```

AST · строки 95–96

```
96 Инициализирует — : mean_(mean), stddev_(stddev)
96 Пустое тело функции.
```

<a id="sym-2030701"></a>

## absl::gaussian_distribution::param_type::mean

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/gaussian_distribution.h, строка 100 · function

```
result_type absl::gaussian_distribution::param_type::mean() const
```

AST · строки 100–100

```
100 Возвращает mean_
```

<a id="sym-2030702"></a>

## absl::gaussian_distribution::param_type::stddev

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/gaussian_distribution.h, строка 103 · function

```
result_type absl::gaussian_distribution::param_type::stddev() const
```

AST · строки 103–103

```
103 Возвращает stddev_
```

<a id="sym-2030703"></a>

## absl::gaussian_distribution::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/gaussian_distribution.h, строка 105 · function

```
bool absl::gaussian_distribution::operator ==(const param_type & a,const param_type & b)
```

AST · строки 105–107

```
106 Возвращает a.mean_ == b.mean_ && a.stddev_ == b.stddev_
```

<a id="sym-2030704"></a>

## absl::gaussian_distribution::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/gaussian_distribution.h, строка 109 · function

```
bool absl::gaussian_distribution::operator !=(const param_type & a,const param_type & b)
```

AST · строки 109–111

```
110 Возвращает !(a == b)
```

<a id="sym-2030705"></a>

## absl::gaussian_distribution::gaussian_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/gaussian_distribution.h, строка 123 · function

```
absl::gaussian_distribution::gaussian_distribution()
```

AST · строки 123–123

```
123 Инициализирует — : gaussian_distribution(0)
123 Пустое тело функции.
```

<a id="sym-2030706"></a>

## absl::gaussian_distribution::gaussian_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/gaussian_distribution.h, строка 125 · function

```
absl::gaussian_distribution::gaussian_distribution(result_type mean,result_type stddev=1)
```

AST · строки 125–126

```
126 Инициализирует — : param_(mean, stddev)
126 Пустое тело функции.
```

<a id="sym-2030707"></a>

## absl::gaussian_distribution::gaussian_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/gaussian_distribution.h, строка 128 · function

```
absl::gaussian_distribution::gaussian_distribution(const param_type & p)
```

AST · строки 128–128

```
128 Инициализирует — : param_(p)
128 Пустое тело функции.
```

<a id="sym-2030708"></a>

## absl::gaussian_distribution::reset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/gaussian_distribution.h, строка 130 · function

```
void absl::gaussian_distribution::reset()
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-2030709"></a>

## absl::gaussian_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/gaussian_distribution.h, строка 134 · function

```
result_type absl::gaussian_distribution::operator ()(URBG & g)
```

AST · строки 134–136

```
135 Возвращает (*this)(g, param_)
```

<a id="sym-2030710"></a>

## absl::gaussian_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/gaussian_distribution.h, строка 139 · prototype

```
result_type absl::gaussian_distribution::operator ()(URBG & g,const param_type & p)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030719)

<a id="sym-2030711"></a>

## absl::gaussian_distribution::param

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/gaussian_distribution.h, строка 142 · function

```
param_type absl::gaussian_distribution::param() const
```

AST · строки 142–142

```
142 Возвращает param_
```

<a id="sym-2030712"></a>

## absl::gaussian_distribution::param

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/gaussian_distribution.h, строка 143 · function

```
void absl::gaussian_distribution::param(const param_type & p)
```

Выполняет присваивание param_ из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 143–143

```
143 Записывает в param_ значение p
```

<a id="sym-2030713"></a>

## absl::gaussian_distribution::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/gaussian_distribution.h, строка 145 · function

```
absl::gaussian_distribution::result_type(min)
```

AST · строки 145–147

```
146 Возвращает -std::numeric_limits<result_type>::infinity()
```

<a id="sym-2030714"></a>

## absl::gaussian_distribution::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/gaussian_distribution.h, строка 148 · function

```
absl::gaussian_distribution::result_type(max)
```

AST · строки 148–150

```
149 Возвращает std::numeric_limits<result_type>::infinity()
```

<a id="sym-2030715"></a>

## absl::gaussian_distribution::mean

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/gaussian_distribution.h, строка 152 · function

```
result_type absl::gaussian_distribution::mean() const
```

Возвращает результат param_.mean без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает param_.mean()
```

<a id="sym-2030716"></a>

## absl::gaussian_distribution::stddev

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/gaussian_distribution.h, строка 153 · function

```
result_type absl::gaussian_distribution::stddev() const
```

Возвращает результат param_.stddev без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает param_.stddev()
```

<a id="sym-2030717"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/gaussian_distribution.h, строка 155 · function

```
bool absl::operator ==(const gaussian_distribution & a,const gaussian_distribution & b)
```

Результат определяет оператор == для левого операнда a.param_ и правого операнда b.param_.

AST · строки 155–158

```
157 Возвращает a.param_ == b.param_
```

<a id="sym-2030718"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/gaussian_distribution.h, строка 159 · function

```
bool absl::operator !=(const gaussian_distribution & a,const gaussian_distribution & b)
```

Результат определяет оператор != для левого операнда a.param_ и правого операнда b.param_.

AST · строки 159–162

```
161 Возвращает a.param_ != b.param_
```

<a id="sym-2030719"></a>

## absl::gaussian_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/gaussian_distribution.h, строка 175 · function

```
gaussian_distribution<RealType>::result_type absl::gaussian_distribution::operator ()(URBG & g,const param_type & p)
```

AST · строки 175–179

```
178 Возвращает p.mean() + p.stddev() * static_cast<result_type>(zignor(g))
```

<a id="sym-2030720"></a>

## absl::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/gaussian_distribution.h, строка 182 · function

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

<a id="sym-2030721"></a>

## absl::operator >>

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/gaussian_distribution.h, строка 192 · function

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

<a id="sym-2030722"></a>

## absl::random_internal::gaussian_distribution_base::zignor_fallback

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/gaussian_distribution.h, строка 211 · function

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

<a id="sym-2030723"></a>

## absl::random_internal::gaussian_distribution_base::zignor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/gaussian_distribution.h, строка 229 · function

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

<a id="sym-2030724"></a>

## absl::random_internal::ChiSquareWithExpected

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/chi_square.h, строка 40 · function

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

<a id="sym-2030725"></a>

## absl::random_internal::ChiSquare

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/chi_square.h, строка 56 · function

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

<a id="sym-2030726"></a>

## absl::random_internal::ChiSquareValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/chi_square.h, строка 80 · prototype

```
double absl::random_internal::ChiSquareValue(int dof,double p)
```

Комментарий исходника

```
Calculates critical chi-square values to produce the given p-value using a
bisection search for a value within epsilon, relying on the monotonicity of
ChiSquarePValue().
```

<a id="sym-2030727"></a>

## absl::random_internal::ChiSquarePValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/chi_square.h, строка 83 · prototype

```
double absl::random_internal::ChiSquarePValue(double chi_square,int dof)
```

Комментарий исходника

```
Calculates the p-value (probability) of a given chi-square value.
```

<a id="sym-2030728"></a>

## absl::random_internal::DistributionCaller::Impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/distribution_caller.h, строка 58 · function

```
DistrT::result_type absl::random_internal::DistributionCaller::Impl(std::false_type,URBG * urbg,Args &&...args)
```

AST · строки 58–62

```
60 Объявляет — DistrT dist(std::forward<Args>(args)...);
61 Возвращает dist(*urbg)
```

<a id="sym-2030729"></a>

## absl::random_internal::DistributionCaller::Impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/distribution_caller.h, строка 67 · function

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

<a id="sym-2030730"></a>

## absl::random_internal::DistributionCaller::Call

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/distribution_caller.h, строка 85 · function

```
DistrT::result_type absl::random_internal::DistributionCaller::Call(URBG * urbg,Args &&...args)
```

AST · строки 85–88

```
86 Возвращает Impl<DistrT, Args...>(HasInvokeMock{}, urbg, std::forward<Args>(args)...)
```

<a id="sym-2030731"></a>

## absl::random_internal::ComputeDistributionMoments

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/distribution_test_util.h, строка 44 · prototype

```
DistributionMoments absl::random_internal::ComputeDistributionMoments(absl::Span<const double> data_points)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030732"></a>

## absl::random_internal::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/distribution_test_util.h, строка 47 · prototype

```
std::ostream & absl::random_internal::operator <<(std::ostream & os,const DistributionMoments & moments)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030733"></a>

## absl::random_internal::ZScore

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/distribution_test_util.h, строка 51 · prototype

```
double absl::random_internal::ZScore(double expected_mean,const DistributionMoments & moments)
```

Комментарий исходника

```
Computes the Z-score for a set of data with the given distribution moments
compared against `expected_mean`.
```

<a id="sym-2030734"></a>

## absl::random_internal::RequiredSuccessProbability

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/distribution_test_util.h, строка 56 · prototype

```
double absl::random_internal::RequiredSuccessProbability(double p_fail,int num_trials)
```

Комментарий исходника

```
Returns the probability of success required for a single trial to ensure that
after `num_trials` trials, the probability of at least one failure is no more
than `p_fail`.
```

<a id="sym-2030735"></a>

## absl::random_internal::MaxErrorTolerance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/distribution_test_util.h, строка 67 · prototype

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

<a id="sym-2030736"></a>

## absl::random_internal::erfinv

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/distribution_test_util.h, строка 71 · prototype

```
double absl::random_internal::erfinv(double x)
```

Комментарий исходника

```
Approximation to inverse of the Error Function in double precision.
(http://people.maths.ox.ac.uk/gilesm/files/gems_erfinv.pdf)
```

<a id="sym-2030737"></a>

## absl::random_internal::beta

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/distribution_test_util.h, строка 74 · prototype

```
double absl::random_internal::beta(double p,double q)
```

Комментарий исходника

```
Beta(p, q) = Gamma(p) * Gamma(q) / Gamma(p+q)
```

<a id="sym-2030738"></a>

## absl::random_internal::InverseNormalSurvival

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/distribution_test_util.h, строка 77 · prototype

```
double absl::random_internal::InverseNormalSurvival(double x)
```

Комментарий исходника

```
The inverse of the normal survival function.
```

<a id="sym-2030739"></a>

## absl::random_internal::Near

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/distribution_test_util.h, строка 80 · prototype

```
bool absl::random_internal::Near(absl::string_view msg,double actual,double expected,double bound)
```

Комментарий исходника

```
Returns whether actual is "near" expected, based on the bound.
```

<a id="sym-2030740"></a>

## absl::random_internal::BetaIncomplete

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/distribution_test_util.h, строка 92 · prototype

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

<a id="sym-2030741"></a>

## absl::random_internal::BetaIncompleteInv

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/distribution_test_util.h, строка 107 · prototype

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

<a id="sym-2030742"></a>

## absl::random_internal::ExplicitSeedSeq::ExplicitSeedSeq

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/explicit_seed_seq.h, строка 48 · function

```
absl::random_internal::ExplicitSeedSeq::ExplicitSeedSeq()
```

AST · строки 48–48

```
48 Инициализирует — : state_()
48 Пустое тело функции.
```

<a id="sym-2030743"></a>

## absl::random_internal::ExplicitSeedSeq::ExplicitSeedSeq

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/explicit_seed_seq.h, строка 51 · prototype

```
absl::random_internal::ExplicitSeedSeq::ExplicitSeedSeq(const ExplicitSeedSeq & other)
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2030744"></a>

## absl::random_internal::ExplicitSeedSeq::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/explicit_seed_seq.h, строка 52 · prototype

```
ExplicitSeedSeq & absl::random_internal::ExplicitSeedSeq::operator =(const ExplicitSeedSeq & other)
```

Явное объявление · строки 52–52

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2030745"></a>

## absl::random_internal::ExplicitSeedSeq::ExplicitSeedSeq

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/explicit_seed_seq.h, строка 53 · prototype

```
absl::random_internal::ExplicitSeedSeq::ExplicitSeedSeq(ExplicitSeedSeq && other)
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2030746"></a>

## absl::random_internal::ExplicitSeedSeq::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/explicit_seed_seq.h, строка 54 · prototype

```
ExplicitSeedSeq & absl::random_internal::ExplicitSeedSeq::operator =(ExplicitSeedSeq && other)
```

Явное объявление · строки 54–54

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2030747"></a>

## absl::random_internal::ExplicitSeedSeq::ExplicitSeedSeq

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/explicit_seed_seq.h, строка 57 · function

```
absl::random_internal::ExplicitSeedSeq::ExplicitSeedSeq(Iterator begin,Iterator end)
```

AST · строки 57–61

```
58 Цикл — for (auto it = begin; it != end; it++)
59   Вызывает state_.push_back(*it & 0xffffffff)
```

<a id="sym-2030748"></a>

## absl::random_internal::ExplicitSeedSeq::ExplicitSeedSeq

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/explicit_seed_seq.h, строка 64 · function

```
absl::random_internal::ExplicitSeedSeq::ExplicitSeedSeq(std::initializer_list<T> il)
```

AST · строки 64–65

```
65 Инициализирует — : ExplicitSeedSeq(il.begin(), il.end())
65 Пустое тело функции.
```

<a id="sym-2030749"></a>

## absl::random_internal::ExplicitSeedSeq::size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/explicit_seed_seq.h, строка 67 · function

```
size_t absl::random_internal::ExplicitSeedSeq::size() const
```

Возвращает результат state_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает state_.size()
```

<a id="sym-2030750"></a>

## absl::random_internal::ExplicitSeedSeq::param

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/explicit_seed_seq.h, строка 70 · function

```
void absl::random_internal::ExplicitSeedSeq::param(OutIterator out) const
```

AST · строки 70–72

```
71 Вызывает std::copy(std::begin(state_), std::end(state_), out)
```

<a id="sym-2030751"></a>

## absl::random_internal::ExplicitSeedSeq::generate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/explicit_seed_seq.h, строка 75 · function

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

<a id="sym-2030752"></a>

## absl::random_internal::IsPowerOfTwoOrZero

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/fast_uniform_bits.h, строка 33 · function

```
bool absl::random_internal::IsPowerOfTwoOrZero(UIntType n)
```

AST · строки 33–35

```
34 Возвращает (n == 0) || ((n & (n - 1)) == 0)
```

<a id="sym-2030753"></a>

## absl::random_internal::RangeSize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/fast_uniform_bits.h, строка 41 · function

```
URBG::result_type absl::random_internal::RangeSize()
```

AST · строки 41–48

```
42 Операция — using result_type = typename URBG::result_type;
43 Операция — static_assert((URBG::max)() != (URBG::min)(), "URBG range cannot be 0.");
44 Возвращает ((URBG::max)() == (std::numeric_limits<result_type>::max)() && (URBG::min)() == std::numeric_limits<result_type>::lowest()) ? result_type{0} : ((URBG::max)() - (URBG::min)() + result_type{1})
```

<a id="sym-2030754"></a>

## absl::random_internal::IntegerLog2

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/fast_uniform_bits.h, строка 52 · function

```
UIntType absl::random_internal::IntegerLog2(UIntType n)
```

AST · строки 52–54

```
53 Возвращает (n <= 1) ? 0 : 1 + IntegerLog2(n >> 1)
```

<a id="sym-2030755"></a>

## absl::random_internal::NumBits

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/fast_uniform_bits.h, строка 59 · function

```
size_t absl::random_internal::NumBits()
```

AST · строки 59–63

```
60 Возвращает RangeSize<URBG>() == 0 ? std::numeric_limits<typename URBG::result_type>::digits : IntegerLog2(RangeSize<URBG>())
```

<a id="sym-2030756"></a>

## absl::random_internal::MaskFromShift

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/fast_uniform_bits.h, строка 68 · function

```
UIntType absl::random_internal::MaskFromShift(size_t n)
```

AST · строки 68–72

```
69 Возвращает ((n % std::numeric_limits<UIntType>::digits) == 0) ? ~UIntType{0} : (UIntType{1} << n) - UIntType{1}
```

<a id="sym-2030757"></a>

## absl::random_internal::FastUniformBits::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/fast_uniform_bits.h, строка 93 · function

```
absl::random_internal::FastUniformBits::result_type(min)
```

AST · строки 93–93

```
93 Возвращает 0
```

<a id="sym-2030758"></a>

## absl::random_internal::FastUniformBits::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/fast_uniform_bits.h, строка 94 · function

```
absl::random_internal::FastUniformBits::result_type(max)
```

AST · строки 94–96

```
95 Возвращает (std::numeric_limits<result_type>::max)()
```

<a id="sym-2030759"></a>

## absl::random_internal::FastUniformBits::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/fast_uniform_bits.h, строка 99 · prototype

```
result_type absl::random_internal::FastUniformBits::operator ()(URBG & g)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030762)

<a id="sym-2030760"></a>

## absl::random_internal::FastUniformBits::Generate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/fast_uniform_bits.h, строка 110 · prototype

```
result_type absl::random_internal::FastUniformBits::Generate(URBG & g,SimplifiedLoopTag)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030763)

Комментарий исходника

```
Generate() generates a random value, dispatched on whether
the underlying URBG must use rejection sampling to generate a value,
or whether a simplified loop will suffice.
```

<a id="sym-2030761"></a>

## absl::random_internal::FastUniformBits::Generate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/fast_uniform_bits.h, строка 114 · prototype

```
result_type absl::random_internal::FastUniformBits::Generate(URBG & g,RejectionLoopTag)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030764)

<a id="sym-2030762"></a>

## absl::random_internal::FastUniformBits::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/fast_uniform_bits.h, строка 121 · function

```
FastUniformBits<UIntType>::result_type absl::random_internal::FastUniformBits::operator ()(URBG & g)
```

AST · строки 121–131

```
125 Операция — static_assert((URBG::max)() > (URBG::min)(), "URBG::max and URBG::min may not be equal.");
128 Операция — using tag = absl::conditional_t<IsPowerOfTwoOrZero(RangeSize<URBG>()), SimplifiedLoopTag, RejectionLoopTag>;
130 Возвращает Generate(g, tag{})
```

<a id="sym-2030763"></a>

## absl::random_internal::FastUniformBits::Generate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/fast_uniform_bits.h, строка 136 · function

```
FastUniformBits<UIntType>::result_type absl::random_internal::FastUniformBits::Generate(URBG & g,SimplifiedLoopTag)
```

AST · строки 136–158

```
141 Операция — static_assert(IsPowerOfTwoOrZero(RangeSize<URBG>()), "incorrect Generate tag for URBG instance");
144 Объявляет — static constexpr size_t kResultBits = std::numeric_limits<result_type>::digits;
146 Объявляет — static constexpr size_t kUrbgBits = NumBits<URBG>();
147 Объявляет — static constexpr size_t kIters = (kResultBits / kUrbgBits) + (kResultBits % kUrbgBits != 0);
149 Объявляет — static constexpr size_t kShift = (kIters == 1) ? 0 : kUrbgBits;
150 Объявляет — static constexpr auto kMin = (URBG::min)();
152 Объявляет — result_type r = static_cast<result_type>(g() - kMin);
153 Цикл — for (size_t n = 1; n < kIters; ++n)
154   Записывает в r значение static_cast<result_type>(r << kShift) + static_cast<result_type>(g() - kMin)
157 Возвращает r
```

<a id="sym-2030764"></a>

## absl::random_internal::FastUniformBits::Generate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/fast_uniform_bits.h, строка 163 · function

```
FastUniformBits<UIntType>::result_type absl::random_internal::FastUniformBits::Generate(URBG & g,RejectionLoopTag)
```

AST · строки 163–264

```
165 Операция — static_assert(!IsPowerOfTwoOrZero(RangeSize<URBG>()), "incorrect Generate tag for URBG instance");
167 Операция — using urbg_result_type = typename URBG::result_type;
186 Объявляет — static constexpr size_t kResultBits = std::numeric_limits<result_type>::digits;
188 Объявляет — static constexpr urbg_result_type kUrbgRange = RangeSize<URBG>();
189 Объявляет — static constexpr size_t kUrbgBits = NumBits<URBG>();
193 Объявляет — static constexpr size_t kA = // ceil(w/m) (kResultBits / kUrbgBits) + ((kResultBits % kUrbgBits) != 0);
196 Объявляет — static constexpr size_t kABits = kResultBits / kA;
197 Объявляет — static constexpr urbg_result_type kARejection = ((kUrbgRange >> kABits) << kABits);
201 Объявляет — static constexpr size_t kTotalIters = ((kUrbgRange - kARejection) <= (kARejection / kA)) ? kA : (kA + 1);
205 Объявляет — static constexpr size_t kSmallIters = kTotalIters - (kResultBits % kTotalIters);
207 Объявляет — static constexpr size_t kSmallBits = kResultBits / kTotalIters;
208 Объявляет — static constexpr urbg_result_type kSmallRejection = ((kUrbgRange >> kSmallBits) << kSmallBits);
211 Объявляет — static constexpr size_t kLargeBits = kSmallBits + 1;
212 Объявляет — static constexpr urbg_result_type kLargeRejection = ((kUrbgRange >> kLargeBits) << kLargeBits);
229 Операция — static_assert(kResultBits == kSmallIters * kSmallBits + (kTotalIters - kSmallIters) * kLargeBits, "Error in looping constant calculations.");
236 Объявляет — static constexpr size_t kSmallShift = kSmallBits % kResultBits;
237 Объявляет — static constexpr auto kSmallMask = MaskFromShift<urbg_result_type>(kSmallShift);
239 Объявляет — static constexpr size_t kLargeShift = kLargeBits % kResultBits;
240 Объявляет — static constexpr auto kLargeMask = MaskFromShift<urbg_result_type>(kLargeShift);
243 Объявляет — static constexpr auto kMin = (URBG::min)();
245 Объявляет — result_type s = 0;
246 Цикл — for (size_t n = 0; n < kSmallIters; ++n)
247   Объявляет — urbg_result_type v;
248   Тело цикла — do
249     Записывает в v значение g() - kMin
248   Условие продолжения — (v >= kSmallRejection)
252   Записывает в s значение (s << kSmallShift) + static_cast<result_type>(v & kSmallMask)
255 Цикл — for (size_t n = kSmallIters; n < kTotalIters; ++n)
256   Объявляет — urbg_result_type v;
257   Тело цикла — do
258     Записывает в v значение g() - kMin
257   Условие продолжения — (v >= kLargeRejection)
261   Записывает в s значение (s << kLargeShift) + static_cast<result_type>(v & kLargeMask)
263 Возвращает s
```

<a id="sym-2030765"></a>

## absl::random_internal::IntLog2Floor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/fastmath.h, строка 36 · function

```
int absl::random_internal::IntLog2Floor(uint64_t n)
```

AST · строки 36–38

```
37 Возвращает (n <= 1) ? 0 : (63 - countl_zero(n))
```

<a id="sym-2030766"></a>

## absl::random_internal::IntLog2Ceil

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/fastmath.h, строка 39 · function

```
int absl::random_internal::IntLog2Ceil(uint64_t n)
```

AST · строки 39–41

```
40 Возвращает (n <= 1) ? 0 : (64 - countl_zero(n - 1))
```

<a id="sym-2030767"></a>

## absl::random_internal::StirlingLogFactorial

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/fastmath.h, строка 43 · function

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

<a id="sym-2030768"></a>

## absl::random_internal::GenerateRealFromBits

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/generate_real.h, строка 70 · function

```
RealType absl::random_internal::GenerateRealFromBits(uint64_t bits,int exp_bias=0)
```

AST · строки 70–138

```
71 Операция — using real_type = RealType;
72 Операция — using uint_type = absl::conditional_t<std::is_same<real_type, float>::value, uint32_t, uint64_t>;
75 Операция — static_assert( (std::is_same<double, real_type>::value || std::is_same<float, real_type>::value), "GenerateRealFromBits must be parameterized by either float or double.");
80 Операция — static_assert(sizeof(uint_type) == sizeof(real_type), "Mismatched unsinged and real types.");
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

<a id="sym-2030769"></a>

## absl::random_internal::null_state_saver::null_state_saver

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/iostream_state_saver.h, строка 37 · function

```
absl::random_internal::null_state_saver::null_state_saver(T &,flags_type)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-2030770"></a>

## absl::random_internal::null_state_saver::~null_state_saver

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/iostream_state_saver.h, строка 38 · function

```
absl::random_internal::null_state_saver::~null_state_saver()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-2030771"></a>

## absl::random_internal::ostream_state_saver::ostream_state_saver

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/iostream_state_saver.h, строка 52 · function

```
absl::random_internal::ostream_state_saver::ostream_state_saver(ostream_type & os,flags_type flags,fill_type fill)
```

AST · строки 52–59

```
54 Инициализирует — : os_(os), flags_(os.flags(flags)), fill_(os.fill(fill)), precision_(os.precision())
57 Пустое тело функции.
```

<a id="sym-2030772"></a>

## absl::random_internal::ostream_state_saver::~ostream_state_saver

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/iostream_state_saver.h, строка 61 · function

```
absl::random_internal::ostream_state_saver::~ostream_state_saver()
```

AST · строки 61–66

```
63 Вызывает os_.precision(precision_)
64 Вызывает os_.fill(fill_)
65 Вызывает os_.flags(flags_)
```

<a id="sym-2030773"></a>

## absl::random_internal::make_ostream_state_saver

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/iostream_state_saver.h, строка 82 · function

```
ostream_state_saver<std::basic_ostream<CharT,Traits>> absl::random_internal::make_ostream_state_saver(std::basic_ostream<CharT,Traits> & os,std::ios_base::fmtflags flags=std::ios_base::dec|std::ios_base::left|std::ios_base::fixed|std::ios_base::scientific)
```

AST · строки 82–91

```
89 Операция — using result_type = ostream_state_saver<std::basic_ostream<CharT, Traits>>;
90 Возвращает result_type(os, flags, os.widen(' '))
```

<a id="sym-2030774"></a>

## absl::random_internal::make_ostream_state_saver

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/iostream_state_saver.h, строка 96 · function

```
absl::enable_if_t<!std::is_base_of<std::ios_base,T>::value,null_state_saver<T>> absl::random_internal::make_ostream_state_saver(T & is,std::ios_base::fmtflags flags=std::ios_base::dec)
```

AST · строки 96–101

```
98 Операция — std::cerr << "null_state_saver"
99 Операция — using result_type = null_state_saver<T>;
100 Возвращает result_type(is, flags)
```

<a id="sym-2030775"></a>

## absl::random_internal::istream_state_saver::istream_state_saver

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/iostream_state_saver.h, строка 137 · function

```
absl::random_internal::istream_state_saver::istream_state_saver(istream_type & is,flags_type flags)
```

AST · строки 137–139

```
139 Инициализирует — : is_(is), flags_(is.flags(flags))
139 Пустое тело функции.
```

<a id="sym-2030776"></a>

## absl::random_internal::istream_state_saver::~istream_state_saver

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/iostream_state_saver.h, строка 141 · function

```
absl::random_internal::istream_state_saver::~istream_state_saver()
```

Передаёт управление is_.flags с аргументами flags_. Сам вызов записан как отдельная инструкция.

AST · строки 141–141

```
141 Вызывает is_.flags(flags_)
```

<a id="sym-2030777"></a>

## absl::random_internal::make_istream_state_saver

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/iostream_state_saver.h, строка 149 · function

```
istream_state_saver<std::basic_istream<CharT,Traits>> absl::random_internal::make_istream_state_saver(std::basic_istream<CharT,Traits> & is,std::ios_base::fmtflags flags=std::ios_base::dec|std::ios_base::scientific|std::ios_base::skipws)
```

AST · строки 149–156

```
154 Операция — using result_type = istream_state_saver<std::basic_istream<CharT, Traits>>;
155 Возвращает result_type(is, flags)
```

<a id="sym-2030778"></a>

## absl::random_internal::make_istream_state_saver

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/iostream_state_saver.h, строка 161 · function

```
absl::enable_if_t<!std::is_base_of<std::ios_base,T>::value,null_state_saver<T>> absl::random_internal::make_istream_state_saver(T & is,std::ios_base::fmtflags flags=std::ios_base::dec)
```

AST · строки 161–165

```
163 Операция — using result_type = null_state_saver<T>;
164 Возвращает result_type(is, flags)
```

<a id="sym-2030779"></a>

## absl::random_internal::stream_u128_helper::read

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/iostream_state_saver.h, строка 186 · function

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

<a id="sym-2030780"></a>

## absl::random_internal::stream_u128_helper::write

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/iostream_state_saver.h, строка 194 · function

```
void absl::random_internal::stream_u128_helper::write(absl::uint128 val,OStream & out)
```

AST · строки 194–198

```
195 Объявляет — uint64_t h = absl::Uint128High64(val);
196 Объявляет — uint64_t l = absl::Uint128Low64(val);
197 Операция — out << h << out.fill() << l
```

<a id="sym-2030781"></a>

## absl::random_internal::stream_u128_helper::read

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/iostream_state_saver.h, строка 205 · function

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

<a id="sym-2030782"></a>

## absl::random_internal::stream_u128_helper::write

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/iostream_state_saver.h, строка 213 · function

```
void absl::random_internal::stream_u128_helper::write(__uint128_t val,OStream & out)
```

AST · строки 213–217

```
214 Объявляет — uint64_t h = static_cast<uint64_t>(val >> 64u);
215 Объявляет — uint64_t l = static_cast<uint64_t>(val);
216 Операция — out << h << out.fill() << l
```

<a id="sym-2030783"></a>

## absl::random_internal::read_floating_point

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/iostream_state_saver.h, строка 222 · function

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

<a id="sym-2030784"></a>

## absl::random_internal::MockHelpers::InvokeMockImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/mock_helpers.h, строка 65 · function

```
absl::optional<ReturnT> absl::random_internal::MockHelpers::InvokeMockImpl(char,URBG *,Args &&...)
```

AST · строки 65–67

```
66 Возвращает absl::nullopt
```

<a id="sym-2030785"></a>

## absl::random_internal::MockHelpers::InvokeMockImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/mock_helpers.h, строка 72 · function

```
absl::optional<ReturnT> absl::random_internal::MockHelpers::InvokeMockImpl(int,URBG * urbg,Args &&...args)
```

AST · строки 72–81

```
74 Объявляет — ArgTupleT arg_tuple(std::forward<Args>(args)...);
75 Объявляет — ReturnT result;
76 Если (urbg->InvokeMock(::absl::base_internal::FastTypeId<KeyT>(), &arg_tuple, &result))
78   Возвращает result
80 Возвращает absl::nullopt
```

<a id="sym-2030786"></a>

## absl::random_internal::MockHelpers::PrivateInvokeMock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/mock_helpers.h, строка 86 · function

```
bool absl::random_internal::MockHelpers::PrivateInvokeMock(URBG * urbg,IdType type,void * args_tuple,void * result)
```

Возвращает результат urbg->InvokeMock с аргументами type, args_tuple, result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает urbg->InvokeMock(type, args_tuple, result)
```

<a id="sym-2030787"></a>

## absl::random_internal::MockHelpers::MaybeInvokeMock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/mock_helpers.h, строка 102 · function

```
absl::optional<typename KeySignature<KeyT>::result_type> absl::random_internal::MockHelpers::MaybeInvokeMock(URBG * urbg,Args &&...args)
```

AST · строки 102–110

```
107 Возвращает InvokeMockImpl<KeyT, typename KeySignature<KeyT>::result_type, typename KeySignature<KeyT>::arg_tuple_type, URBG>( 0, urbg, std::forward<Args>(args)...)
```

<a id="sym-2030788"></a>

## absl::random_internal::MockHelpers::MockFor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/mock_helpers.h, строка 120 · function

```
decltype(m.template RegisterMock<typename KeySignature<KeyT>::result_type,typename KeySignature<KeyT>::arg_tuple_type> (m,std::declval<IdType> ())) absl::random_internal::MockHelpers::MockFor(MockURBG & m)
```

AST · строки 120–128

```
125 Возвращает m.template RegisterMock<typename KeySignature<KeyT>::result_type, typename KeySignature<KeyT>::arg_tuple_type>( m, ::absl::base_internal::FastTypeId<KeyT>())
```

<a id="sym-2030789"></a>

## absl::random_internal::MockSingleOverload::gmock_Call

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/mock_overload_set.h, строка 49 · function

```
decltype(MockHelpers::MockFor<KeyT> (gen).gmock_Call (matchers...)) absl::random_internal::MockSingleOverload::gmock_Call(MockURBG & gen,const::testing::Matcher<Args> &...matchers)
```

AST · строки 49–54

```
51 Операция — static_assert(std::is_base_of<MockingBitGen, MockURBG>::value, "Mocking requires an absl::MockingBitGen");
53 Возвращает MockHelpers::MockFor<KeyT>(gen).gmock_Call(matchers...)
```

<a id="sym-2030790"></a>

## absl::random_internal::MockSingleOverload::gmock_Call

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/mock_overload_set.h, строка 65 · function

```
decltype(MockHelpers::MockFor<KeyT> (gen).gmock_Call (matcher,matchers...)) absl::random_internal::MockSingleOverload::gmock_Call(const::testing::Matcher<Arg> & matcher,MockURBG & gen,const::testing::Matcher<Args> &...matchers)
```

AST · строки 65–72

```
69 Операция — static_assert(std::is_base_of<MockingBitGen, MockURBG>::value, "Mocking requires an absl::MockingBitGen");
71 Возвращает MockHelpers::MockFor<KeyT>(gen).gmock_Call(matcher, matchers...)
```

<a id="sym-2030791"></a>

## absl::random_internal_nanobenchmark::PinThreadToCPU

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/nanobenchmark.h, строка 127 · prototype

```
void absl::random_internal_nanobenchmark::PinThreadToCPU(const int cpu=-1)
```

Комментарий исходника

```
Ensures the thread is running on the specified cpu, and no others.
Reduces noise due to desynchronized socket RDTSC and context switches.
If "cpu" is negative, pin to the currently running core.
```

<a id="sym-2030792"></a>

## absl::random_internal_nanobenchmark::InvariantTicksPerSecond

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/nanobenchmark.h, строка 132 · prototype

```
double absl::random_internal_nanobenchmark::InvariantTicksPerSecond()
```

Комментарий исходника

```
Returns tick rate, useful for converting measurements to seconds. Invariant
means the tick counter frequency is independent of CPU throttling or sleep.
This call may be expensive, callers should cache the result.
```

<a id="sym-2030793"></a>

## absl::random_internal_nanobenchmark::Measure

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/nanobenchmark.h, строка 146 · prototype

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

<a id="sym-2030794"></a>

## absl::random_internal_nanobenchmark::CallClosure

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/nanobenchmark.h, строка 152 · function

```
FuncOutput absl::random_internal_nanobenchmark::CallClosure(const void * f,const FuncInput input)
```

AST · строки 152–154

```
153 Возвращает (*reinterpret_cast<const Closure*>(f))(input)
```

<a id="sym-2030795"></a>

## absl::random_internal_nanobenchmark::MeasureClosure

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/nanobenchmark.h, строка 159 · function

```
size_t absl::random_internal_nanobenchmark::MeasureClosure(const Closure & closure,const FuncInput * inputs,const size_t num_inputs,Result * results,const Params & p=Params ())
```

AST · строки 159–166

```
163 Возвращает Measure(reinterpret_cast<Func>(&CallClosure<Closure>), reinterpret_cast<const void*>(&closure), inputs, num_inputs, results, p)
```

<a id="sym-2030796"></a>

## absl::random_internal::RandenPoolSeedSeq::generate_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/nonsecure_base.h, строка 46 · function

```
void absl::random_internal::RandenPoolSeedSeq::generate_impl(ContiguousTag,Contiguous begin,Contiguous end)
```

AST · строки 46–51

```
47 Объявляет — const size_t n = static_cast<size_t>(std::distance(begin, end));
48 Объявляет — auto* a = &(*begin);
49 Вызывает RandenPool<uint8_t>::Fill( absl::MakeSpan(reinterpret_cast<uint8_t*>(a), sizeof(*a) * n))
```

<a id="sym-2030797"></a>

## absl::random_internal::RandenPoolSeedSeq::generate_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/nonsecure_base.h, строка 56 · function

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

<a id="sym-2030798"></a>

## absl::random_internal::RandenPoolSeedSeq::size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/nonsecure_base.h, строка 67 · function

```
size_t absl::random_internal::RandenPoolSeedSeq::size()
```

AST · строки 67–67

```
67 Возвращает 0
```

<a id="sym-2030799"></a>

## absl::random_internal::RandenPoolSeedSeq::param

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/nonsecure_base.h, строка 70 · function

```
void absl::random_internal::RandenPoolSeedSeq::param(OutIterator) const
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-2030800"></a>

## absl::random_internal::RandenPoolSeedSeq::generate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/nonsecure_base.h, строка 73 · function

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

<a id="sym-2030801"></a>

## absl::random_internal::NonsecureURBGBase::NonsecureURBGBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/nonsecure_base.h, строка 101 · function

```
absl::random_internal::NonsecureURBGBase::NonsecureURBGBase()
```

AST · строки 101–101

```
101 Инициализирует — : urbg_(ConstructURBG())
101 Пустое тело функции.
```

<a id="sym-2030802"></a>

## absl::random_internal::NonsecureURBGBase::NonsecureURBGBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/nonsecure_base.h, строка 104 · prototype

```
absl::random_internal::NonsecureURBGBase::NonsecureURBGBase(const NonsecureURBGBase &)
```

Явное объявление · строки 104–104

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2030803"></a>

## absl::random_internal::NonsecureURBGBase::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/nonsecure_base.h, строка 105 · prototype

```
NonsecureURBGBase & absl::random_internal::NonsecureURBGBase::operator =(const NonsecureURBGBase &)
```

Явное объявление · строки 105–105

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2030804"></a>

## absl::random_internal::NonsecureURBGBase::NonsecureURBGBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/nonsecure_base.h, строка 106 · prototype

```
absl::random_internal::NonsecureURBGBase::NonsecureURBGBase(NonsecureURBGBase &&)
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2030805"></a>

## absl::random_internal::NonsecureURBGBase::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/nonsecure_base.h, строка 107 · prototype

```
NonsecureURBGBase & absl::random_internal::NonsecureURBGBase::operator =(NonsecureURBGBase &&)
```

Явное объявление · строки 107–107

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2030806"></a>

## absl::random_internal::NonsecureURBGBase::NonsecureURBGBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/nonsecure_base.h, строка 112 · function

```
absl::random_internal::NonsecureURBGBase::NonsecureURBGBase(SSeq && seq)
```

AST · строки 112–113

```
113 Инициализирует — : urbg_(ConstructURBG(std::forward<SSeq>(seq)))
113 Пустое тело функции.
```

<a id="sym-2030807"></a>

## absl::random_internal::NonsecureURBGBase::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/nonsecure_base.h, строка 120 · function

```
absl::random_internal::NonsecureURBGBase::result_type(min)
```

AST · строки 120–120

```
120 Возвращает (URBG::min)()
```

<a id="sym-2030808"></a>

## absl::random_internal::NonsecureURBGBase::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/nonsecure_base.h, строка 123 · function

```
absl::random_internal::NonsecureURBGBase::result_type(max)
```

AST · строки 123–123

```
123 Возвращает (URBG::max)()
```

<a id="sym-2030809"></a>

## absl::random_internal::NonsecureURBGBase::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/nonsecure_base.h, строка 126 · function

```
result_type absl::random_internal::NonsecureURBGBase::operator ()()
```

Возвращает результат urbg_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает urbg_()
```

<a id="sym-2030810"></a>

## absl::random_internal::NonsecureURBGBase::discard

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/nonsecure_base.h, строка 129 · function

```
void absl::random_internal::NonsecureURBGBase::discard(unsigned long long values)
```

Передаёт управление urbg_.discard с аргументами values. Сам вызов записан как отдельная инструкция.

AST · строки 129–131

```
130 Вызывает urbg_.discard(values)
```

<a id="sym-2030811"></a>

## absl::random_internal::NonsecureURBGBase::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/nonsecure_base.h, строка 133 · function

```
bool absl::random_internal::NonsecureURBGBase::operator ==(const NonsecureURBGBase & other) const
```

Результат определяет оператор == для левого операнда urbg_ и правого операнда other.urbg_.

AST · строки 133–135

```
134 Возвращает urbg_ == other.urbg_
```

<a id="sym-2030812"></a>

## absl::random_internal::NonsecureURBGBase::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/nonsecure_base.h, строка 137 · function

```
bool absl::random_internal::NonsecureURBGBase::operator !=(const NonsecureURBGBase & other) const
```

AST · строки 137–139

```
138 Возвращает !(urbg_ == other.urbg_)
```

<a id="sym-2030813"></a>

## absl::random_internal::NonsecureURBGBase::ConstructURBG

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/nonsecure_base.h, строка 142 · function

```
URBG absl::random_internal::NonsecureURBGBase::ConstructURBG()
```

AST · строки 142–145

```
143 Объявляет — Seeder seeder;
144 Возвращает URBG(seeder)
```

<a id="sym-2030814"></a>

## absl::random_internal::NonsecureURBGBase::ConstructURBG

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/nonsecure_base.h, строка 148 · function

```
URBG absl::random_internal::NonsecureURBGBase::ConstructURBG(SSeq && seq)
```

AST · строки 148–152

```
149 Объявляет — auto salted_seq = random_internal::MakeSaltedSeedSeq(std::forward<SSeq>(seq));
151 Возвращает URBG(salted_seq)
```

<a id="sym-2030815"></a>

## absl::random_internal::pcg_engine::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 59 · function

```
absl::random_internal::pcg_engine::result_type(min)
```

AST · строки 59–61

```
60 Возвращает (std::numeric_limits<result_type>::min)()
```

<a id="sym-2030816"></a>

## absl::random_internal::pcg_engine::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 63 · function

```
absl::random_internal::pcg_engine::result_type(max)
```

AST · строки 63–65

```
64 Возвращает (std::numeric_limits<result_type>::max)()
```

<a id="sym-2030817"></a>

## absl::random_internal::pcg_engine::pcg_engine

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 67 · function

```
absl::random_internal::pcg_engine::pcg_engine(uint64_t seed_value=0)
```

Передаёт управление seed с аргументами seed_value. Сам вызов записан как отдельная инструкция.

AST · строки 67–67

```
67 Вызывает seed(seed_value)
```

<a id="sym-2030818"></a>

## absl::random_internal::pcg_engine::pcg_engine

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 72 · function

```
absl::random_internal::pcg_engine::pcg_engine(SeedSequence && seq)
```

Передаёт управление seed с аргументами seq. Сам вызов записан как отдельная инструкция.

AST · строки 72–74

```
73 Вызывает seed(seq)
```

<a id="sym-2030819"></a>

## absl::random_internal::pcg_engine::pcg_engine

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 76 · prototype

```
absl::random_internal::pcg_engine::pcg_engine(const pcg_engine &)
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2030820"></a>

## absl::random_internal::pcg_engine::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 77 · prototype

```
pcg_engine & absl::random_internal::pcg_engine::operator =(const pcg_engine &)
```

Явное объявление · строки 77–77

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2030821"></a>

## absl::random_internal::pcg_engine::pcg_engine

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 78 · prototype

```
absl::random_internal::pcg_engine::pcg_engine(pcg_engine &&)
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2030822"></a>

## absl::random_internal::pcg_engine::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 79 · prototype

```
pcg_engine & absl::random_internal::pcg_engine::operator =(pcg_engine &&)
```

Явное объявление · строки 79–79

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2030823"></a>

## absl::random_internal::pcg_engine::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 81 · function

```
result_type absl::random_internal::pcg_engine::operator ()()
```

AST · строки 81–85

```
83 Записывает в state_ значение lcg(state_)
84 Возвращает Mix{}(state_)
```

<a id="sym-2030824"></a>

## absl::random_internal::pcg_engine::seed

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 87 · function

```
void absl::random_internal::pcg_engine::seed(uint64_t seed_value=0)
```

AST · строки 87–90

```
88 Объявляет — state_type tmp = seed_value;
89 Записывает в state_ значение lcg(tmp + Params::increment())
```

<a id="sym-2030825"></a>

## absl::random_internal::pcg_engine::seed

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 95 · function

```
absl::enable_if_t<!std::is_convertible<SeedSequence,uint64_t>::value,void> absl::random_internal::pcg_engine::seed(SeedSequence && seq)
```

Передаёт управление reseed с аргументами seq. Сам вызов записан как отдельная инструкция.

AST · строки 95–97

```
96 Вызывает reseed(seq)
```

<a id="sym-2030826"></a>

## absl::random_internal::pcg_engine::discard

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 99 · function

```
void absl::random_internal::pcg_engine::discard(uint64_t count)
```

AST · строки 99–99

```
99 Записывает в state_ значение advance(state_, count)
```

<a id="sym-2030827"></a>

## absl::random_internal::pcg_engine::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 101 · function

```
bool absl::random_internal::pcg_engine::operator ==(const pcg_engine & other) const
```

Результат определяет оператор == для левого операнда state_ и правого операнда other.state_.

AST · строки 101–103

```
102 Возвращает state_ == other.state_
```

<a id="sym-2030828"></a>

## absl::random_internal::pcg_engine::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 105 · function

```
bool absl::random_internal::pcg_engine::operator !=(const pcg_engine & other) const
```

AST · строки 105–105

```
105 Возвращает !(*this == other)
```

<a id="sym-2030829"></a>

## absl::random_internal::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 110 · function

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

<a id="sym-2030830"></a>

## absl::random_internal::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 126 · function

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

<a id="sym-2030831"></a>

## absl::random_internal::operator >>

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 139 · function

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

<a id="sym-2030832"></a>

## absl::random_internal::operator >>

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 160 · function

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

<a id="sym-2030833"></a>

## absl::random_internal::pcg_engine::lcg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 180 · function

```
state_type absl::random_internal::pcg_engine::lcg(state_type s)
```

AST · строки 180–182

```
181 Возвращает s * Params::multiplier() + Params::increment()
```

<a id="sym-2030834"></a>

## absl::random_internal::pcg_engine::advance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 185 · function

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

<a id="sym-2030835"></a>

## absl::random_internal::pcg_engine::reseed

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 203 · function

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

<a id="sym-2030836"></a>

## absl::random_internal::pcg128_params::multiplier

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 225 · function

```
state_type absl::random_internal::pcg128_params::multiplier()
```

Возвращает результат absl::MakeUint128 с аргументами kMultA, kMultB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–227

```
226 Возвращает absl::MakeUint128(kMultA, kMultB)
```

<a id="sym-2030837"></a>

## absl::random_internal::pcg128_params::increment

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 228 · function

```
state_type absl::random_internal::pcg128_params::increment()
```

Возвращает результат absl::MakeUint128 с аргументами kIncA, kIncB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–230

```
229 Возвращает absl::MakeUint128(kIncA, kIncB)
```

<a id="sym-2030838"></a>

## absl::random_internal::pcg_xsl_rr_128_64::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 239 · function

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

<a id="sym-2030839"></a>

## absl::random_internal::pcg64_params::multiplier

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 254 · function

```
state_type absl::random_internal::pcg64_params::multiplier()
```

AST · строки 254–254

```
254 Возвращает kMult
```

<a id="sym-2030840"></a>

## absl::random_internal::pcg64_params::increment

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 255 · function

```
state_type absl::random_internal::pcg64_params::increment()
```

AST · строки 255–255

```
255 Возвращает kInc
```

<a id="sym-2030841"></a>

## absl::random_internal::pcg_xsh_rr_64_32::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pcg_engine.h, строка 263 · function

```
uint32_t absl::random_internal::pcg_xsh_rr_64_32::operator ()(uint64_t state)
```

AST · строки 263–266

```
264 Возвращает rotr(static_cast<uint32_t>(((state >> 18) ^ state) >> 27), state >> 59)
```

<a id="sym-2030842"></a>

## absl::random_internal::RandenPool::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pool_urbg.h, строка 40 · function

```
absl::random_internal::RandenPool::result_type(min)
```

AST · строки 40–42

```
41 Возвращает (std::numeric_limits<result_type>::min)()
```

<a id="sym-2030843"></a>

## absl::random_internal::RandenPool::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pool_urbg.h, строка 44 · function

```
absl::random_internal::RandenPool::result_type(max)
```

AST · строки 44–46

```
45 Возвращает (std::numeric_limits<result_type>::max)()
```

<a id="sym-2030844"></a>

## absl::random_internal::RandenPool::RandenPool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pool_urbg.h, строка 48 · function

```
absl::random_internal::RandenPool::RandenPool()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-2030845"></a>

## absl::random_internal::RandenPool::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pool_urbg.h, строка 51 · function

```
result_type absl::random_internal::RandenPool::operator ()()
```

Возвращает результат Generate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает Generate()
```

<a id="sym-2030846"></a>

## absl::random_internal::RandenPool::Fill

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pool_urbg.h, строка 54 · prototype

```
void absl::random_internal::RandenPool::Fill(absl::Span<result_type> data)
```

Комментарий исходника

```
Fill data with random values.
```

<a id="sym-2030847"></a>

## absl::random_internal::RandenPool::Generate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pool_urbg.h, строка 58 · prototype

```
result_type absl::random_internal::RandenPool::Generate()
```

Комментарий исходника

```
Generate returns a single value.
```

<a id="sym-2030848"></a>

## absl::random_internal::PoolURBG::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pool_urbg.h, строка 91 · function

```
absl::random_internal::PoolURBG::result_type(min)
```

AST · строки 91–93

```
92 Возвращает (std::numeric_limits<result_type>::min)()
```

<a id="sym-2030849"></a>

## absl::random_internal::PoolURBG::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pool_urbg.h, строка 95 · function

```
absl::random_internal::PoolURBG::result_type(max)
```

AST · строки 95–97

```
96 Возвращает (std::numeric_limits<result_type>::max)()
```

<a id="sym-2030850"></a>

## absl::random_internal::PoolURBG::PoolURBG

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pool_urbg.h, строка 99 · function

```
absl::random_internal::PoolURBG::PoolURBG()
```

AST · строки 99–99

```
99 Инициализирует — : next_(kInitialBuffer)
99 Пустое тело функции.
```

<a id="sym-2030851"></a>

## absl::random_internal::PoolURBG::PoolURBG

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pool_urbg.h, строка 102 · function

```
absl::random_internal::PoolURBG::PoolURBG(const PoolURBG &)
```

AST · строки 102–102

```
102 Инициализирует — : next_(kInitialBuffer)
102 Пустое тело функции.
```

<a id="sym-2030852"></a>

## absl::random_internal::PoolURBG::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pool_urbg.h, строка 103 · function

```
const PoolURBG & absl::random_internal::PoolURBG::operator =(const PoolURBG &)
```

Границы Ctags · строки 103–106

```
104 Записывает в next_ значение kInitialBuffer
105 Возвращает *this
```

<a id="sym-2030853"></a>

## absl::random_internal::PoolURBG::PoolURBG

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pool_urbg.h, строка 109 · prototype

```
absl::random_internal::PoolURBG::PoolURBG(PoolURBG &&)
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2030854"></a>

## absl::random_internal::PoolURBG::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pool_urbg.h, строка 110 · prototype

```
PoolURBG & absl::random_internal::PoolURBG::operator =(PoolURBG &&)
```

Явное объявление · строки 110–110

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2030855"></a>

## absl::random_internal::PoolURBG::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/pool_urbg.h, строка 112 · function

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

<a id="sym-2030856"></a>

## absl::random_internal::Randen::~Randen

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen.h, строка 40 · prototype

```
absl::random_internal::Randen::~Randen()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2030857"></a>

## absl::random_internal::Randen::Randen

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen.h, строка 42 · prototype

```
absl::random_internal::Randen::Randen()
```

Реализация для этой записи пока не установлена.

<a id="sym-2030858"></a>

## absl::random_internal::Randen::Generate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen.h, строка 47 · function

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

<a id="sym-2030859"></a>

## absl::random_internal::Randen::Absorb

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen.h, строка 68 · function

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

<a id="sym-2030860"></a>

## absl::random_internal::CPUSupportsRandenHwAes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen_detect.h, строка 27 · prototype

```
bool absl::random_internal::CPUSupportsRandenHwAes()
```

Комментарий исходника

```
Returns whether the current CPU supports RandenHwAes implementation.
This typically involves supporting cryptographic extensions on whichever
platform is currently running.
```

<a id="sym-2030861"></a>

## absl::random_internal::randen_engine::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen_engine.h, строка 53 · function

```
absl::random_internal::randen_engine::result_type(min)
```

AST · строки 53–55

```
54 Возвращает (std::numeric_limits<result_type>::min)()
```

<a id="sym-2030862"></a>

## absl::random_internal::randen_engine::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen_engine.h, строка 57 · function

```
absl::random_internal::randen_engine::result_type(max)
```

AST · строки 57–59

```
58 Возвращает (std::numeric_limits<result_type>::max)()
```

<a id="sym-2030863"></a>

## absl::random_internal::randen_engine::randen_engine

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen_engine.h, строка 61 · function

```
absl::random_internal::randen_engine::randen_engine()
```

AST · строки 61–61

```
61 Инициализирует — : randen_engine(0)
61 Пустое тело функции.
```

<a id="sym-2030864"></a>

## absl::random_internal::randen_engine::randen_engine

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen_engine.h, строка 62 · function

```
absl::random_internal::randen_engine::randen_engine(result_type seed_value)
```

Передаёт управление seed с аргументами seed_value. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает seed(seed_value)
```

<a id="sym-2030865"></a>

## absl::random_internal::randen_engine::randen_engine

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen_engine.h, строка 67 · function

```
absl::random_internal::randen_engine::randen_engine(SeedSequence && seq)
```

Передаёт управление seed с аргументами seq. Сам вызов записан как отдельная инструкция.

AST · строки 67–69

```
68 Вызывает seed(seq)
```

<a id="sym-2030866"></a>

## absl::random_internal::randen_engine::randen_engine

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen_engine.h, строка 72 · function

```
absl::random_internal::randen_engine::randen_engine(const randen_engine & other)
```

AST · строки 72–75

```
73 Инициализирует — : next_(other.next_), impl_(other.impl_)
74 Вызывает std::memcpy(state(), other.state(), kStateSizeT * sizeof(result_type))
```

<a id="sym-2030867"></a>

## absl::random_internal::randen_engine::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen_engine.h, строка 76 · function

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

<a id="sym-2030868"></a>

## absl::random_internal::randen_engine::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen_engine.h, строка 84 · function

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

<a id="sym-2030869"></a>

## absl::random_internal::randen_engine::seed

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen_engine.h, строка 97 · function

```
absl::enable_if_t<!std::is_convertible<SeedSequence,result_type>::value> absl::random_internal::randen_engine::seed(SeedSequence && seq)
```

AST · строки 97–101

```
99 Вызывает seed()
100 Вызывает reseed(seq)
```

<a id="sym-2030870"></a>

## absl::random_internal::randen_engine::seed

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen_engine.h, строка 103 · function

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

<a id="sym-2030871"></a>

## absl::random_internal::randen_engine::reseed

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen_engine.h, строка 116 · function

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

<a id="sym-2030872"></a>

## absl::random_internal::randen_engine::discard

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen_engine.h, строка 168 · function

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

<a id="sym-2030873"></a>

## absl::random_internal::randen_engine::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen_engine.h, строка 183 · function

```
bool absl::random_internal::randen_engine::operator ==(const randen_engine & other) const
```

AST · строки 183–187

```
184 Объявляет — const auto* begin = state();
185 Возвращает next_ == other.next_ && std::equal(begin, begin + kStateSizeT, other.state())
```

<a id="sym-2030874"></a>

## absl::random_internal::randen_engine::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen_engine.h, строка 189 · function

```
bool absl::random_internal::randen_engine::operator !=(const randen_engine & other) const
```

AST · строки 189–191

```
190 Возвращает !(*this == other)
```

<a id="sym-2030875"></a>

## absl::random_internal::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen_engine.h, строка 194 · function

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

<a id="sym-2030876"></a>

## absl::random_internal::operator >>

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen_engine.h, строка 213 · function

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

<a id="sym-2030877"></a>

## absl::random_internal::randen_engine::state

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen_engine.h, строка 244 · function

```
result_type * absl::random_internal::randen_engine::state()
```

AST · строки 244–248

```
245 Возвращает reinterpret_cast<result_type*>( (reinterpret_cast<uintptr_t>(&raw_state_) & 0xf) ? (raw_state_ + 8) : raw_state_)
```

<a id="sym-2030878"></a>

## absl::random_internal::randen_engine::state

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen_engine.h, строка 249 · function

```
const result_type * absl::random_internal::randen_engine::state() const
```

AST · строки 249–251

```
250 Возвращает const_cast<randen_engine*>(this)->state()
```

<a id="sym-2030879"></a>

## absl::random_internal::RandenHwAes::Generate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen_hwaes.h, строка 36 · prototype

```
void absl::random_internal::RandenHwAes::Generate(const void * keys,void * state_void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030880"></a>

## absl::random_internal::RandenHwAes::Absorb

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen_hwaes.h, строка 37 · prototype

```
void absl::random_internal::RandenHwAes::Absorb(const void * seed_void,void * state_void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030881"></a>

## absl::random_internal::RandenHwAes::GetKeys

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen_hwaes.h, строка 38 · prototype

```
const void * absl::random_internal::RandenHwAes::GetKeys()
```

Реализация для этой записи пока не установлена.

<a id="sym-2030882"></a>

## absl::random_internal::HasRandenHwAesImplementation

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen_hwaes.h, строка 44 · prototype

```
bool absl::random_internal::HasRandenHwAesImplementation()
```

Комментарий исходника

```
HasRandenHwAesImplementation returns true when there is an accelerated
implementation, and false otherwise.  If there is no implementation,
then attempting to use it will abort the program.
```

<a id="sym-2030883"></a>

## absl::random_internal::RandenSlow::Generate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen_slow.h, строка 31 · prototype

```
void absl::random_internal::RandenSlow::Generate(const void * keys,void * state_void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030884"></a>

## absl::random_internal::RandenSlow::Absorb

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen_slow.h, строка 32 · prototype

```
void absl::random_internal::RandenSlow::Absorb(const void * seed_void,void * state_void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030885"></a>

## absl::random_internal::RandenSlow::GetKeys

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/randen_slow.h, строка 33 · prototype

```
const void * absl::random_internal::RandenSlow::GetKeys()
```

Реализация для этой записи пока не установлена.

<a id="sym-2030886"></a>

## absl::random_internal::SaltedSeedSeq::SaltedSeedSeq

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/salted_seed_seq.h, строка 51 · function

```
absl::random_internal::SaltedSeedSeq::SaltedSeedSeq()
```

AST · строки 51–51

```
51 Инициализирует — : seq_(absl::make_unique<SSeq>())
51 Пустое тело функции.
```

<a id="sym-2030887"></a>

## absl::random_internal::SaltedSeedSeq::SaltedSeedSeq

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/salted_seed_seq.h, строка 54 · function

```
absl::random_internal::SaltedSeedSeq::SaltedSeedSeq(Iterator begin,Iterator end)
```

AST · строки 54–55

```
55 Инициализирует — : seq_(absl::make_unique<SSeq>(begin, end))
55 Пустое тело функции.
```

<a id="sym-2030888"></a>

## absl::random_internal::SaltedSeedSeq::SaltedSeedSeq

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/salted_seed_seq.h, строка 58 · function

```
absl::random_internal::SaltedSeedSeq::SaltedSeedSeq(std::initializer_list<T> il)
```

AST · строки 58–59

```
59 Инициализирует — : SaltedSeedSeq(il.begin(), il.end())
59 Пустое тело функции.
```

<a id="sym-2030889"></a>

## absl::random_internal::SaltedSeedSeq::SaltedSeedSeq

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/salted_seed_seq.h, строка 61 · prototype

```
absl::random_internal::SaltedSeedSeq::SaltedSeedSeq(const SaltedSeedSeq &)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2030890"></a>

## absl::random_internal::SaltedSeedSeq::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/salted_seed_seq.h, строка 62 · prototype

```
SaltedSeedSeq & absl::random_internal::SaltedSeedSeq::operator =(const SaltedSeedSeq &)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2030891"></a>

## absl::random_internal::SaltedSeedSeq::SaltedSeedSeq

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/salted_seed_seq.h, строка 64 · prototype

```
absl::random_internal::SaltedSeedSeq::SaltedSeedSeq(SaltedSeedSeq &&)
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2030892"></a>

## absl::random_internal::SaltedSeedSeq::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/salted_seed_seq.h, строка 65 · prototype

```
SaltedSeedSeq & absl::random_internal::SaltedSeedSeq::operator =(SaltedSeedSeq &&)
```

Явное объявление · строки 65–65

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2030893"></a>

## absl::random_internal::SaltedSeedSeq::generate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/salted_seed_seq.h, строка 68 · function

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

<a id="sym-2030894"></a>

## absl::random_internal::SaltedSeedSeq::param

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/salted_seed_seq.h, строка 86 · function

```
void absl::random_internal::SaltedSeedSeq::param(OutIterator out) const
```

Передаёт управление seq_->param с аргументами out. Сам вызов записан как отдельная инструкция.

AST · строки 86–88

```
87 Вызывает seq_->param(out)
```

<a id="sym-2030895"></a>

## absl::random_internal::SaltedSeedSeq::size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/salted_seed_seq.h, строка 90 · function

```
size_t absl::random_internal::SaltedSeedSeq::size() const
```

Возвращает результат seq_->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает seq_->size()
```

<a id="sym-2030896"></a>

## absl::random_internal::SaltedSeedSeq::generate_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/salted_seed_seq.h, строка 100 · function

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

<a id="sym-2030897"></a>

## absl::random_internal::SaltedSeedSeq::generate_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/salted_seed_seq.h, строка 113 · function

```
void absl::random_internal::SaltedSeedSeq::generate_impl(DefaultTag,RandomAccessIterator begin,RandomAccessIterator,size_t n)
```

AST · строки 113–120

```
117 Объявляет — absl::InlinedVector<uint32_t, 8> data(n, 0);
118 Вызывает generate_impl(ContiguousAndUint32Tag{}, data.begin(), data.end(), n)
119 Вызывает std::copy(data.begin(), data.end(), begin)
```

<a id="sym-2030898"></a>

## absl::random_internal::MakeSaltedSeedSeq

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/salted_seed_seq.h, строка 152 · function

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

<a id="sym-2030899"></a>

## absl::random_internal::SeedBitsToBlocks

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/seed_material.h, строка 35 · function

```
size_t absl::random_internal::SeedBitsToBlocks(size_t seed_size)
```

AST · строки 35–37

```
36 Возвращает (seed_size + 31) / 32
```

<a id="sym-2030900"></a>

## absl::random_internal::ReadSeedMaterialFromOSEntropy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/seed_material.h, строка 58 · prototype

```
ABSL_MUST_USE_RESULT bool absl::random_internal::ReadSeedMaterialFromOSEntropy(absl::Span<uint32_t> values)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030901"></a>

## absl::random_internal::ReadSeedMaterialFromURBG

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/seed_material.h, строка 68 · function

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

<a id="sym-2030902"></a>

## absl::random_internal::MixIntoSeedMaterial

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/seed_material.h, строка 90 · prototype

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

<a id="sym-2030903"></a>

## absl::random_internal::GetSaltMaterial

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/seed_material.h, строка 98 · prototype

```
absl::optional<uint32_t> absl::random_internal::GetSaltMaterial()
```

Комментарий исходника

```
Returns salt value.

Salt is obtained only once and stored in static variable.

May return empty value if optaining the salt was not possible.
```

<a id="sym-2030904"></a>

## absl::random_internal::sequence_urbg::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/sequence_urbg.h, строка 37 · function

```
absl::random_internal::sequence_urbg::result_type(min)
```

AST · строки 37–39

```
38 Возвращает (std::numeric_limits<result_type>::min)()
```

<a id="sym-2030905"></a>

## absl::random_internal::sequence_urbg::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/sequence_urbg.h, строка 40 · function

```
absl::random_internal::sequence_urbg::result_type(max)
```

AST · строки 40–42

```
41 Возвращает (std::numeric_limits<result_type>::max)()
```

<a id="sym-2030906"></a>

## absl::random_internal::sequence_urbg::sequence_urbg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/sequence_urbg.h, строка 44 · function

```
absl::random_internal::sequence_urbg::sequence_urbg(std::initializer_list<result_type> data)
```

AST · строки 44–44

```
44 Инициализирует — : i_(0), data_(data)
44 Пустое тело функции.
```

<a id="sym-2030907"></a>

## absl::random_internal::sequence_urbg::reset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/sequence_urbg.h, строка 45 · function

```
void absl::random_internal::sequence_urbg::reset()
```

Выполняет присваивание i_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–45

```
45 Записывает в i_ значение 0
```

<a id="sym-2030908"></a>

## absl::random_internal::sequence_urbg::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/sequence_urbg.h, строка 47 · function

```
result_type absl::random_internal::sequence_urbg::operator ()()
```

AST · строки 47–47

```
47 Возвращает data_[i_++ % data_.size()]
```

<a id="sym-2030909"></a>

## absl::random_internal::sequence_urbg::invocations

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/sequence_urbg.h, строка 49 · function

```
size_t absl::random_internal::sequence_urbg::invocations() const
```

AST · строки 49–49

```
49 Возвращает i_
```

<a id="sym-2030910"></a>

## absl::random_internal::is_widening_convertible::rank

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/traits.h, строка 50 · function

```
int absl::random_internal::is_widening_convertible::rank()
```

AST · строки 50–53

```
51 Возвращает !std::numeric_limits<T>::is_integer + std::numeric_limits<T>::is_signed
```

<a id="sym-2030911"></a>

## absl::random_internal::BitWidth

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/traits.h, строка 133 · function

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

<a id="sym-2030912"></a>

## absl::random_internal::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/uniform_helper.h, строка 43 · function

```
bool absl::random_internal::operator ==(TagTypeCompare<T>,TagTypeCompare<T>)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–46

```
45 Возвращает true
```

<a id="sym-2030913"></a>

## absl::random_internal::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/uniform_helper.h, строка 48 · function

```
bool absl::random_internal::operator !=(TagTypeCompare<T>,TagTypeCompare<T>)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–50

```
49 Возвращает false
```

<a id="sym-2030914"></a>

## absl::random_internal::uniform_lower_bound

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/uniform_helper.h, строка 107 · function

```
absl::random_internal::uniform_lower_bound(Tag,IntType a,IntType)
```

AST · строки 107–109

```
108 Возвращает a < (std::numeric_limits<IntType>::max)() ? (a + 1) : a
```

<a id="sym-2030915"></a>

## absl::random_internal::uniform_lower_bound

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/uniform_helper.h, строка 118 · function

```
absl::random_internal::uniform_lower_bound(Tag,FloatType a,FloatType b)
```

Возвращает результат std::nextafter с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–120

```
119 Возвращает std::nextafter(a, b)
```

<a id="sym-2030916"></a>

## absl::random_internal::uniform_lower_bound

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/uniform_helper.h, строка 127 · function

```
absl::random_internal::uniform_lower_bound(Tag,NumType a,NumType)
```

AST · строки 127–129

```
128 Возвращает a
```

<a id="sym-2030917"></a>

## absl::random_internal::uniform_upper_bound

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/uniform_helper.h, строка 138 · function

```
absl::random_internal::uniform_upper_bound(Tag,IntType,IntType b)
```

AST · строки 138–140

```
139 Возвращает b > (std::numeric_limits<IntType>::min)() ? (b - 1) : b
```

<a id="sym-2030918"></a>

## absl::random_internal::uniform_upper_bound

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/uniform_helper.h, строка 149 · function

```
absl::random_internal::uniform_upper_bound(Tag,FloatType,FloatType b)
```

AST · строки 149–151

```
150 Возвращает b
```

<a id="sym-2030919"></a>

## absl::random_internal::uniform_upper_bound

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/uniform_helper.h, строка 160 · function

```
absl::random_internal::uniform_upper_bound(Tag,IntType,IntType b)
```

AST · строки 160–162

```
161 Возвращает b
```

<a id="sym-2030920"></a>

## absl::random_internal::uniform_upper_bound

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/uniform_helper.h, строка 171 · function

```
absl::random_internal::uniform_upper_bound(Tag,FloatType,FloatType b)
```

AST · строки 171–173

```
172 Возвращает std::nextafter(b, (std::numeric_limits<FloatType>::max)())
```

<a id="sym-2030921"></a>

## absl::random_internal::is_uniform_range_valid

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/uniform_helper.h, строка 199 · function

```
absl::enable_if_t<std::is_floating_point<FloatType>::value,bool> absl::random_internal::is_uniform_range_valid(FloatType a,FloatType b)
```

AST · строки 199–201

```
200 Возвращает a <= b && std::isfinite(b - a)
```

<a id="sym-2030922"></a>

## absl::random_internal::is_uniform_range_valid

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/uniform_helper.h, строка 205 · function

```
absl::enable_if_t<IsIntegral<IntType>::value,bool> absl::random_internal::is_uniform_range_valid(IntType a,IntType b)
```

Результат определяет оператор <= для левого операнда a и правого операнда b.

AST · строки 205–207

```
206 Возвращает a <= b
```

<a id="sym-2030923"></a>

## absl::random_internal::UniformDistributionWrapper::UniformDistributionWrapper

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/uniform_helper.h, строка 225 · function

```
absl::random_internal::UniformDistributionWrapper::UniformDistributionWrapper(TagType,NumType lo,NumType hi)
```

AST · строки 225–228

```
226 Инициализирует — : UniformDistribution<NumType>( uniform_lower_bound<NumType>(TagType{}, lo, hi), uniform_upper_bound<NumType>(TagType{}, lo, hi))
228 Пустое тело функции.
```

<a id="sym-2030924"></a>

## absl::random_internal::UniformDistributionWrapper::UniformDistributionWrapper

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/uniform_helper.h, строка 230 · function

```
absl::random_internal::UniformDistributionWrapper::UniformDistributionWrapper(NumType lo,NumType hi)
```

AST · строки 230–233

```
231 Инициализирует — : UniformDistribution<NumType>( uniform_lower_bound<NumType>(IntervalClosedOpenTag(), lo, hi), uniform_upper_bound<NumType>(IntervalClosedOpenTag(), lo, hi))
233 Пустое тело функции.
```

<a id="sym-2030925"></a>

## absl::random_internal::UniformDistributionWrapper::UniformDistributionWrapper

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/uniform_helper.h, строка 235 · function

```
absl::random_internal::UniformDistributionWrapper::UniformDistributionWrapper()
```

AST · строки 235–237

```
236 Инициализирует — : UniformDistribution<NumType>(std::numeric_limits<NumType>::lowest(), (std::numeric_limits<NumType>::max)())
237 Пустое тело функции.
```

<a id="sym-2030926"></a>

## absl::random_internal::wide_multiply::multiply

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/wide_multiply.h, строка 44 · function

```
result_type absl::random_internal::wide_multiply::multiply(input_type a,input_type b)
```

AST · строки 44–46

```
45 Возвращает static_cast<result_type>(a) * b
```

<a id="sym-2030927"></a>

## absl::random_internal::wide_multiply::hi

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/wide_multiply.h, строка 48 · function

```
input_type absl::random_internal::wide_multiply::hi(result_type r)
```

AST · строки 48–50

```
49 Возвращает static_cast<input_type>(r >> kN)
```

<a id="sym-2030928"></a>

## absl::random_internal::wide_multiply::lo

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/wide_multiply.h, строка 51 · function

```
input_type absl::random_internal::wide_multiply::lo(result_type r)
```

AST · строки 51–51

```
51 Возвращает static_cast<input_type>(r)
```

<a id="sym-2030929"></a>

## absl::random_internal::MultiplyU128ToU256

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/wide_multiply.h, строка 58 · function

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

<a id="sym-2030930"></a>

## absl::random_internal::wide_multiply::multiply

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/wide_multiply.h, строка 84 · function

```
result_type absl::random_internal::wide_multiply::multiply(input_type a,input_type b)
```

Возвращает результат MultiplyU128ToU256 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–86

```
85 Возвращает MultiplyU128ToU256(a, b)
```

<a id="sym-2030931"></a>

## absl::random_internal::wide_multiply::hi

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/wide_multiply.h, строка 88 · function

```
input_type absl::random_internal::wide_multiply::hi(result_type r)
```

AST · строки 88–88

```
88 Возвращает r.hi
```

<a id="sym-2030932"></a>

## absl::random_internal::wide_multiply::lo

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/internal/wide_multiply.h, строка 89 · function

```
input_type absl::random_internal::wide_multiply::lo(result_type r)
```

AST · строки 89–89

```
89 Возвращает r.lo
```

<a id="sym-2030933"></a>

## absl::log_uniform_int_distribution::param_type::param_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/log_uniform_int_distribution.h, строка 56 · function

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

<a id="sym-2030934"></a>

## absl::log_uniform_int_distribution::param_type::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/log_uniform_int_distribution.h, строка 90 · function

```
absl::log_uniform_int_distribution::param_type::result_type(min)
```

AST · строки 90–90

```
90 Возвращает min_
```

<a id="sym-2030935"></a>

## absl::log_uniform_int_distribution::param_type::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/log_uniform_int_distribution.h, строка 91 · function

```
absl::log_uniform_int_distribution::param_type::result_type(max)
```

AST · строки 91–91

```
91 Возвращает max_
```

<a id="sym-2030936"></a>

## absl::log_uniform_int_distribution::param_type::base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/log_uniform_int_distribution.h, строка 92 · function

```
result_type absl::log_uniform_int_distribution::param_type::base() const
```

AST · строки 92–92

```
92 Возвращает base_
```

<a id="sym-2030937"></a>

## absl::log_uniform_int_distribution::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/log_uniform_int_distribution.h, строка 94 · function

```
bool absl::log_uniform_int_distribution::operator ==(const param_type & a,const param_type & b)
```

AST · строки 94–96

```
95 Возвращает a.min_ == b.min_ && a.max_ == b.max_ && a.base_ == b.base_
```

<a id="sym-2030938"></a>

## absl::log_uniform_int_distribution::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/log_uniform_int_distribution.h, строка 98 · function

```
bool absl::log_uniform_int_distribution::operator !=(const param_type & a,const param_type & b)
```

AST · строки 98–100

```
99 Возвращает !(a == b)
```

<a id="sym-2030939"></a>

## absl::log_uniform_int_distribution::param_type::log_range

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/log_uniform_int_distribution.h, строка 105 · function

```
int absl::log_uniform_int_distribution::param_type::log_range() const
```

AST · строки 105–105

```
105 Возвращает log_range_
```

<a id="sym-2030940"></a>

## absl::log_uniform_int_distribution::param_type::range

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/log_uniform_int_distribution.h, строка 106 · function

```
unsigned_type absl::log_uniform_int_distribution::param_type::range() const
```

AST · строки 106–106

```
106 Возвращает range_
```

<a id="sym-2030941"></a>

## absl::log_uniform_int_distribution::log_uniform_int_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/log_uniform_int_distribution.h, строка 119 · function

```
absl::log_uniform_int_distribution::log_uniform_int_distribution()
```

AST · строки 119–119

```
119 Инициализирует — : log_uniform_int_distribution(0)
119 Пустое тело функции.
```

<a id="sym-2030942"></a>

## absl::log_uniform_int_distribution::log_uniform_int_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/log_uniform_int_distribution.h, строка 121 · function

```
absl::log_uniform_int_distribution::log_uniform_int_distribution(result_type min,result_type max=(std::numeric_limits<result_type>::max)(),result_type base=2)
```

AST · строки 121–125

```
125 Инициализирует — : param_(min, max, base)
125 Пустое тело функции.
```

<a id="sym-2030943"></a>

## absl::log_uniform_int_distribution::log_uniform_int_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/log_uniform_int_distribution.h, строка 127 · function

```
absl::log_uniform_int_distribution::log_uniform_int_distribution(const param_type & p)
```

AST · строки 127–127

```
127 Инициализирует — : param_(p)
127 Пустое тело функции.
```

<a id="sym-2030944"></a>

## absl::log_uniform_int_distribution::reset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/log_uniform_int_distribution.h, строка 129 · function

```
void absl::log_uniform_int_distribution::reset()
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-2030945"></a>

## absl::log_uniform_int_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/log_uniform_int_distribution.h, строка 133 · function

```
result_type absl::log_uniform_int_distribution::operator ()(URBG & g)
```

AST · строки 133–135

```
134 Возвращает (*this)(g, param_)
```

<a id="sym-2030946"></a>

## absl::log_uniform_int_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/log_uniform_int_distribution.h, строка 138 · function

```
result_type absl::log_uniform_int_distribution::operator ()(URBG & g,const param_type & p)
```

AST · строки 138–141

```
140 Возвращает static_cast<result_type>((p.min)() + Generate(g, p))
```

<a id="sym-2030947"></a>

## absl::log_uniform_int_distribution::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/log_uniform_int_distribution.h, строка 143 · function

```
absl::log_uniform_int_distribution::result_type(min)
```

AST · строки 143–143

```
143 Возвращает (param_.min)()
```

<a id="sym-2030948"></a>

## absl::log_uniform_int_distribution::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/log_uniform_int_distribution.h, строка 144 · function

```
absl::log_uniform_int_distribution::result_type(max)
```

AST · строки 144–144

```
144 Возвращает (param_.max)()
```

<a id="sym-2030949"></a>

## absl::log_uniform_int_distribution::base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/log_uniform_int_distribution.h, строка 145 · function

```
result_type absl::log_uniform_int_distribution::base() const
```

Возвращает результат param_.base без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает param_.base()
```

<a id="sym-2030950"></a>

## absl::log_uniform_int_distribution::param

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/log_uniform_int_distribution.h, строка 147 · function

```
param_type absl::log_uniform_int_distribution::param() const
```

AST · строки 147–147

```
147 Возвращает param_
```

<a id="sym-2030951"></a>

## absl::log_uniform_int_distribution::param

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/log_uniform_int_distribution.h, строка 148 · function

```
void absl::log_uniform_int_distribution::param(const param_type & p)
```

Выполняет присваивание param_ из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 148–148

```
148 Записывает в param_ значение p
```

<a id="sym-2030952"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/log_uniform_int_distribution.h, строка 150 · function

```
bool absl::operator ==(const log_uniform_int_distribution & a,const log_uniform_int_distribution & b)
```

Результат определяет оператор == для левого операнда a.param_ и правого операнда b.param_.

AST · строки 150–153

```
152 Возвращает a.param_ == b.param_
```

<a id="sym-2030953"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/log_uniform_int_distribution.h, строка 154 · function

```
bool absl::operator !=(const log_uniform_int_distribution & a,const log_uniform_int_distribution & b)
```

Результат определяет оператор != для левого операнда a.param_ и правого операнда b.param_.

AST · строки 154–157

```
156 Возвращает a.param_ != b.param_
```

<a id="sym-2030954"></a>

## absl::log_uniform_int_distribution::Generate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/log_uniform_int_distribution.h, строка 163 · prototype

```
unsigned_type absl::log_uniform_int_distribution::Generate(URNG & g,const param_type & p)
```

Комментарий исходника

```
Returns a log-uniform variate in the range [0, p.range()]. The caller
should add min() to shift the result to the correct range.
```

<a id="sym-2030955"></a>

## absl::log_uniform_int_distribution::Generate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/log_uniform_int_distribution.h, строка 172 · function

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

<a id="sym-2030956"></a>

## absl::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/log_uniform_int_distribution.h, строка 217 · function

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

<a id="sym-2030957"></a>

## absl::operator >>

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/log_uniform_int_distribution.h, строка 230 · function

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

<a id="sym-2030958"></a>

## absl::MockingBitGen::MockingBitGen

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/mocking_bit_gen.h, строка 106 · prototype

```
absl::MockingBitGen::MockingBitGen()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2030959"></a>

## absl::MockingBitGen::~MockingBitGen

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/mocking_bit_gen.h, строка 107 · prototype

```
absl::MockingBitGen::~MockingBitGen()
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2030960"></a>

## absl::MockingBitGen::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/mocking_bit_gen.h, строка 112 · function

```
absl::MockingBitGen::result_type(min)
```

AST · строки 112–112

```
112 Возвращает (absl::BitGen::min)()
```

<a id="sym-2030961"></a>

## absl::MockingBitGen::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/mocking_bit_gen.h, строка 113 · function

```
absl::MockingBitGen::result_type(max)
```

AST · строки 113–113

```
113 Возвращает (absl::BitGen::max)()
```

<a id="sym-2030962"></a>

## absl::MockingBitGen::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/mocking_bit_gen.h, строка 114 · function

```
result_type absl::MockingBitGen::operator ()()
```

Возвращает результат gen_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает gen_()
```

<a id="sym-2030963"></a>

## absl::MockingBitGen::GetMockFnType

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/mocking_bit_gen.h, строка 120 · prototype

```
::testing::MockFunction<ResultT (Args...)> absl::MockingBitGen::GetMockFnType(ResultT,std::tuple<Args...>)
```

Комментарий исходника

```
GetMockFnType returns the testing::MockFunction for a result and tuple.
This method only exists for type deduction and is otherwise unimplemented.
```

<a id="sym-2030964"></a>

## absl::MockingBitGen::MockFnCaller::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/mocking_bit_gen.h, строка 135 · function

```
ResultT absl::MockingBitGen::MockFnCaller::operator ()(Args...args)
```

AST · строки 135–137

```
136 Возвращает fn->Call(std::move(args)...)
```

<a id="sym-2030965"></a>

## absl::MockingBitGen::FunctionHolder::~FunctionHolder

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/mocking_bit_gen.h, строка 145 · prototype

```
absl::MockingBitGen::FunctionHolder::~FunctionHolder()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2030966"></a>

## absl::MockingBitGen::FunctionHolder::Apply

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/mocking_bit_gen.h, строка 149 · prototype

```
void absl::MockingBitGen::FunctionHolder::Apply(void * args_tuple,void * result)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2030967"></a>

## absl::MockingBitGen::FunctionHolderImpl::Apply

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/mocking_bit_gen.h, строка 156 · function

```
void absl::MockingBitGen::FunctionHolderImpl::Apply(void * args_tuple,void * result)
```

AST · строки 156–163

```
160 Записывает в *static_cast<ResultT*>(result) значение absl::apply(MockFnCaller<MockFnType, ResultT, ArgTupleT>{&mock_fn_}, *static_cast<ArgTupleT*>(args_tuple))
```

<a id="sym-2030968"></a>

## absl::MockingBitGen::RegisterMock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/mocking_bit_gen.h, строка 179 · function

```
decltype(GetMockFnType (std::declval<ResultT> (),std::declval<ArgTupleT> ())) & absl::MockingBitGen::RegisterMock(SelfT &,base_internal::FastTypeIdType type)
```

AST · строки 179–203

```
182 Операция — using MockFnType = decltype(GetMockFnType(std::declval<ResultT>(), std::declval<ArgTupleT>()));
185 Операция — using WrappedFnType = absl::conditional_t< std::is_same<SelfT, ::testing::NiceMock<absl::MockingBitGen>>::value, ::testing::NiceMock<MockFnType>, absl::conditional_t< std::is_same<SelfT, ::testing::NaggyMock<absl::MockingBitGen>>::value, ::testing::NaggyMock<MockFnType>, absl::conditional_t< std::is_same<SelfT, ::testing::StrictMock<absl::MockingBitGen>>::value, ::testing::StrictMock<MockFnType>, MockFnType>>>;
197 Операция — using ImplT = FunctionHolderImpl<WrappedFnType, ResultT, ArgTupleT>;
198 Объявляет — auto& mock = mocks_[type];
199 Если (!mock)
200   Записывает в mock значение absl::make_unique<ImplT>()
202 Возвращает static_cast<ImplT*>(mock.get())->mock_fn_
```

<a id="sym-2030969"></a>

## absl::MockingBitGen::InvokeMock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/mocking_bit_gen.h, строка 216 · function

```
bool absl::MockingBitGen::InvokeMock(base_internal::FastTypeIdType type,void * args_tuple,void * result)
```

AST · строки 216–223

```
219 Объявляет — auto it = mocks_.find(type);
220 Если (it == mocks_.end())
220   Возвращает false
221 Вызывает it->second->Apply(args_tuple, result)
222 Возвращает true
```

<a id="sym-2030970"></a>

## absl::poisson_distribution::param_type::param_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/poisson_distribution.h, строка 62 · prototype

```
absl::poisson_distribution::param_type::param_type(double mean=1.0)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030987)

<a id="sym-2030971"></a>

## absl::poisson_distribution::param_type::mean

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/poisson_distribution.h, строка 64 · function

```
double absl::poisson_distribution::param_type::mean() const
```

AST · строки 64–64

```
64 Возвращает mean_
```

<a id="sym-2030972"></a>

## absl::poisson_distribution::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/poisson_distribution.h, строка 66 · function

```
bool absl::poisson_distribution::operator ==(const param_type & a,const param_type & b)
```

Результат определяет оператор == для левого операнда a.mean_ и правого операнда b.mean_.

AST · строки 66–68

```
67 Возвращает a.mean_ == b.mean_
```

<a id="sym-2030973"></a>

## absl::poisson_distribution::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/poisson_distribution.h, строка 70 · function

```
bool absl::poisson_distribution::operator !=(const param_type & a,const param_type & b)
```

AST · строки 70–72

```
71 Возвращает !(a == b)
```

<a id="sym-2030974"></a>

## absl::poisson_distribution::poisson_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/poisson_distribution.h, строка 89 · function

```
absl::poisson_distribution::poisson_distribution()
```

AST · строки 89–89

```
89 Инициализирует — : poisson_distribution(1.0)
89 Пустое тело функции.
```

<a id="sym-2030975"></a>

## absl::poisson_distribution::poisson_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/poisson_distribution.h, строка 91 · function

```
absl::poisson_distribution::poisson_distribution(double mean)
```

AST · строки 91–91

```
91 Инициализирует — : param_(mean)
91 Пустое тело функции.
```

<a id="sym-2030976"></a>

## absl::poisson_distribution::poisson_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/poisson_distribution.h, строка 93 · function

```
absl::poisson_distribution::poisson_distribution(const param_type & p)
```

AST · строки 93–93

```
93 Инициализирует — : param_(p)
93 Пустое тело функции.
```

<a id="sym-2030977"></a>

## absl::poisson_distribution::reset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/poisson_distribution.h, строка 95 · function

```
void absl::poisson_distribution::reset()
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-2030978"></a>

## absl::poisson_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/poisson_distribution.h, строка 99 · function

```
result_type absl::poisson_distribution::operator ()(URBG & g)
```

AST · строки 99–101

```
100 Возвращает (*this)(g, param_)
```

<a id="sym-2030979"></a>

## absl::poisson_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/poisson_distribution.h, строка 104 · prototype

```
result_type absl::poisson_distribution::operator ()(URBG & g,const param_type & p)
```

[Разбор связанной реализации](symbols-2031.md#sym-2030988)

<a id="sym-2030980"></a>

## absl::poisson_distribution::param

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/poisson_distribution.h, строка 107 · function

```
param_type absl::poisson_distribution::param() const
```

AST · строки 107–107

```
107 Возвращает param_
```

<a id="sym-2030981"></a>

## absl::poisson_distribution::param

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/poisson_distribution.h, строка 108 · function

```
void absl::poisson_distribution::param(const param_type & p)
```

Выполняет присваивание param_ из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–108

```
108 Записывает в param_ значение p
```

<a id="sym-2030982"></a>

## absl::poisson_distribution::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/poisson_distribution.h, строка 110 · function

```
absl::poisson_distribution::result_type(min)
```

AST · строки 110–110

```
110 Возвращает 0
```

<a id="sym-2030983"></a>

## absl::poisson_distribution::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/poisson_distribution.h, строка 111 · function

```
absl::poisson_distribution::result_type(max)
```

AST · строки 111–111

```
111 Возвращает (std::numeric_limits<result_type>::max)()
```

<a id="sym-2030984"></a>

## absl::poisson_distribution::mean

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/poisson_distribution.h, строка 113 · function

```
double absl::poisson_distribution::mean() const
```

Возвращает результат param_.mean без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает param_.mean()
```

<a id="sym-2030985"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/poisson_distribution.h, строка 115 · function

```
bool absl::operator ==(const poisson_distribution & a,const poisson_distribution & b)
```

Результат определяет оператор == для левого операнда a.param_ и правого операнда b.param_.

AST · строки 115–118

```
117 Возвращает a.param_ == b.param_
```

<a id="sym-2030986"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/poisson_distribution.h, строка 119 · function

```
bool absl::operator !=(const poisson_distribution & a,const poisson_distribution & b)
```

Результат определяет оператор != для левого операнда a.param_ и правого операнда b.param_.

AST · строки 119–122

```
121 Возвращает a.param_ != b.param_
```

<a id="sym-2030987"></a>

## absl::poisson_distribution::param_type::param_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/poisson_distribution.h, строка 134 · function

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

<a id="sym-2030988"></a>

## absl::poisson_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/poisson_distribution.h, строка 167 · function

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

<a id="sym-2030989"></a>

## absl::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/poisson_distribution.h, строка 235 · function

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

<a id="sym-2030990"></a>

## absl::operator >>

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/poisson_distribution.h, строка 245 · function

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

<a id="sym-2030991"></a>

## absl::SeedGenException::SeedGenException

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/seed_gen_exception.h, строка 41 · prototype

```
absl::SeedGenException::SeedGenException()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2030992"></a>

## absl::SeedGenException::what

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/seed_gen_exception.h, строка 43 · prototype

```
const char * absl::SeedGenException::what() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2030993"></a>

## absl::random_internal::ThrowSeedGenException

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/seed_gen_exception.h, строка 49 · prototype

```
void absl::random_internal::ThrowSeedGenException()
```

Комментарий исходника

```
throw delegator
```

<a id="sym-2030994"></a>

## absl::CreateSeedSeqFrom

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/seed_sequences.h, строка 80 · function

```
SeedSeq absl::CreateSeedSeqFrom(URBG * urbg)
```

AST · строки 80–89

```
81 Объявляет — SeedSeq::result_type seed_material[random_internal::kEntropyBlocksNeeded];
84 Если (!random_internal::ReadSeedMaterialFromURBG( urbg, absl::MakeSpan(seed_material)))
86   Вызывает random_internal::ThrowSeedGenException()
88 Возвращает SeedSeq(std::begin(seed_material), std::end(seed_material))
```

<a id="sym-2030995"></a>

## absl::MakeSeedSeq

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/seed_sequences.h, строка 106 · prototype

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

<a id="sym-2030996"></a>

## absl::uniform_int_distribution::param_type::param_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_int_distribution.h, строка 70 · function

```
absl::uniform_int_distribution::param_type::param_type(result_type lo=0,result_type hi=(std::numeric_limits<result_type>::max)())
```

AST · строки 70–78

```
73 Инициализирует — : lo_(lo), range_(static_cast<unsigned_type>(hi) - static_cast<unsigned_type>(lo))
77 Вызывает assert(lo <= hi)
```

<a id="sym-2030997"></a>

## absl::uniform_int_distribution::param_type::a

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_int_distribution.h, строка 80 · function

```
result_type absl::uniform_int_distribution::param_type::a() const
```

AST · строки 80–80

```
80 Возвращает lo_
```

<a id="sym-2030998"></a>

## absl::uniform_int_distribution::param_type::b

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_int_distribution.h, строка 81 · function

```
result_type absl::uniform_int_distribution::param_type::b() const
```

AST · строки 81–83

```
82 Возвращает static_cast<result_type>(static_cast<unsigned_type>(lo_) + range_)
```

<a id="sym-2030999"></a>

## absl::uniform_int_distribution::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_int_distribution.h, строка 85 · function

```
bool absl::uniform_int_distribution::operator ==(const param_type & a,const param_type & b)
```

AST · строки 85–87

```
86 Возвращает a.lo_ == b.lo_ && a.range_ == b.range_
```

<a id="sym-2031000"></a>

## absl::uniform_int_distribution::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_int_distribution.h, строка 89 · function

```
bool absl::uniform_int_distribution::operator !=(const param_type & a,const param_type & b)
```

AST · строки 89–91

```
90 Возвращает !(a == b)
```

