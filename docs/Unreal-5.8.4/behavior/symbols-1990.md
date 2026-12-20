# Записи 1989001–1990000

[По модулям](README.md) · [Предыдущий том](symbols-1989.md) · [Следующий том](symbols-1991.md)

<a id="sym-1989001"></a>

## base::debug::ScopedProcessWaitActivity::operator =

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1389 · prototype

```
ScopedProcessWaitActivity & base::debug::ScopedProcessWaitActivity::operator =(const ScopedProcessWaitActivity &)
```

Явное объявление · строки 1389–1389

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989002"></a>

## base::debug::ScopedProcessWaitActivity::ScopedProcessWaitActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1393 · prototype

```
base::debug::ScopedProcessWaitActivity::ScopedProcessWaitActivity(const void * program_counter,const Process * process)
```

Вхождение вызова · строки 1393–1394

```
1393 В теле другой функции вызывается ScopedProcessWaitActivity(const void* program_counter, const Process* process). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1989003"></a>

## base::debug::Alias

Source/ThirdParty/WebRTC/5414/Include/base/debug/alias.h, строка 71 · prototype

```
void BASE_EXPORT base::debug::Alias(const void * var)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 97](symbols-1996.md#sym-1995661) · [строка 120](symbols-1996.md#sym-1995662)

<a id="sym-1989004"></a>

## base::strlcpy

Source/ThirdParty/WebRTC/5414/Include/base/debug/alias.h, строка 75 · prototype

```
BASE_EXPORT size_t base::strlcpy(char * dst,const char * src,size_t dst_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989005"></a>

## base::debug::AsanHeapOverflow

Source/ThirdParty/WebRTC/5414/Include/base/debug/asan_invalid_access.h, строка 22 · prototype

```
BASE_EXPORT NOINLINE void base::debug::AsanHeapOverflow()
```

Комментарий исходника

```
Generates an heap buffer overflow.
```

<a id="sym-1989006"></a>

## base::debug::AsanHeapUnderflow

Source/ThirdParty/WebRTC/5414/Include/base/debug/asan_invalid_access.h, строка 25 · prototype

```
BASE_EXPORT NOINLINE void base::debug::AsanHeapUnderflow()
```

Комментарий исходника

```
Generates an heap buffer underflow.
```

<a id="sym-1989007"></a>

## base::debug::AsanHeapUseAfterFree

Source/ThirdParty/WebRTC/5414/Include/base/debug/asan_invalid_access.h, строка 28 · prototype

```
BASE_EXPORT NOINLINE void base::debug::AsanHeapUseAfterFree()
```

Комментарий исходника

```
Generates an use after free.
```

<a id="sym-1989008"></a>

## base::debug::AsanCorruptHeapBlock

Source/ThirdParty/WebRTC/5414/Include/base/debug/asan_invalid_access.h, строка 35 · prototype

```
BASE_EXPORT NOINLINE void base::debug::AsanCorruptHeapBlock()
```

Комментарий исходника

```
Corrupts a memory block and makes sure that the corruption gets detected when
we try to free this block.
```

<a id="sym-1989009"></a>

## base::debug::AsanCorruptHeap

Source/ThirdParty/WebRTC/5414/Include/base/debug/asan_invalid_access.h, строка 39 · prototype

```
BASE_EXPORT NOINLINE void base::debug::AsanCorruptHeap()
```

Комментарий исходника

```
Corrupts the heap and makes sure that the corruption gets detected when a
crash occur.
```

<a id="sym-1989010"></a>

## base::debug::BufferedDwarfReader::BufferedDwarfReader

Source/ThirdParty/WebRTC/5414/Include/base/debug/buffered_dwarf_reader.h, строка 24 · prototype

```
base::debug::BufferedDwarfReader::BufferedDwarfReader(int fd,uint64_t position)
```

Комментарий исходника

```
Constructs a BufferedDwarfReader for a given `fd` starting
`position` bytes from the start of the file.

BufferedDwarfReader does not affect the `fd` state so it is completely
okay to have multiple BufferedDwarfReader attached to one `fd` to act
as cursors into different parts of the file.
```

<a id="sym-1989011"></a>

## base::debug::BufferedDwarfReader::position

Source/ThirdParty/WebRTC/5414/Include/base/debug/buffered_dwarf_reader.h, строка 27 · function

```
uint64_t base::debug::BufferedDwarfReader::position() const
```

AST · строки 27–27

```
27 Возвращает last_chunk_start_ + cursor_in_buffer_
```

<a id="sym-1989012"></a>

## base::debug::BufferedDwarfReader::set_position

Source/ThirdParty/WebRTC/5414/Include/base/debug/buffered_dwarf_reader.h, строка 29 · function

```
void base::debug::BufferedDwarfReader::set_position(uint64_t position)
```

AST · строки 29–35

```
30 Записывает в last_chunk_start_ значение next_chunk_start_ = position
33 Записывает в cursor_in_buffer_ значение 0
34 Записывает в unconsumed_amount_ значение 0
```

<a id="sym-1989013"></a>

## base::debug::BufferedDwarfReader::ReadChar

Source/ThirdParty/WebRTC/5414/Include/base/debug/buffered_dwarf_reader.h, строка 37 · function

```
bool base::debug::BufferedDwarfReader::ReadChar(char & value)
```

Возвращает результат ReadInt с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает ReadInt(value)
```

<a id="sym-1989014"></a>

## base::debug::BufferedDwarfReader::ReadInt8

Source/ThirdParty/WebRTC/5414/Include/base/debug/buffered_dwarf_reader.h, строка 38 · function

```
bool base::debug::BufferedDwarfReader::ReadInt8(uint8_t & value)
```

Возвращает результат ReadInt с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает ReadInt(value)
```

<a id="sym-1989015"></a>

## base::debug::BufferedDwarfReader::ReadInt8

Source/ThirdParty/WebRTC/5414/Include/base/debug/buffered_dwarf_reader.h, строка 39 · function

```
bool base::debug::BufferedDwarfReader::ReadInt8(int8_t & value)
```

Возвращает результат ReadInt с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает ReadInt(value)
```

<a id="sym-1989016"></a>

## base::debug::BufferedDwarfReader::ReadInt16

Source/ThirdParty/WebRTC/5414/Include/base/debug/buffered_dwarf_reader.h, строка 40 · function

```
bool base::debug::BufferedDwarfReader::ReadInt16(uint16_t & value)
```

Возвращает результат ReadInt с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает ReadInt(value)
```

<a id="sym-1989017"></a>

## base::debug::BufferedDwarfReader::ReadInt32

Source/ThirdParty/WebRTC/5414/Include/base/debug/buffered_dwarf_reader.h, строка 41 · function

```
bool base::debug::BufferedDwarfReader::ReadInt32(uint32_t & value)
```

Возвращает результат ReadInt с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает ReadInt(value)
```

<a id="sym-1989018"></a>

## base::debug::BufferedDwarfReader::ReadInt64

Source/ThirdParty/WebRTC/5414/Include/base/debug/buffered_dwarf_reader.h, строка 42 · function

```
bool base::debug::BufferedDwarfReader::ReadInt64(uint64_t & value)
```

Возвращает результат ReadInt с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает ReadInt(value)
```

<a id="sym-1989019"></a>

## base::debug::BufferedDwarfReader::ReadCString

Source/ThirdParty/WebRTC/5414/Include/base/debug/buffered_dwarf_reader.h, строка 53 · prototype

```
size_t base::debug::BufferedDwarfReader::ReadCString(uint64_t max_position,char * out,size_t out_size)
```

Комментарий исходника

```
Helper to read a null-terminated sequence of bytes.

Reads at most `max_position - position()` bytes.

Returns the number of bytes written into `out`.
On a read error, the internal position of the BufferedDwarfReader may
still be advanced. This should only happen if something funky
happens at the OS layer at which case it's all best-effort
recovery afterwards anyways.
```

<a id="sym-1989020"></a>

## base::debug::BufferedDwarfReader::ReadLeb128

Source/ThirdParty/WebRTC/5414/Include/base/debug/buffered_dwarf_reader.h, строка 57 · prototype

```
bool base::debug::BufferedDwarfReader::ReadLeb128(uint64_t & value)
```

Комментарий исходника

```
Leb128 is a variable-length integer encoding format. This reads
both the signed and unsigned variants of this field.
```

<a id="sym-1989021"></a>

## base::debug::BufferedDwarfReader::ReadLeb128

Source/ThirdParty/WebRTC/5414/Include/base/debug/buffered_dwarf_reader.h, строка 58 · prototype

```
bool base::debug::BufferedDwarfReader::ReadLeb128(int64_t & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989022"></a>

## base::debug::BufferedDwarfReader::ReadInitialLength

Source/ThirdParty/WebRTC/5414/Include/base/debug/buffered_dwarf_reader.h, строка 66 · prototype

```
bool base::debug::BufferedDwarfReader::ReadInitialLength(bool & is_64bit,uint64_t & length)
```

Комментарий исходника

```
Headers in DWARF often start with a length field of type "initial length."
This is a variable-length field that both indicates if the entry is in
32-bit or 64-bit DWARF format and the length of the entry.

Note: is_64bit refers to the DWARF format, not the target architecture.
Most 64-bit binaries use 32-bit DWARF so is_64bit is frequently false.
```

<a id="sym-1989023"></a>

## base::debug::BufferedDwarfReader::ReadOffset

Source/ThirdParty/WebRTC/5414/Include/base/debug/buffered_dwarf_reader.h, строка 71 · prototype

```
bool base::debug::BufferedDwarfReader::ReadOffset(bool is_64bit,uint64_t & offset)
```

Комментарий исходника

```
Offsets inside DWARF are encoded at different sizes based on if it is
32-bit DWARF or 64-bit DWARF. The value of `is_64bit` is usually retrieved
by a prior ReadInitialLength() call.
```

<a id="sym-1989024"></a>

## base::debug::BufferedDwarfReader::ReadAddress

Source/ThirdParty/WebRTC/5414/Include/base/debug/buffered_dwarf_reader.h, строка 78 · prototype

```
bool base::debug::BufferedDwarfReader::ReadAddress(uint8_t address_size,uint64_t & address)
```

Комментарий исходника

```
Addresses in DWARF are stored based on address size of the
target architecture. This helper reads the correct sized field
but then up-converts to a uint64_t type. It does an unsigned
extension so 0xffffffff on a 32-bit system will still read out
as 0xffffffff.
```

<a id="sym-1989025"></a>

## base::debug::BufferedDwarfReader::ReadCommonHeader

Source/ThirdParty/WebRTC/5414/Include/base/debug/buffered_dwarf_reader.h, строка 90 · prototype

```
bool base::debug::BufferedDwarfReader::ReadCommonHeader(bool & is_64bit,uint64_t & length,uint16_t & version,uint64_t & offset,uint8_t & address_size,uint64_t & end_position)
```

Комментарий исходника

```
Many DWARF headers seem to start with
length (initial length)
version (ushort)
offset (32bit or 64-bit dependent on initial length parsing)
address_size (ubyte)

The initial length also encodes if this is 32-bit or 64-bit dwarf.
This function parses the above sequence of fields.

It also returns `end_position` which is the first position after `length`.
```

<a id="sym-1989026"></a>

## base::debug::BufferedDwarfReader::ReadInt

Source/ThirdParty/WebRTC/5414/Include/base/debug/buffered_dwarf_reader.h, строка 101 · function

```
bool base::debug::BufferedDwarfReader::ReadInt(IntType & value)
```

AST · строки 101–103

```
102 Возвращает BufferedRead(&value, sizeof(value))
```

<a id="sym-1989027"></a>

## base::debug::BufferedDwarfReader::BufferedRead

Source/ThirdParty/WebRTC/5414/Include/base/debug/buffered_dwarf_reader.h, строка 105 · prototype

```
bool base::debug::BufferedDwarfReader::BufferedRead(void * buf,const size_t count)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 102](symbols-1990.md#sym-1989026)

<a id="sym-1989028"></a>

## base::debug::AllocateCrashKeyString

Source/ThirdParty/WebRTC/5414/Include/base/debug/crash_logging.h, строка 84 · prototype

```
BASE_EXPORT CrashKeyString * base::debug::AllocateCrashKeyString(const char name[],CrashKeySize size)
```

Комментарий исходника

```
Allocates a new crash key with the specified |name| with storage for a
value up to length |size|. This will return null if the crash key system is
not initialized.

Note: this internally allocates, so the returned pointer should always
be cached in a variable with static storage duration, e.g.:
static auto* const crash_key = base::debug::AllocateCrashKeyString(...);
```

<a id="sym-1989029"></a>

## base::debug::SetCrashKeyString

Source/ThirdParty/WebRTC/5414/Include/base/debug/crash_logging.h, строка 90 · prototype

```
BASE_EXPORT void base::debug::SetCrashKeyString(CrashKeyString * crash_key,base::StringPiece value)
```

Комментарий исходника

```
Stores |value| into the specified |crash_key|. The |crash_key| may be null
if AllocateCrashKeyString() returned null. If |value| is longer than the
size with which the key was allocated, it will be truncated.
```

<a id="sym-1989030"></a>

## base::debug::ClearCrashKeyString

Source/ThirdParty/WebRTC/5414/Include/base/debug/crash_logging.h, строка 95 · prototype

```
BASE_EXPORT void base::debug::ClearCrashKeyString(CrashKeyString * crash_key)
```

Комментарий исходника

```
Clears any value that was stored in |crash_key|. The |crash_key| may be
null.
```

<a id="sym-1989031"></a>

## base::debug::OutputCrashKeysToStream

Source/ThirdParty/WebRTC/5414/Include/base/debug/crash_logging.h, строка 98 · prototype

```
BASE_EXPORT void base::debug::OutputCrashKeysToStream(std::ostream & out)
```

Комментарий исходника

```
Outputs current (i.e. allocated and non-empty) crash keys to `out`.
```

<a id="sym-1989032"></a>

## base::debug::ScopedCrashKeyString::ScopedCrashKeyString

Source/ThirdParty/WebRTC/5414/Include/base/debug/crash_logging.h, строка 104 · prototype

```
base::debug::ScopedCrashKeyString::ScopedCrashKeyString(CrashKeyString * crash_key,base::StringPiece value)
```

Вхождение вызова · строки 104–104

```
104 В теле другой функции вызывается ScopedCrashKeyString(CrashKeyString* crash_key, base::StringPiece value). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1989033"></a>

## base::debug::ScopedCrashKeyString::ScopedCrashKeyString

Source/ThirdParty/WebRTC/5414/Include/base/debug/crash_logging.h, строка 105 · prototype

```
base::debug::ScopedCrashKeyString::ScopedCrashKeyString(ScopedCrashKeyString && other)
```

Вхождение вызова · строки 105–105

```
105 В теле другой функции вызывается ScopedCrashKeyString(ScopedCrashKeyString&& other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1989034"></a>

## base::debug::ScopedCrashKeyString::~ScopedCrashKeyString

Source/ThirdParty/WebRTC/5414/Include/base/debug/crash_logging.h, строка 106 · prototype

```
base::debug::ScopedCrashKeyString::~ScopedCrashKeyString()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989035"></a>

## base::debug::ScopedCrashKeyString::ScopedCrashKeyString

Source/ThirdParty/WebRTC/5414/Include/base/debug/crash_logging.h, строка 109 · prototype

```
base::debug::ScopedCrashKeyString::ScopedCrashKeyString(const ScopedCrashKeyString &)
```

Явное объявление · строки 109–109

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989036"></a>

## base::debug::ScopedCrashKeyString::operator =

Source/ThirdParty/WebRTC/5414/Include/base/debug/crash_logging.h, строка 110 · prototype

```
ScopedCrashKeyString & base::debug::ScopedCrashKeyString::operator =(const ScopedCrashKeyString &)
```

Явное объявление · строки 110–110

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989037"></a>

## base::debug::ScopedCrashKeyString::operator =

Source/ThirdParty/WebRTC/5414/Include/base/debug/crash_logging.h, строка 115 · prototype

```
ScopedCrashKeyString & base::debug::ScopedCrashKeyString::operator =(ScopedCrashKeyString &&)
```

Явное объявление · строки 115–115

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989038"></a>

## base::debug::CrashKeyImplementation::~CrashKeyImplementation

Source/ThirdParty/WebRTC/5414/Include/base/debug/crash_logging.h, строка 184 · prototype

```
base::debug::CrashKeyImplementation::~CrashKeyImplementation()
```

Явное объявление · строки 184–184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1989039"></a>

## base::debug::CrashKeyImplementation::Allocate

Source/ThirdParty/WebRTC/5414/Include/base/debug/crash_logging.h, строка 186 · prototype

```
CrashKeyString * base::debug::CrashKeyImplementation::Allocate(const char name[],CrashKeySize size)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1989040"></a>

## base::debug::CrashKeyImplementation::Set

Source/ThirdParty/WebRTC/5414/Include/base/debug/crash_logging.h, строка 187 · prototype

```
void base::debug::CrashKeyImplementation::Set(CrashKeyString * crash_key,base::StringPiece value)
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1989041"></a>

## base::debug::CrashKeyImplementation::Clear

Source/ThirdParty/WebRTC/5414/Include/base/debug/crash_logging.h, строка 188 · prototype

```
void base::debug::CrashKeyImplementation::Clear(CrashKeyString * crash_key)
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1989042"></a>

## base::debug::CrashKeyImplementation::OutputCrashKeysToStream

Source/ThirdParty/WebRTC/5414/Include/base/debug/crash_logging.h, строка 189 · prototype

```
void base::debug::CrashKeyImplementation::OutputCrashKeysToStream(std::ostream & out)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1989043"></a>

## base::debug::SetCrashKeyImplementation

Source/ThirdParty/WebRTC/5414/Include/base/debug/crash_logging.h, строка 194 · prototype

```
BASE_EXPORT void base::debug::SetCrashKeyImplementation(std::unique_ptr<CrashKeyImplementation> impl)
```

Комментарий исходника

```
Initializes the crash key system in base by replacing the existing
implementation, if it exists, with |impl|. The |impl| is copied into base.
```

<a id="sym-1989044"></a>

## base::debug::CrashKeyString::CrashKeyString

Source/ThirdParty/WebRTC/5414/Include/base/debug/crash_logging.h, строка 199 · function

```
base::debug::CrashKeyString::CrashKeyString(const char name[],CrashKeySize size)
```

AST · строки 199–200

```
200 Инициализирует — : name(name), size(size)
200 Пустое тело функции.
```

<a id="sym-1989045"></a>

## base::debug::WaitForDebugger

Source/ThirdParty/WebRTC/5414/Include/base/debug/debugger.h, строка 19 · prototype

```
BASE_EXPORT bool base::debug::WaitForDebugger(int wait_seconds,bool silent)
```

Комментарий исходника

```
Waits wait_seconds seconds for a debugger to attach to the current process.
When silent is false, an exception is thrown when a debugger is detected.
```

<a id="sym-1989046"></a>

## base::debug::BeingDebugged

Source/ThirdParty/WebRTC/5414/Include/base/debug/debugger.h, строка 28 · prototype

```
BASE_EXPORT bool base::debug::BeingDebugged()
```

Комментарий исходника

```
Returns true if the given process is being run under a debugger.

On OS X, the underlying mechanism doesn't work when the sandbox is enabled.
To get around this, this function caches its value.

WARNING: Because of this, on OS X, a call MUST be made to this function
BEFORE the sandbox is enabled.
```

<a id="sym-1989047"></a>

## base::debug::BreakDebugger

Source/ThirdParty/WebRTC/5414/Include/base/debug/debugger.h, строка 31 · prototype

```
BASE_EXPORT void base::debug::BreakDebugger()
```

Комментарий исходника

```
Break into the debugger, assumes a debugger is present.
```

<a id="sym-1989048"></a>

## base::debug::BreakDebuggerAsyncSafe

Source/ThirdParty/WebRTC/5414/Include/base/debug/debugger.h, строка 35 · prototype

```
BASE_EXPORT void base::debug::BreakDebuggerAsyncSafe()
```

Комментарий исходника

```
Async-safe version of BreakDebugger(). In particular, this does not allocate
any memory. More broadly, must be safe to call from anywhere, including
signal handlers.
```

<a id="sym-1989049"></a>

## base::debug::SetSuppressDebugUI

Source/ThirdParty/WebRTC/5414/Include/base/debug/debugger.h, строка 42 · prototype

```
BASE_EXPORT void base::debug::SetSuppressDebugUI(bool suppress)
```

Комментарий исходника

```
Used in test code, this controls whether showing dialogs and breaking into
the debugger is suppressed for debug errors, even in debug mode (normally
release mode doesn't do this stuff --  this is controlled separately).
Normally UI is not suppressed.  This is normally used when running automated
tests where we want a crash rather than a dialog or a debugger.
```

<a id="sym-1989050"></a>

## base::debug::IsDebugUISuppressed

Source/ThirdParty/WebRTC/5414/Include/base/debug/debugger.h, строка 43 · prototype

```
BASE_EXPORT bool base::debug::IsDebugUISuppressed()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989051"></a>

## base::debug::VerifyDebugger

Source/ThirdParty/WebRTC/5414/Include/base/debug/debugger.h, строка 49 · prototype

```
BASE_EXPORT void base::debug::VerifyDebugger()
```

Комментарий исходника

```
If a debugger is present, verifies that it is properly set up, and DCHECK()s
if misconfigured.  Currently only verifies that //tools/gdb/gdbinit has been
sourced when using gdb on Linux and //tools/lldb/lldbinit.py has been sourced
when using lldb on macOS.
```

<a id="sym-1989052"></a>

## base::debug::DumpWithoutCrashingUnthrottled

Source/ThirdParty/WebRTC/5414/Include/base/debug/dump_without_crashing.h, строка 45 · prototype

```
BASE_EXPORT bool NOT_TAIL_CALLED base::debug::DumpWithoutCrashingUnthrottled()
```

Комментарий исходника

```
Handler to silently dump the current process without crashing.
Before calling this function, call SetDumpWithoutCrashingFunction to pass a
function pointer.
Windows:
This must be done for each instance of base (i.e. module) and is normally
chrome_elf!DumpProcessWithoutCrash. See example code in chrome_main.cc that
does this for chrome.dll and chrome_child.dll. Note: Crashpad sets this up
for main chrome.exe as part of calling crash_reporter::InitializeCrashpad.
Mac/Linux:
Crashpad does this as part of crash_reporter::InitializeCrashpad.
Returns false if called before SetDumpWithoutCrashingFunction.

This function must not be called with a tail call because that would cause
the caller to be omitted from the call stack in the crash dump, and that is
confusing and omits what is likely the most important context.

Note: Calls to this function will not be throttled. To avoid performance
problems if this is called many times in quick succession, prefer using one
of the below variants.
```

<a id="sym-1989053"></a>

## base::debug::DumpWithoutCrashing

Source/ThirdParty/WebRTC/5414/Include/base/debug/dump_without_crashing.h, строка 53 · prototype

```
BASE_EXPORT bool NOT_TAIL_CALLED base::debug::DumpWithoutCrashing(const base::Location & location=base::Location::Current (),base::TimeDelta time_between_dumps=base::Minutes (5))
```

Реализация для этой записи пока не установлена.

<a id="sym-1989054"></a>

## base::debug::DumpWithoutCrashingWithUniqueId

Source/ThirdParty/WebRTC/5414/Include/base/debug/dump_without_crashing.h, строка 70 · prototype

```
BASE_EXPORT bool NOT_TAIL_CALLED base::debug::DumpWithoutCrashingWithUniqueId(size_t unique_identifier,const base::Location & location=base::Location::Current (),base::TimeDelta time_between_dumps=base::Minutes (5))
```

Комментарий исходника

```
Handler to silently dump the current process without crashing that takes a
location and unique id to keep a track and apply throttling. This function
should be used when a domain wishes to capture dumps for multiple, unique
reasons from a single location. An example would be unique bad mojo
messages, or a value outside an expected range and the value should be
considered interesting in the dump. The goal is to allow a single call to
generate multiple dumps as needed and throttle future instances of the same
identifiers for a short period of time.
`unique_identifier` Hash to uniquely identify the function call. Consider
using base::FastHash to generate the hash.
`location` Location of the file from where the function is called.
`time_between_dumps` Time until the next dump should be captured.
Note: The unique identifier, as of now, is not comparable across different
runs or builds and is stable only for a process lifetime.
```

<a id="sym-1989055"></a>

## base::debug::SetDumpWithoutCrashingFunction

Source/ThirdParty/WebRTC/5414/Include/base/debug/dump_without_crashing.h, строка 78 · prototype

```
BASE_EXPORT void base::debug::SetDumpWithoutCrashingFunction(void (CDECL * function)())
```

Комментарий исходника

```
Sets a function that'll be invoked to dump the current process when
DumpWithoutCrashing* is called. May be called with null to remove a
previously set function.
```

<a id="sym-1989056"></a>

## base::debug::GetDwarfCompileUnitOffsets

Source/ThirdParty/WebRTC/5414/Include/base/debug/dwarf_line_no.h, строка 18 · prototype

```
void base::debug::GetDwarfCompileUnitOffsets(void * const * trace,uint64_t * cu_offsets,size_t num_frames)
```

Комментарий исходника

```
Finds the compile unit offset in .debug_info for each frame in `trace`.

Expects `trace` and `cu_offsets` to be `num_frames` in size. If a frame
cannot be found, the corresponding value stored in `cu_offsets` is 0.
```

<a id="sym-1989057"></a>

## base::debug::GetDwarfSourceLineNumber

Source/ThirdParty/WebRTC/5414/Include/base/debug/dwarf_line_no.h, строка 32 · prototype

```
bool base::debug::GetDwarfSourceLineNumber(void * pc,uint64_t cu_offsets,char * out,size_t out_size)
```

Комментарий исходника

```
Formats the source file, line number and column for `pc` and into `out`.

The `cu_offsets` is the offset in the .debug_info section for the compile
unit or partial unit DIE corresponding to the `pc`. It can be found using
GetDwarfCompileUnitOffsets() and must not be 0.

Example:
../../base/debug/stack_trace_unittest.cc:120,16

This means `pc` was from line 120, column 16, of stack_trace_unittest.cc.
```

<a id="sym-1989058"></a>

## base::debug::ReadElfBuildId

Source/ThirdParty/WebRTC/5414/Include/base/debug/elf_reader.h, строка 35 · prototype

```
size_t BASE_EXPORT base::debug::ReadElfBuildId(const void * elf_mapped_base,bool uppercase,ElfBuildIdBuffer build_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989059"></a>

## base::debug::ReadElfLibraryName

Source/ThirdParty/WebRTC/5414/Include/base/debug/elf_reader.h, строка 42 · prototype

```
absl::optional<StringPiece> BASE_EXPORT base::debug::ReadElfLibraryName(const void * elf_mapped_base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989060"></a>

## base::debug::GetElfProgramHeaders

Source/ThirdParty/WebRTC/5414/Include/base/debug/elf_reader.h, строка 46 · prototype

```
span<const Phdr> BASE_EXPORT base::debug::GetElfProgramHeaders(const void * elf_mapped_base)
```

Комментарий исходника

```
Returns a span of ELF program headers for the ELF file mapped at
|elf_mapped_base|, or an empty span if the header couldn't be read.
```

<a id="sym-1989061"></a>

## base::debug::GetRelocationOffset

Source/ThirdParty/WebRTC/5414/Include/base/debug/elf_reader.h, строка 51 · prototype

```
size_t BASE_EXPORT base::debug::GetRelocationOffset(const void * elf_mapped_base)
```

Комментарий исходника

```
Returns the offset to add to virtual addresses in the image to compute the
mapped virtual address. This value must be added to the p_vaddr field in the
Phdrs to obtain the mapped virtual address.
```

<a id="sym-1989062"></a>

## base::debug::CollectGDIUsageAndDie

Source/ThirdParty/WebRTC/5414/Include/base/debug/gdi_debug_util_win.h, строка 31 · prototype

```
BASE_EXPORT void base::debug::CollectGDIUsageAndDie(BITMAPINFOHEADER * header=nullptr,HANDLE shared_section=nullptr)
```

Комментарий исходника

```
Crashes the process, using base::debug::Alias to leave valuable debugging
information in the crash dump. Pass values for |header| and |shared_section|
in the event of a bitmap allocation failure, to gather information about
those as well.
```

<a id="sym-1989063"></a>

## base::debug::GetGDIHandleCountsInCurrentProcessForTesting

Source/ThirdParty/WebRTC/5414/Include/base/debug/gdi_debug_util_win.h, строка 34 · prototype

```
BASE_EXPORT GdiHandleCounts base::debug::GetGDIHandleCountsInCurrentProcessForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989064"></a>

## base::debug::HandleHooks::HandleHooks

Source/ThirdParty/WebRTC/5414/Include/base/debug/handle_hooks_win.h, строка 22 · prototype

```
base::debug::HandleHooks::HandleHooks()
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989065"></a>

## base::debug::HandleHooks::HandleHooks

Source/ThirdParty/WebRTC/5414/Include/base/debug/handle_hooks_win.h, строка 24 · prototype

```
base::debug::HandleHooks::HandleHooks(const HandleHooks &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989066"></a>

## base::debug::HandleHooks::operator =

Source/ThirdParty/WebRTC/5414/Include/base/debug/handle_hooks_win.h, строка 25 · prototype

```
HandleHooks & base::debug::HandleHooks::operator =(const HandleHooks &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989067"></a>

## base::debug::HandleHooks::AddIATPatch

Source/ThirdParty/WebRTC/5414/Include/base/debug/handle_hooks_win.h, строка 28 · prototype

```
void base::debug::HandleHooks::AddIATPatch(HMODULE module)
```

Комментарий исходника

```
Patch IAT for a specified module.
```

<a id="sym-1989068"></a>

## base::debug::HandleHooks::AddEATPatch

Source/ThirdParty/WebRTC/5414/Include/base/debug/handle_hooks_win.h, строка 32 · prototype

```
void base::debug::HandleHooks::AddEATPatch()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989069"></a>

## base::debug::HandleHooks::PatchLoadedModules

Source/ThirdParty/WebRTC/5414/Include/base/debug/handle_hooks_win.h, строка 35 · prototype

```
void base::debug::HandleHooks::PatchLoadedModules()
```

Комментарий исходника

```
Patch IAT for all currently loaded modules.
```

<a id="sym-1989070"></a>

## base::debug::win::TerminateWithHeapCorruption

Source/ThirdParty/WebRTC/5414/Include/base/debug/invalid_access_win.h, строка 16 · prototype

```
BASE_EXPORT void base::debug::win::TerminateWithHeapCorruption()
```

Комментарий исходника

```
Creates a synthetic heap corruption that causes the current process to
terminate immediately with a fast fail exception.
```

<a id="sym-1989071"></a>

## base::debug::win::TerminateWithControlFlowViolation

Source/ThirdParty/WebRTC/5414/Include/base/debug/invalid_access_win.h, строка 19 · prototype

```
BASE_EXPORT void base::debug::win::TerminateWithControlFlowViolation()
```

Комментарий исходника

```
Creates a CFG violation.
```

<a id="sym-1989072"></a>

## ScopedLeakSanitizerDisabler::ScopedLeakSanitizerDisabler

Source/ThirdParty/WebRTC/5414/Include/base/debug/leak_annotations.h, строка 27 · function

```
ScopedLeakSanitizerDisabler::ScopedLeakSanitizerDisabler()
```

Передаёт управление __lsan_disable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–27

```
27 Вызывает __lsan_disable()
```

<a id="sym-1989073"></a>

## ScopedLeakSanitizerDisabler::ScopedLeakSanitizerDisabler

Source/ThirdParty/WebRTC/5414/Include/base/debug/leak_annotations.h, строка 29 · prototype

```
ScopedLeakSanitizerDisabler::ScopedLeakSanitizerDisabler(const ScopedLeakSanitizerDisabler &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989074"></a>

## ScopedLeakSanitizerDisabler::operator =

Source/ThirdParty/WebRTC/5414/Include/base/debug/leak_annotations.h, строка 30 · prototype

```
ScopedLeakSanitizerDisabler & ScopedLeakSanitizerDisabler::operator =(const ScopedLeakSanitizerDisabler &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989075"></a>

## ScopedLeakSanitizerDisabler::~ScopedLeakSanitizerDisabler

Source/ThirdParty/WebRTC/5414/Include/base/debug/leak_annotations.h, строка 33 · function

```
ScopedLeakSanitizerDisabler::~ScopedLeakSanitizerDisabler()
```

Передаёт управление __lsan_enable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–33

```
33 Вызывает __lsan_enable()
```

<a id="sym-1989076"></a>

## base::debug::ReadProcMaps

Source/ThirdParty/WebRTC/5414/Include/base/debug/proc_maps_linux.h, строка 84 · prototype

```
BASE_EXPORT bool base::debug::ReadProcMaps(std::string * proc_maps)
```

Комментарий исходника

```
Reads the data from /proc/self/maps and stores the result in |proc_maps|.
Returns true if successful, false otherwise.

There is *NO* guarantee that the resulting contents will be free of
duplicates or even contain valid entries by time the method returns.


THE GORY DETAILS

Did you know it's next-to-impossible to atomically read the whole contents
of /proc/<pid>/maps? You would think that if we passed in a large-enough
buffer to read() that It Should Just Work(tm), but sadly that's not the case.

Linux's procfs uses seq_file [1] for handling iteration, text formatting,
and dealing with resulting data that is larger than the size of a page. That
last bit is especially important because it means that seq_file will never
return more than the size of a page in a single call to read().

Unfortunately for a program like Chrome the size of /proc/self/maps is
larger than the size of page so we're forced to call read() multiple times.
If the virtual memory table changed in any way between calls to read() (e.g.,
a different thread calling mprotect()), it can make seq_file generate
duplicate entries or skip entries.

Even if seq_file was changed to keep flushing the contents of its page-sized
buffer to the usermode buffer inside a single call to read(), it has to
release its lock on the virtual memory table to handle page faults while
copying data to usermode. This puts us in the same situation where the table
can change while we're copying data.

Alternatives such as fork()-and-suspend-the-parent-while-child-reads were
attempted, but they present more subtle problems than it's worth. Depending
on your use case your best bet may be to read /proc/<pid>/maps prior to
starting other threads.

[1] http://kernelnewbies.org/Documents/SeqFileHowTo
```

<a id="sym-1989077"></a>

## base::debug::ParseProcMaps

Source/ThirdParty/WebRTC/5414/Include/base/debug/proc_maps_linux.h, строка 88 · prototype

```
BASE_EXPORT bool base::debug::ParseProcMaps(const std::string & input,std::vector<MappedMemoryRegion> * regions)
```

Комментарий исходника

```
Parses /proc/<pid>/maps input data and stores in |regions|. Returns true
and updates |regions| if and only if all of |input| was successfully parsed.
```

<a id="sym-1989078"></a>

## base::debug::StartProfiling

Source/ThirdParty/WebRTC/5414/Include/base/debug/profiler.h, строка 24 · prototype

```
BASE_EXPORT void base::debug::StartProfiling(const std::string & name)
```

Комментарий исходника

```
Start profiling with the supplied name.
{pid} will be replaced by the process' pid and {count} will be replaced
by the count of the profile run (starts at 1 with each process).
```

<a id="sym-1989079"></a>

## base::debug::StopProfiling

Source/ThirdParty/WebRTC/5414/Include/base/debug/profiler.h, строка 27 · prototype

```
BASE_EXPORT void base::debug::StopProfiling()
```

Комментарий исходника

```
Stop profiling and write out data.
```

<a id="sym-1989080"></a>

## base::debug::FlushProfiling

Source/ThirdParty/WebRTC/5414/Include/base/debug/profiler.h, строка 30 · prototype

```
BASE_EXPORT void base::debug::FlushProfiling()
```

Комментарий исходника

```
Force data to be written to file.
```

<a id="sym-1989081"></a>

## base::debug::BeingProfiled

Source/ThirdParty/WebRTC/5414/Include/base/debug/profiler.h, строка 33 · prototype

```
BASE_EXPORT bool base::debug::BeingProfiled()
```

Комментарий исходника

```
Returns true if process is being profiled.
```

<a id="sym-1989082"></a>

## base::debug::RestartProfilingAfterFork

Source/ThirdParty/WebRTC/5414/Include/base/debug/profiler.h, строка 36 · prototype

```
BASE_EXPORT void base::debug::RestartProfilingAfterFork()
```

Комментарий исходника

```
Reset profiling after a fork, which disables timers.
```

<a id="sym-1989083"></a>

## base::debug::IsProfilingSupported

Source/ThirdParty/WebRTC/5414/Include/base/debug/profiler.h, строка 39 · prototype

```
BASE_EXPORT bool base::debug::IsProfilingSupported()
```

Комментарий исходника

```
Returns true iff this executable supports profiling.
```

<a id="sym-1989084"></a>

## base::debug::GetProfilerReturnAddrResolutionFunc

Source/ThirdParty/WebRTC/5414/Include/base/debug/profiler.h, строка 69 · prototype

```
BASE_EXPORT ReturnAddressLocationResolver base::debug::GetProfilerReturnAddrResolutionFunc()
```

Комментарий исходника

```
If this binary is instrumented and the instrumentation supplies a function
for each of those purposes, find and return the function in question.
Otherwise returns NULL.
```

<a id="sym-1989085"></a>

## base::debug::GetProfilerAddDynamicSymbolFunc

Source/ThirdParty/WebRTC/5414/Include/base/debug/profiler.h, строка 70 · prototype

```
BASE_EXPORT AddDynamicSymbol base::debug::GetProfilerAddDynamicSymbolFunc()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989086"></a>

## base::debug::GetProfilerMoveDynamicSymbolFunc

Source/ThirdParty/WebRTC/5414/Include/base/debug/profiler.h, строка 71 · prototype

```
BASE_EXPORT MoveDynamicSymbol base::debug::GetProfilerMoveDynamicSymbolFunc()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989087"></a>

## base::debug::EnableInProcessStackDumping

Source/ThirdParty/WebRTC/5414/Include/base/debug/stack_trace.h, строка 42 · prototype

```
BASE_EXPORT bool base::debug::EnableInProcessStackDumping()
```

Комментарий исходника

```
Enables stack dump to console output on exception and signals.
When enabled, the process will quit immediately. This is meant to be used in
unit_tests only! This is not thread-safe: only call from main thread.
In sandboxed processes, this has to be called before the sandbox is turned
on.
Calling this function on Linux opens /proc/self/maps and caches its
contents. In non-official builds, this function also opens the object files
that are loaded in memory and caches their file descriptors (this cannot be
done in official builds because it has security implications).
```

<a id="sym-1989088"></a>

## base::debug::SetStackDumpFirstChanceCallback

Source/ThirdParty/WebRTC/5414/Include/base/debug/stack_trace.h, строка 52 · prototype

```
BASE_EXPORT bool base::debug::SetStackDumpFirstChanceCallback(bool (* handler)(int,siginfo_t *,void *))
```

Комментарий исходника

```
Sets a first-chance callback for the stack dump signal handler. This callback
is called at the beginning of the signal handler to handle special kinds of
signals, like out-of-bounds memory accesses in WebAssembly (WebAssembly Trap
Handler).
{SetStackDumpFirstChanceCallback} returns {true} if the callback
has been set correctly. It returns {false} if the stack dump signal handler
has not been registered with the OS, e.g. because of ASAN.
```

<a id="sym-1989089"></a>

## base::debug::GetStackEnd

Source/ThirdParty/WebRTC/5414/Include/base/debug/stack_trace.h, строка 59 · prototype

```
BASE_EXPORT uintptr_t base::debug::GetStackEnd()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989090"></a>

## base::debug::StackTrace::StackTrace

Source/ThirdParty/WebRTC/5414/Include/base/debug/stack_trace.h, строка 68 · prototype

```
base::debug::StackTrace::StackTrace()
```

Комментарий исходника

```
Creates a stacktrace from the current location.
```

<a id="sym-1989091"></a>

## base::debug::StackTrace::StackTrace

Source/ThirdParty/WebRTC/5414/Include/base/debug/stack_trace.h, строка 72 · prototype

```
base::debug::StackTrace::StackTrace(size_t count)
```

Комментарий исходника

```
Creates a stacktrace from the current location, of up to |count| entries.
|count| will be limited to at most |kMaxTraces|.
```

<a id="sym-1989092"></a>

## base::debug::StackTrace::StackTrace

Source/ThirdParty/WebRTC/5414/Include/base/debug/stack_trace.h, строка 77 · prototype

```
base::debug::StackTrace::StackTrace(const void * const * trace,size_t count)
```

Комментарий исходника

```
Creates a stacktrace from an existing array of instruction
pointers (such as returned by Addresses()).  |count| will be
limited to at most |kMaxTraces|.
```

<a id="sym-1989093"></a>

## base::debug::StackTrace::StackTrace

Source/ThirdParty/WebRTC/5414/Include/base/debug/stack_trace.h, строка 83 · prototype

```
base::debug::StackTrace::StackTrace(_EXCEPTION_POINTERS * exception_pointers)
```

Комментарий исходника

```
Creates a stacktrace for an exception.
Note: this function will throw an import not found (StackWalk64) exception
on system without dbghelp 5.1.
```

<a id="sym-1989094"></a>

## base::debug::StackTrace::StackTrace

Source/ThirdParty/WebRTC/5414/Include/base/debug/stack_trace.h, строка 84 · prototype

```
base::debug::StackTrace::StackTrace(const _CONTEXT * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989095"></a>

## base::debug::StackTrace::WillSymbolizeToStreamForTesting

Source/ThirdParty/WebRTC/5414/Include/base/debug/stack_trace.h, строка 89 · prototype

```
bool base::debug::StackTrace::WillSymbolizeToStreamForTesting()
```

Комментарий исходника

```
Returns true if this current test environment is expected to have
symbolized frames when printing a stack trace.
```

<a id="sym-1989096"></a>

## base::debug::StackTrace::Addresses

Source/ThirdParty/WebRTC/5414/Include/base/debug/stack_trace.h, строка 97 · prototype

```
const void * const * base::debug::StackTrace::Addresses(size_t * count) const
```

Комментарий исходника

```
Gets an array of instruction pointer values. |*count| will be set to the
number of elements in the returned array. Addresses()[0] will contain an
address from the leaf function, and Addresses()[count-1] will contain an
address from the root function (i.e.; the thread's entry point).
```

<a id="sym-1989097"></a>

## base::debug::StackTrace::Print

Source/ThirdParty/WebRTC/5414/Include/base/debug/stack_trace.h, строка 100 · prototype

```
void base::debug::StackTrace::Print() const
```

Комментарий исходника

```
Prints the stack trace to stderr.
```

<a id="sym-1989098"></a>

## base::debug::StackTrace::PrintWithPrefix

Source/ThirdParty/WebRTC/5414/Include/base/debug/stack_trace.h, строка 104 · prototype

```
void base::debug::StackTrace::PrintWithPrefix(const char * prefix_string) const
```

Комментарий исходника

```
Prints the stack trace to stderr, prepending the given string before
each output line.
```

<a id="sym-1989099"></a>

## base::debug::StackTrace::OutputToStream

Source/ThirdParty/WebRTC/5414/Include/base/debug/stack_trace.h, строка 108 · prototype

```
void base::debug::StackTrace::OutputToStream(std::ostream * os) const
```

Комментарий исходника

```
Resolves backtrace to symbols and write to stream.
```

<a id="sym-1989100"></a>

## base::debug::StackTrace::OutputToStreamWithPrefix

Source/ThirdParty/WebRTC/5414/Include/base/debug/stack_trace.h, строка 111 · prototype

```
void base::debug::StackTrace::OutputToStreamWithPrefix(std::ostream * os,const char * prefix_string) const
```

Комментарий исходника

```
Resolves backtrace to symbols and write to stream, with the provided
prefix string prepended to each line.
```

<a id="sym-1989101"></a>

## base::debug::StackTrace::ToString

Source/ThirdParty/WebRTC/5414/Include/base/debug/stack_trace.h, строка 116 · prototype

```
std::string base::debug::StackTrace::ToString() const
```

Комментарий исходника

```
Resolves backtrace to symbols and returns as string.
```

<a id="sym-1989102"></a>

## base::debug::StackTrace::ToStringWithPrefix

Source/ThirdParty/WebRTC/5414/Include/base/debug/stack_trace.h, строка 120 · prototype

```
std::string base::debug::StackTrace::ToStringWithPrefix(const char * prefix_string) const
```

Комментарий исходника

```
Resolves backtrace to symbols and returns as string, prepending the
provided prefix string to each line.
```

<a id="sym-1989103"></a>

## base::debug::StackTrace::InitTrace

Source/ThirdParty/WebRTC/5414/Include/base/debug/stack_trace.h, строка 124 · prototype

```
void base::debug::StackTrace::InitTrace(const _CONTEXT * context_record)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989104"></a>

## base::debug::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/debug/stack_trace.h, строка 144 · prototype

```
BASE_EXPORT std::ostream & base::debug::operator <<(std::ostream & os,const StackTrace & s)
```

Комментарий исходника

```
Forwards to StackTrace::OutputToStream().
```

<a id="sym-1989105"></a>

## base::debug::CollectStackTrace

Source/ThirdParty/WebRTC/5414/Include/base/debug/stack_trace.h, строка 148 · prototype

```
BASE_EXPORT size_t base::debug::CollectStackTrace(void ** trace,size_t count)
```

Комментарий исходника

```
Record a stack trace with up to |count| frames into |trace|. Returns the
number of frames read.
```

<a id="sym-1989106"></a>

## base::debug::TraceStackFramePointers

Source/ThirdParty/WebRTC/5414/Include/base/debug/stack_trace.h, строка 175 · prototype

```
BASE_EXPORT size_t base::debug::TraceStackFramePointers(const void ** out_trace,size_t max_depth,size_t skip_initial,bool enable_scanning=kEnableScanningByDefault)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989107"></a>

## base::debug::TraceStackFramePointersFromBuffer

Source/ThirdParty/WebRTC/5414/Include/base/debug/stack_trace.h, строка 184 · prototype

```
BASE_EXPORT size_t base::debug::TraceStackFramePointersFromBuffer(uintptr_t fp,uintptr_t stack_end,const void ** out_trace,size_t max_depth,size_t skip_initial,bool enable_scanning=kEnableScanningByDefault)
```

Комментарий исходника

```
Same as above function, but allows to pass in frame pointer and stack end
address for unwinding. This is useful when unwinding based on a copied stack
segment. Note that the client has to take care of rewriting all the pointers
in the stack pointing within the stack to point to the copied addresses.
```

<a id="sym-1989108"></a>

## base::debug::ScopedStackFrameLinker::ScopedStackFrameLinker

Source/ThirdParty/WebRTC/5414/Include/base/debug/stack_trace.h, строка 231 · prototype

```
base::debug::ScopedStackFrameLinker::ScopedStackFrameLinker(void * fp,void * parent_fp)
```

Вхождение вызова · строки 231–231

```
231 В теле другой функции вызывается ScopedStackFrameLinker(void* fp, void* parent_fp). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1989109"></a>

## base::debug::ScopedStackFrameLinker::ScopedStackFrameLinker

Source/ThirdParty/WebRTC/5414/Include/base/debug/stack_trace.h, строка 233 · prototype

```
base::debug::ScopedStackFrameLinker::ScopedStackFrameLinker(const ScopedStackFrameLinker &)
```

Явное объявление · строки 233–233

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989110"></a>

## base::debug::ScopedStackFrameLinker::operator =

Source/ThirdParty/WebRTC/5414/Include/base/debug/stack_trace.h, строка 234 · prototype

```
ScopedStackFrameLinker & base::debug::ScopedStackFrameLinker::operator =(const ScopedStackFrameLinker &)
```

Явное объявление · строки 234–234

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989111"></a>

## base::debug::ScopedStackFrameLinker::~ScopedStackFrameLinker

Source/ThirdParty/WebRTC/5414/Include/base/debug/stack_trace.h, строка 236 · prototype

```
base::debug::ScopedStackFrameLinker::~ScopedStackFrameLinker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989112"></a>

## base::debug::internal::itoa_r

Source/ThirdParty/WebRTC/5414/Include/base/debug/stack_trace.h, строка 255 · prototype

```
BASE_EXPORT char * base::debug::internal::itoa_r(intptr_t i,char * buf,size_t sz,int base,size_t padding)
```

Комментарий исходника

```
POSIX doesn't define any async-signal safe function for converting
an integer to ASCII. We'll have to define our own version.
itoa_r() converts a (signed) integer to ASCII. It returns "buf", if the
conversion was successful or NULL otherwise. It never writes more than "sz"
bytes. Output will be truncated as needed, and a NUL character is always
appended.
```

<a id="sym-1989113"></a>

## base::debug::TaskTrace::TaskTrace

Source/ThirdParty/WebRTC/5414/Include/base/debug/task_trace.h, строка 38 · prototype

```
base::debug::TaskTrace::TaskTrace()
```

Вхождение вызова · строки 38–38

```
38 В теле другой функции вызывается TaskTrace(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1989114"></a>

## base::debug::TaskTrace::empty

Source/ThirdParty/WebRTC/5414/Include/base/debug/task_trace.h, строка 41 · prototype

```
bool base::debug::TaskTrace::empty() const
```

Комментарий исходника

```
Whether there is any trace data.
```

<a id="sym-1989115"></a>

## base::debug::TaskTrace::Print

Source/ThirdParty/WebRTC/5414/Include/base/debug/task_trace.h, строка 44 · prototype

```
void base::debug::TaskTrace::Print() const
```

Комментарий исходника

```
Outputs to stderr via OutputToStream.
```

<a id="sym-1989116"></a>

## base::debug::TaskTrace::OutputToStream

Source/ThirdParty/WebRTC/5414/Include/base/debug/task_trace.h, строка 47 · prototype

```
void base::debug::TaskTrace::OutputToStream(std::ostream * os) const
```

Комментарий исходника

```
Outputs trace to |os|, may be called when empty() is true.
```

<a id="sym-1989117"></a>

## base::debug::TaskTrace::ToString

Source/ThirdParty/WebRTC/5414/Include/base/debug/task_trace.h, строка 50 · prototype

```
std::string base::debug::TaskTrace::ToString() const
```

Комментарий исходника

```
Resolves trace to symbols and returns as string.
```

<a id="sym-1989118"></a>

## base::debug::TaskTrace::AddressesForTesting

Source/ThirdParty/WebRTC/5414/Include/base/debug/task_trace.h, строка 53 · prototype

```
base::span<const void * const> base::debug::TaskTrace::AddressesForTesting() const
```

Комментарий исходника

```
Returns the list of addresses in the task trace for testing.
```

<a id="sym-1989119"></a>

## base::debug::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/debug/task_trace.h, строка 61 · prototype

```
BASE_EXPORT std::ostream & base::debug::operator <<(std::ostream & os,const TaskTrace & task_trace)
```

Комментарий исходника

```
Forwards to TaskTrace::OutputToStream.
```

<a id="sym-1989120"></a>

## base::TestElfImage::TestElfImage

Source/ThirdParty/WebRTC/5414/Include/base/debug/test_elf_image_builder.h, строка 42 · prototype

```
base::TestElfImage::TestElfImage(std::vector<uint8_t> buffer,const void * elf_start)
```

Комментарий исходника

```
|buffer| is a memory buffer containing the ELF image. |elf_start| is the
start address of the ELF image within the buffer.
```

<a id="sym-1989121"></a>

## base::TestElfImage::~TestElfImage

Source/ThirdParty/WebRTC/5414/Include/base/debug/test_elf_image_builder.h, строка 43 · prototype

```
base::TestElfImage::~TestElfImage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989122"></a>

## base::TestElfImage::TestElfImage

Source/ThirdParty/WebRTC/5414/Include/base/debug/test_elf_image_builder.h, строка 45 · prototype

```
base::TestElfImage::TestElfImage(TestElfImage &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989123"></a>

## base::TestElfImage::operator =

Source/ThirdParty/WebRTC/5414/Include/base/debug/test_elf_image_builder.h, строка 46 · prototype

```
TestElfImage & base::TestElfImage::operator =(TestElfImage &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989124"></a>

## base::TestElfImage::elf_start

Source/ThirdParty/WebRTC/5414/Include/base/debug/test_elf_image_builder.h, строка 49 · function

```
const void * base::TestElfImage::elf_start() const
```

AST · строки 49–49

```
49 Возвращает elf_start_
```

<a id="sym-1989125"></a>

## base::TestElfImageBuilder::TestElfImageBuilder

Source/ThirdParty/WebRTC/5414/Include/base/debug/test_elf_image_builder.h, строка 70 · prototype

```
base::TestElfImageBuilder::TestElfImageBuilder(MappingType mapping_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989126"></a>

## base::TestElfImageBuilder::~TestElfImageBuilder

Source/ThirdParty/WebRTC/5414/Include/base/debug/test_elf_image_builder.h, строка 71 · prototype

```
base::TestElfImageBuilder::~TestElfImageBuilder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989127"></a>

## base::TestElfImageBuilder::TestElfImageBuilder

Source/ThirdParty/WebRTC/5414/Include/base/debug/test_elf_image_builder.h, строка 73 · prototype

```
base::TestElfImageBuilder::TestElfImageBuilder(const TestElfImageBuilder &)
```

Явное объявление · строки 73–73

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989128"></a>

## base::TestElfImageBuilder::operator =

Source/ThirdParty/WebRTC/5414/Include/base/debug/test_elf_image_builder.h, строка 74 · prototype

```
TestElfImageBuilder & base::TestElfImageBuilder::operator =(const TestElfImageBuilder &)
```

Явное объявление · строки 74–74

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989129"></a>

## base::TestElfImageBuilder::AddLoadSegment

Source/ThirdParty/WebRTC/5414/Include/base/debug/test_elf_image_builder.h, строка 78 · prototype

```
TestElfImageBuilder & base::TestElfImageBuilder::AddLoadSegment(Word flags,size_t size)
```

Комментарий исходника

```
Add a PT_LOAD segment with the specified rwx |flags|. The contents will be
filled with |size| bytes of zeros.
```

<a id="sym-1989130"></a>

## base::TestElfImageBuilder::AddNoteSegment

Source/ThirdParty/WebRTC/5414/Include/base/debug/test_elf_image_builder.h, строка 81 · prototype

```
TestElfImageBuilder & base::TestElfImageBuilder::AddNoteSegment(Word type,StringPiece name,span<const uint8_t> desc)
```

Комментарий исходника

```
Add a PT_NOTE segment with the specified state.
```

<a id="sym-1989131"></a>

## base::TestElfImageBuilder::AddSoName

Source/ThirdParty/WebRTC/5414/Include/base/debug/test_elf_image_builder.h, строка 87 · prototype

```
TestElfImageBuilder & base::TestElfImageBuilder::AddSoName(StringPiece soname)
```

Комментарий исходника

```
Adds a DT_SONAME dynamic section and the necessary state to support it. May
be invoked at most once.
```

<a id="sym-1989132"></a>

## base::TestElfImageBuilder::Build

Source/ThirdParty/WebRTC/5414/Include/base/debug/test_elf_image_builder.h, строка 89 · prototype

```
TestElfImage base::TestElfImageBuilder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989133"></a>

## base::TestElfImageBuilder::GetVirtualAddressForOffset

Source/ThirdParty/WebRTC/5414/Include/base/debug/test_elf_image_builder.h, строка 103 · prototype

```
Addr base::TestElfImageBuilder::GetVirtualAddressForOffset(Off offset,const uint8_t * elf_start) const
```

Комментарий исходника

```
Gets the 'virtual address' corresponding to |offset| to write into the
image, according to |mapping_type_|. Relocatable ELF images have virtual
addresses equal to the offset with a possible constant load bias.
Non-relocatable ELF images have virtual addresses equal to the actual
memory address.
```

<a id="sym-1989134"></a>

## base::TestElfImageBuilder::MeasureSizesAndOffsets

Source/ThirdParty/WebRTC/5414/Include/base/debug/test_elf_image_builder.h, строка 106 · prototype

```
ImageMeasures base::TestElfImageBuilder::MeasureSizesAndOffsets() const
```

Комментарий исходника

```
Measures sizes/start offset of segments in the image.
```

<a id="sym-1989135"></a>

## base::TestElfImageBuilder::AppendHdr

Source/ThirdParty/WebRTC/5414/Include/base/debug/test_elf_image_builder.h, строка 111 · prototype

```
uint8_t * base::TestElfImageBuilder::AppendHdr(const T & hdr,uint8_t * loc)
```

Комментарий исходника

```
Appends a header of type |T| at |loc|, a memory address within the ELF
image being constructed, and returns the address past the header.
```

<a id="sym-1989136"></a>

## base::TestElfImageBuilder::CreateEhdr

Source/ThirdParty/WebRTC/5414/Include/base/debug/test_elf_image_builder.h, строка 113 · prototype

```
Ehdr base::TestElfImageBuilder::CreateEhdr(Half phnum)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989137"></a>

## base::TestElfImageBuilder::CreatePhdr

Source/ThirdParty/WebRTC/5414/Include/base/debug/test_elf_image_builder.h, строка 114 · prototype

```
Phdr base::TestElfImageBuilder::CreatePhdr(Word type,Word flags,size_t align,Off offset,Addr vaddr,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989138"></a>

## base::IsManagedDevice

Source/ThirdParty/WebRTC/5414/Include/base/enterprise_util.h, строка 20 · prototype

```
BASE_EXPORT bool base::IsManagedDevice()
```

Комментарий исходника

```
Returns true if an outside entity manages the current machine. To be
"managed" means that an entity such as a company or school is applying
policies to this device. This is primarily checking the device for MDM
management.
Not all managed devices are enterprise devices, as BYOD (bring your own
device) is becoming more common in connection with workplace joining of
personal computers.
```

<a id="sym-1989139"></a>

## base::IsEnterpriseDevice

Source/ThirdParty/WebRTC/5414/Include/base/enterprise_util.h, строка 28 · prototype

```
BASE_EXPORT bool base::IsEnterpriseDevice()
```

Комментарий исходника

```
Returns true if the device should be considered an enterprise device. To be
an enterprise device means that the enterprise actually owns or has complete
control over a device. This is primarily checking if the device is joined to
a domain.
Not all enterprise devices are managed devices because not all enterprises
actually apply policies to all devices.
```

<a id="sym-1989140"></a>

## base::IsManagedOrEnterpriseDevice

Source/ThirdParty/WebRTC/5414/Include/base/enterprise_util.h, строка 33 · prototype

```
BASE_EXPORT bool base::IsManagedOrEnterpriseDevice()
```

Комментарий исходника

```
Returns true if the device is either managed or enterprise. In general, it is
recommended to use the PlatformManagementService to obtain this information,
if possible.
```

<a id="sym-1989141"></a>

## base::IsDeviceRegisteredWithManagementOld

Source/ThirdParty/WebRTC/5414/Include/base/enterprise_util.h, строка 47 · prototype

```
BASE_EXPORT MacDeviceManagementStateOld base::IsDeviceRegisteredWithManagementOld()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989142"></a>

## base::IsDeviceRegisteredWithManagementNew

Source/ThirdParty/WebRTC/5414/Include/base/enterprise_util.h, строка 65 · prototype

```
BASE_EXPORT MacDeviceManagementStateNew base::IsDeviceRegisteredWithManagementNew()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989143"></a>

## base::AreDeviceAndUserJoinedToDomain

Source/ThirdParty/WebRTC/5414/Include/base/enterprise_util.h, строка 72 · prototype

```
BASE_EXPORT DeviceUserDomainJoinState base::AreDeviceAndUserJoinedToDomain()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989144"></a>

## base::Environment::~Environment

Source/ThirdParty/WebRTC/5414/Include/base/environment.h, строка 28 · prototype

```
base::Environment::~Environment()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989145"></a>

## base::Environment::Create

Source/ThirdParty/WebRTC/5414/Include/base/environment.h, строка 31 · prototype

```
std::unique_ptr<Environment> base::Environment::Create()
```

Комментарий исходника

```
Returns the appropriate platform-specific instance.
```

<a id="sym-1989146"></a>

## base::Environment::GetVar

Source/ThirdParty/WebRTC/5414/Include/base/environment.h, строка 35 · prototype

```
bool base::Environment::GetVar(StringPiece variable_name,std::string * result)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1989147"></a>

## base::Environment::HasVar

Source/ThirdParty/WebRTC/5414/Include/base/environment.h, строка 38 · prototype

```
bool base::Environment::HasVar(StringPiece variable_name)
```

Комментарий исходника

```
Syntactic sugar for GetVar(variable_name, nullptr);
```

<a id="sym-1989148"></a>

## base::Environment::SetVar

Source/ThirdParty/WebRTC/5414/Include/base/environment.h, строка 42 · prototype

```
bool base::Environment::SetVar(StringPiece variable_name,const std::string & new_value)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1989149"></a>

## base::Environment::UnSetVar

Source/ThirdParty/WebRTC/5414/Include/base/environment.h, строка 47 · prototype

```
bool base::Environment::UnSetVar(StringPiece variable_name)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1989150"></a>

## base::Feature::Feature

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 96 · function

```
base::Feature::Feature(const char * name,FeatureState default_state)
```

AST · строки 96–104

```
97 Инициализирует — : name(name), default_state(default_state)
98 Ветка препроцессора — #if BUILDFLAG(ENABLE_BANNED_BASE_FEATURE_PREFIX)
99   Если (StringPiece(name).find(BUILDFLAG(BANNED_BASE_FEATURE_PREFIX)) == 0)
100     Операция — LOG(FATAL) << "Invalid feature name " << name << " starts with " << BUILDFLAG(BANNED_BASE_FEATURE_PREFIX)
```

<a id="sym-1989151"></a>

## base::Feature::Feature

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 109 · prototype

```
base::Feature::Feature(const Feature &)
```

Явное объявление · строки 109–109

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989152"></a>

## base::Feature::operator =

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 110 · prototype

```
Feature & base::Feature::operator =(const Feature &)
```

Явное объявление · строки 110–110

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989153"></a>

## base::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 149 · prototype

```
BASE_EXPORT base::BASE_DECLARE_FEATURE(kDCheckIsFatalFeature)
```

[Одноимённые определения макроса](macros.md#macro-42)

Комментарий исходника

```
DCHECKs have been built-in, and are configurable at run-time to be fatal, or
not, via a DcheckIsFatal feature. We define the Feature here since it is
checked in FeatureList::SetInstance(). See https://crbug.com/596231.
```

<a id="sym-1989154"></a>

## base::FeatureList::FeatureList

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 193 · prototype

```
base::FeatureList::FeatureList()
```

Вхождение вызова · строки 193–193

```
193 В теле другой функции вызывается FeatureList(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1989155"></a>

## base::FeatureList::FeatureList

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 194 · prototype

```
base::FeatureList::FeatureList(const FeatureList &)
```

Явное объявление · строки 194–194

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989156"></a>

## base::FeatureList::operator =

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 195 · prototype

```
FeatureList & base::FeatureList::operator =(const FeatureList &)
```

Явное объявление · строки 195–195

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989157"></a>

## base::FeatureList::~FeatureList

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 196 · prototype

```
base::FeatureList::~FeatureList()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989158"></a>

## base::FeatureList::ScopedDisallowOverrides::ScopedDisallowOverrides

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 202 · prototype

```
base::FeatureList::ScopedDisallowOverrides::ScopedDisallowOverrides(const char * reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989159"></a>

## base::FeatureList::ScopedDisallowOverrides::ScopedDisallowOverrides

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 203 · prototype

```
base::FeatureList::ScopedDisallowOverrides::ScopedDisallowOverrides(const ScopedDisallowOverrides &)
```

Явное объявление · строки 203–203

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989160"></a>

## base::FeatureList::ScopedDisallowOverrides::operator =

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 204 · prototype

```
ScopedDisallowOverrides & base::FeatureList::ScopedDisallowOverrides::operator =(const ScopedDisallowOverrides &)
```

Явное объявление · строки 204–204

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989161"></a>

## base::FeatureList::ScopedDisallowOverrides::~ScopedDisallowOverrides

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 205 · prototype

```
base::FeatureList::ScopedDisallowOverrides::~ScopedDisallowOverrides()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989162"></a>

## base::FeatureList::Accessor::Accessor

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 225 · prototype

```
base::FeatureList::Accessor::Accessor(const Accessor &)
```

Явное объявление · строки 225–225

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989163"></a>

## base::FeatureList::Accessor::operator =

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 226 · prototype

```
Accessor & base::FeatureList::Accessor::operator =(const Accessor &)
```

Явное объявление · строки 226–226

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989164"></a>

## base::FeatureList::Accessor::GetOverrideStateByFeatureName

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 232 · prototype

```
FeatureList::OverrideState base::FeatureList::Accessor::GetOverrideStateByFeatureName(StringPiece feature_name)
```

Комментарий исходника

```
Looks up the feature, returning only its override state, rather than
falling back on a default value (since there is no default value given).
Callers of this MUST ensure that there is a consistent, compile-time
default value associated.
```

<a id="sym-1989165"></a>

## base::FeatureList::Accessor::GetParamsByFeatureName

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 237 · prototype

```
bool base::FeatureList::Accessor::GetParamsByFeatureName(StringPiece feature_name,std::map<std::string,std::string> * params)
```

Комментарий исходника

```
Look up the feature, and, if present, populate |params|.
See GetFieldTrialParams in field_trial_params.h for more documentation.
```

<a id="sym-1989166"></a>

## base::FeatureList::Accessor::Accessor

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 244 · prototype

```
base::FeatureList::Accessor::Accessor(FeatureList * feature_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989167"></a>

## base::FeatureList::InitializeFromCommandLine

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 277 · prototype

```
void base::FeatureList::InitializeFromCommandLine(const std::string & enable_features,const std::string & disable_features)
```

Комментарий исходника

```
Initializes feature overrides via command-line flags `--enable-features=`
and `--disable-features=`, each of which is a comma-separated list of
features to enable or disable, respectively. This function also allows
users to set a feature's field trial params via `--enable-features=`. Must
only be invoked during the initialization phase (before
FinalizeInitialization() has been called).

If a feature appears on both lists, then it will be disabled. If
a list entry has the format "FeatureName<TrialName" then this
initialization will also associate the feature state override with the
named field trial, if it exists. If a list entry has the format
"FeatureName:k1/v1/k2/v2", "FeatureName<TrialName:k1/v1/k2/v2" or
"FeatureName<TrialName.GroupName:k1/v1/k2/v2" then this initialization will
also associate the feature state override with the named field trial and
its params. If the feature params part is provided but trial and/or group
isn't, this initialization will also create a synthetic trial, named
"Study" followed by the feature name, i.e. "StudyFeature", and group, named
"Group" followed by the feature name, i.e. "GroupFeature", for the params.
If a feature name is prefixed with the '*' character, it will be created
with OVERRIDE_USE_DEFAULT - which is useful for associating with a trial
while using the default state.
```

<a id="sym-1989168"></a>

## base::FeatureList::InitializeFromSharedMemory

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 283 · prototype

```
void base::FeatureList::InitializeFromSharedMemory(PersistentMemoryAllocator * allocator)
```

Комментарий исходника

```
Initializes feature overrides through the field trial allocator, which
we're using to store the feature names, their override state, and the name
of the associated field trial.
```

<a id="sym-1989169"></a>

## base::FeatureList::IsFeatureOverridden

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 288 · prototype

```
bool base::FeatureList::IsFeatureOverridden(const std::string & feature_name) const
```

Комментарий исходника

```
Returns true if the state of |feature_name| has been overridden (regardless
of whether the overridden value is the same as the default value) for any
reason (e.g. command line or field trial).
```

<a id="sym-1989170"></a>

## base::FeatureList::IsFeatureOverriddenFromCommandLine

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 294 · prototype

```
bool base::FeatureList::IsFeatureOverriddenFromCommandLine(const std::string & feature_name) const
```

Комментарий исходника

```
Returns true if the state of |feature_name| has been overridden via
|InitializeFromCommandLine()|. This includes features explicitly
disabled/enabled with --disable-features and --enable-features, as well as
any extra feature overrides that depend on command line switches.
```

<a id="sym-1989171"></a>

## base::FeatureList::IsFeatureOverriddenFromCommandLine

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 299 · prototype

```
bool base::FeatureList::IsFeatureOverriddenFromCommandLine(const std::string & feature_name,OverrideState state) const
```

Комментарий исходника

```
Returns true if the state |feature_name| has been overridden by
|InitializeFromCommandLine()| and the state matches |state|.
```

<a id="sym-1989172"></a>

## base::FeatureList::AssociateReportingFieldTrial

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 307 · prototype

```
void base::FeatureList::AssociateReportingFieldTrial(const std::string & feature_name,OverrideState for_overridden_state,FieldTrial * field_trial)
```

Комментарий исходника

```
Associates a field trial for reporting purposes corresponding to the
command-line setting the feature state to |for_overridden_state|. The trial
will be activated when the state of the feature is first queried. This
should be called during registration, after InitializeFromCommandLine() has
been called but before the instance is registered via SetInstance().
```

<a id="sym-1989173"></a>

## base::FeatureList::RegisterFieldTrialOverride

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 318 · prototype

```
void base::FeatureList::RegisterFieldTrialOverride(const std::string & feature_name,OverrideState override_state,FieldTrial * field_trial)
```

Комментарий исходника

```
Registers a field trial to override the enabled state of the specified
feature to |override_state|. Command-line overrides still take precedence
over field trials, so this will have no effect if the feature is being
overridden from the command-line. The associated field trial will be
activated when the feature state for this feature is queried. This should
be called during registration, after InitializeFromCommandLine() has been
called but before the instance is registered via SetInstance().
```

<a id="sym-1989174"></a>

## base::FeatureList::RegisterExtraFeatureOverrides

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 328 · prototype

```
void base::FeatureList::RegisterExtraFeatureOverrides(const std::vector<FeatureOverrideInfo> & extra_overrides)
```

Комментарий исходника

```
Adds extra overrides (not associated with a field trial). Should be called
before SetInstance().
The ordering of calls with respect to InitializeFromCommandLine(),
RegisterFieldTrialOverride(), etc. matters. The first call wins out,
because the |overrides_| map uses insert(), which retains the first
inserted entry and does not overwrite it on subsequent calls to insert().
```

<a id="sym-1989175"></a>

## base::FeatureList::AddFeaturesToAllocator

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 332 · prototype

```
void base::FeatureList::AddFeaturesToAllocator(PersistentMemoryAllocator * allocator)
```

Комментарий исходника

```
Loops through feature overrides and serializes them all into |allocator|.
```

<a id="sym-1989176"></a>

## base::FeatureList::GetFeatureOverrides

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 345 · prototype

```
void base::FeatureList::GetFeatureOverrides(std::string * enable_overrides,std::string * disable_overrides,bool include_group_names=false) const
```

Комментарий исходника

```
Returns comma-separated lists of feature names (in the same format that is
accepted by InitializeFromCommandLine()) corresponding to features that
have been overridden - either through command-line or via FieldTrials. For
those features that have an associated FieldTrial, the output entry will be
of the format "FeatureName<TrialName" (|include_group_name|=false) or
"FeatureName<TrialName.GroupName" (if |include_group_name|=true), where
"TrialName" is the name of the FieldTrial and "GroupName" is the group
name of the FieldTrial. Features that have overrides with
OVERRIDE_USE_DEFAULT will be added to |enable_overrides| with a '*'
character prefix. Must be called only after the instance has been
initialized and registered.
```

<a id="sym-1989177"></a>

## base::FeatureList::GetCommandLineFeatureOverrides

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 351 · prototype

```
void base::FeatureList::GetCommandLineFeatureOverrides(std::string * enable_overrides,std::string * disable_overrides) const
```

Комментарий исходника

```
Like GetFeatureOverrides(), but only returns overrides that were specified
explicitly on the command-line, omitting the ones from field trials.
```

<a id="sym-1989178"></a>

## base::FeatureList::GetAssociatedFieldTrialByFeatureName

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 356 · prototype

```
base::FieldTrial * base::FeatureList::GetAssociatedFieldTrialByFeatureName(StringPiece name) const
```

Комментарий исходника

```
Returns the field trial associated with the given feature |name|. Used for
getting the FieldTrial without requiring a struct Feature.
```

<a id="sym-1989179"></a>

## base::FeatureList::HasAssociatedFieldTrialByFeatureName

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 368 · prototype

```
bool base::FeatureList::HasAssociatedFieldTrialByFeatureName(StringPiece name) const
```

Комментарий исходника

```
DO NOT USE outside of internal field trial implementation code. Instead use
GetAssociatedFieldTrialByFeatureName(), which performs some additional
validation.

Returns whether the given feature |name| is associated with a field trial.
If the given feature |name| does not exist, return false. Unlike
GetAssociatedFieldTrialByFeatureName(), this function must be called during
|FeatureList| initialization; the returned value will report whether the
provided |name| has been used so far.
```

<a id="sym-1989180"></a>

## base::FeatureList::GetEnabledFieldTrialByFeatureName

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 372 · prototype

```
FieldTrial * base::FeatureList::GetEnabledFieldTrialByFeatureName(StringPiece name) const
```

Комментарий исходника

```
Get associated field trial for the given feature |name| only if override
enables it.
```

<a id="sym-1989181"></a>

## base::FeatureList::ConstructAccessor

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 379 · prototype

```
std::unique_ptr<Accessor> base::FeatureList::ConstructAccessor()
```

Комментарий исходника

```
Construct an accessor allowing access to GetOverrideStateByFeatureName().
This can only be called before the FeatureList is initialized, and is
intended for very narrow use.
If you're tempted to use it, do so only in consultation with feature_list
OWNERS.
```

<a id="sym-1989182"></a>

## base::FeatureList::IsEnabled

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 385 · prototype

```
bool base::FeatureList::IsEnabled(const Feature & feature)
```

Комментарий исходника

```
Returns whether the given |feature| is enabled. Must only be called after
the singleton instance has been registered via SetInstance(). Additionally,
a feature with a given name must only have a single corresponding Feature
struct, which is checked in builds with DCHECKs enabled.
```

<a id="sym-1989183"></a>

## base::FeatureList::IsValidFeatureOrFieldTrialName

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 393 · prototype

```
bool base::FeatureList::IsValidFeatureOrFieldTrialName(StringPiece name)
```

Комментарий исходника

```
Some characters are not allowed to appear in feature names or the
associated field trial names, as they are used as special characters for
command-line serialization. This function checks that the strings are ASCII
(since they are used in command-line API functions that require ASCII) and
whether there are any reserved characters present, returning true if the
string is valid.
```

<a id="sym-1989184"></a>

## base::FeatureList::GetStateIfOverridden

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 400 · prototype

```
absl::optional<bool> base::FeatureList::GetStateIfOverridden(const Feature & feature)
```

Комментарий исходника

```
If the given |feature| is overridden, returns its enabled state; otherwise,
returns an empty optional. Must only be called after the singleton instance
has been registered via SetInstance(). Additionally, a feature with a given
name must only have a single corresponding Feature struct, which is checked
in builds with DCHECKs enabled.
```

<a id="sym-1989185"></a>

## base::FeatureList::GetFieldTrial

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 404 · prototype

```
FieldTrial * base::FeatureList::GetFieldTrial(const Feature & feature)
```

Комментарий исходника

```
Returns the field trial associated with the given |feature|. Must only be
called after the singleton instance has been registered via SetInstance().
```

<a id="sym-1989186"></a>

## base::FeatureList::SplitFeatureListString

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 408 · prototype

```
std::vector<base::StringPiece> base::FeatureList::SplitFeatureListString(base::StringPiece input)
```

Комментарий исходника

```
Splits a comma-separated string containing feature names into a vector. The
resulting pieces point to parts of |input|.
```

<a id="sym-1989187"></a>

## base::FeatureList::ParseEnableFeatureString

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 418 · prototype

```
bool base::FeatureList::ParseEnableFeatureString(StringPiece enable_feature,std::string * feature_name,std::string * study_name,std::string * group_name,std::string * params)
```

Комментарий исходника

```
Checks and parses the |enable_feature| (e.g.
FeatureName<Study.Group:Param1/value1/) obtained by applying
SplitFeatureListString() to the |enable_features| flag, and sets
|feature_name| to be the feature's name, |study_name| and |group_name| to
be the field trial name and its group name if the field trial is specified
or field trial parameters are given, |params| to be the field trial
parameters if exists.
```

<a id="sym-1989188"></a>

## base::FeatureList::InitializeInstance

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 429 · prototype

```
bool base::FeatureList::InitializeInstance(const std::string & enable_features,const std::string & disable_features)
```

Комментарий исходника

```
Initializes and sets an instance of FeatureList with feature overrides via
command-line flags |enable_features| and |disable_features| if one has not
already been set from command-line flags. Returns true if an instance did
not previously exist. See InitializeFromCommandLine() for more details
about |enable_features| and |disable_features| parameters.
```

<a id="sym-1989189"></a>

## base::FeatureList::InitializeInstance

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 435 · prototype

```
bool base::FeatureList::InitializeInstance(const std::string & enable_features,const std::string & disable_features,const std::vector<FeatureOverrideInfo> & extra_overrides)
```

Комментарий исходника

```
Like the above, but also adds extra overrides. If a feature appears in
|extra_overrides| and also |enable_features| or |disable_features|, the
disable/enable will supersede the extra overrides.
```

<a id="sym-1989190"></a>

## base::FeatureList::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 442 · prototype

```
FeatureList * base::FeatureList::GetInstance()
```

Комментарий исходника

```
Returns the singleton instance of FeatureList. Will return null until an
instance is registered via SetInstance().
```

<a id="sym-1989191"></a>

## base::FeatureList::SetInstance

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 448 · prototype

```
void base::FeatureList::SetInstance(std::unique_ptr<FeatureList> instance)
```

Комментарий исходника

```
Registers the given |instance| to be the singleton feature list for this
process. This should only be called once and |instance| must not be null.
Note: If you are considering using this for the purposes of testing, take
a look at using base/test/scoped_feature_list.h instead.
```

<a id="sym-1989192"></a>

## base::FeatureList::ClearInstanceForTesting

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 454 · prototype

```
std::unique_ptr<FeatureList> base::FeatureList::ClearInstanceForTesting()
```

Комментарий исходника

```
Clears the previously-registered singleton instance for tests and returns
the old instance.
Note: Most tests should never call this directly. Instead consider using
base::test::ScopedFeatureList.
```

<a id="sym-1989193"></a>

## base::FeatureList::RestoreInstanceForTesting

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 459 · prototype

```
void base::FeatureList::RestoreInstanceForTesting(std::unique_ptr<FeatureList> instance)
```

Комментарий исходника

```
Sets a given (initialized) |instance| to be the singleton feature list,
for testing. Existing instance must be null. This is primarily intended
to support base::test::ScopedFeatureList helper class.
```

<a id="sym-1989194"></a>

## base::FeatureList::ForbidUseForCurrentModule

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 465 · prototype

```
void base::FeatureList::ForbidUseForCurrentModule()
```

Комментарий исходника

```
On some platforms, the base::FeatureList singleton might be duplicated to
more than one module. If this function is called, then using base::Feature
API will result in DCHECK if accessed from the same module as the callee.
Has no effect if DCHECKs are not enabled.
```

<a id="sym-1989195"></a>

## base::FeatureList::SetCachingContextForTesting

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 467 · prototype

```
void base::FeatureList::SetCachingContextForTesting(uint16_t caching_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989196"></a>

## base::FeatureList::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 470 · prototype

```
base::FeatureList::FRIEND_TEST_ALL_PREFIXES(FeatureListTest,CheckFeatureIdentity)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1989197"></a>

## base::FeatureList::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 471 · prototype

```
base::FeatureList::FRIEND_TEST_ALL_PREFIXES(FeatureListTest,StoreAndRetrieveFeaturesFromSharedMemory)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1989198"></a>

## base::FeatureList::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 473 · prototype

```
base::FeatureList::FRIEND_TEST_ALL_PREFIXES(FeatureListTest,StoreAndRetrieveAssociatedFeaturesFromSharedMemory)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1989199"></a>

## base::FeatureList::OverrideEntry::OverrideEntry

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 498 · prototype

```
base::FeatureList::OverrideEntry::OverrideEntry(OverrideState overridden_state,FieldTrial * field_trial)
```

Комментарий исходника

```
Constructs an OverrideEntry for the given |overridden_state|. If
|field_trial| is not null, it implies that |overridden_state| comes from
the trial, so |overridden_by_field_trial| will be set to true.
```

<a id="sym-1989200"></a>

## base::FeatureList::GetOverrideEntryByFeatureName

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 503 · prototype

```
const base::FeatureList::OverrideEntry * base::FeatureList::GetOverrideEntryByFeatureName(StringPiece name) const
```

Комментарий исходника

```
Returns the override for the field trial associated with the given feature
|name| or null if the feature is not found.
```

<a id="sym-1989201"></a>

## base::FeatureList::FinalizeInitialization

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 509 · prototype

```
void base::FeatureList::FinalizeInitialization()
```

Комментарий исходника

```
Finalizes the initialization state of the FeatureList, so that no further
overrides can be registered. This is called by SetInstance() on the
singleton feature list that is being registered.
```

<a id="sym-1989202"></a>

## base::FeatureList::IsFeatureEnabled

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 514 · prototype

```
bool base::FeatureList::IsFeatureEnabled(const Feature & feature) const
```

Комментарий исходника

```
Returns whether the given |feature| is enabled. This is invoked by the
public FeatureList::IsEnabled() static function on the global singleton.
Requires the FeatureList to have already been fully initialized.
```

<a id="sym-1989203"></a>

## base::FeatureList::IsFeatureEnabledIfOverridden

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 519 · prototype

```
absl::optional<bool> base::FeatureList::IsFeatureEnabledIfOverridden(const Feature & feature) const
```

Комментарий исходника

```
Returns whether the given |feature| is enabled. This is invoked by the
public FeatureList::GetStateIfOverridden() static function on the global
singleton. Requires the FeatureList to have already been fully initialized.
```

<a id="sym-1989204"></a>

## base::FeatureList::GetOverrideState

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 525 · prototype

```
OverrideState base::FeatureList::GetOverrideState(const Feature & feature) const
```

Комментарий исходника

```
Returns the override state of a given |feature|. If the feature was not
overridden, returns OVERRIDE_USE_DEFAULT. Performs any necessary callbacks
for when the feature state has been observed, e.g. activating field trials.
```

<a id="sym-1989205"></a>

## base::FeatureList::GetOverrideStateByFeatureName

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 528 · prototype

```
OverrideState base::FeatureList::GetOverrideStateByFeatureName(StringPiece feature_name) const
```

Комментарий исходника

```
Same as GetOverrideState(), but without a default value.
```

<a id="sym-1989206"></a>

## base::FeatureList::GetAssociatedFieldTrial

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 534 · prototype

```
base::FieldTrial * base::FeatureList::GetAssociatedFieldTrial(const Feature & feature) const
```

Комментарий исходника

```
Returns the field trial associated with the given |feature|. This is
invoked by the public FeatureList::GetFieldTrial() static function on the
global singleton. Requires the FeatureList to have already been fully
initialized.
```

<a id="sym-1989207"></a>

## base::FeatureList::RegisterOverridesFromCommandLine

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 540 · prototype

```
void base::FeatureList::RegisterOverridesFromCommandLine(const std::string & feature_list,OverrideState overridden_state)
```

Комментарий исходника

```
For each feature name in comma-separated list of strings |feature_list|,
registers an override with the specified |overridden_state|. Also, will
associate an optional named field trial if the entry is of the format
"FeatureName<TrialName".
```

<a id="sym-1989208"></a>

## base::FeatureList::RegisterOverride

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 550 · prototype

```
void base::FeatureList::RegisterOverride(StringPiece feature_name,OverrideState overridden_state,FieldTrial * field_trial)
```

Комментарий исходника

```
Registers an override for feature |feature_name|. The override specifies
whether the feature should be on or off (via |overridden_state|), which
will take precedence over the feature's default state. If |field_trial| is
not null, registers the specified field trial object to be associated with
the feature, which will activate the field trial when the feature state is
queried. If an override is already registered for the given feature, it
will not be changed.
```

<a id="sym-1989209"></a>

## base::FeatureList::GetFeatureOverridesImpl

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 557 · prototype

```
void base::FeatureList::GetFeatureOverridesImpl(std::string * enable_overrides,std::string * disable_overrides,bool command_line_only,bool include_group_name=false) const
```

Комментарий исходника

```
Implementation of GetFeatureOverrides() with a parameter that specifies
whether only command-line enabled overrides should be emitted. See that
function's comments for more details.
```

<a id="sym-1989210"></a>

## base::FeatureList::CheckFeatureIdentity

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 568 · prototype

```
bool base::FeatureList::CheckFeatureIdentity(const Feature & feature) const
```

Комментарий исходника

```
Verifies that there's only a single definition of a Feature struct for a
given feature name. Keeps track of the first seen Feature struct for each
feature. Returns false when called on a Feature struct with a different
address than the first one it saw for that feature name. Used only from
DCHECKs and tests. This is const because it's called from const getters and
doesn't modify externally visible state.
```

<a id="sym-1989211"></a>

## base::FeatureList::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/feature_list.h, строка 580 · prototype

```
std::map<std::string,const Feature * > feature_identity_tracker_ base::FeatureList::GUARDED_BY(feature_identity_tracker_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1989212"></a>

## base::features::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/features.h, строка 17 · prototype

```
BASE_EXPORT base::features::BASE_DECLARE_FEATURE(kOptimizeDataUrls)
```

[Одноимённые определения макроса](macros.md#macro-42)

Комментарий исходника

```
Alphabetical:
```

<a id="sym-1989213"></a>

## base::FileDescriptor::FileDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/file_descriptor_posix.h, строка 33 · prototype

```
base::FileDescriptor::FileDescriptor()
```

Вхождение вызова · строки 33–33

```
33 В теле другой функции вызывается FileDescriptor(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1989214"></a>

## base::FileDescriptor::FileDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/file_descriptor_posix.h, строка 34 · prototype

```
base::FileDescriptor::FileDescriptor(int ifd,bool iauto_close)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989215"></a>

## base::FileDescriptor::FileDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/file_descriptor_posix.h, строка 35 · prototype

```
base::FileDescriptor::FileDescriptor(File file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989216"></a>

## base::FileDescriptor::FileDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/file_descriptor_posix.h, строка 36 · prototype

```
base::FileDescriptor::FileDescriptor(ScopedFD fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989217"></a>

## base::FileDescriptor::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/file_descriptor_posix.h, строка 38 · prototype

```
bool base::FileDescriptor::operator ==(const FileDescriptor & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1989218"></a>

## base::FileDescriptor::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/file_descriptor_posix.h, строка 39 · prototype

```
bool base::FileDescriptor::operator !=(const FileDescriptor & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1989219"></a>

## base::FileDescriptor::operator <

Source/ThirdParty/WebRTC/5414/Include/base/file_descriptor_posix.h, строка 42 · prototype

```
bool base::FileDescriptor::operator <(const FileDescriptor & other) const
```

Комментарий исходника

```
A comparison operator so that we can use these as keys in a std::map.
```

<a id="sym-1989220"></a>

## base::FileDescriptorStore::FileDescriptorStore

Source/ThirdParty/WebRTC/5414/Include/base/file_descriptor_store.h, строка 22 · prototype

```
base::FileDescriptorStore::FileDescriptorStore(const FileDescriptorStore &)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989221"></a>

## base::FileDescriptorStore::operator =

Source/ThirdParty/WebRTC/5414/Include/base/file_descriptor_store.h, строка 23 · prototype

```
FileDescriptorStore & base::FileDescriptorStore::operator =(const FileDescriptorStore &)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989222"></a>

## base::FileDescriptorStore::Descriptor::Descriptor

Source/ThirdParty/WebRTC/5414/Include/base/file_descriptor_store.h, строка 25 · prototype

```
base::FileDescriptorStore::Descriptor::Descriptor(const std::string & key,base::ScopedFD fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989223"></a>

## base::FileDescriptorStore::Descriptor::Descriptor

Source/ThirdParty/WebRTC/5414/Include/base/file_descriptor_store.h, строка 26 · prototype

```
base::FileDescriptorStore::Descriptor::Descriptor(const std::string & key,base::ScopedFD fd,base::MemoryMappedFile::Region region)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989224"></a>

## base::FileDescriptorStore::Descriptor::Descriptor

Source/ThirdParty/WebRTC/5414/Include/base/file_descriptor_store.h, строка 29 · prototype

```
base::FileDescriptorStore::Descriptor::Descriptor(Descriptor && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989225"></a>

## base::FileDescriptorStore::Descriptor::~Descriptor

Source/ThirdParty/WebRTC/5414/Include/base/file_descriptor_store.h, строка 30 · prototype

```
base::FileDescriptorStore::Descriptor::~Descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989226"></a>

## base::FileDescriptorStore::Descriptor::operator =

Source/ThirdParty/WebRTC/5414/Include/base/file_descriptor_store.h, строка 32 · prototype

```
Descriptor & base::FileDescriptorStore::Descriptor::operator =(Descriptor && other)
```

Явное объявление · строки 32–32

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1989227"></a>

## base::FileDescriptorStore::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/file_descriptor_store.h, строка 44 · prototype

```
FileDescriptorStore & base::FileDescriptorStore::GetInstance()
```

Комментарий исходника

```
Returns the singleton instance of FileDescriptorStore.
```

<a id="sym-1989228"></a>

## base::FileDescriptorStore::TakeFD

Source/ThirdParty/WebRTC/5414/Include/base/file_descriptor_store.h, строка 48 · prototype

```
base::ScopedFD base::FileDescriptorStore::TakeFD(const std::string & key,base::MemoryMappedFile::Region * region)
```

Комментарий исходника

```
Gets a descriptor given a key and also populates |region|.
It is a fatal error if the key is not known.
```

<a id="sym-1989229"></a>

## base::FileDescriptorStore::MaybeTakeFD

Source/ThirdParty/WebRTC/5414/Include/base/file_descriptor_store.h, строка 52 · prototype

```
base::ScopedFD base::FileDescriptorStore::MaybeTakeFD(const std::string & key,base::MemoryMappedFile::Region * region)
```

Комментарий исходника

```
Gets a descriptor given a key. Returns an empty ScopedFD on error.
```

<a id="sym-1989230"></a>

## base::FileDescriptorStore::Set

Source/ThirdParty/WebRTC/5414/Include/base/file_descriptor_store.h, строка 57 · prototype

```
void base::FileDescriptorStore::Set(const std::string & key,base::ScopedFD fd)
```

Комментарий исходника

```
Sets the descriptor for the given |key|. This sets the region associated
with |key| to kWholeFile.
```

<a id="sym-1989231"></a>

## base::FileDescriptorStore::Set

Source/ThirdParty/WebRTC/5414/Include/base/file_descriptor_store.h, строка 60 · prototype

```
void base::FileDescriptorStore::Set(const std::string & key,base::ScopedFD fd,base::MemoryMappedFile::Region region)
```

Комментарий исходника

```
Sets the descriptor and |region| for the given |key|.
```

<a id="sym-1989232"></a>

## base::FileDescriptorStore::FileDescriptorStore

Source/ThirdParty/WebRTC/5414/Include/base/file_descriptor_store.h, строка 65 · prototype

```
base::FileDescriptorStore::FileDescriptorStore()
```

Вхождение вызова · строки 65–65

```
65 В теле другой функции вызывается FileDescriptorStore(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1989233"></a>

## base::FileDescriptorStore::~FileDescriptorStore

Source/ThirdParty/WebRTC/5414/Include/base/file_descriptor_store.h, строка 66 · prototype

```
base::FileDescriptorStore::~FileDescriptorStore()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989234"></a>

## FileVersionInfo::~FileVersionInfo

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info.h, строка 34 · function

```
FileVersionInfo::~FileVersionInfo()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1989235"></a>

## FileVersionInfo::CreateFileVersionInfo

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info.h, строка 39 · prototype

```
std::unique_ptr<FileVersionInfo> FileVersionInfo::CreateFileVersionInfo(const base::FilePath & file_path)
```

Комментарий исходника

```
Creates a FileVersionInfo for the specified path. Returns nullptr if
something goes wrong (typically the file does not exit or cannot be
opened).
```

<a id="sym-1989236"></a>

## FileVersionInfo::CreateFileVersionInfoForModule

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info.h, строка 46 · prototype

```
std::unique_ptr<FileVersionInfo> FileVersionInfo::CreateFileVersionInfoForModule(HMODULE module)
```

Комментарий исходника

```
Creates a FileVersionInfo for the specified module. Returns nullptr in
case of error.
```

<a id="sym-1989237"></a>

## FileVersionInfo::CreateFileVersionInfoForCurrentModule

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info.h, строка 52 · prototype

```
std::unique_ptr<FileVersionInfo> FileVersionInfo::CreateFileVersionInfoForCurrentModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989238"></a>

## FileVersionInfo::company_name

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info.h, строка 57 · prototype

```
std::u16string FileVersionInfo::company_name()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1989239"></a>

## FileVersionInfo::company_short_name

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info.h, строка 58 · prototype

```
std::u16string FileVersionInfo::company_short_name()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1989240"></a>

## FileVersionInfo::product_name

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info.h, строка 59 · prototype

```
std::u16string FileVersionInfo::product_name()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1989241"></a>

## FileVersionInfo::product_short_name

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info.h, строка 60 · prototype

```
std::u16string FileVersionInfo::product_short_name()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1989242"></a>

## FileVersionInfo::internal_name

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info.h, строка 61 · prototype

```
std::u16string FileVersionInfo::internal_name()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1989243"></a>

## FileVersionInfo::product_version

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info.h, строка 62 · prototype

```
std::u16string FileVersionInfo::product_version()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1989244"></a>

## FileVersionInfo::special_build

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info.h, строка 63 · prototype

```
std::u16string FileVersionInfo::special_build()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1989245"></a>

## FileVersionInfo::original_filename

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info.h, строка 64 · prototype

```
std::u16string FileVersionInfo::original_filename()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1989246"></a>

## FileVersionInfo::file_description

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info.h, строка 65 · prototype

```
std::u16string FileVersionInfo::file_description()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1989247"></a>

## FileVersionInfo::file_version

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info.h, строка 66 · prototype

```
std::u16string FileVersionInfo::file_version()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1989248"></a>

## FileVersionInfoMac::FileVersionInfoMac

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_mac.h, строка 18 · prototype

```
FileVersionInfoMac::FileVersionInfoMac(NSBundle * bundle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989249"></a>

## FileVersionInfoMac::FileVersionInfoMac

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_mac.h, строка 19 · prototype

```
FileVersionInfoMac::FileVersionInfoMac(const FileVersionInfoMac &)
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989250"></a>

## FileVersionInfoMac::operator =

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_mac.h, строка 20 · prototype

```
FileVersionInfoMac & FileVersionInfoMac::operator =(const FileVersionInfoMac &)
```

Явное объявление · строки 20–20

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989251"></a>

## FileVersionInfoMac::company_name

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_mac.h, строка 25 · prototype

```
std::u16string FileVersionInfoMac::company_name()
```

Комментарий исходника

```
Accessors to the different version properties.
Returns an empty string if the property is not found.
```

<a id="sym-1989252"></a>

## FileVersionInfoMac::company_short_name

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_mac.h, строка 26 · prototype

```
std::u16string FileVersionInfoMac::company_short_name()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989253"></a>

## FileVersionInfoMac::product_name

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_mac.h, строка 27 · prototype

```
std::u16string FileVersionInfoMac::product_name()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989254"></a>

## FileVersionInfoMac::product_short_name

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_mac.h, строка 28 · prototype

```
std::u16string FileVersionInfoMac::product_short_name()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989255"></a>

## FileVersionInfoMac::internal_name

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_mac.h, строка 29 · prototype

```
std::u16string FileVersionInfoMac::internal_name()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989256"></a>

## FileVersionInfoMac::product_version

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_mac.h, строка 30 · prototype

```
std::u16string FileVersionInfoMac::product_version()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989257"></a>

## FileVersionInfoMac::special_build

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_mac.h, строка 31 · prototype

```
std::u16string FileVersionInfoMac::special_build()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989258"></a>

## FileVersionInfoMac::original_filename

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_mac.h, строка 32 · prototype

```
std::u16string FileVersionInfoMac::original_filename()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989259"></a>

## FileVersionInfoMac::file_description

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_mac.h, строка 33 · prototype

```
std::u16string FileVersionInfoMac::file_description()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989260"></a>

## FileVersionInfoMac::file_version

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_mac.h, строка 34 · prototype

```
std::u16string FileVersionInfoMac::file_version()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989261"></a>

## FileVersionInfoMac::GetString16Value

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_mac.h, строка 39 · prototype

```
std::u16string FileVersionInfoMac::GetString16Value(CFStringRef name)
```

Комментарий исходника

```
Returns a std::u16string value for a property name.
Returns the empty string if the property does not exist.
```

<a id="sym-1989262"></a>

## FileVersionInfoWin::FileVersionInfoWin

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_win.h, строка 26 · prototype

```
FileVersionInfoWin::FileVersionInfoWin(const FileVersionInfoWin &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989263"></a>

## FileVersionInfoWin::operator =

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_win.h, строка 27 · prototype

```
FileVersionInfoWin & FileVersionInfoWin::operator =(const FileVersionInfoWin &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989264"></a>

## FileVersionInfoWin::company_name

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_win.h, строка 32 · prototype

```
std::u16string FileVersionInfoWin::company_name()
```

Комментарий исходника

```
Accessors to the different version properties.
Returns an empty string if the property is not found.
```

<a id="sym-1989265"></a>

## FileVersionInfoWin::company_short_name

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_win.h, строка 33 · prototype

```
std::u16string FileVersionInfoWin::company_short_name()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989266"></a>

## FileVersionInfoWin::product_name

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_win.h, строка 34 · prototype

```
std::u16string FileVersionInfoWin::product_name()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989267"></a>

## FileVersionInfoWin::product_short_name

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_win.h, строка 35 · prototype

```
std::u16string FileVersionInfoWin::product_short_name()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989268"></a>

## FileVersionInfoWin::internal_name

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_win.h, строка 36 · prototype

```
std::u16string FileVersionInfoWin::internal_name()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989269"></a>

## FileVersionInfoWin::product_version

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_win.h, строка 37 · prototype

```
std::u16string FileVersionInfoWin::product_version()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989270"></a>

## FileVersionInfoWin::special_build

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_win.h, строка 38 · prototype

```
std::u16string FileVersionInfoWin::special_build()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989271"></a>

## FileVersionInfoWin::original_filename

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_win.h, строка 39 · prototype

```
std::u16string FileVersionInfoWin::original_filename()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989272"></a>

## FileVersionInfoWin::file_description

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_win.h, строка 40 · prototype

```
std::u16string FileVersionInfoWin::file_description()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989273"></a>

## FileVersionInfoWin::file_version

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_win.h, строка 41 · prototype

```
std::u16string FileVersionInfoWin::file_version()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989274"></a>

## FileVersionInfoWin::GetValue

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_win.h, строка 45 · prototype

```
bool FileVersionInfoWin::GetValue(const char16_t * name,std::u16string * value) const
```

Комментарий исходника

```
Lets you access other properties not covered above. |value| is only
modified if GetValue() returns true.
```

<a id="sym-1989275"></a>

## FileVersionInfoWin::GetStringValue

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_win.h, строка 49 · prototype

```
std::u16string FileVersionInfoWin::GetStringValue(const char16_t * name) const
```

Комментарий исходника

```
Similar to GetValue but returns a std::u16string (empty string if the
property does not exist).
```

<a id="sym-1989276"></a>

## FileVersionInfoWin::GetFileVersion

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_win.h, строка 52 · prototype

```
base::Version FileVersionInfoWin::GetFileVersion() const
```

Комментарий исходника

```
Get file version number in dotted version format.
```

<a id="sym-1989277"></a>

## FileVersionInfoWin::CreateFileVersionInfoWin

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_win.h, строка 55 · prototype

```
std::unique_ptr<FileVersionInfoWin> FileVersionInfoWin::CreateFileVersionInfoWin(const base::FilePath & file_path)
```

Комментарий исходника

```
Behaves like CreateFileVersionInfo, but returns a FileVersionInfoWin.
```

<a id="sym-1989278"></a>

## FileVersionInfoWin::FileVersionInfoWin

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_win.h, строка 63 · prototype

```
FileVersionInfoWin::FileVersionInfoWin(std::vector<uint8_t> && data,WORD language,WORD code_page)
```

Комментарий исходника

```
|data| is a VS_VERSION_INFO resource. |language| and |code_page| are
extracted from the \VarFileInfo\Translation value of |data|.
```

<a id="sym-1989279"></a>

## FileVersionInfoWin::FileVersionInfoWin

Source/ThirdParty/WebRTC/5414/Include/base/file_version_info_win.h, строка 66 · prototype

```
FileVersionInfoWin::FileVersionInfoWin(void * data,WORD language,WORD code_page)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989280"></a>

## base::DirReaderFallback::DirReaderFallback

Source/ThirdParty/WebRTC/5414/Include/base/files/dir_reader_fallback.h, строка 14 · function

```
base::DirReaderFallback::DirReaderFallback(const char * directory_path)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1989281"></a>

## base::DirReaderFallback::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/files/dir_reader_fallback.h, строка 18 · function

```
bool base::DirReaderFallback::IsValid() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 18–18

```
18 Возвращает false
```

<a id="sym-1989282"></a>

## base::DirReaderFallback::Next

Source/ThirdParty/WebRTC/5414/Include/base/files/dir_reader_fallback.h, строка 21 · function

```
bool base::DirReaderFallback::Next()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–21

```
21 Возвращает false
```

<a id="sym-1989283"></a>

## base::DirReaderFallback::name

Source/ThirdParty/WebRTC/5414/Include/base/files/dir_reader_fallback.h, строка 24 · function

```
const char * base::DirReaderFallback::name()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 24–24

```
24 Возвращает nullptr
```

<a id="sym-1989284"></a>

## base::DirReaderFallback::fd

Source/ThirdParty/WebRTC/5414/Include/base/files/dir_reader_fallback.h, строка 27 · function

```
int base::DirReaderFallback::fd() const
```

AST · строки 27–27

```
27 Возвращает -1
```

<a id="sym-1989285"></a>

## base::DirReaderFallback::IsFallback

Source/ThirdParty/WebRTC/5414/Include/base/files/dir_reader_fallback.h, строка 30 · function

```
bool base::DirReaderFallback::IsFallback()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-1989286"></a>

## base::DirReaderLinux::DirReaderLinux

Source/ThirdParty/WebRTC/5414/Include/base/files/dir_reader_linux.h, строка 33 · function

```
base::DirReaderLinux::DirReaderLinux(const char * directory_path)
```

AST · строки 33–38

```
34 Инициализирует — : fd_(open(directory_path, O_RDONLY | O_DIRECTORY)), offset_(0), size_(0)
37 Вызывает memset(buf_, 0, sizeof(buf_))
```

<a id="sym-1989287"></a>

## base::DirReaderLinux::DirReaderLinux

Source/ThirdParty/WebRTC/5414/Include/base/files/dir_reader_linux.h, строка 40 · prototype

```
base::DirReaderLinux::DirReaderLinux(const DirReaderLinux &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989288"></a>

## base::DirReaderLinux::operator =

Source/ThirdParty/WebRTC/5414/Include/base/files/dir_reader_linux.h, строка 41 · prototype

```
DirReaderLinux & base::DirReaderLinux::operator =(const DirReaderLinux &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989289"></a>

## base::DirReaderLinux::~DirReaderLinux

Source/ThirdParty/WebRTC/5414/Include/base/files/dir_reader_linux.h, строка 43 · function

```
base::DirReaderLinux::~DirReaderLinux()
```

AST · строки 43–48

```
44 Если (fd_ >= 0)
45   Если (IGNORE_EINTR(close(fd_)))
46     Вызывает RAW_LOG(ERROR, "Failed to close directory handle")
```

<a id="sym-1989290"></a>

## base::DirReaderLinux::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/files/dir_reader_linux.h, строка 50 · function

```
bool base::DirReaderLinux::IsValid() const
```

Результат определяет оператор >= для левого операнда fd_ и правого операнда 0.

AST · строки 50–52

```
51 Возвращает fd_ >= 0
```

<a id="sym-1989291"></a>

## base::DirReaderLinux::Next

Source/ThirdParty/WebRTC/5414/Include/base/files/dir_reader_linux.h, строка 55 · function

```
bool base::DirReaderLinux::Next()
```

AST · строки 55–74

```
56 Если (size_)
57   Объявляет — linux_dirent* dirent = reinterpret_cast<linux_dirent*>(&buf_[offset_]);
58   Обновляет offset_ операцией += с dirent->d_reclen
61 Если (offset_ != size_)
62   Возвращает true
64 Объявляет — const long r = syscall(__NR_getdents64, fd_, buf_, sizeof(buf_));
65 Если (r == 0)
66   Возвращает false
67 Если (r < 0)
68   Операция — DPLOG(FATAL) << "getdents64 failed"
69   Возвращает false
71 Записывает в size_ значение static_cast<size_t>(r)
72 Записывает в offset_ значение 0
73 Возвращает true
```

<a id="sym-1989292"></a>

## base::DirReaderLinux::name

Source/ThirdParty/WebRTC/5414/Include/base/files/dir_reader_linux.h, строка 76 · function

```
const char * base::DirReaderLinux::name() const
```

AST · строки 76–83

```
77 Если (!size_)
78   Возвращает nullptr
80 Объявляет — const linux_dirent* dirent = reinterpret_cast<const linux_dirent*>(&buf_[offset_]);
82 Возвращает dirent->d_name
```

<a id="sym-1989293"></a>

## base::DirReaderLinux::fd

Source/ThirdParty/WebRTC/5414/Include/base/files/dir_reader_linux.h, строка 85 · function

```
int base::DirReaderLinux::fd() const
```

AST · строки 85–87

```
86 Возвращает fd_
```

<a id="sym-1989294"></a>

## base::DirReaderLinux::IsFallback

Source/ThirdParty/WebRTC/5414/Include/base/files/dir_reader_linux.h, строка 89 · function

```
bool base::DirReaderLinux::IsFallback()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 89–91

```
90 Возвращает false
```

<a id="sym-1989295"></a>

## base::File::Info::Info

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 124 · prototype

```
base::File::Info::Info()
```

Вхождение вызова · строки 124–124

```
124 В теле другой функции вызывается Info(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1989296"></a>

## base::File::Info::~Info

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 125 · prototype

```
base::File::Info::~Info()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989297"></a>

## base::File::Info::FromStat

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 128 · prototype

```
void base::File::Info::FromStat(const stat_wrapper_t & stat_info)
```

Комментарий исходника

```
Fills this struct with values from |stat_info|.
```

<a id="sym-1989298"></a>

## base::File::File

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 151 · prototype

```
base::File::File()
```

Вхождение вызова · строки 151–151

```
151 В теле другой функции вызывается File(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1989299"></a>

## base::File::File

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 155 · prototype

```
base::File::File(const FilePath & path,uint32_t flags)
```

Комментарий исходника

```
Creates or opens the given file. This will fail with 'access denied' if the
|path| contains path traversal ('..') components.
```

<a id="sym-1989300"></a>

## base::File::File

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 158 · prototype

```
base::File::File(ScopedPlatformFile platform_file)
```

Комментарий исходника

```
Takes ownership of |platform_file| and sets async to false.
```

<a id="sym-1989301"></a>

## base::File::File

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 159 · prototype

```
base::File::File(PlatformFile platform_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989302"></a>

## base::File::File

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 164 · prototype

```
base::File::File(ScopedPlatformFile platform_file,bool async)
```

Комментарий исходника

```
Takes ownership of |platform_file| and sets async to the given value.
This constructor exists because on Windows you can't check if platform_file
is async or not.
```

<a id="sym-1989303"></a>

## base::File::File

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 165 · prototype

```
base::File::File(PlatformFile platform_file,bool async)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989304"></a>

## base::File::File

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 168 · prototype

```
base::File::File(Error error_details)
```

Комментарий исходника

```
Creates an object with a specific error_details code.
```

<a id="sym-1989305"></a>

## base::File::File

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 170 · prototype

```
base::File::File(File && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989306"></a>

## base::File::File

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 172 · prototype

```
base::File::File(const File &)
```

Явное объявление · строки 172–172

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989307"></a>

## base::File::operator =

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 173 · prototype

```
File & base::File::operator =(const File &)
```

Явное объявление · строки 173–173

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989308"></a>

## base::File::~File

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 175 · prototype

```
base::File::~File()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989309"></a>

## base::File::operator =

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 177 · prototype

```
File & base::File::operator =(File && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989310"></a>

## base::File::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 180 · prototype

```
void base::File::Initialize(const FilePath & path,uint32_t flags)
```

Комментарий исходника

```
Creates or opens the given file.
```

<a id="sym-1989311"></a>

## base::File::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 185 · prototype

```
bool base::File::IsValid() const
```

Комментарий исходника

```
Returns |true| if the handle / fd wrapped by this object is valid.  This
method doesn't interact with the file system and is thus safe to be called
from threads that disallow blocking.
```

<a id="sym-1989312"></a>

## base::File::created

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 190 · function

```
bool base::File::created() const
```

AST · строки 190–190

```
190 Возвращает created_
```

<a id="sym-1989313"></a>

## base::File::error_details

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 197 · function

```
Error base::File::error_details() const
```

AST · строки 197–197

```
197 Возвращает error_details_
```

<a id="sym-1989314"></a>

## base::File::GetPlatformFile

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 199 · prototype

```
PlatformFile base::File::GetPlatformFile() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1989315"></a>

## base::File::TakePlatformFile

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 200 · prototype

```
PlatformFile base::File::TakePlatformFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989316"></a>

## base::File::Close

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 203 · prototype

```
void base::File::Close()
```

Комментарий исходника

```
Destroying this object closes the file automatically.
```

<a id="sym-1989317"></a>

## base::File::Seek

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 208 · prototype

```
int64_t base::File::Seek(Whence whence,int64_t offset)
```

Комментарий исходника

```
Changes current position in the file to an |offset| relative to an origin
defined by |whence|. Returns the resultant current position in the file
(relative to the start) or -1 in case of error.
```

<a id="sym-1989318"></a>

## base::File::ReadAndCheck

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 213 · prototype

```
bool base::File::ReadAndCheck(int64_t offset,span<uint8_t> data)
```

Комментарий исходника

```
Simplified versions of Read() and friends (see below) that check the int
return value and just return a boolean. They return true if and only if
the function read in / wrote out exactly |data.size()| bytes of data.
```

<a id="sym-1989319"></a>

## base::File::ReadAtCurrentPosAndCheck

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 214 · prototype

```
bool base::File::ReadAtCurrentPosAndCheck(span<uint8_t> data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989320"></a>

## base::File::WriteAndCheck

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 215 · prototype

```
bool base::File::WriteAndCheck(int64_t offset,span<const uint8_t> data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989321"></a>

## base::File::WriteAtCurrentPosAndCheck

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 216 · prototype

```
bool base::File::WriteAtCurrentPosAndCheck(span<const uint8_t> data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989322"></a>

## base::File::Read

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 224 · prototype

```
int base::File::Read(int64_t offset,char * data,int size)
```

Комментарий исходника

```
Reads the given number of bytes (or until EOF is reached) starting with the
given offset. Returns the number of bytes read, or -1 on error. Note that
this function makes a best effort to read all data on all platforms, so it
is not intended for stream oriented files but instead for cases when the
normal expectation is that actually |size| bytes are read unless there is
an error.
```

<a id="sym-1989323"></a>

## base::File::ReadAtCurrentPos

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 227 · prototype

```
int base::File::ReadAtCurrentPos(char * data,int size)
```

Комментарий исходника

```
Same as above but without seek.
```

<a id="sym-1989324"></a>

## base::File::ReadNoBestEffort

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 232 · prototype

```
int base::File::ReadNoBestEffort(int64_t offset,char * data,int size)
```

Комментарий исходника

```
Reads the given number of bytes (or until EOF is reached) starting with the
given offset, but does not make any effort to read all data on all
platforms. Returns the number of bytes read, or -1 on error.
```

<a id="sym-1989325"></a>

## base::File::ReadAtCurrentPosNoBestEffort

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 235 · prototype

```
int base::File::ReadAtCurrentPosNoBestEffort(char * data,int size)
```

Комментарий исходника

```
Same as above but without seek.
```

<a id="sym-1989326"></a>

## base::File::Write

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 243 · prototype

```
int base::File::Write(int64_t offset,const char * data,int size)
```

Комментарий исходника

```
Writes the given buffer into the file at the given offset, overwritting any
data that was previously there. Returns the number of bytes written, or -1
on error. Note that this function makes a best effort to write all data on
all platforms. |data| can be nullptr when |size| is 0.
Ignores the offset and writes to the end of the file if the file was opened
with FLAG_APPEND.
```

<a id="sym-1989327"></a>

## base::File::WriteAtCurrentPos

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 246 · prototype

```
int base::File::WriteAtCurrentPos(const char * data,int size)
```

Комментарий исходника

```
Save as above but without seek.
```

<a id="sym-1989328"></a>

## base::File::WriteAtCurrentPosNoBestEffort

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 250 · prototype

```
int base::File::WriteAtCurrentPosNoBestEffort(const char * data,int size)
```

Комментарий исходника

```
Save as above but does not make any effort to write all data on all
platforms. Returns the number of bytes written, or -1 on error.
```

<a id="sym-1989329"></a>

## base::File::GetLength

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 253 · prototype

```
int64_t base::File::GetLength()
```

Комментарий исходника

```
Returns the current size of this file, or a negative number on failure.
```

<a id="sym-1989330"></a>

## base::File::SetLength

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 258 · prototype

```
bool base::File::SetLength(int64_t length)
```

Комментарий исходника

```
Truncates the file to the given length. If |length| is greater than the
current size of the file, the file is extended with zeros. If the file
doesn't exist, |false| is returned.
```

<a id="sym-1989331"></a>

## base::File::Flush

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 272 · prototype

```
bool base::File::Flush()
```

Комментарий исходника

```
Instructs the filesystem to flush the file to disk. (POSIX: fsync, Windows:
FlushFileBuffers).
Calling Flush() does not guarantee file integrity and thus is not a valid
substitute for file integrity checks and recovery codepaths for malformed
files. It can also be *really* slow, so avoid blocking on Flush(),
especially please don't block shutdown on Flush().
Latency percentiles of Flush() across all platforms as of July 2016:
50 %     > 5 ms
10 %     > 58 ms
1 %     > 357 ms
0.1 %   > 1.8 seconds
0.01 %  > 7.6 seconds
```

<a id="sym-1989332"></a>

## base::File::SetTimes

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 275 · prototype

```
bool base::File::SetTimes(Time last_access_time,Time last_modified_time)
```

Комментарий исходника

```
Updates the file times.
```

<a id="sym-1989333"></a>

## base::File::GetInfo

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 278 · prototype

```
bool base::File::GetInfo(Info * info)
```

Комментарий исходника

```
Returns some basic information for the given file.
```

<a id="sym-1989334"></a>

## base::File::Lock

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 307 · prototype

```
Error base::File::Lock(LockMode mode)
```

Комментарий исходника

```
Attempts to take an exclusive write lock on the file. Returns immediately
(i.e. does not wait for another process to unlock the file). If the lock
was obtained, the result will be FILE_OK. A lock only guarantees
that other processes may not also take a lock on the same file with the
same API - it may still be opened, renamed, unlinked, etc.

Common semantics:
* Locks are held by processes, but not inherited by child processes.
* Locks are released by the OS on file close or process termination.
* Locks are reliable only on local filesystems.
* Duplicated file handles may also write to locked files.
Windows-specific semantics:
* Locks are mandatory for read/write APIs, advisory for mapping APIs.
* Within a process, locking the same file (by the same or new handle)
will fail.
POSIX-specific semantics:
* Locks are advisory only.
* Within a process, locking the same file (by the same or new handle)
will succeed. The new lock replaces the old lock.
* Closing any descriptor on a given file releases the lock.
```

<a id="sym-1989335"></a>

## base::File::Unlock

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 310 · prototype

```
Error base::File::Unlock()
```

Комментарий исходника

```
Unlock a file previously locked.
```

<a id="sym-1989336"></a>

## base::File::Duplicate

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 319 · prototype

```
File base::File::Duplicate() const
```

Комментарий исходника

```
Returns a new object referencing this file for use within the current
process. Handling of FLAG_DELETE_ON_CLOSE varies by OS. On POSIX, the File
object that was created or initialized with this flag will have unlinked
the underlying file when it was created or opened. On Windows, the
underlying file is deleted when the last handle to it is closed.
```

<a id="sym-1989337"></a>

## base::File::async

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 321 · function

```
bool base::File::async() const
```

AST · строки 321–321

```
321 Возвращает async_
```

<a id="sym-1989338"></a>

## base::File::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 324 · prototype

```
void base::File::WriteIntoTrace(perfetto::TracedValue context) const
```

Комментарий исходника

```
Serialise this object into a trace.
```

<a id="sym-1989339"></a>

## base::File::DeleteOnClose

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 358 · prototype

```
bool base::File::DeleteOnClose(bool delete_on_close)
```

Комментарий исходника

```
Sets or clears the DeleteFile disposition on the file. Returns true if
the disposition was set or cleared, as indicated by |delete_on_close|.

Microsoft Windows deletes a file only when the DeleteFile disposition is
set on a file when the last handle to the last underlying kernel File
object is closed. This disposition is be set by:
- Calling the Win32 DeleteFile function with the path to a file.
- Opening/creating a file with FLAG_DELETE_ON_CLOSE and then closing all
handles to that File object.
- Opening/creating a file with FLAG_CAN_DELETE_ON_CLOSE and subsequently
calling DeleteOnClose(true).

In all cases, all pre-existing handles to the file must have been opened
with FLAG_WIN_SHARE_DELETE. Once the disposition has been set by any of the
above means, no new File objects can be created for the file.

So:
- Use FLAG_WIN_SHARE_DELETE when creating/opening a file to allow another
entity on the system to cause it to be deleted when it is closed. (Note:
another entity can delete the file the moment after it is closed, so not
using this permission doesn't provide any protections.)
- Use FLAG_DELETE_ON_CLOSE for any file that is to be deleted after use.
The OS will ensure it is deleted even in the face of process termination.
Note that it's possible for deletion to be cancelled via another File
object referencing the same file using DeleteOnClose(false) to clear the
DeleteFile disposition after the original File is closed.
- Use FLAG_CAN_DELETE_ON_CLOSE in conjunction with DeleteOnClose() to alter
the DeleteFile disposition on an open handle. This fine-grained control
allows for marking a file for deletion during processing so that it is
deleted in the event of untimely process termination, and then clearing
this state once the file is suitable for persistence.
```

<a id="sym-1989340"></a>

## base::File::OSErrorToFileError

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 362 · prototype

```
Error base::File::OSErrorToFileError(DWORD last_error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989341"></a>

## base::File::OSErrorToFileError

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 364 · prototype

```
Error base::File::OSErrorToFileError(int saved_errno)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989342"></a>

## base::File::GetLastFileError

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 371 · prototype

```
Error base::File::GetLastFileError()
```

Комментарий исходника

```
Gets the last global error (errno or GetLastError()) and converts it to the
closest base::File::Error equivalent via OSErrorToFileError(). The returned
value is only trustworthy immediately after another base::File method
fails. base::File never resets the global error to zero.
```

<a id="sym-1989343"></a>

## base::File::ErrorToString

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 374 · prototype

```
std::string base::File::ErrorToString(Error error)
```

Комментарий исходника

```
Converts an error value to a human-readable form. Used for logging.
```

<a id="sym-1989344"></a>

## base::File::Stat

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 378 · prototype

```
int base::File::Stat(const char * path,stat_wrapper_t * sb)
```

Комментарий исходника

```
Wrapper for stat() or stat64().
```

<a id="sym-1989345"></a>

## base::File::Fstat

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 379 · prototype

```
int base::File::Fstat(int fd,stat_wrapper_t * sb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989346"></a>

## base::File::Lstat

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 380 · prototype

```
int base::File::Lstat(const char * path,stat_wrapper_t * sb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989347"></a>

## base::File::DoInitialize

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 388 · prototype

```
void base::File::DoInitialize(const FilePath & path,uint32_t flags)
```

Комментарий исходника

```
Creates or opens the given file. Only called if |path| has no
traversal ('..') components.
```

<a id="sym-1989348"></a>

## base::File::SetPlatformFile

Source/ThirdParty/WebRTC/5414/Include/base/files/file.h, строка 390 · prototype

```
void base::File::SetPlatformFile(PlatformFile file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989349"></a>

## base::FileDescriptorWatcher::Controller::Controller

Source/ThirdParty/WebRTC/5414/Include/base/files/file_descriptor_watcher_posix.h, строка 42 · prototype

```
base::FileDescriptorWatcher::Controller::Controller(const Controller &)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989350"></a>

## base::FileDescriptorWatcher::Controller::operator =

Source/ThirdParty/WebRTC/5414/Include/base/files/file_descriptor_watcher_posix.h, строка 43 · prototype

```
Controller & base::FileDescriptorWatcher::Controller::operator =(const Controller &)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989351"></a>

## base::FileDescriptorWatcher::Controller::~Controller

Source/ThirdParty/WebRTC/5414/Include/base/files/file_descriptor_watcher_posix.h, строка 45 · prototype

```
base::FileDescriptorWatcher::Controller::~Controller()
```

Комментарий исходника

```
Unregisters the callback registered by the constructor.
```

<a id="sym-1989352"></a>

## base::FileDescriptorWatcher::Controller::Controller

Source/ThirdParty/WebRTC/5414/Include/base/files/file_descriptor_watcher_posix.h, строка 53 · prototype

```
base::FileDescriptorWatcher::Controller::Controller(MessagePumpForIO::Mode mode,int fd,const RepeatingClosure & callback)
```

Комментарий исходника

```
Registers |callback| to be invoked when |fd| is readable or writable
without blocking (depending on |mode|).
```

<a id="sym-1989353"></a>

## base::FileDescriptorWatcher::Controller::StartWatching

Source/ThirdParty/WebRTC/5414/Include/base/files/file_descriptor_watcher_posix.h, строка 58 · prototype

```
void base::FileDescriptorWatcher::Controller::StartWatching()
```

Комментарий исходника

```
Starts watching the file descriptor.
```

<a id="sym-1989354"></a>

## base::FileDescriptorWatcher::Controller::RunCallback

Source/ThirdParty/WebRTC/5414/Include/base/files/file_descriptor_watcher_posix.h, строка 61 · prototype

```
void base::FileDescriptorWatcher::Controller::RunCallback()
```

Комментарий исходника

```
Runs |callback_|.
```

<a id="sym-1989355"></a>

## base::FileDescriptorWatcher::Controller::SEQUENCE_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/files/file_descriptor_watcher_posix.h, строка 88 · prototype

```
base::FileDescriptorWatcher::Controller::SEQUENCE_CHECKER(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1776)

Комментарий исходника

```
Validates that the Controller is used on the sequence on which it was
instantiated.
```

<a id="sym-1989356"></a>

## base::FileDescriptorWatcher::FileDescriptorWatcher

Source/ThirdParty/WebRTC/5414/Include/base/files/file_descriptor_watcher_posix.h, строка 99 · prototype

```
base::FileDescriptorWatcher::FileDescriptorWatcher(scoped_refptr<SingleThreadTaskRunner> io_thread_task_runner)
```

Комментарий исходника

```
Registers |io_thread_task_runner| to watch file descriptors for which
callbacks are registered from the current thread via WatchReadable() or
WatchWritable(). |io_thread_task_runner| must post tasks to a thread which
runs a MessagePumpForIO. If it is not the current thread, it must be highly
responsive (i.e. not used to run other expensive tasks such as potentially
blocking I/O) since ~Controller waits for a task posted to it.
```

<a id="sym-1989357"></a>

## base::FileDescriptorWatcher::FileDescriptorWatcher

Source/ThirdParty/WebRTC/5414/Include/base/files/file_descriptor_watcher_posix.h, строка 101 · prototype

```
base::FileDescriptorWatcher::FileDescriptorWatcher(const FileDescriptorWatcher &)
```

Явное объявление · строки 101–101

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989358"></a>

## base::FileDescriptorWatcher::operator =

Source/ThirdParty/WebRTC/5414/Include/base/files/file_descriptor_watcher_posix.h, строка 102 · prototype

```
FileDescriptorWatcher & base::FileDescriptorWatcher::operator =(const FileDescriptorWatcher &)
```

Явное объявление · строки 102–102

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989359"></a>

## base::FileDescriptorWatcher::~FileDescriptorWatcher

Source/ThirdParty/WebRTC/5414/Include/base/files/file_descriptor_watcher_posix.h, строка 103 · prototype

```
base::FileDescriptorWatcher::~FileDescriptorWatcher()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989360"></a>

## base::FileDescriptorWatcher::WatchReadable

Source/ThirdParty/WebRTC/5414/Include/base/files/file_descriptor_watcher_posix.h, строка 118 · prototype

```
std::unique_ptr<Controller> base::FileDescriptorWatcher::WatchReadable(int fd,const RepeatingClosure & callback)
```

Комментарий исходника

```
Registers |callback| to be posted on the current sequence when |fd| is
readable or writable without blocking. |callback| is unregistered when the
returned Controller is deleted (deletion must happen on the current
sequence).
Usage note: To call these methods, a FileDescriptorWatcher must have been
instantiated on the current thread and SequencedTaskRunnerHandle::IsSet()
must return true (these conditions are met at least on all ThreadPool
threads as well as on threads backed by a MessageLoopForIO). |fd| must
outlive the returned Controller.
Shutdown note: notifications aren't guaranteed to be emitted once the bound
(current) SequencedTaskRunner enters its shutdown phase (i.e.
ThreadPool::Shutdown() or Thread::Stop()) regardless of the
SequencedTaskRunner's TaskShutdownBehavior.
```

<a id="sym-1989361"></a>

## base::FileDescriptorWatcher::WatchWritable

Source/ThirdParty/WebRTC/5414/Include/base/files/file_descriptor_watcher_posix.h, строка 121 · prototype

```
std::unique_ptr<Controller> base::FileDescriptorWatcher::WatchWritable(int fd,const RepeatingClosure & callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989362"></a>

## base::FileDescriptorWatcher::AssertAllowed

Source/ThirdParty/WebRTC/5414/Include/base/files/file_descriptor_watcher_posix.h, строка 126 · prototype

```
void base::FileDescriptorWatcher::AssertAllowed()
```

Комментарий исходника

```
Asserts that usage of this API is allowed on this thread.
```

<a id="sym-1989363"></a>

## base::FileDescriptorWatcher::io_thread_task_runner

Source/ThirdParty/WebRTC/5414/Include/base/files/file_descriptor_watcher_posix.h, строка 135 · function

```
scoped_refptr<SingleThreadTaskRunner> base::FileDescriptorWatcher::io_thread_task_runner() const
```

AST · строки 135–137

```
136 Возвращает io_thread_task_runner_
```

<a id="sym-1989364"></a>

## base::FileEnumerator::FileInfo::FileInfo

Source/ThirdParty/WebRTC/5414/Include/base/files/file_enumerator.h, строка 46 · prototype

```
base::FileEnumerator::FileInfo::FileInfo()
```

Вхождение вызова · строки 46–46

```
46 В теле другой функции вызывается FileInfo(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1989365"></a>

## base::FileEnumerator::FileInfo::~FileInfo

Source/ThirdParty/WebRTC/5414/Include/base/files/file_enumerator.h, строка 47 · prototype

```
base::FileEnumerator::FileInfo::~FileInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989366"></a>

## base::FileEnumerator::FileInfo::IsDirectory

Source/ThirdParty/WebRTC/5414/Include/base/files/file_enumerator.h, строка 49 · prototype

```
bool base::FileEnumerator::FileInfo::IsDirectory() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1989367"></a>

## base::FileEnumerator::FileInfo::GetName

Source/ThirdParty/WebRTC/5414/Include/base/files/file_enumerator.h, строка 54 · prototype

```
FilePath base::FileEnumerator::FileInfo::GetName() const
```

Комментарий исходника

```
The name of the file. This will not include any path information. This
is in constrast to the value returned by FileEnumerator.Next() which
includes the |root_path| passed into the FileEnumerator constructor.
```

<a id="sym-1989368"></a>

## base::FileEnumerator::FileInfo::GetSize

Source/ThirdParty/WebRTC/5414/Include/base/files/file_enumerator.h, строка 56 · prototype

```
int64_t base::FileEnumerator::FileInfo::GetSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1989369"></a>

## base::FileEnumerator::FileInfo::GetLastModifiedTime

Source/ThirdParty/WebRTC/5414/Include/base/files/file_enumerator.h, строка 59 · prototype

```
Time base::FileEnumerator::FileInfo::GetLastModifiedTime() const
```

Комментарий исходника

```
On POSIX systems, this is rounded down to the second.
```

<a id="sym-1989370"></a>

## base::FileEnumerator::FileInfo::find_data

Source/ThirdParty/WebRTC/5414/Include/base/files/file_enumerator.h, строка 65 · function

```
const WIN32_FIND_DATA & base::FileEnumerator::FileInfo::find_data() const
```

Границы Ctags · строки 65–67

```
66 Возвращает *ChromeToWindowsType(&find_data_)
```

<a id="sym-1989371"></a>

## base::FileEnumerator::FileInfo::stat

Source/ThirdParty/WebRTC/5414/Include/base/files/file_enumerator.h, строка 69 · function

```
const stat_wrapper_t & base::FileEnumerator::FileInfo::stat() const
```

Границы Ctags · строки 69–69

```
69 Возвращает stat_
```

<a id="sym-1989372"></a>

## base::FileEnumerator::FileEnumerator

Source/ThirdParty/WebRTC/5414/Include/base/files/file_enumerator.h, строка 142 · prototype

```
base::FileEnumerator::FileEnumerator(const FilePath & root_path,bool recursive,int file_type)
```

Комментарий исходника

```
|root_path| is the starting directory to search for. It may or may not end
in a slash.

If |recursive| is true, this will enumerate all matches in any
subdirectories matched as well. It does a breadth-first search, so all
files in one directory will be returned before any files in a
subdirectory.

|file_type|, a bit mask of FileType, specifies whether the enumerator
should match files, directories, or both.

|pattern| is an optional pattern for which files to match. This
works like shell globbing. For example, "*.txt" or "Foo???.doc".
However, be careful in specifying patterns that aren't cross platform
since the underlying code uses OS-specific matching routines.  In general,
Windows matching is less featureful than others, so test there first.
If unspecified, this will match all files.
```

<a id="sym-1989373"></a>

## base::FileEnumerator::FileEnumerator

Source/ThirdParty/WebRTC/5414/Include/base/files/file_enumerator.h, строка 143 · prototype

```
base::FileEnumerator::FileEnumerator(const FilePath & root_path,bool recursive,int file_type,const FilePath::StringType & pattern)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989374"></a>

## base::FileEnumerator::FileEnumerator

Source/ThirdParty/WebRTC/5414/Include/base/files/file_enumerator.h, строка 147 · prototype

```
base::FileEnumerator::FileEnumerator(const FilePath & root_path,bool recursive,int file_type,const FilePath::StringType & pattern,FolderSearchPolicy folder_search_policy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989375"></a>

## base::FileEnumerator::FileEnumerator

Source/ThirdParty/WebRTC/5414/Include/base/files/file_enumerator.h, строка 152 · prototype

```
base::FileEnumerator::FileEnumerator(const FilePath & root_path,bool recursive,int file_type,const FilePath::StringType & pattern,FolderSearchPolicy folder_search_policy,ErrorPolicy error_policy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989376"></a>

## base::FileEnumerator::FileEnumerator

Source/ThirdParty/WebRTC/5414/Include/base/files/file_enumerator.h, строка 158 · prototype

```
base::FileEnumerator::FileEnumerator(const FileEnumerator &)
```

Явное объявление · строки 158–158

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989377"></a>

## base::FileEnumerator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/files/file_enumerator.h, строка 159 · prototype

```
FileEnumerator & base::FileEnumerator::operator =(const FileEnumerator &)
```

Явное объявление · строки 159–159

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989378"></a>

## base::FileEnumerator::~FileEnumerator

Source/ThirdParty/WebRTC/5414/Include/base/files/file_enumerator.h, строка 160 · prototype

```
base::FileEnumerator::~FileEnumerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989379"></a>

## base::FileEnumerator::Next

Source/ThirdParty/WebRTC/5414/Include/base/files/file_enumerator.h, строка 167 · prototype

```
FilePath base::FileEnumerator::Next()
```

Комментарий исходника

```
Returns the next file or an empty string if there are no more results.

The returned path will incorporate the |root_path| passed in the
constructor: "<root_path>/file_name.txt". If the |root_path| is absolute,
then so will be the result of Next().
```

<a id="sym-1989380"></a>

## base::FileEnumerator::GetInfo

Source/ThirdParty/WebRTC/5414/Include/base/files/file_enumerator.h, строка 175 · prototype

```
FileInfo base::FileEnumerator::GetInfo() const
```

Комментарий исходника

```
Returns info about the file last returned by Next(). Note that on Windows
and Fuchsia, GetInfo() does not play well with INCLUDE_DOT_DOT. In
particular, the GetLastModifiedTime() for the .. directory is 1601-01-01
on Fuchsia (https://crbug.com/1106172) and is equal to the last modified
time of the current directory on Windows (https://crbug.com/1119546).
Must not be used with FileType::NAMES_ONLY.
```

<a id="sym-1989381"></a>

## base::FileEnumerator::GetError

Source/ThirdParty/WebRTC/5414/Include/base/files/file_enumerator.h, строка 181 · function

```
File::Error base::FileEnumerator::GetError() const
```

AST · строки 181–181

```
181 Возвращает error_
```

<a id="sym-1989382"></a>

## base::FileEnumerator::ShouldSkip

Source/ThirdParty/WebRTC/5414/Include/base/files/file_enumerator.h, строка 185 · prototype

```
bool base::FileEnumerator::ShouldSkip(const FilePath & path)
```

Комментарий исходника

```
Returns true if the given path should be skipped in enumeration.
```

<a id="sym-1989383"></a>

## base::FileEnumerator::IsTypeMatched

Source/ThirdParty/WebRTC/5414/Include/base/files/file_enumerator.h, строка 187 · prototype

```
bool base::FileEnumerator::IsTypeMatched(bool is_dir) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1989384"></a>

## base::FileEnumerator::IsPatternMatched

Source/ThirdParty/WebRTC/5414/Include/base/files/file_enumerator.h, строка 189 · prototype

```
bool base::FileEnumerator::IsPatternMatched(const FilePath & src) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1989385"></a>

## base::FileEnumerator::find_data

Source/ThirdParty/WebRTC/5414/Include/base/files/file_enumerator.h, строка 192 · function

```
const WIN32_FIND_DATA & base::FileEnumerator::find_data() const
```

Границы Ctags · строки 192–194

```
193 Возвращает *ChromeToWindowsType(&find_data_)
```

<a id="sym-1989386"></a>

## base::FilePath::FilePath

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 194 · prototype

```
base::FilePath::FilePath()
```

Вхождение вызова · строки 194–194

```
194 В теле другой функции вызывается FilePath(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1989387"></a>

## base::FilePath::FilePath

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 195 · prototype

```
base::FilePath::FilePath(const FilePath & that)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989388"></a>

## base::FilePath::FilePath

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 196 · prototype

```
base::FilePath::FilePath(StringPieceType path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989389"></a>

## base::FilePath::~FilePath

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 197 · prototype

```
base::FilePath::~FilePath()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989390"></a>

## base::FilePath::operator =

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 198 · prototype

```
FilePath & base::FilePath::operator =(const FilePath & that)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989391"></a>

## base::FilePath::FilePath

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 202 · prototype

```
base::FilePath::FilePath(FilePath && that)
```

Комментарий исходника

```
Constructs FilePath with the contents of |that|, which is left in valid but
unspecified state.
```

<a id="sym-1989392"></a>

## base::FilePath::operator =

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 205 · prototype

```
FilePath & base::FilePath::operator =(FilePath && that)
```

Комментарий исходника

```
Replaces the contents with those of |that|, which is left in valid but
unspecified state.
```

<a id="sym-1989393"></a>

## base::FilePath::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 207 · prototype

```
bool base::FilePath::operator ==(const FilePath & that) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1989394"></a>

## base::FilePath::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 209 · prototype

```
bool base::FilePath::operator !=(const FilePath & that) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1989395"></a>

## base::FilePath::operator <

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 212 · function

```
bool base::FilePath::operator <(const FilePath & that) const
```

Результат определяет оператор < для левого операнда path_ и правого операнда that.path_.

AST · строки 212–214

```
213 Возвращает path_ < that.path_
```

<a id="sym-1989396"></a>

## base::FilePath::value

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 216 · function

```
const StringType & base::FilePath::value() const
```

Границы Ctags · строки 216–216

```
216 Возвращает path_
```

<a id="sym-1989397"></a>

## base::FilePath::empty

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 218 · function

```
bool base::FilePath::empty() const
```

Возвращает результат path_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает path_.empty()
```

<a id="sym-1989398"></a>

## base::FilePath::clear

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 220 · function

```
void base::FilePath::clear()
```

Передаёт управление path_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 220–220

```
220 Вызывает path_.clear()
```

<a id="sym-1989399"></a>

## base::FilePath::IsSeparator

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 223 · prototype

```
bool base::FilePath::IsSeparator(CharType character)
```

Комментарий исходника

```
Returns true if |character| is in kSeparators.
```

<a id="sym-1989400"></a>

## base::FilePath::GetComponents

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 235 · prototype

```
std::vector<FilePath::StringType> base::FilePath::GetComponents() const
```

Комментарий исходника

```
Returns a vector of all of the components of the provided path. It is
equivalent to calling DirName().value() on the path's root component,
and BaseName().value() on each child component.

To make sure this is lossless so we can differentiate absolute and
relative paths, the root slash will be included even though no other
slashes will be. The precise behavior is:

Posix:  "/foo/bar"  ->  [ "/", "foo", "bar" ]
Windows:  "C:\foo\bar"  ->  [ "C:", "\\", "foo", "bar" ]
```

<a id="sym-1989401"></a>

## base::FilePath::IsParent

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 243 · prototype

```
bool base::FilePath::IsParent(const FilePath & child) const
```

Комментарий исходника

```
Returns true if this FilePath is a parent or ancestor of the |child|.
Absolute and relative paths are accepted i.e. /foo is a parent to /foo/bar,
and foo is a parent to foo/bar. Any ancestor is considered a parent i.e. /a
is a parent to both /a/b and /a/b/c.  Does not convert paths to absolute,
follow symlinks or directory navigation (e.g. ".."). A path is *NOT* its
own parent.
```

<a id="sym-1989402"></a>

## base::FilePath::AppendRelativePath

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 253 · prototype

```
bool base::FilePath::AppendRelativePath(const FilePath & child,FilePath * path) const
```

Комментарий исходника

```
If IsParent(child) holds, appends to path (if non-NULL) the
relative path to child and returns true.  For example, if parent
holds "/Users/johndoe/Library/Application Support", child holds
"/Users/johndoe/Library/Application Support/Google/Chrome/Default", and
*path holds "/Users/johndoe/Library/Caches", then after
parent.AppendRelativePath(child, path) is called *path will hold
"/Users/johndoe/Library/Caches/Google/Chrome/Default".  Otherwise,
returns false.
```

<a id="sym-1989403"></a>

## base::FilePath::DirName

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 261 · prototype

```
FilePath base::FilePath::DirName() const
```

Комментарий исходника

```
Returns a FilePath corresponding to the directory containing the path
named by this object, stripping away the file component.  If this object
only contains one component, returns a FilePath identifying
kCurrentDirectory.  If this object already refers to the root directory,
returns a FilePath identifying the root directory. Please note that this
doesn't resolve directory navigation, e.g. the result for "../a" is "..".
```

<a id="sym-1989404"></a>

## base::FilePath::BaseName

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 267 · prototype

```
FilePath base::FilePath::BaseName() const
```

Комментарий исходника

```
Returns a FilePath corresponding to the last path component of this
object, either a file or a directory.  If this object already refers to
the root directory, returns a FilePath identifying the root directory;
this is the only situation in which BaseName will return an absolute path.
```

<a id="sym-1989405"></a>

## base::FilePath::Extension

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 293 · prototype

```
StringType base::FilePath::Extension() const
```

Комментарий исходника

```
Returns the extension of a file path.  This method works very similarly to
FinalExtension(), except when the file path ends with a common
double-extension.  For common double-extensions like ".tar.gz" and
".user.js", this method returns the combined extension.

Common means that detecting double-extensions is based on a hard-coded
allow-list (including but not limited to ".*.gz" and ".user.js") and isn't
solely dependent on the number of dots.  Specifically, even if somebody
invents a new Blah compression algorithm:
- calling this function with "foo.tar.bz2" will return ".tar.bz2", but
- calling this function with "foo.tar.blah" will return just ".blah"
until ".*.blah" is added to the hard-coded allow-list.

That hard-coded allow-list is case-insensitive: ".GZ" and ".gz" are
equivalent. However, the StringType returned is not canonicalized for
case: "foo.TAR.bz2" input will produce ".TAR.bz2", not ".tar.bz2", and
"bar.EXT", which is not a double-extension, will produce ".EXT".

The following code should always work regardless of the value of path.
new_path = path.RemoveExtension().value().append(path.Extension());
ASSERT(new_path == path.value());

NOTE: this is different from the original file_util implementation which
returned the extension without a leading "." ("jpg" instead of ".jpg").
```

<a id="sym-1989406"></a>

## base::FilePath::FinalExtension

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 307 · prototype

```
StringType base::FilePath::FinalExtension() const
```

Комментарий исходника

```
Returns the final extension of a file path, or an empty string if the file
path has no extension.  In most cases, the final extension of a file path
refers to the part of the file path from the last dot to the end (including
the dot itself).  For example, this method applied to "/pics/jojo.jpg"
and "/pics/jojo." returns ".jpg" and ".", respectively.  However, if the
base name of the file path is either "." or "..", this method returns an
empty string.

TODO(davidben): Check all our extension-sensitive code to see if
we can rename this to Extension() and the other to something like
LongExtension(), defaulting to short extensions and leaving the
long "extensions" to logic like base::GetUniquePathNumber().
```

<a id="sym-1989407"></a>

## base::FilePath::RemoveExtension

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 312 · prototype

```
FilePath base::FilePath::RemoveExtension() const
```

Комментарий исходника

```
Returns "C:\pics\jojo" for path "C:\pics\jojo.jpg"
NOTE: this is slightly different from the similar file_util implementation
which returned simply 'jojo'.
```

<a id="sym-1989408"></a>

## base::FilePath::RemoveFinalExtension

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 316 · prototype

```
FilePath base::FilePath::RemoveFinalExtension() const
```

Комментарий исходника

```
Removes the path's file extension, as in RemoveExtension(), but
ignores double extensions.
```

<a id="sym-1989409"></a>

## base::FilePath::InsertBeforeExtension

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 325 · prototype

```
FilePath base::FilePath::InsertBeforeExtension(StringPieceType suffix) const
```

Комментарий исходника

```
Inserts |suffix| after the file name portion of |path| but before the
extension.  Returns "" if BaseName() == "." or "..".
Examples:
path == "C:\pics\jojo.jpg" suffix == " (1)", returns "C:\pics\jojo (1).jpg"
path == "jojo.jpg"         suffix == " (1)", returns "jojo (1).jpg"
path == "C:\pics\jojo"     suffix == " (1)", returns "C:\pics\jojo (1)"
path == "C:\pics.old\jojo" suffix == " (1)", returns "C:\pics.old\jojo (1)"
```

<a id="sym-1989410"></a>

## base::FilePath::InsertBeforeExtensionASCII

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 326 · prototype

```
FilePath base::FilePath::InsertBeforeExtensionASCII(StringPiece suffix) const
```

Комментарий исходника

```
Inserts |suffix| after the file name portion of |path| but before the
extension.  Returns "" if BaseName() == "." or "..".
Examples:
path == "C:\pics\jojo.jpg" suffix == " (1)", returns "C:\pics\jojo (1).jpg"
path == "jojo.jpg"         suffix == " (1)", returns "jojo (1).jpg"
path == "C:\pics\jojo"     suffix == " (1)", returns "C:\pics\jojo (1)"
path == "C:\pics.old\jojo" suffix == " (1)", returns "C:\pics.old\jojo (1)"
```

<a id="sym-1989411"></a>

## base::FilePath::AddExtension

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 330 · prototype

```
FilePath base::FilePath::AddExtension(StringPieceType extension) const
```

Комментарий исходника

```
Adds |extension| to |file_name|. Returns the current FilePath if
|extension| is empty. Returns "" if BaseName() == "." or "..".
```

<a id="sym-1989412"></a>

## base::FilePath::AddExtensionASCII

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 334 · prototype

```
FilePath base::FilePath::AddExtensionASCII(StringPiece extension) const
```

Комментарий исходника

```
Like above, but takes the extension as an ASCII string. See AppendASCII for
details on how this is handled.
```

<a id="sym-1989413"></a>

## base::FilePath::ReplaceExtension

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 340 · prototype

```
FilePath base::FilePath::ReplaceExtension(StringPieceType extension) const
```

Комментарий исходника

```
Replaces the extension of |file_name| with |extension|.  If |file_name|
does not have an extension, then |extension| is added.  If |extension| is
empty, then the extension is removed from |file_name|.
Returns "" if BaseName() == "." or "..".
```

<a id="sym-1989414"></a>

## base::FilePath::MatchesExtension

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 344 · prototype

```
bool base::FilePath::MatchesExtension(StringPieceType extension) const
```

Комментарий исходника

```
Returns true if file path's Extension() matches `extension`. The test is
case insensitive. Don't forget the leading period if appropriate.
```

<a id="sym-1989415"></a>

## base::FilePath::MatchesFinalExtension

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 348 · prototype

```
bool base::FilePath::MatchesFinalExtension(StringPieceType extension) const
```

Комментарий исходника

```
Returns true if file path's FinalExtension() matches `extension`. The
test is case insensitive. Don't forget the leading period if appropriate.
```

<a id="sym-1989416"></a>

## base::FilePath::Append

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 356 · prototype

```
FilePath base::FilePath::Append(StringPieceType component) const
```

Комментарий исходника

```
Returns a FilePath by appending a separator and the supplied path
component to this object's path.  Append takes care to avoid adding
excessive separators if this object's path already ends with a separator.
If this object's path is kCurrentDirectory, a new FilePath corresponding
only to |component| is returned.  |component| must be a relative path;
it is an error to pass an absolute path.
```

<a id="sym-1989417"></a>

## base::FilePath::Append

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 357 · prototype

```
FilePath base::FilePath::Append(const FilePath & component) const
```

Комментарий исходника

```
Returns a FilePath by appending a separator and the supplied path
component to this object's path.  Append takes care to avoid adding
excessive separators if this object's path already ends with a separator.
If this object's path is kCurrentDirectory, a new FilePath corresponding
only to |component| is returned.  |component| must be a relative path;
it is an error to pass an absolute path.
```

<a id="sym-1989418"></a>

## base::FilePath::Append

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 358 · prototype

```
FilePath base::FilePath::Append(const SafeBaseName & component) const
```

Комментарий исходника

```
Returns a FilePath by appending a separator and the supplied path
component to this object's path.  Append takes care to avoid adding
excessive separators if this object's path already ends with a separator.
If this object's path is kCurrentDirectory, a new FilePath corresponding
only to |component| is returned.  |component| must be a relative path;
it is an error to pass an absolute path.
```

<a id="sym-1989419"></a>

## base::FilePath::AppendASCII

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 366 · prototype

```
FilePath base::FilePath::AppendASCII(StringPiece component) const
```

Комментарий исходника

```
Although Windows StringType is std::wstring, since the encoding it uses for
paths is well defined, it can handle ASCII path components as well.
Mac uses UTF8, and since ASCII is a subset of that, it works there as well.
On Linux, although it can use any 8-bit encoding for paths, we assume that
ASCII is a valid subset, regardless of the encoding, since many operating
system paths will always be ASCII.
```

<a id="sym-1989420"></a>

## base::FilePath::IsAbsolute

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 372 · prototype

```
bool base::FilePath::IsAbsolute() const
```

Комментарий исходника

```
Returns true if this FilePath contains an absolute path.  On Windows, an
absolute path begins with either a drive letter specification followed by
a separator character, or with two separator characters.  On POSIX
platforms, an absolute path begins with a separator character.
```

<a id="sym-1989421"></a>

## base::FilePath::IsNetwork

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 376 · prototype

```
bool base::FilePath::IsNetwork() const
```

Комментарий исходника

```
Returns true if this FilePath is a network path which starts with 2 path
separators. See class documentation for 'Alternate root'.
```

<a id="sym-1989422"></a>

## base::FilePath::EndsWithSeparator

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 379 · prototype

```
bool base::FilePath::EndsWithSeparator() const
```

Комментарий исходника

```
Returns true if the patch ends with a path separator character.
```

<a id="sym-1989423"></a>

## base::FilePath::AsEndingWithSeparator

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 383 · prototype

```
FilePath base::FilePath::AsEndingWithSeparator() const
```

Комментарий исходника

```
Returns a copy of this FilePath that ends with a trailing separator. If
the input path is empty, an empty FilePath will be returned.
```

<a id="sym-1989424"></a>

## base::FilePath::StripTrailingSeparators

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 387 · prototype

```
FilePath base::FilePath::StripTrailingSeparators() const
```

Комментарий исходника

```
Returns a copy of this FilePath that does not end with a trailing
separator.
```

<a id="sym-1989425"></a>

## base::FilePath::ReferencesParent

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 391 · prototype

```
bool base::FilePath::ReferencesParent() const
```

Комментарий исходника

```
Returns true if this FilePath contains an attempt to reference a parent
directory (e.g. has a path component that is "..").
```

<a id="sym-1989426"></a>

## base::FilePath::LossyDisplayName

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 397 · prototype

```
std::u16string base::FilePath::LossyDisplayName() const
```

Комментарий исходника

```
Return a Unicode human-readable version of this path.
Warning: you can *not*, in general, go from a display name back to a real
path.  Only use this when displaying paths to users, not just when you
want to stuff a std::u16string into some other API.
```

<a id="sym-1989427"></a>

## base::FilePath::MaybeAsASCII

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 402 · prototype

```
std::string base::FilePath::MaybeAsASCII() const
```

Комментарий исходника

```
Return the path as ASCII, or the empty string if the path is not ASCII.
This should only be used for cases where the FilePath is representing a
known-ASCII filename.
```

<a id="sym-1989428"></a>

## base::FilePath::AsUTF8Unsafe

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 417 · prototype

```
std::string base::FilePath::AsUTF8Unsafe() const
```

Комментарий исходника

```
Return the path as UTF-8.

This function is *unsafe* as there is no way to tell what encoding is
used in file names on POSIX systems other than Mac and Chrome OS,
although UTF-8 is practically used everywhere these days. To mitigate
the encoding issue, this function internally calls
SysNativeMBToWide() on POSIX systems other than Mac and Chrome OS,
per assumption that the current locale's encoding is used in file
names, but this isn't a perfect solution.

Once it becomes safe to to stop caring about non-UTF-8 file names,
the SysNativeMBToWide() hack will be removed from the code, along
with "Unsafe" in the function name.
```

<a id="sym-1989429"></a>

## base::FilePath::AsUTF16Unsafe

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 420 · prototype

```
std::u16string base::FilePath::AsUTF16Unsafe() const
```

Комментарий исходника

```
Similar to AsUTF8Unsafe, but returns UTF-16 instead.
```

<a id="sym-1989430"></a>

## base::FilePath::FromASCII

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 423 · prototype

```
FilePath base::FilePath::FromASCII(StringPiece ascii)
```

Комментарий исходника

```
Returns a FilePath object from a path name in ASCII.
```

<a id="sym-1989431"></a>

## base::FilePath::FromUTF8Unsafe

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 433 · prototype

```
FilePath base::FilePath::FromUTF8Unsafe(StringPiece utf8)
```

Комментарий исходника

```
Returns a FilePath object from a path name in UTF-8. This function
should only be used for cases where you are sure that the input
string is UTF-8.

Like AsUTF8Unsafe(), this function is unsafe. This function
internally calls SysWideToNativeMB() on POSIX systems other than Mac
and Chrome OS, to mitigate the encoding issue. See the comment at
AsUTF8Unsafe() for details.
```

<a id="sym-1989432"></a>

## base::FilePath::FromUTF16Unsafe

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 436 · prototype

```
FilePath base::FilePath::FromUTF16Unsafe(StringPiece16 utf16)
```

Комментарий исходника

```
Similar to FromUTF8Unsafe, but accepts UTF-16 instead.
```

<a id="sym-1989433"></a>

## base::FilePath::WriteToPickle

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 438 · prototype

```
void base::FilePath::WriteToPickle(Pickle * pickle) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1989434"></a>

## base::FilePath::ReadFromPickle

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 439 · prototype

```
bool base::FilePath::ReadFromPickle(PickleIterator * iter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989435"></a>

## base::FilePath::NormalizePathSeparators

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 443 · prototype

```
FilePath base::FilePath::NormalizePathSeparators() const
```

Комментарий исходника

```
Normalize all path separators to backslash on Windows
(if FILE_PATH_USES_WIN_SEPARATORS is true), or do nothing on POSIX systems.
```

<a id="sym-1989436"></a>

## base::FilePath::NormalizePathSeparatorsTo

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 447 · prototype

```
FilePath base::FilePath::NormalizePathSeparatorsTo(CharType separator) const
```

Комментарий исходника

```
Normalize all path separattors to given type on Windows
(if FILE_PATH_USES_WIN_SEPARATORS is true), or do nothing on POSIX systems.
```

<a id="sym-1989437"></a>

## base::FilePath::CompareIgnoreCase

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 457 · prototype

```
int base::FilePath::CompareIgnoreCase(StringPieceType string1,StringPieceType string2)
```

Комментарий исходника

```
Compare two strings in the same way the file system does.
Note that these always ignore case, even on file systems that are case-
sensitive. If case-sensitive comparison is ever needed, add corresponding
methods here.
The methods are written as a static method so that they can also be used
on parts of a file path, e.g., just the extension.
CompareIgnoreCase() returns -1, 0 or 1 for less-than, equal-to and
greater-than respectively.
```

<a id="sym-1989438"></a>

## base::FilePath::CompareEqualIgnoreCase

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 459 · function

```
bool base::FilePath::CompareEqualIgnoreCase(StringPieceType string1,StringPieceType string2)
```

AST · строки 459–462

```
461 Возвращает CompareIgnoreCase(string1, string2) == 0
```

<a id="sym-1989439"></a>

## base::FilePath::CompareLessIgnoreCase

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 463 · function

```
bool base::FilePath::CompareLessIgnoreCase(StringPieceType string1,StringPieceType string2)
```

AST · строки 463–466

```
465 Возвращает CompareIgnoreCase(string1, string2) < 0
```

<a id="sym-1989440"></a>

## base::FilePath::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 469 · prototype

```
void base::FilePath::WriteIntoTrace(perfetto::TracedValue context) const
```

Комментарий исходника

```
Serialise this object into a trace.
```

<a id="sym-1989441"></a>

## base::FilePath::GetHFSDecomposedForm

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 477 · prototype

```
StringType base::FilePath::GetHFSDecomposedForm(StringPieceType string)
```

Комментарий исходника

```
Returns the string in the special canonical decomposed form as defined for
HFS, which is close to, but not quite, decomposition form D. See
http://developer.apple.com/mac/library/technotes/tn/tn1150.html#UnicodeSubtleties
for further comments.
Returns the epmty string if the conversion failed.
```

<a id="sym-1989442"></a>

## base::FilePath::HFSFastUnicodeCompare

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 483 · prototype

```
int base::FilePath::HFSFastUnicodeCompare(StringPieceType string1,StringPieceType string2)
```

Комментарий исходника

```
Special UTF-8 version of FastUnicodeCompare. Cf:
http://developer.apple.com/mac/library/technotes/tn/tn1150.html#StringComparisonAlgorithm
IMPORTANT: The input strings must be in the special HFS decomposed form!
(cf. above GetHFSDecomposedForm method)
```

<a id="sym-1989443"></a>

## base::FilePath::IsContentUri

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 493 · prototype

```
bool base::FilePath::IsContentUri() const
```

Комментарий исходника

```
On android, file selection dialog can return a file with content uri
scheme(starting with content://). Content uri needs to be opened with
ContentResolver to guarantee that the app has appropriate permissions
to access it.
Returns true if the path is a content uri, or false otherwise.
```

<a id="sym-1989444"></a>

## base::FilePath::StripTrailingSeparatorsInternal

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 502 · prototype

```
void base::FilePath::StripTrailingSeparatorsInternal()
```

Комментарий исходника

```
Remove trailing separators from this object.  If the path is absolute, it
will never be stripped any more than to refer to the absolute root
directory, so "////" will become "/", not "".  A leading pair of
separators is never stripped, to support alternate roots.  This is used to
support UNC paths on Windows.
```

<a id="sym-1989445"></a>

## base::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 507 · prototype

```
BASE_EXPORT std::ostream & base::operator <<(std::ostream & out,const FilePath & file_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989446"></a>

## std::hash::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path.h, строка 518 · function

```
result_type std::hash::operator ()(argument_type const & f) const
```

AST · строки 518–520

```
519 Возвращает hash<base::FilePath::StringType>()(f.value())
```

<a id="sym-1989447"></a>

## base::FilePathWatcher::PlatformDelegate::PlatformDelegate

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher.h, строка 67 · prototype

```
base::FilePathWatcher::PlatformDelegate::PlatformDelegate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989448"></a>

## base::FilePathWatcher::PlatformDelegate::PlatformDelegate

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher.h, строка 68 · prototype

```
base::FilePathWatcher::PlatformDelegate::PlatformDelegate(const PlatformDelegate &)
```

Явное объявление · строки 68–68

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989449"></a>

## base::FilePathWatcher::PlatformDelegate::operator =

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher.h, строка 69 · prototype

```
PlatformDelegate & base::FilePathWatcher::PlatformDelegate::operator =(const PlatformDelegate &)
```

Явное объявление · строки 69–69

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989450"></a>

## base::FilePathWatcher::PlatformDelegate::~PlatformDelegate

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher.h, строка 70 · prototype

```
base::FilePathWatcher::PlatformDelegate::~PlatformDelegate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989451"></a>

## base::FilePathWatcher::PlatformDelegate::Watch

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher.h, строка 73 · prototype

```
bool base::FilePathWatcher::PlatformDelegate::Watch(const FilePath & path,Type type,const Callback & callback)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1989452"></a>

## base::FilePathWatcher::PlatformDelegate::Cancel

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher.h, строка 79 · prototype

```
void base::FilePathWatcher::PlatformDelegate::Cancel()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1989453"></a>

## base::FilePathWatcher::PlatformDelegate::task_runner

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher.h, строка 84 · function

```
scoped_refptr<SequencedTaskRunner> base::FilePathWatcher::PlatformDelegate::task_runner() const
```

AST · строки 84–86

```
85 Возвращает task_runner_
```

<a id="sym-1989454"></a>

## base::FilePathWatcher::PlatformDelegate::set_task_runner

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher.h, строка 88 · function

```
void base::FilePathWatcher::PlatformDelegate::set_task_runner(scoped_refptr<SequencedTaskRunner> runner)
```

AST · строки 88–90

```
89 Записывает в task_runner_ значение std::move(runner)
```

<a id="sym-1989455"></a>

## base::FilePathWatcher::PlatformDelegate::set_cancelled

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher.h, строка 93 · function

```
void base::FilePathWatcher::PlatformDelegate::set_cancelled()
```

Выполняет присваивание cancelled_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–95

```
94 Записывает в cancelled_ значение true
```

<a id="sym-1989456"></a>

## base::FilePathWatcher::PlatformDelegate::is_cancelled

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher.h, строка 97 · function

```
bool base::FilePathWatcher::PlatformDelegate::is_cancelled() const
```

AST · строки 97–99

```
98 Возвращает cancelled_
```

<a id="sym-1989457"></a>

## base::FilePathWatcher::FilePathWatcher

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher.h, строка 106 · prototype

```
base::FilePathWatcher::FilePathWatcher()
```

Вхождение вызова · строки 106–106

```
106 В теле другой функции вызывается FilePathWatcher(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1989458"></a>

## base::FilePathWatcher::FilePathWatcher

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher.h, строка 107 · prototype

```
base::FilePathWatcher::FilePathWatcher(const FilePathWatcher &)
```

Явное объявление · строки 107–107

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989459"></a>

## base::FilePathWatcher::operator =

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher.h, строка 108 · prototype

```
FilePathWatcher & base::FilePathWatcher::operator =(const FilePathWatcher &)
```

Явное объявление · строки 108–108

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989460"></a>

## base::FilePathWatcher::~FilePathWatcher

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher.h, строка 109 · prototype

```
base::FilePathWatcher::~FilePathWatcher()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989461"></a>

## base::FilePathWatcher::RecursiveWatchAvailable

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher.h, строка 112 · prototype

```
bool base::FilePathWatcher::RecursiveWatchAvailable()
```

Комментарий исходника

```
Returns true if the platform and OS version support recursive watches.
```

<a id="sym-1989462"></a>

## base::FilePathWatcher::HasWatchesForTest

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher.h, строка 116 · prototype

```
bool base::FilePathWatcher::HasWatchesForTest()
```

Комментарий исходника

```
Whether there are outstanding inotify watches.
```

<a id="sym-1989463"></a>

## base::FilePathWatcher::Watch

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher.h, строка 127 · prototype

```
bool base::FilePathWatcher::Watch(const FilePath & path,Type type,const Callback & callback)
```

Комментарий исходника

```
Starts watching |path| (and its descendants if |type| is kRecursive) for
changes. |callback| will be run on the caller's sequence to report such
changes. Returns true if the watch was started successfully and |callback|
may one day be run, or false in case of failure (e.g., a recursive watch on
platforms that do not support such).

On POSIX, this must be called from a thread that supports
FileDescriptorWatcher.
```

<a id="sym-1989464"></a>

## base::FilePathWatcher::SEQUENCE_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher.h, строка 132 · prototype

```
base::FilePathWatcher::SEQUENCE_CHECKER(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1776)

<a id="sym-1989465"></a>

## base::FilePathWatcherFSEvents::FilePathWatcherFSEvents

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_fsevents.h, строка 28 · prototype

```
base::FilePathWatcherFSEvents::FilePathWatcherFSEvents()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989466"></a>

## base::FilePathWatcherFSEvents::FilePathWatcherFSEvents

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_fsevents.h, строка 29 · prototype

```
base::FilePathWatcherFSEvents::FilePathWatcherFSEvents(const FilePathWatcherFSEvents &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989467"></a>

## base::FilePathWatcherFSEvents::operator =

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_fsevents.h, строка 30 · prototype

```
FilePathWatcherFSEvents & base::FilePathWatcherFSEvents::operator =(const FilePathWatcherFSEvents &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989468"></a>

## base::FilePathWatcherFSEvents::Watch

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_fsevents.h, строка 34 · prototype

```
bool base::FilePathWatcherFSEvents::Watch(const FilePath & path,Type type,const FilePathWatcher::Callback & callback)
```

Комментарий исходника

```
FilePathWatcher::PlatformDelegate overrides.
```

<a id="sym-1989469"></a>

## base::FilePathWatcherFSEvents::Cancel

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_fsevents.h, строка 37 · prototype

```
void base::FilePathWatcherFSEvents::Cancel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989470"></a>

## base::FilePathWatcherFSEvents::FSEventsCallback

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_fsevents.h, строка 40 · prototype

```
void base::FilePathWatcherFSEvents::FSEventsCallback(ConstFSEventStreamRef stream,void * event_watcher,size_t num_events,void * event_paths,const FSEventStreamEventFlags flags[],const FSEventStreamEventId event_ids[])
```

Реализация для этой записи пока не установлена.

<a id="sym-1989471"></a>

## base::FilePathWatcherFSEvents::OnFilePathsChanged

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_fsevents.h, строка 48 · prototype

```
void base::FilePathWatcherFSEvents::OnFilePathsChanged(const std::vector<FilePath> & paths)
```

Комментарий исходника

```
Called from FSEventsCallback whenever there is a change to the paths.
```

<a id="sym-1989472"></a>

## base::FilePathWatcherFSEvents::DispatchEvents

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_fsevents.h, строка 53 · prototype

```
void base::FilePathWatcherFSEvents::DispatchEvents(const std::vector<FilePath> & paths,const FilePath & target,const FilePath & resolved_target)
```

Комментарий исходника

```
Called on the task_runner() thread to dispatch path events. Can't access
target_ and resolved_target_ directly as those are modified on the
libdispatch thread.
```

<a id="sym-1989473"></a>

## base::FilePathWatcherFSEvents::UpdateEventStream

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_fsevents.h, строка 59 · prototype

```
void base::FilePathWatcherFSEvents::UpdateEventStream(FSEventStreamEventId start_event)
```

Комментарий исходника

```
(Re-)Initialize the event stream to start reporting events from
|start_event|.
```

<a id="sym-1989474"></a>

## base::FilePathWatcherFSEvents::ResolveTargetPath

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_fsevents.h, строка 63 · prototype

```
bool base::FilePathWatcherFSEvents::ResolveTargetPath()
```

Комментарий исходника

```
Returns true if resolving the target path got a different result than
last time it was done.
```

<a id="sym-1989475"></a>

## base::FilePathWatcherFSEvents::ReportError

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_fsevents.h, строка 66 · prototype

```
void base::FilePathWatcherFSEvents::ReportError(const FilePath & target)
```

Комментарий исходника

```
Report an error watching the given target.
```

<a id="sym-1989476"></a>

## base::FilePathWatcherFSEvents::DestroyEventStream

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_fsevents.h, строка 69 · prototype

```
void base::FilePathWatcherFSEvents::DestroyEventStream()
```

Комментарий исходника

```
Destroy the event stream.
```

<a id="sym-1989477"></a>

## base::FilePathWatcherFSEvents::StartEventStream

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_fsevents.h, строка 72 · prototype

```
void base::FilePathWatcherFSEvents::StartEventStream(FSEventStreamEventId start_event,const FilePath & path)
```

Комментарий исходника

```
Start watching the FSEventStream.
```

<a id="sym-1989478"></a>

## base::ScopedMaxNumberOfInotifyWatchesOverrideForTest::ScopedMaxNumberOfInotifyWatchesOverrideForTest

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_inotify.h, строка 17 · prototype

```
base::ScopedMaxNumberOfInotifyWatchesOverrideForTest::ScopedMaxNumberOfInotifyWatchesOverrideForTest(size_t override_max)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989479"></a>

## base::ScopedMaxNumberOfInotifyWatchesOverrideForTest::~ScopedMaxNumberOfInotifyWatchesOverrideForTest

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_inotify.h, строка 18 · prototype

```
base::ScopedMaxNumberOfInotifyWatchesOverrideForTest::~ScopedMaxNumberOfInotifyWatchesOverrideForTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989480"></a>

## base::FilePathWatcherKQueue::FilePathWatcherKQueue

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_kqueue.h, строка 32 · prototype

```
base::FilePathWatcherKQueue::FilePathWatcherKQueue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989481"></a>

## base::FilePathWatcherKQueue::FilePathWatcherKQueue

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_kqueue.h, строка 33 · prototype

```
base::FilePathWatcherKQueue::FilePathWatcherKQueue(const FilePathWatcherKQueue &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989482"></a>

## base::FilePathWatcherKQueue::operator =

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_kqueue.h, строка 34 · prototype

```
FilePathWatcherKQueue & base::FilePathWatcherKQueue::operator =(const FilePathWatcherKQueue &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989483"></a>

## base::FilePathWatcherKQueue::Watch

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_kqueue.h, строка 38 · prototype

```
bool base::FilePathWatcherKQueue::Watch(const FilePath & path,Type type,const FilePathWatcher::Callback & callback)
```

Комментарий исходника

```
FilePathWatcher::PlatformDelegate overrides.
```

<a id="sym-1989484"></a>

## base::FilePathWatcherKQueue::Cancel

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_kqueue.h, строка 41 · prototype

```
void base::FilePathWatcherKQueue::Cancel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989485"></a>

## base::FilePathWatcherKQueue::EventData::EventData

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_kqueue.h, строка 46 · function

```
base::FilePathWatcherKQueue::EventData::EventData(const FilePath & path,const FilePath::StringType & subdir)
```

AST · строки 46–47

```
47 Инициализирует — : path_(path), subdir_(subdir)
47 Пустое тело функции.
```

<a id="sym-1989486"></a>

## base::FilePathWatcherKQueue::OnKQueueReadable

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_kqueue.h, строка 55 · prototype

```
void base::FilePathWatcherKQueue::OnKQueueReadable()
```

Комментарий исходника

```
Called when data is available in |kqueue_|.
```

<a id="sym-1989487"></a>

## base::FilePathWatcherKQueue::AreKeventValuesValid

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_kqueue.h, строка 58 · prototype

```
bool base::FilePathWatcherKQueue::AreKeventValuesValid(struct kevent * kevents,int count)
```

Комментарий исходника

```
Returns true if the kevent values are error free.
```

<a id="sym-1989488"></a>

## base::FilePathWatcherKQueue::HandleAttributesChange

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_kqueue.h, строка 63 · prototype

```
void base::FilePathWatcherKQueue::HandleAttributesChange(const EventVector::iterator & event,bool * target_file_affected,bool * update_watches)
```

Комментарий исходника

```
Respond to a change of attributes of the path component represented by
|event|. Sets |target_file_affected| to true if |target_| is affected.
Sets |update_watches| to true if |events_| need to be updated.
```

<a id="sym-1989489"></a>

## base::FilePathWatcherKQueue::HandleDeleteOrMoveChange

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_kqueue.h, строка 70 · prototype

```
void base::FilePathWatcherKQueue::HandleDeleteOrMoveChange(const EventVector::iterator & event,bool * target_file_affected,bool * update_watches)
```

Комментарий исходника

```
Respond to a move or deletion of the path component represented by
|event|. Sets |target_file_affected| to true if |target_| is affected.
Sets |update_watches| to true if |events_| need to be updated.
```

<a id="sym-1989490"></a>

## base::FilePathWatcherKQueue::HandleCreateItemChange

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_kqueue.h, строка 77 · prototype

```
void base::FilePathWatcherKQueue::HandleCreateItemChange(const EventVector::iterator & event,bool * target_file_affected,bool * update_watches)
```

Комментарий исходника

```
Respond to a creation of an item in the path component represented by
|event|. Sets |target_file_affected| to true if |target_| is affected.
Sets |update_watches| to true if |events_| need to be updated.
```

<a id="sym-1989491"></a>

## base::FilePathWatcherKQueue::UpdateWatches

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_kqueue.h, строка 84 · prototype

```
bool base::FilePathWatcherKQueue::UpdateWatches(bool * target_file_affected)
```

Комментарий исходника

```
Update |events_| with the current status of the system.
Sets |target_file_affected| to true if |target_| is affected.
Returns false if an error occurs.
```

<a id="sym-1989492"></a>

## base::FilePathWatcherKQueue::EventsForPath

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_kqueue.h, строка 89 · prototype

```
size_t base::FilePathWatcherKQueue::EventsForPath(FilePath path,EventVector * events)
```

Комментарий исходника

```
Fills |events| with one kevent per component in |path|.
Returns the number of valid events created where a valid event is
defined as one that has a ident (file descriptor) field != -1.
```

<a id="sym-1989493"></a>

## base::FilePathWatcherKQueue::EventForItem

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_kqueue.h, строка 93 · prototype

```
size_t base::FilePathWatcherKQueue::EventForItem(const FilePath & path,EventVector * events)
```

Комментарий исходника

```
Fills |events| with one kevent for |path|. Returns 1 if a file descriptor
for |path| could be created, or 0 otherwise.
```

<a id="sym-1989494"></a>

## base::FilePathWatcherKQueue::ReleaseEvent

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_kqueue.h, строка 96 · prototype

```
void base::FilePathWatcherKQueue::ReleaseEvent(struct kevent & event)
```

Комментарий исходника

```
Release a kevent generated by EventsForPath.
```

<a id="sym-1989495"></a>

## base::FilePathWatcherKQueue::FileDescriptorForPath

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_kqueue.h, строка 100 · prototype

```
uintptr_t base::FilePathWatcherKQueue::FileDescriptorForPath(const FilePath & path)
```

Комментарий исходника

```
Returns a file descriptor that will not block the system from deleting
the file it references.
```

<a id="sym-1989496"></a>

## base::FilePathWatcherKQueue::CloseFileDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_kqueue.h, строка 105 · prototype

```
void base::FilePathWatcherKQueue::CloseFileDescriptor(uintptr_t * fd)
```

Комментарий исходника

```
Closes |*fd| and sets |*fd| to -1.
```

<a id="sym-1989497"></a>

## base::FilePathWatcherKQueue::IsKeventFileDescriptorOpen

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_kqueue.h, строка 108 · function

```
bool base::FilePathWatcherKQueue::IsKeventFileDescriptorOpen(const struct kevent & event)
```

Результат определяет оператор != для левого операнда event.ident и правого операнда kNoFileDescriptor.

AST · строки 108–110

```
109 Возвращает event.ident != kNoFileDescriptor
```

<a id="sym-1989498"></a>

## base::FilePathWatcherKQueue::EventDataForKevent

Source/ThirdParty/WebRTC/5414/Include/base/files/file_path_watcher_kqueue.h, строка 112 · function

```
EventData * base::FilePathWatcherKQueue::EventDataForKevent(const struct kevent & event)
```

AST · строки 112–114

```
113 Возвращает reinterpret_cast<EventData*>(event.udata)
```

<a id="sym-1989499"></a>

## base::FileProxy::FileProxy

Source/ThirdParty/WebRTC/5414/Include/base/files/file_proxy.h, строка 50 · prototype

```
base::FileProxy::FileProxy(TaskRunner * task_runner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989500"></a>

## base::FileProxy::FileProxy

Source/ThirdParty/WebRTC/5414/Include/base/files/file_proxy.h, строка 51 · prototype

```
base::FileProxy::FileProxy(const FileProxy &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989501"></a>

## base::FileProxy::operator =

Source/ThirdParty/WebRTC/5414/Include/base/files/file_proxy.h, строка 52 · prototype

```
FileProxy & base::FileProxy::operator =(const FileProxy &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989502"></a>

## base::FileProxy::~FileProxy

Source/ThirdParty/WebRTC/5414/Include/base/files/file_proxy.h, строка 53 · prototype

```
base::FileProxy::~FileProxy()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989503"></a>

## base::FileProxy::CreateOrOpen

Source/ThirdParty/WebRTC/5414/Include/base/files/file_proxy.h, строка 61 · prototype

```
bool base::FileProxy::CreateOrOpen(const FilePath & file_path,uint32_t file_flags,StatusCallback callback)
```

Комментарий исходника

```
Creates or opens a file with the given flags. It is invalid to pass a null
callback. If File::FLAG_CREATE is set in |file_flags| it always tries to
create a new file at the given |file_path| and fails if the file already
exists.

This returns false if task posting to |task_runner| has failed.
```

<a id="sym-1989504"></a>

## base::FileProxy::CreateTemporary

Source/ThirdParty/WebRTC/5414/Include/base/files/file_proxy.h, строка 73 · prototype

```
bool base::FileProxy::CreateTemporary(uint32_t additional_file_flags,CreateTemporaryCallback callback)
```

Комментарий исходника

```
Creates a temporary file for writing. The path and an open file are
returned. It is invalid to pass a null callback. These additional file
flags will be added on top of the default file flags:
File::FLAG_CREATE_ALWAYS
File::FLAG_WRITE
File::FLAG_WIN_TEMPORARY.

This returns false if task posting to |task_runner| has failed.
```

<a id="sym-1989505"></a>

## base::FileProxy::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/files/file_proxy.h, строка 77 · prototype

```
bool base::FileProxy::IsValid() const
```

Комментарий исходника

```
Returns true if the underlying |file_| is valid.
```

<a id="sym-1989506"></a>

## base::FileProxy::created

Source/ThirdParty/WebRTC/5414/Include/base/files/file_proxy.h, строка 81 · function

```
bool base::FileProxy::created() const
```

Возвращает результат file_.created без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает file_.created()
```

<a id="sym-1989507"></a>

## base::FileProxy::SetFile

Source/ThirdParty/WebRTC/5414/Include/base/files/file_proxy.h, строка 85 · prototype

```
void base::FileProxy::SetFile(File file)
```

Комментарий исходника

```
Claims ownership of |file|. It is an error to call this method when
IsValid() returns true.
```

<a id="sym-1989508"></a>

## base::FileProxy::TakeFile

Source/ThirdParty/WebRTC/5414/Include/base/files/file_proxy.h, строка 87 · prototype

```
File base::FileProxy::TakeFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989509"></a>

## base::FileProxy::DuplicateFile

Source/ThirdParty/WebRTC/5414/Include/base/files/file_proxy.h, строка 91 · prototype

```
File base::FileProxy::DuplicateFile()
```

Комментарий исходника

```
Returns a new File object that is a duplicate of the underlying |file_|.
See the comment at File::Duplicate for caveats.
```

<a id="sym-1989510"></a>

## base::FileProxy::GetPlatformFile

Source/ThirdParty/WebRTC/5414/Include/base/files/file_proxy.h, строка 93 · prototype

```
PlatformFile base::FileProxy::GetPlatformFile() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1989511"></a>

## base::FileProxy::Close

Source/ThirdParty/WebRTC/5414/Include/base/files/file_proxy.h, строка 97 · prototype

```
bool base::FileProxy::Close(StatusCallback callback)
```

Комментарий исходника

```
Proxies File::Close. The callback can be null.
This returns false if task posting to |task_runner| has failed.
```

<a id="sym-1989512"></a>

## base::FileProxy::GetInfo

Source/ThirdParty/WebRTC/5414/Include/base/files/file_proxy.h, строка 101 · prototype

```
bool base::FileProxy::GetInfo(GetFileInfoCallback callback)
```

Комментарий исходника

```
Proxies File::GetInfo. The callback can't be null.
This returns false if task posting to |task_runner| has failed.
```

<a id="sym-1989513"></a>

## base::FileProxy::Read

Source/ThirdParty/WebRTC/5414/Include/base/files/file_proxy.h, строка 106 · prototype

```
bool base::FileProxy::Read(int64_t offset,int bytes_to_read,ReadCallback callback)
```

Комментарий исходника

```
Proxies File::Read. The callback can't be null.
This returns false if |bytes_to_read| is less than zero, or
if task posting to |task_runner| has failed.
```

<a id="sym-1989514"></a>

## base::FileProxy::Write

Source/ThirdParty/WebRTC/5414/Include/base/files/file_proxy.h, строка 111 · prototype

```
bool base::FileProxy::Write(int64_t offset,const char * buffer,int bytes_to_write,WriteCallback callback)
```

Комментарий исходника

```
Proxies File::Write. The callback can be null.
This returns false if |bytes_to_write| is less than or equal to zero,
if |buffer| is NULL, or if task posting to |task_runner| has failed.
```

<a id="sym-1989515"></a>

## base::FileProxy::SetTimes

Source/ThirdParty/WebRTC/5414/Include/base/files/file_proxy.h, строка 118 · prototype

```
bool base::FileProxy::SetTimes(Time last_access_time,Time last_modified_time,StatusCallback callback)
```

Комментарий исходника

```
Proxies File::SetTimes. The callback can be null.
This returns false if task posting to |task_runner| has failed.
```

<a id="sym-1989516"></a>

## base::FileProxy::SetLength

Source/ThirdParty/WebRTC/5414/Include/base/files/file_proxy.h, строка 124 · prototype

```
bool base::FileProxy::SetLength(int64_t length,StatusCallback callback)
```

Комментарий исходника

```
Proxies File::SetLength. The callback can be null.
This returns false if task posting to |task_runner| has failed.
```

<a id="sym-1989517"></a>

## base::FileProxy::Flush

Source/ThirdParty/WebRTC/5414/Include/base/files/file_proxy.h, строка 128 · prototype

```
bool base::FileProxy::Flush(StatusCallback callback)
```

Комментарий исходника

```
Proxies File::Flush. The callback can be null.
This returns false if task posting to |task_runner| has failed.
```

<a id="sym-1989518"></a>

## base::FileProxy::task_runner

Source/ThirdParty/WebRTC/5414/Include/base/files/file_proxy.h, строка 132 · function

```
TaskRunner * base::FileProxy::task_runner()
```

Возвращает результат task_runner_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает task_runner_.get()
```

<a id="sym-1989519"></a>

## base::FileTracing::IsCategoryEnabled

Source/ThirdParty/WebRTC/5414/Include/base/files/file_tracing.h, строка 30 · prototype

```
bool base::FileTracing::IsCategoryEnabled()
```

Комментарий исходника

```
Whether the file tracing category is enabled.
```

<a id="sym-1989520"></a>

## base::FileTracing::Provider::~Provider

Source/ThirdParty/WebRTC/5414/Include/base/files/file_tracing.h, строка 34 · prototype

```
base::FileTracing::Provider::~Provider()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1989521"></a>

## base::FileTracing::Provider::FileTracingCategoryIsEnabled

Source/ThirdParty/WebRTC/5414/Include/base/files/file_tracing.h, строка 37 · prototype

```
bool base::FileTracing::Provider::FileTracingCategoryIsEnabled() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1989522"></a>

## base::FileTracing::Provider::FileTracingEnable

Source/ThirdParty/WebRTC/5414/Include/base/files/file_tracing.h, строка 40 · prototype

```
void base::FileTracing::Provider::FileTracingEnable(const void * id)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1989523"></a>

## base::FileTracing::Provider::FileTracingDisable

Source/ThirdParty/WebRTC/5414/Include/base/files/file_tracing.h, строка 43 · prototype

```
void base::FileTracing::Provider::FileTracingDisable(const void * id)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1989524"></a>

## base::FileTracing::Provider::FileTracingEventBegin

Source/ThirdParty/WebRTC/5414/Include/base/files/file_tracing.h, строка 48 · prototype

```
void base::FileTracing::Provider::FileTracingEventBegin(const char * name,const void * id,const FilePath & path,int64_t size)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1989525"></a>

## base::FileTracing::Provider::FileTracingEventEnd

Source/ThirdParty/WebRTC/5414/Include/base/files/file_tracing.h, строка 54 · prototype

```
void base::FileTracing::Provider::FileTracingEventEnd(const char * name,const void * id)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1989526"></a>

## base::FileTracing::SetProvider

Source/ThirdParty/WebRTC/5414/Include/base/files/file_tracing.h, строка 58 · prototype

```
void base::FileTracing::SetProvider(Provider * provider)
```

Комментарий исходника

```
Sets a global file tracing provider to query categories and record events.
```

<a id="sym-1989527"></a>

## base::FileTracing::ScopedEnabler::ScopedEnabler

Source/ThirdParty/WebRTC/5414/Include/base/files/file_tracing.h, строка 63 · prototype

```
base::FileTracing::ScopedEnabler::ScopedEnabler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989528"></a>

## base::FileTracing::ScopedEnabler::~ScopedEnabler

Source/ThirdParty/WebRTC/5414/Include/base/files/file_tracing.h, строка 64 · prototype

```
base::FileTracing::ScopedEnabler::~ScopedEnabler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989529"></a>

## base::FileTracing::ScopedTrace::ScopedTrace

Source/ThirdParty/WebRTC/5414/Include/base/files/file_tracing.h, строка 69 · prototype

```
base::FileTracing::ScopedTrace::ScopedTrace()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1989530"></a>

## base::FileTracing::ScopedTrace::ScopedTrace

Source/ThirdParty/WebRTC/5414/Include/base/files/file_tracing.h, строка 70 · prototype

```
base::FileTracing::ScopedTrace::ScopedTrace(const ScopedTrace &)
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989531"></a>

## base::FileTracing::ScopedTrace::operator =

Source/ThirdParty/WebRTC/5414/Include/base/files/file_tracing.h, строка 71 · prototype

```
ScopedTrace & base::FileTracing::ScopedTrace::operator =(const ScopedTrace &)
```

Явное объявление · строки 71–71

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989532"></a>

## base::FileTracing::ScopedTrace::~ScopedTrace

Source/ThirdParty/WebRTC/5414/Include/base/files/file_tracing.h, строка 72 · prototype

```
base::FileTracing::ScopedTrace::~ScopedTrace()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989533"></a>

## base::FileTracing::ScopedTrace::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/files/file_tracing.h, строка 78 · prototype

```
void base::FileTracing::ScopedTrace::Initialize(const char * name,const File * file,int64_t size)
```

Комментарий исходника

```
Called only if the tracing category is enabled. |name| is the name of the
event to trace (e.g. "Read", "Write") and must have an application
lifetime (e.g. static or literal). |file| is the file being traced; must
outlive this class. |size| is the size (in bytes) of this event.
```

<a id="sym-1989534"></a>

## base::FileTracing::FileTracing

Source/ThirdParty/WebRTC/5414/Include/base/files/file_tracing.h, строка 90 · prototype

```
base::FileTracing::FileTracing(const FileTracing &)
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989535"></a>

## base::FileTracing::operator =

Source/ThirdParty/WebRTC/5414/Include/base/files/file_tracing.h, строка 91 · prototype

```
FileTracing & base::FileTracing::operator =(const FileTracing &)
```

Явное объявление · строки 91–91

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989536"></a>

## base::MakeAbsoluteFilePath

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 47 · prototype

```
BASE_EXPORT FilePath base::MakeAbsoluteFilePath(const FilePath & input)
```

Комментарий исходника

```
Returns an absolute version of a relative path. Returns an empty path on
error. On POSIX, this function fails if the path does not exist. This
function can result in I/O so it can be slow.
```

<a id="sym-1989537"></a>

## base::ComputeDirectorySize

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 54 · prototype

```
BASE_EXPORT int64_t base::ComputeDirectorySize(const FilePath & root_path)
```

Комментарий исходника

```
Returns the total number of bytes used by all the files under |root_path|.
If the path does not exist the function returns 0.

This function is implemented using the FileEnumerator class so it is not
particularly speedy on any platform.
```

<a id="sym-1989538"></a>

## base::DeleteFile

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 65 · prototype

```
BASE_EXPORT bool base::DeleteFile(const FilePath & path)
```

Комментарий исходника

```
Deletes the given path, whether it's a file or a directory.
If it's a directory, it's perfectly happy to delete all of the directory's
contents, but it will not recursively delete subdirectories and their
contents.
Returns true if successful, false otherwise. It is considered successful to
attempt to delete a file that does not exist.

In POSIX environment and if |path| is a symbolic link, this deletes only
the symlink. (even if the symlink points to a non-existent file)
```

<a id="sym-1989539"></a>

## base::DeletePathRecursively

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 77 · prototype

```
BASE_EXPORT bool base::DeletePathRecursively(const FilePath & path)
```

Комментарий исходника

```
Deletes the given path, whether it's a file or a directory.
If it's a directory, it's perfectly happy to delete all of the
directory's contents, including subdirectories and their contents.
Returns true if successful, false otherwise. It is considered successful
to attempt to delete a file that does not exist.

In POSIX environment and if |path| is a symbolic link, this deletes only
the symlink. (even if the symlink points to a non-existent file)

WARNING: USING THIS EQUIVALENT TO "rm -rf", SO USE WITH CAUTION.
```

<a id="sym-1989540"></a>

## base::GetDeleteFileCallback

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 94 · prototype

```
BASE_EXPORT OnceClosure base::GetDeleteFileCallback(const FilePath & path,OnceCallback<void (bool)> reply_callback={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1989541"></a>

## base::GetDeletePathRecursivelyCallback

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 97 · prototype

```
BASE_EXPORT OnceClosure base::GetDeletePathRecursivelyCallback(const FilePath & path,OnceCallback<void (bool)> reply_callback={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1989542"></a>

## base::DeleteFileAfterReboot

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 106 · prototype

```
BASE_EXPORT bool base::DeleteFileAfterReboot(const FilePath & path)
```

Комментарий исходника

```
Schedules to delete the given path, whether it's a file or a directory, until
the operating system is restarted.
Note:
1) The file/directory to be deleted should exist in a temp folder.
2) The directory to be deleted must be empty.
```

<a id="sym-1989543"></a>

## base::Move

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 114 · prototype

```
BASE_EXPORT bool base::Move(const FilePath & from_path,const FilePath & to_path)
```

Комментарий исходника

```
Moves the given path, whether it's a file or a directory.
If a simple rename is not possible, such as in the case where the paths are
on different volumes, this will attempt to copy and delete. Returns
true for success.
This function fails if either path contains traversal components ('..').
```

<a id="sym-1989544"></a>

## base::ReplaceFile

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 122 · prototype

```
BASE_EXPORT bool base::ReplaceFile(const FilePath & from_path,const FilePath & to_path,File::Error * error)
```

Комментарий исходника

```
Renames file |from_path| to |to_path|. Both paths must be on the same
volume, or the function will fail. Destination file will be created
if it doesn't exist. Prefer this function over Move when dealing with
temporary files. On Windows it preserves attributes of the target file.
Returns true on success, leaving *error unchanged.
Returns false on failure and sets *error appropriately, if it is non-NULL.
```

<a id="sym-1989545"></a>

## base::CopyFile

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 146 · prototype

```
BASE_EXPORT bool base::CopyFile(const FilePath & from_path,const FilePath & to_path)
```

Комментарий исходника

```
Copies a single file. Use CopyDirectory() to copy directories.
This function fails if either path contains traversal components ('..').
This function also fails if |to_path| is a directory.

On POSIX, if |to_path| is a symlink, CopyFile() will follow the symlink. This
may have security implications. Use with care.

If |to_path| already exists and is a regular file, it will be overwritten,
though its permissions will stay the same.

If |to_path| does not exist, it will be created. The new file's permissions
varies per platform:

- This function keeps the metadata on Windows. The read only bit is not kept.
- On Mac and iOS, |to_path| retains |from_path|'s permissions, except user
read/write permissions are always set.
- On Linux and Android, |to_path| has user read/write permissions only. i.e.
Always 0600.
- On ChromeOS, |to_path| has user read/write permissions and group/others
read permissions. i.e. Always 0644.
```

<a id="sym-1989546"></a>

## base::CopyFileContents

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 152 · prototype

```
BASE_EXPORT bool base::CopyFileContents(File & infile,File & outfile)
```

Комментарий исходника

```
Copies the contents of one file into another.
The files are taken as is: the copy is done starting from the current offset
of |infile| until the end of |infile| is reached, into the current offset of
|outfile|.
```

<a id="sym-1989547"></a>

## base::CopyDirectory

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 163 · prototype

```
BASE_EXPORT bool base::CopyDirectory(const FilePath & from_path,const FilePath & to_path,bool recursive)
```

Комментарий исходника

```
Copies the given path, and optionally all subdirectories and their contents
as well.

If there are files existing under to_path, always overwrite. Returns true
if successful, false otherwise. Wildcards on the names are not supported.

This function has the same metadata behavior as CopyFile().

If you only need to copy a file use CopyFile, it's faster.
```

<a id="sym-1989548"></a>

## base::CopyDirectoryExcl

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 169 · prototype

```
BASE_EXPORT bool base::CopyDirectoryExcl(const FilePath & from_path,const FilePath & to_path,bool recursive)
```

Комментарий исходника

```
Like CopyDirectory() except trying to overwrite an existing file will not
work and will return false.
```

<a id="sym-1989549"></a>

## base::PathExists

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 175 · prototype

```
BASE_EXPORT bool base::PathExists(const FilePath & path)
```

Комментарий исходника

```
Returns true if the given path exists on the local filesystem,
false otherwise.
```

<a id="sym-1989550"></a>

## base::PathIsReadable

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 178 · prototype

```
BASE_EXPORT bool base::PathIsReadable(const FilePath & path)
```

Комментарий исходника

```
Returns true if the given path is readable by the user, false otherwise.
```

<a id="sym-1989551"></a>

## base::PathIsWritable

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 181 · prototype

```
BASE_EXPORT bool base::PathIsWritable(const FilePath & path)
```

Комментарий исходника

```
Returns true if the given path is writable by the user, false otherwise.
```

<a id="sym-1989552"></a>

## base::DirectoryExists

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 184 · prototype

```
BASE_EXPORT bool base::DirectoryExists(const FilePath & path)
```

Комментарий исходника

```
Returns true if the given path exists and is a directory, false otherwise.
```

<a id="sym-1989553"></a>

## base::ContentsEqual

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 188 · prototype

```
BASE_EXPORT bool base::ContentsEqual(const FilePath & filename1,const FilePath & filename2)
```

Комментарий исходника

```
Returns true if the contents of the two files given are equal, false
otherwise.  If either file can't be read, returns false.
```

<a id="sym-1989554"></a>

## base::TextContentsEqual

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 193 · prototype

```
BASE_EXPORT bool base::TextContentsEqual(const FilePath & filename1,const FilePath & filename2)
```

Комментарий исходника

```
Returns true if the contents of the two text files given are equal, false
otherwise.  This routine treats "\r\n" and "\n" as equivalent.
```

<a id="sym-1989555"></a>

## base::ReadFileToBytes

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 199 · prototype

```
BASE_EXPORT absl::optional<std::vector<uint8_t>> base::ReadFileToBytes(const FilePath & path)
```

Комментарий исходника

```
Reads the file at |path| and returns a vector of bytes on success, and
nullopt on error. For security reasons, a |path| containing path traversal
components ('..') is treated as a read error, returning nullopt.
```

<a id="sym-1989556"></a>

## base::ReadFileToString

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 209 · prototype

```
BASE_EXPORT bool base::ReadFileToString(const FilePath & path,std::string * contents)
```

Комментарий исходника

```
Reads the file at |path| into |contents| and returns true on success and
false on error.  For security reasons, a |path| containing path traversal
components ('..') is treated as a read error and |contents| is set to empty.
In case of I/O error, |contents| holds the data that could be read from the
file before the error occurred.
|contents| may be NULL, in which case this function is useful for its side
effect of priming the disk cache (could be used for unit tests).
```

<a id="sym-1989557"></a>

## base::ReadFileToStringWithMaxSize

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 220 · prototype

```
BASE_EXPORT bool base::ReadFileToStringWithMaxSize(const FilePath & path,std::string * contents,size_t max_size)
```

Комментарий исходника

```
Reads the file at |path| into |contents| and returns true on success and
false on error.  For security reasons, a |path| containing path traversal
components ('..') is treated as a read error and |contents| is set to empty.
In case of I/O error, |contents| holds the data that could be read from the
file before the error occurred.  When the file size exceeds |max_size|, the
function returns false with |contents| holding the file truncated to
|max_size|.
|contents| may be NULL, in which case this function is useful for its side
effect of priming the disk cache (could be used for unit tests).
```

<a id="sym-1989558"></a>

## base::ReadStreamToString

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 228 · prototype

```
BASE_EXPORT bool base::ReadStreamToString(FILE * stream,std::string * contents)
```

Комментарий исходника

```
As ReadFileToString, but reading from an open stream after seeking to its
start (if supported by the stream). This can also be used to read the whole
file from a file descriptor by converting the file descriptor into a stream
by using base::FileToFILE() before calling this function.
```

<a id="sym-1989559"></a>

## base::ReadStreamToStringWithMaxSize

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 232 · prototype

```
BASE_EXPORT bool base::ReadStreamToStringWithMaxSize(FILE * stream,size_t max_size,std::string * contents)
```

Комментарий исходника

```
As ReadFileToStringWithMaxSize, but reading from an open stream after seeking
to its start (if supported by the stream).
```

<a id="sym-1989560"></a>

## base::ReadFromFD

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 241 · prototype

```
BASE_EXPORT bool base::ReadFromFD(int fd,char * buffer,size_t bytes)
```

Комментарий исходника

```
Read exactly |bytes| bytes from file descriptor |fd|, storing the result
in |buffer|. This function is protected against EINTR and partial reads.
Returns true iff |bytes| bytes have been successfully read from |fd|.
```

<a id="sym-1989561"></a>

## base::CreateAndOpenFdForTemporaryFileInDir

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 246 · prototype

```
BASE_EXPORT ScopedFD base::CreateAndOpenFdForTemporaryFileInDir(const FilePath & dir,FilePath * path)
```

Комментарий исходника

```
Performs the same function as CreateAndOpenTemporaryStreamInDir(), but
returns the file-descriptor wrapped in a ScopedFD, rather than the stream
wrapped in a ScopedFILE.
```

<a id="sym-1989562"></a>

## base::ReadFileToStringNonBlocking

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 259 · prototype

```
BASE_EXPORT bool base::ReadFileToStringNonBlocking(const base::FilePath & file,std::string * ret)
```

Комментарий исходника

```
ReadFileToStringNonBlocking is identical to ReadFileToString except it
guarantees that it will not block. This guarantee is provided on POSIX by
opening the file as O_NONBLOCK. This variant should only be used on files
which are guaranteed not to block (such as kernel files). Or in situations
where a partial read would be acceptable because the backing store returned
EWOULDBLOCK.
```

<a id="sym-1989563"></a>

## base::CreateSymbolicLink

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 264 · prototype

```
BASE_EXPORT bool base::CreateSymbolicLink(const FilePath & target,const FilePath & symlink)
```

Комментарий исходника

```
Creates a symbolic link at |symlink| pointing to |target|.  Returns
false on failure.
```

<a id="sym-1989564"></a>

## base::ReadSymbolicLink

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 269 · prototype

```
BASE_EXPORT bool base::ReadSymbolicLink(const FilePath & symlink,FilePath * target)
```

Комментарий исходника

```
Reads the given |symlink| and returns where it points to in |target|.
Returns false upon failure.
```

<a id="sym-1989565"></a>

## base::GetPosixFilePermissions

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 292 · prototype

```
BASE_EXPORT bool base::GetPosixFilePermissions(const FilePath & path,int * mode)
```

Комментарий исходника

```
Reads the permission of the given |path|, storing the file permission
bits in |mode|. If |path| is symbolic link, |mode| is the permission of
a file which the symlink points to.
```

<a id="sym-1989566"></a>

## base::SetPosixFilePermissions

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 295 · prototype

```
BASE_EXPORT bool base::SetPosixFilePermissions(const FilePath & path,int mode)
```

Комментарий исходника

```
Sets the permission of the given |path|. If |path| is symbolic link, sets
the permission of a file which the symlink points to.
```

<a id="sym-1989567"></a>

## base::ExecutableExistsInPath

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 299 · prototype

```
BASE_EXPORT bool base::ExecutableExistsInPath(Environment * env,const FilePath::StringType & executable)
```

Комментарий исходника

```
Returns true iff |executable| can be found in any directory specified by the
environment variable in |env|.
```

<a id="sym-1989568"></a>

## base::IsPathExecutable

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 308 · prototype

```
BASE_EXPORT bool base::IsPathExecutable(const FilePath & path)
```

Комментарий исходника

```
Determine if files under a given |path| can be mapped and then mprotect'd
PROT_EXEC. This depends on the mount options used for |path|, which vary
among different Linux distributions and possibly local configuration. It also
depends on details of kernel--ChromeOS uses the noexec option for /dev/shm
but its kernel allows mprotect with PROT_EXEC anyway.
```

<a id="sym-1989569"></a>

## base::IsDirectoryEmpty

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 314 · prototype

```
BASE_EXPORT bool base::IsDirectoryEmpty(const FilePath & dir_path)
```

Комментарий исходника

```
Returns true if the given directory is empty
```

<a id="sym-1989570"></a>

## base::GetTempDir

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 322 · prototype

```
BASE_EXPORT bool base::GetTempDir(FilePath * path)
```

Комментарий исходника

```
Get the temporary directory provided by the system.

WARNING: In general, you should use CreateTemporaryFile variants below
instead of this function. Those variants will ensure that the proper
permissions are set so that other users on the system can't edit them while
they're open (which can lead to security issues).
```

<a id="sym-1989571"></a>

## base::GetHomeDir

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 330 · prototype

```
BASE_EXPORT FilePath base::GetHomeDir()
```

Комментарий исходника

```
Get the home directory. This is more complicated than just getenv("HOME")
as it knows to fall back on getpwent() etc.

You should not generally call this directly. Instead use DIR_HOME with the
path service which will use this function but cache the value.
Path service may also override DIR_HOME.
```

<a id="sym-1989572"></a>

## base::CreateAndOpenTemporaryFileInDir

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 336 · prototype

```
BASE_EXPORT File base::CreateAndOpenTemporaryFileInDir(const FilePath & dir,FilePath * temp_file)
```

Комментарий исходника

```
Returns a new temporary file in |dir| with a unique name. The file is opened
for exclusive read, write, and delete access (note: exclusivity is unique to
Windows). On Windows, the returned file supports File::DeleteOnClose.
On success, |temp_file| is populated with the full path to the created file.
```

<a id="sym-1989573"></a>

## base::CreateTemporaryFile

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 342 · prototype

```
BASE_EXPORT bool base::CreateTemporaryFile(FilePath * path)
```

Комментарий исходника

```
Creates a temporary file. The full path is placed in |path|, and the
function returns true if was successful in creating the file. The file will
be empty and all handles closed after this function returns.
```

<a id="sym-1989574"></a>

## base::CreateTemporaryFileInDir

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 345 · prototype

```
BASE_EXPORT bool base::CreateTemporaryFileInDir(const FilePath & dir,FilePath * temp_file)
```

Комментарий исходника

```
Same as CreateTemporaryFile but the file is created in |dir|.
```

<a id="sym-1989575"></a>

## base::FormatTemporaryFileName

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 351 · prototype

```
BASE_EXPORT FilePath base::FormatTemporaryFileName(FilePath::StringPieceType identifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989576"></a>

## base::CreateAndOpenTemporaryStream

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 356 · prototype

```
BASE_EXPORT ScopedFILE base::CreateAndOpenTemporaryStream(FilePath * path)
```

Комментарий исходника

```
Create and open a temporary file stream for exclusive read, write, and delete
access (note: exclusivity is unique to Windows). The full path is placed in
|path|. Returns the opened file stream, or null in case of error.
```

<a id="sym-1989577"></a>

## base::CreateAndOpenTemporaryStreamInDir

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 359 · prototype

```
BASE_EXPORT ScopedFILE base::CreateAndOpenTemporaryStreamInDir(const FilePath & dir,FilePath * path)
```

Комментарий исходника

```
Similar to CreateAndOpenTemporaryStream, but the file is created in |dir|.
```

<a id="sym-1989578"></a>

## base::CreateNewTempDirectory

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 370 · prototype

```
BASE_EXPORT bool base::CreateNewTempDirectory(const FilePath::StringType & prefix,FilePath * new_temp_path)
```

Комментарий исходника

```
Do NOT USE in new code. Use ScopedTempDir instead.
TODO(crbug.com/561597) Remove existing usage and make this an implementation
detail inside ScopedTempDir.

Create a new directory. If prefix is provided, the new directory name is in
the format of prefixyyyy.
NOTE: prefix is ignored in the POSIX implementation.
If success, return true and output the full path of the directory created.
```

<a id="sym-1989579"></a>

## base::CreateTemporaryDirInDir

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 376 · prototype

```
BASE_EXPORT bool base::CreateTemporaryDirInDir(const FilePath & base_dir,const FilePath::StringType & prefix,FilePath * new_dir)
```

Комментарий исходника

```
Create a directory within another directory.
Extra characters will be appended to |prefix| to ensure that the
new directory does not have the same name as an existing directory.
```

<a id="sym-1989580"></a>

## base::CreateDirectoryAndGetError

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 385 · prototype

```
BASE_EXPORT bool base::CreateDirectoryAndGetError(const FilePath & full_path,File::Error * error)
```

Комментарий исходника

```
Creates a directory, as well as creating any parent directories, if they
don't exist. Returns 'true' on successful creation, or if the directory
already exists.  The directory is only readable by the current user.
Returns true on success, leaving *error unchanged.
Returns false on failure and sets *error appropriately, if it is non-NULL.
```

<a id="sym-1989581"></a>

## base::CreateDirectory

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 389 · prototype

```
BASE_EXPORT bool base::CreateDirectory(const FilePath & full_path)
```

Комментарий исходника

```
Backward-compatible convenience method for the above.
```

<a id="sym-1989582"></a>

## base::GetFileSize

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 392 · prototype

```
BASE_EXPORT bool base::GetFileSize(const FilePath & file_path,int64_t * file_size)
```

Комментарий исходника

```
Returns the file size. Returns true on success.
```

<a id="sym-1989583"></a>

## base::NormalizeFilePath

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 399 · prototype

```
BASE_EXPORT bool base::NormalizeFilePath(const FilePath & path,FilePath * real_path)
```

Комментарий исходника

```
Sets |real_path| to |path| with symbolic links and junctions expanded.
On windows, make sure the path starts with a lettered drive.
|path| must reference a file.  Function will fail if |path| points to
a directory or to a nonexistent path.  On windows, this function will
fail if |real_path| would be longer than MAX_PATH characters.
```

<a id="sym-1989584"></a>

## base::DevicePathToDriveLetterPath

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 406 · prototype

```
BASE_EXPORT bool base::DevicePathToDriveLetterPath(const FilePath & device_path,FilePath * drive_letter_path)
```

Комментарий исходника

```
Given a path in NT native form ("\Device\HarddiskVolumeXX\..."),
return in |drive_letter_path| the equivalent path that starts with
a drive letter ("C:\...").  Return false if no such path exists.
```

<a id="sym-1989585"></a>

## base::MakeLongFilePath

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 416 · prototype

```
BASE_EXPORT FilePath base::MakeLongFilePath(const FilePath & input)
```

Комментарий исходника

```
Method that wraps the win32 GetLongPathName API, normalizing the specified
path to its long form. An example where this is needed is when comparing
temp file paths. If a username isn't a valid 8.3 short file name (even just a
lengthy name like "user with long name"), Windows will set the TMP and TEMP
environment variables to be 8.3 paths. ::GetTempPath (called in
base::GetTempDir) just uses the value specified by TMP or TEMP, and so can
return a short path. Returns an empty path on error.
```

<a id="sym-1989586"></a>

## base::CreateWinHardLink

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 421 · prototype

```
BASE_EXPORT bool base::CreateWinHardLink(const FilePath & to_file,const FilePath & from_file)
```

Комментарий исходника

```
Creates a hard link named |to_file| to the file |from_file|. Both paths
must be on the same volume, and |from_file| may not name a directory.
Returns true if the hard link is created, false if it fails.
```

<a id="sym-1989587"></a>

## base::IsLink

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 426 · prototype

```
BASE_EXPORT bool base::IsLink(const FilePath & file_path)
```

Комментарий исходника

```
This function will return if the given file is a symlink or not.
```

<a id="sym-1989588"></a>

## base::GetFileInfo

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 429 · prototype

```
BASE_EXPORT bool base::GetFileInfo(const FilePath & file_path,File::Info * info)
```

Комментарий исходника

```
Returns information about the given file path.
```

<a id="sym-1989589"></a>

## base::TouchFile

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 432 · prototype

```
BASE_EXPORT bool base::TouchFile(const FilePath & path,const Time & last_accessed,const Time & last_modified)
```

Комментарий исходника

```
Sets the time of the last access and the time of the last modification.
```

<a id="sym-1989590"></a>

## base::OpenFile

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 439 · prototype

```
BASE_EXPORT FILE * base::OpenFile(const FilePath & filename,const char * mode)
```

Комментарий исходника

```
Wrapper for fopen-like calls. Returns non-NULL FILE* on success. The
underlying file descriptor (POSIX) or handle (Windows) is unconditionally
configured to not be propagated to child processes.
```

<a id="sym-1989591"></a>

## base::CloseFile

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 442 · prototype

```
BASE_EXPORT bool base::CloseFile(FILE * file)
```

Комментарий исходника

```
Closes file opened by OpenFile. Returns true on success.
```

<a id="sym-1989592"></a>

## base::FileToFILE

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 446 · prototype

```
BASE_EXPORT FILE * base::FileToFILE(File file,const char * mode)
```

Комментарий исходника

```
Associates a standard FILE stream with an existing File. Note that this
functions take ownership of the existing File.
```

<a id="sym-1989593"></a>

## base::FILEToFile

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 449 · prototype

```
BASE_EXPORT File base::FILEToFile(FILE * file_stream)
```

Комментарий исходника

```
Returns a new handle to the file underlying |file_stream|.
```

<a id="sym-1989594"></a>

## base::TruncateFile

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 453 · prototype

```
BASE_EXPORT bool base::TruncateFile(FILE * file)
```

Комментарий исходника

```
Truncates an open file to end at the location of the current file pointer.
This is a cross-platform analog to Windows' SetEndOfFile() function.
```

<a id="sym-1989595"></a>

## base::ReadFile

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 457 · prototype

```
BASE_EXPORT int base::ReadFile(const FilePath & filename,char * data,int max_size)
```

Комментарий исходника

```
Reads at most the given number of bytes from the file into the buffer.
Returns the number of read bytes, or -1 on error.
```

<a id="sym-1989596"></a>

## base::WriteFile

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 463 · prototype

```
BASE_EXPORT int base::WriteFile(const FilePath & filename,const char * data,int size)
```

Комментарий исходника

```
Writes the given buffer into the file, overwriting any data that was
previously there.  Returns the number of bytes written, or -1 on error.
If file doesn't exist, it gets created with read/write permissions for all.
Note that the other variants of WriteFile() below may be easier to use.
```

<a id="sym-1989597"></a>

## base::WriteFile

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 469 · prototype

```
BASE_EXPORT bool base::WriteFile(const FilePath & filename,span<const uint8_t> data)
```

Комментарий исходника

```
Writes |data| into the file, overwriting any data that was previously there.
Returns true if and only if all of |data| was written. If the file does not
exist, it gets created with read/write permissions for all.
```

<a id="sym-1989598"></a>

## base::WriteFile

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 473 · prototype

```
BASE_EXPORT bool base::WriteFile(const FilePath & filename,StringPiece data)
```

Комментарий исходника

```
Another WriteFile() variant that takes a StringPiece so callers don't have to
do manual conversions from a char span to a uint8_t span.
```

<a id="sym-1989599"></a>

## base::WriteFileDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 478 · prototype

```
BASE_EXPORT bool base::WriteFileDescriptor(int fd,span<const uint8_t> data)
```

Комментарий исходника

```
Appends |data| to |fd|. Does not close |fd| when done.  Returns true iff all
of |data| were written to |fd|.
```

<a id="sym-1989600"></a>

## base::WriteFileDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 482 · prototype

```
BASE_EXPORT bool base::WriteFileDescriptor(int fd,StringPiece data)
```

Комментарий исходника

```
WriteFileDescriptor() variant that takes a StringPiece so callers don't have
to do manual conversions from a char span to a uint8_t span.
```

<a id="sym-1989601"></a>

## base::AllocateFileRegion

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 490 · prototype

```
BASE_EXPORT bool base::AllocateFileRegion(File * file,int64_t offset,size_t size)
```

Комментарий исходника

```
Allocates disk space for the file referred to by |fd| for the byte range
starting at |offset| and continuing for |size| bytes. The file size will be
changed if |offset|+|len| is greater than the file size. Zeros will fill the
new space.
After a successful call, subsequent writes into the specified range are
guaranteed not to fail because of lack of disk space.
```

<a id="sym-1989602"></a>

## base::AppendToFile

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 495 · prototype

```
BASE_EXPORT bool base::AppendToFile(const FilePath & filename,span<const uint8_t> data)
```

Комментарий исходника

```
Appends |data| to |filename|.  Returns true iff |data| were written to
|filename|.
```

<a id="sym-1989603"></a>

## base::AppendToFile

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 500 · prototype

```
BASE_EXPORT bool base::AppendToFile(const FilePath & filename,StringPiece data)
```

Комментарий исходника

```
AppendToFile() variant that takes a StringPiece so callers don't have to do
manual conversions from a char span to a uint8_t span.
```

<a id="sym-1989604"></a>

## base::GetCurrentDirectory

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 503 · prototype

```
BASE_EXPORT bool base::GetCurrentDirectory(FilePath * path)
```

Комментарий исходника

```
Gets the current working directory for the process.
```

<a id="sym-1989605"></a>

## base::SetCurrentDirectory

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 506 · prototype

```
BASE_EXPORT bool base::SetCurrentDirectory(const FilePath & path)
```

Комментарий исходника

```
Sets the current working directory for the process.
```

<a id="sym-1989606"></a>

## base::GetUniquePathNumber

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 515 · prototype

```
BASE_EXPORT int base::GetUniquePathNumber(const FilePath & path)
```

Комментарий исходника

```
Returns the number N that makes |path| unique when formatted as " (N)" in a
suffix to its basename before any file extension, where N is a number between
1 and 100 (inclusive). Returns 0 if |path| does not exist (meaning that it is
unique as-is), or -1 if no such number can be found.
```

<a id="sym-1989607"></a>

## base::GetUniquePath

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 521 · prototype

```
BASE_EXPORT FilePath base::GetUniquePath(const FilePath & path)
```

Комментарий исходника

```
Returns |path| if it does not exist. Otherwise, returns |path| with the
suffix " (N)" appended to its basename before any file extension, where N is
a number between 1 and 100 (inclusive). Returns an empty path if no such
number can be found.
```

<a id="sym-1989608"></a>

## base::SetNonBlocking

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 526 · prototype

```
BASE_EXPORT bool base::SetNonBlocking(int fd)
```

Комментарий исходника

```
Sets the given |fd| to non-blocking mode.
Returns true if it was able to set it in the non-blocking mode, otherwise
false.
```

<a id="sym-1989609"></a>

## base::PreReadFile

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 548 · prototype

```
BASE_EXPORT bool base::PreReadFile(const FilePath & file_path,bool is_executable,int64_t max_bytes=std::numeric_limits<int64_t>::max ())
```

Комментарий исходника

```
Hints the OS to prefetch the first |max_bytes| of |file_path| into its cache.

If called at the appropriate time, this can reduce the latency incurred by
feature code that needs to read the file.

|max_bytes| specifies how many bytes should be pre-fetched. It may exceed the
file's size. Passing in std::numeric_limits<int64_t>::max() is a convenient
way to get the entire file pre-fetched.

|is_executable| specifies whether the file is to be prefetched as
executable code or as data. Windows treats the file backed pages in RAM
differently, and specifying the wrong value results in two copies in RAM.

Returns true if at least part of the requested range was successfully
prefetched.

Calling this before using ::LoadLibrary() on Windows is more efficient memory
wise, but we must be sure no other threads try to LoadLibrary() the file
while we are doing the mapping and prefetching, or the process will get a
private copy of the DLL via COW.
```

<a id="sym-1989610"></a>

## base::CreatePipe

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 560 · prototype

```
BASE_EXPORT bool base::CreatePipe(ScopedFD * read_fd,ScopedFD * write_fd,bool non_blocking=false)
```

Комментарий исходника

```
Creates a pipe. Returns true on success, otherwise false.
On success, |read_fd| will be set to the fd of the read side, and
|write_fd| will be set to the one of write side. If |non_blocking|
is set the pipe will be created with O_NONBLOCK|O_CLOEXEC flags set
otherwise flag is set to zero (default).
```

<a id="sym-1989611"></a>

## base::CreateLocalNonBlockingPipe

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 568 · prototype

```
BASE_EXPORT bool base::CreateLocalNonBlockingPipe(int fds[2])
```

Комментарий исходника

```
Creates a non-blocking, close-on-exec pipe.
This creates a non-blocking pipe that is not intended to be shared with any
child process. This will be done atomically if the operating system supports
it. Returns true if it was able to create the pipe, otherwise false.
```

<a id="sym-1989612"></a>

## base::SetCloseOnExec

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 573 · prototype

```
BASE_EXPORT bool base::SetCloseOnExec(int fd)
```

Комментарий исходника

```
Sets the given |fd| to close-on-exec mode.
Returns true if it was able to set it in the close-on-exec mode, otherwise
false.
```

<a id="sym-1989613"></a>

## base::VerifyPathControlledByUser

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 588 · prototype

```
BASE_EXPORT bool base::VerifyPathControlledByUser(const base::FilePath & base,const base::FilePath & path,uid_t owner_uid,const std::set<gid_t> & group_gids)
```

Комментарий исходника

```
Test that |path| can only be changed by a given user and members of
a given set of groups.
Specifically, test that all parts of |path| under (and including) |base|:
* Exist.
* Are owned by a specific user.
* Are not writable by all users.
* Are owned by a member of a given set of groups, or are not writable by
their group.
* Are not symbolic links.
This is useful for checking that a config file is administrator-controlled.
|base| must contain |path|.
```

<a id="sym-1989614"></a>

## base::VerifyPathControlledByAdmin

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 600 · prototype

```
BASE_EXPORT bool base::VerifyPathControlledByAdmin(const base::FilePath & path)
```

Комментарий исходника

```
Is |path| writable only by a user with administrator privileges?
This function uses Mac OS conventions.  The super user is assumed to have
uid 0, and the administrator group is assumed to be named "admin".
Testing that |path|, and every parent directory including the root of
the filesystem, are owned by the superuser, controlled by the group
"admin", are not writable by all users, and contain no symbolic links.
Will return false if |path| does not exist.
```

<a id="sym-1989615"></a>

## base::GetMaximumPathComponentLength

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 605 · prototype

```
BASE_EXPORT int base::GetMaximumPathComponentLength(const base::FilePath & path)
```

Комментарий исходника

```
Returns the maximum length of path component on the volume containing
the directory |path|, in the number of FilePath::CharType, or -1 on failure.
```

<a id="sym-1989616"></a>

## base::GetFileSystemType

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 624 · prototype

```
BASE_EXPORT bool base::GetFileSystemType(const FilePath & path,FileSystemType * type)
```

Комментарий исходника

```
Attempts determine the FileSystemType for |path|.
Returns false if |path| doesn't exist.
```

<a id="sym-1989617"></a>

## base::GetShmemTempDir

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 633 · prototype

```
BASE_EXPORT bool base::GetShmemTempDir(bool executable,FilePath * path)
```

Комментарий исходника

```
Get a temporary directory for shared memory files. The directory may depend
on whether the destination is intended for executable files, which in turn
depends on how /dev/shmem was mounted. As a result, you must supply whether
you intend to create executable shmem segments so this function can find
an appropriate location.
```

<a id="sym-1989618"></a>

## base::internal::MoveUnsafe

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 642 · prototype

```
BASE_EXPORT bool base::internal::MoveUnsafe(const FilePath & from_path,const FilePath & to_path)
```

Комментарий исходника

```
Same as Move but allows paths with traversal components.
Use only with extreme care.
```

<a id="sym-1989619"></a>

## base::internal::CopyAndDeleteDirectory

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 650 · prototype

```
BASE_EXPORT bool base::internal::CopyAndDeleteDirectory(const FilePath & from_path,const FilePath & to_path)
```

Комментарий исходника

```
Copy from_path to to_path recursively and then delete from_path recursively.
Returns true if all operations succeed.
This function simulates Move(), but unlike Move() it works across volumes.
This function is not transactional.
```

<a id="sym-1989620"></a>

## base::internal::CopyFileContentsWithSendfile

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 663 · prototype

```
BASE_EXPORT bool base::internal::CopyFileContentsWithSendfile(File & infile,File & outfile,bool & retry_slow)
```

Комментарий исходника

```
CopyFileContentsWithSendfile will use the sendfile(2) syscall to perform a
file copy without moving the data between kernel and userspace. This is much
more efficient than sequences of read(2)/write(2) calls. The |retry_slow|
parameter instructs the caller that it should try to fall back to a normal
sequences of read(2)/write(2) syscalls.

The input file |infile| must be opened for reading and the output file
|outfile| must be opened for writing.
```

<a id="sym-1989621"></a>

## base::internal::PreReadFileSlow

Source/ThirdParty/WebRTC/5414/Include/base/files/file_util.h, строка 670 · prototype

```
bool base::internal::PreReadFileSlow(const FilePath & file_path,int64_t max_bytes)
```

Комментарий исходника

```
Used by PreReadFile() when no kernel support for prefetching is available.
```

<a id="sym-1989622"></a>

## base::ImportantFileWriter::DataSerializer::SerializeData

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 53 · prototype

```
bool base::ImportantFileWriter::DataSerializer::SerializeData(std::string * data)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1989623"></a>

## base::ImportantFileWriter::DataSerializer::~DataSerializer

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 56 · prototype

```
base::ImportantFileWriter::DataSerializer::~DataSerializer()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1989624"></a>

## base::ImportantFileWriter::BackgroundDataSerializer::GetSerializedDataProducerForBackgroundSequence

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 68 · prototype

```
BackgroundDataProducerCallback base::ImportantFileWriter::BackgroundDataSerializer::GetSerializedDataProducerForBackgroundSequence()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1989625"></a>

## base::ImportantFileWriter::BackgroundDataSerializer::~BackgroundDataSerializer

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 71 · prototype

```
base::ImportantFileWriter::BackgroundDataSerializer::~BackgroundDataSerializer()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1989626"></a>

## base::ImportantFileWriter::WriteFileAtomically

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 77 · prototype

```
bool base::ImportantFileWriter::WriteFileAtomically(const FilePath & path,StringPiece data,StringPiece histogram_suffix=StringPiece ())
```

Комментарий исходника

```
Save |data| to |path| in an atomic manner. Blocks and writes data on the
current thread. Does not guarantee file integrity across system crash (see
the class comment above).
```

<a id="sym-1989627"></a>

## base::ImportantFileWriter::ImportantFileWriter

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 86 · prototype

```
base::ImportantFileWriter::ImportantFileWriter(const FilePath & path,scoped_refptr<SequencedTaskRunner> task_runner,StringPiece histogram_suffix=StringPiece ())
```

Комментарий исходника

```
Initialize the writer.
|path| is the name of file to write.
|task_runner| is the SequencedTaskRunner instance where on which we will
execute file I/O operations.
All non-const methods, ctor and dtor must be called on the same thread.
```

<a id="sym-1989628"></a>

## base::ImportantFileWriter::ImportantFileWriter

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 91 · prototype

```
base::ImportantFileWriter::ImportantFileWriter(const FilePath & path,scoped_refptr<SequencedTaskRunner> task_runner,TimeDelta interval,StringPiece histogram_suffix=StringPiece ())
```

Комментарий исходника

```
Same as above, but with a custom commit interval.
```

<a id="sym-1989629"></a>

## base::ImportantFileWriter::ImportantFileWriter

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 96 · prototype

```
base::ImportantFileWriter::ImportantFileWriter(const ImportantFileWriter &)
```

Явное объявление · строки 96–96

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989630"></a>

## base::ImportantFileWriter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 97 · prototype

```
ImportantFileWriter & base::ImportantFileWriter::operator =(const ImportantFileWriter &)
```

Явное объявление · строки 97–97

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989631"></a>

## base::ImportantFileWriter::~ImportantFileWriter

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 101 · prototype

```
base::ImportantFileWriter::~ImportantFileWriter()
```

Комментарий исходника

```
You have to ensure that there are no pending writes at the moment
of destruction.
```

<a id="sym-1989632"></a>

## base::ImportantFileWriter::path

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 103 · function

```
const FilePath & base::ImportantFileWriter::path() const
```

Границы Ctags · строки 103–103

```
103 Возвращает path_
```

<a id="sym-1989633"></a>

## base::ImportantFileWriter::HasPendingWrite

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 107 · prototype

```
bool base::ImportantFileWriter::HasPendingWrite() const
```

Комментарий исходника

```
Returns true if there is a scheduled write pending which has not yet
been started.
```

<a id="sym-1989634"></a>

## base::ImportantFileWriter::WriteNow

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 111 · prototype

```
void base::ImportantFileWriter::WriteNow(std::unique_ptr<std::string> data)
```

Комментарий исходника

```
Save |data| to target filename. Does not block. If there is a pending write
scheduled by ScheduleWrite(), it is cancelled.
```

<a id="sym-1989635"></a>

## base::ImportantFileWriter::ScheduleWrite

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 119 · prototype

```
void base::ImportantFileWriter::ScheduleWrite(DataSerializer * serializer)
```

Комментарий исходника

```
Schedule a save to target filename. Data will be serialized and saved
to disk after the commit interval. If another ScheduleWrite is issued
before that, only one serialization and write to disk will happen, and
the most recent |serializer| will be used. This operation does not block.
|serializer| should remain valid through the lifetime of
ImportantFileWriter.
```

<a id="sym-1989636"></a>

## base::ImportantFileWriter::ScheduleWriteWithBackgroundDataSerializer

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 122 · prototype

```
void base::ImportantFileWriter::ScheduleWriteWithBackgroundDataSerializer(BackgroundDataSerializer * serializer)
```

Комментарий исходника

```
Same as above but uses the BackgroundDataSerializer API.
```

<a id="sym-1989637"></a>

## base::ImportantFileWriter::DoScheduledWrite

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 126 · prototype

```
void base::ImportantFileWriter::DoScheduledWrite()
```

Комментарий исходника

```
Serialize data pending to be saved and execute write on background thread.
```

<a id="sym-1989638"></a>

## base::ImportantFileWriter::RegisterOnNextWriteCallbacks

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 136 · prototype

```
void base::ImportantFileWriter::RegisterOnNextWriteCallbacks(OnceClosure before_next_write_callback,OnceCallback<void (bool success)> after_next_write_callback)
```

Комментарий исходника

```
Registers |before_next_write_callback| and |after_next_write_callback| to
be synchronously invoked from WriteFileAtomically() before its next write
and after its next write, respectively. The boolean passed to
|after_next_write_callback| indicates whether the write was successful.
Both callbacks must be thread safe as they will be called on |task_runner_|
and may be called during Chrome shutdown.
If called more than once before a write is scheduled on |task_runner|, the
latest callbacks clobber the others.
```

<a id="sym-1989639"></a>

## base::ImportantFileWriter::commit_interval

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 140 · function

```
TimeDelta base::ImportantFileWriter::commit_interval() const
```

AST · строки 140–142

```
141 Возвращает commit_interval_
```

<a id="sym-1989640"></a>

## base::ImportantFileWriter::SetTimerForTesting

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 145 · prototype

```
void base::ImportantFileWriter::SetTimerForTesting(OneShotTimer * timer_override)
```

Комментарий исходника

```
Overrides the timer to use for scheduling writes with |timer_override|.
```

<a id="sym-1989641"></a>

## base::ImportantFileWriter::previous_data_size

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 148 · function

```
size_t base::ImportantFileWriter::previous_data_size() const
```

AST · строки 148–148

```
148 Возвращает previous_data_size_
```

<a id="sym-1989642"></a>

## base::ImportantFileWriter::set_previous_data_size

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 150 · function

```
void base::ImportantFileWriter::set_previous_data_size(size_t previous_data_size)
```

Выполняет присваивание previous_data_size_ из previous_data_size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–152

```
151 Записывает в previous_data_size_ значение previous_data_size
```

<a id="sym-1989643"></a>

## base::ImportantFileWriter::timer

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 155 · function

```
const OneShotTimer & base::ImportantFileWriter::timer() const
```

Границы Ctags · строки 155–157

```
156 Возвращает timer_override_ ? *timer_override_ : timer_
```

<a id="sym-1989644"></a>

## base::ImportantFileWriter::timer

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 158 · function

```
OneShotTimer & base::ImportantFileWriter::timer()
```

Границы Ctags · строки 158–158

```
158 Возвращает timer_override_ ? *timer_override_ : timer_
```

<a id="sym-1989645"></a>

## base::ImportantFileWriter::WriteNowWithBackgroundDataProducer

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 162 · prototype

```
void base::ImportantFileWriter::WriteNowWithBackgroundDataProducer(BackgroundDataProducerCallback background_producer)
```

Комментарий исходника

```
Same as WriteNow() but it uses a promise-like signature that allows running
custom logic in the background sequence.
```

<a id="sym-1989646"></a>

## base::ImportantFileWriter::ProduceAndWriteStringToFileAtomically

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 167 · prototype

```
void base::ImportantFileWriter::ProduceAndWriteStringToFileAtomically(const FilePath & path,BackgroundDataProducerCallback data_producer_for_background_sequence,OnceClosure before_write_callback,OnceCallback<void (bool success)> after_write_callback,const std::string & histogram_suffix)
```

Комментарий исходника

```
Helper function to call WriteFileAtomically() with a promise-like callback
producing a std::string.
```

<a id="sym-1989647"></a>

## base::ImportantFileWriter::WriteFileAtomicallyImpl

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 179 · prototype

```
bool base::ImportantFileWriter::WriteFileAtomicallyImpl(const FilePath & path,StringPiece data,StringPiece histogram_suffix,bool from_instance)
```

Комментарий исходника

```
Writes |data| to |path|, recording histograms with an optional
|histogram_suffix|. |from_instance| indicates whether the call originates
from an instance of ImportantFileWriter or a direct call to
WriteFileAtomically. When false, the directory containing |path| is added
to the set cleaned by the ImportantFileWriterCleaner (Windows only).
```

<a id="sym-1989648"></a>

## base::ImportantFileWriter::ClearPendingWrite

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 184 · prototype

```
void base::ImportantFileWriter::ClearPendingWrite()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989649"></a>

## base::ImportantFileWriter::SEQUENCE_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer.h, строка 217 · prototype

```
base::ImportantFileWriter::SEQUENCE_CHECKER(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1776)

<a id="sym-1989650"></a>

## base::ImportantFileWriterCleaner::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer_cleaner.h, строка 43 · prototype

```
ImportantFileWriterCleaner & base::ImportantFileWriterCleaner::GetInstance()
```

Комментарий исходника

```
Gets the process-wide single instance of the cleaner.
```

<a id="sym-1989651"></a>

## base::ImportantFileWriterCleaner::ImportantFileWriterCleaner

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer_cleaner.h, строка 45 · prototype

```
base::ImportantFileWriterCleaner::ImportantFileWriterCleaner(const ImportantFileWriterCleaner &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989652"></a>

## base::ImportantFileWriterCleaner::operator =

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer_cleaner.h, строка 46 · prototype

```
ImportantFileWriterCleaner & base::ImportantFileWriterCleaner::operator =(const ImportantFileWriterCleaner &)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989653"></a>

## base::ImportantFileWriterCleaner::~ImportantFileWriterCleaner

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer_cleaner.h, строка 48 · prototype

```
base::ImportantFileWriterCleaner::~ImportantFileWriterCleaner()
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989654"></a>

## base::ImportantFileWriterCleaner::AddDirectory

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer_cleaner.h, строка 55 · prototype

```
void base::ImportantFileWriterCleaner::AddDirectory(const FilePath & directory)
```

Комментарий исходника

```
Adds |directory| to the set to be cleaned if it has not already been
handled. If the Start method has already been called, the cleaner will
begin processing |directory| after all others that have previously been
added have been cleaned (immediately, if there are no others). Any calls to
this method prior to Initialize are ignored.
```

<a id="sym-1989655"></a>

## base::ImportantFileWriterCleaner::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer_cleaner.h, строка 60 · prototype

```
void base::ImportantFileWriterCleaner::Initialize()
```

Комментарий исходника

```
Initializes the instance on the hosting process's main sequence (the one on
which Start and Stop will ultimately be called). It is safe to call this
any number of times from the main sequence.
```

<a id="sym-1989656"></a>

## base::ImportantFileWriterCleaner::Start

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer_cleaner.h, строка 65 · prototype

```
void base::ImportantFileWriterCleaner::Start()
```

Комментарий исходника

```
Starts the instance. If any directories have already been added, the
background task is posted immediately to begin processing them. Otherwise,
the next call to AddDirectory will begin processing.
```

<a id="sym-1989657"></a>

## base::ImportantFileWriterCleaner::Stop

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer_cleaner.h, строка 69 · prototype

```
void base::ImportantFileWriterCleaner::Stop()
```

Комментарий исходника

```
Stops the instance. The background task, if it is active, is notified to
halt processing and return.
```

<a id="sym-1989658"></a>

## base::ImportantFileWriterCleaner::UninitializeForTesting

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer_cleaner.h, строка 74 · prototype

```
void base::ImportantFileWriterCleaner::UninitializeForTesting()
```

Комментарий исходника

```
Brings the instance back to the uninitialized state. This should be used in
tests that call Initialize so that the instance forgets about the test's
main thread task runner.
```

<a id="sym-1989659"></a>

## base::ImportantFileWriterCleaner::GetUpperBoundTimeForTest

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer_cleaner.h, строка 78 · prototype

```
base::Time base::ImportantFileWriterCleaner::GetUpperBoundTimeForTest() const
```

Комментарий исходника

```
Returns the upper-bound time. Files with modification times older than this
are assumed to have been orphaned by a previous instance of the process.
```

<a id="sym-1989660"></a>

## base::ImportantFileWriterCleaner::ImportantFileWriterCleaner

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer_cleaner.h, строка 83 · prototype

```
base::ImportantFileWriterCleaner::ImportantFileWriterCleaner()
```

Вхождение вызова · строки 83–83

```
83 В теле другой функции вызывается ImportantFileWriterCleaner(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1989661"></a>

## base::ImportantFileWriterCleaner::is_started

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer_cleaner.h, строка 86 · function

```
bool base::ImportantFileWriterCleaner::is_started() const
```

AST · строки 86–89

```
87 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(sequence_checker_)
88 Возвращает started_
```

<a id="sym-1989662"></a>

## base::ImportantFileWriterCleaner::is_running

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer_cleaner.h, строка 92 · function

```
bool base::ImportantFileWriterCleaner::is_running() const
```

AST · строки 92–95

```
93 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(sequence_checker_)
94 Возвращает running_
```

<a id="sym-1989663"></a>

## base::ImportantFileWriterCleaner::AddDirectoryImpl

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer_cleaner.h, строка 98 · prototype

```
void base::ImportantFileWriterCleaner::AddDirectoryImpl(const FilePath & directory)
```

Комментарий исходника

```
The workhorse for AddDirectory.
```

<a id="sym-1989664"></a>

## base::ImportantFileWriterCleaner::ScheduleTask

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer_cleaner.h, строка 102 · prototype

```
void base::ImportantFileWriterCleaner::ScheduleTask()
```

Комментарий исходника

```
Schedules the background task to run, processing all directories that have
accumulated.
```

<a id="sym-1989665"></a>

## base::ImportantFileWriterCleaner::CleanInBackground

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer_cleaner.h, строка 109 · prototype

```
bool base::ImportantFileWriterCleaner::CleanInBackground(Time upper_bound_time,std::vector<FilePath> directories,std::atomic_bool & stop_flag)
```

Комментарий исходника

```
Iterates over the contents of |directories|, deleting all *.tmp files older
than |upper_bound_time|. Checks |stop_flag| after each deletion to see if
the instance has been stopped by the host process. Returns false if
processing was interrupted by |stop_flag| having been set, or true
indicating that all directories were fully processed.
```

<a id="sym-1989666"></a>

## base::ImportantFileWriterCleaner::OnBackgroundTaskFinished

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer_cleaner.h, строка 116 · prototype

```
void base::ImportantFileWriterCleaner::OnBackgroundTaskFinished(bool processing_completed)
```

Комментарий исходника

```
Cleans up after completion of the background task. |processing_completed|
is true when all directories were fully processed, or false if the task
potentially exited early in response to Stop().
```

<a id="sym-1989667"></a>

## base::ImportantFileWriterCleaner::DoStop

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer_cleaner.h, строка 119 · prototype

```
void base::ImportantFileWriterCleaner::DoStop()
```

Комментарий исходника

```
Finalizes a request to stop after the background task returns.
```

<a id="sym-1989668"></a>

## base::ImportantFileWriterCleaner::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer_cleaner.h, строка 125 · prototype

```
scoped_refptr<SequencedTaskRunner> task_runner_ base::ImportantFileWriterCleaner::GUARDED_BY(task_runner_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
The hosting process's main thread task runner.
```

<a id="sym-1989669"></a>

## base::ImportantFileWriterCleaner::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer_cleaner.h, строка 133 · prototype

```
flat_set<FilePath> important_directories_ base::ImportantFileWriterCleaner::GUARDED_BY_CONTEXT(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-610)

<a id="sym-1989670"></a>

## base::ImportantFileWriterCleaner::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer_cleaner.h, строка 138 · prototype

```
std::vector<FilePath> pending_directories_ base::ImportantFileWriterCleaner::GUARDED_BY_CONTEXT(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-610)

<a id="sym-1989671"></a>

## base::ImportantFileWriterCleaner::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer_cleaner.h, строка 142 · prototype

```
bool started_ base::ImportantFileWriterCleaner::GUARDED_BY_CONTEXT(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-610)

<a id="sym-1989672"></a>

## base::ImportantFileWriterCleaner::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer_cleaner.h, строка 143 · prototype

```
bool running_ base::ImportantFileWriterCleaner::GUARDED_BY_CONTEXT(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-610)

<a id="sym-1989673"></a>

## base::ImportantFileWriterCleaner::SEQUENCE_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/files/important_file_writer_cleaner.h, строка 145 · prototype

```
base::ImportantFileWriterCleaner::SEQUENCE_CHECKER(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1776)

<a id="sym-1989674"></a>

## base::MemoryMappedFile::MemoryMappedFile

Source/ThirdParty/WebRTC/5414/Include/base/files/memory_mapped_file.h, строка 60 · prototype

```
base::MemoryMappedFile::MemoryMappedFile()
```

Комментарий исходника

```
The default constructor sets all members to invalid/null values.
```

<a id="sym-1989675"></a>

## base::MemoryMappedFile::MemoryMappedFile

Source/ThirdParty/WebRTC/5414/Include/base/files/memory_mapped_file.h, строка 61 · prototype

```
base::MemoryMappedFile::MemoryMappedFile(const MemoryMappedFile &)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989676"></a>

## base::MemoryMappedFile::operator =

Source/ThirdParty/WebRTC/5414/Include/base/files/memory_mapped_file.h, строка 62 · prototype

```
MemoryMappedFile & base::MemoryMappedFile::operator =(const MemoryMappedFile &)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989677"></a>

## base::MemoryMappedFile::~MemoryMappedFile

Source/ThirdParty/WebRTC/5414/Include/base/files/memory_mapped_file.h, строка 63 · prototype

```
base::MemoryMappedFile::~MemoryMappedFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989678"></a>

## base::MemoryMappedFile::Region::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/files/memory_mapped_file.h, строка 69 · prototype

```
bool base::MemoryMappedFile::Region::operator ==(const Region & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1989679"></a>

## base::MemoryMappedFile::Region::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/files/memory_mapped_file.h, строка 70 · prototype

```
bool base::MemoryMappedFile::Region::operator !=(const Region & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1989680"></a>

## base::MemoryMappedFile::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/files/memory_mapped_file.h, строка 84 · prototype

```
bool base::MemoryMappedFile::Initialize(const FilePath & file_name,Access access)
```

Комментарий исходника

```
Opens an existing file and maps it into memory. |access| can be read-only
or read/write but not read/write+extend. If this object already points
to a valid memory mapped file then this method will fail and return
false. If it cannot open the file, the file does not exist, or the
memory mapping fails, it will return false.
```

<a id="sym-1989681"></a>

## base::MemoryMappedFile::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/files/memory_mapped_file.h, строка 85 · function

```
bool base::MemoryMappedFile::Initialize(const FilePath & file_name)
```

Возвращает результат Initialize с аргументами file_name, READ_ONLY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–87

```
86 Возвращает Initialize(file_name, READ_ONLY)
```

<a id="sym-1989682"></a>

## base::MemoryMappedFile::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/files/memory_mapped_file.h, строка 94 · prototype

```
bool base::MemoryMappedFile::Initialize(File file,Access access)
```

Комментарий исходника

```
As above, but works with an already-opened file. |access| can be read-only
or read/write but not read/write+extend. MemoryMappedFile takes ownership
of |file| and closes it when done. |file| must have been opened with
permissions suitable for |access|. If the memory mapping fails, it will
return false.
```

<a id="sym-1989683"></a>

## base::MemoryMappedFile::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/files/memory_mapped_file.h, строка 95 · function

```
bool base::MemoryMappedFile::Initialize(File file)
```

AST · строки 95–97

```
96 Возвращает Initialize(std::move(file), READ_ONLY)
```

<a id="sym-1989684"></a>

## base::MemoryMappedFile::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/files/memory_mapped_file.h, строка 103 · prototype

```
bool base::MemoryMappedFile::Initialize(File file,const Region & region,Access access)
```

Комментарий исходника

```
As above, but works with a region of an already-opened file. |access|
must not be READ_CODE_IMAGE. If READ_WRITE_EXTEND is specified then
|region| provides the maximum size of the file. If the memory mapping
fails, it return false.
```

<a id="sym-1989685"></a>

## base::MemoryMappedFile::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/files/memory_mapped_file.h, строка 104 · function

```
bool base::MemoryMappedFile::Initialize(File file,const Region & region)
```

AST · строки 104–106

```
105 Возвращает Initialize(std::move(file), region, READ_ONLY)
```

<a id="sym-1989686"></a>

## base::MemoryMappedFile::data

Source/ThirdParty/WebRTC/5414/Include/base/files/memory_mapped_file.h, строка 108 · function

```
const uint8_t * base::MemoryMappedFile::data() const
```

AST · строки 108–108

```
108 Возвращает data_
```

<a id="sym-1989687"></a>

## base::MemoryMappedFile::data

Source/ThirdParty/WebRTC/5414/Include/base/files/memory_mapped_file.h, строка 109 · function

```
uint8_t * base::MemoryMappedFile::data()
```

AST · строки 109–109

```
109 Возвращает data_
```

<a id="sym-1989688"></a>

## base::MemoryMappedFile::length

Source/ThirdParty/WebRTC/5414/Include/base/files/memory_mapped_file.h, строка 110 · function

```
size_t base::MemoryMappedFile::length() const
```

AST · строки 110–110

```
110 Возвращает length_
```

<a id="sym-1989689"></a>

## base::MemoryMappedFile::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/files/memory_mapped_file.h, строка 113 · prototype

```
bool base::MemoryMappedFile::IsValid() const
```

Комментарий исходника

```
Is file_ a valid file handle that points to an open, memory mapped file?
```

<a id="sym-1989690"></a>

## base::MemoryMappedFile::CalculateVMAlignedBoundaries

Source/ThirdParty/WebRTC/5414/Include/base/files/memory_mapped_file.h, строка 122 · prototype

```
void base::MemoryMappedFile::CalculateVMAlignedBoundaries(int64_t start,size_t size,int64_t * aligned_start,size_t * aligned_size,int32_t * offset)
```

Комментарий исходника

```
Given the arbitrarily aligned memory region [start, size], returns the
boundaries of the region aligned to the granularity specified by the OS,
(a page on Linux, ~32k on Windows) as follows:
- |aligned_start| is page aligned and <= |start|.
- |aligned_size| is a multiple of the VM granularity and >= |size|.
- |offset| is the displacement of |start| w.r.t |aligned_start|.
```

<a id="sym-1989691"></a>

## base::MemoryMappedFile::MapImageToMemory

Source/ThirdParty/WebRTC/5414/Include/base/files/memory_mapped_file.h, строка 131 · prototype

```
bool base::MemoryMappedFile::MapImageToMemory(Access access)
```

Комментарий исходника

```
Maps the executable file to memory, set |data_| to that memory address.
Return true on success.
```

<a id="sym-1989692"></a>

## base::MemoryMappedFile::MapFileRegionToMemory

Source/ThirdParty/WebRTC/5414/Include/base/files/memory_mapped_file.h, строка 136 · prototype

```
bool base::MemoryMappedFile::MapFileRegionToMemory(const Region & region,Access access)
```

Комментарий исходника

```
Map the file to memory, set data_ to that memory address. Return true on
success, false on any kind of failure. This is a helper for Initialize().
```

<a id="sym-1989693"></a>

## base::MemoryMappedFile::CloseHandles

Source/ThirdParty/WebRTC/5414/Include/base/files/memory_mapped_file.h, строка 139 · prototype

```
void base::MemoryMappedFile::CloseHandles()
```

Комментарий исходника

```
Closes all open handles.
```

<a id="sym-1989694"></a>

## base::SafeBaseName::SafeBaseName

Source/ThirdParty/WebRTC/5414/Include/base/files/safe_base_name.h, строка 25 · prototype

```
base::SafeBaseName::SafeBaseName()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1989695"></a>

## base::SafeBaseName::Create

Source/ThirdParty/WebRTC/5414/Include/base/files/safe_base_name.h, строка 28 · prototype

```
absl::optional<SafeBaseName> base::SafeBaseName::Create(const FilePath &)
```

Комментарий исходника

```
Factory method that returns a valid SafeBaseName or absl::nullopt.
```

<a id="sym-1989696"></a>

## base::SafeBaseName::Create

Source/ThirdParty/WebRTC/5414/Include/base/files/safe_base_name.h, строка 31 · prototype

```
absl::optional<SafeBaseName> base::SafeBaseName::Create(FilePath::StringPieceType)
```

Комментарий исходника

```
Same as above, but takes a StringPieceType for convenience.
```

<a id="sym-1989697"></a>

## base::SafeBaseName::path

Source/ThirdParty/WebRTC/5414/Include/base/files/safe_base_name.h, строка 32 · function

```
const FilePath & base::SafeBaseName::path() const
```

Границы Ctags · строки 32–32

```
32 Возвращает path_
```

<a id="sym-1989698"></a>

## base::SafeBaseName::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/files/safe_base_name.h, строка 34 · prototype

```
bool base::SafeBaseName::operator ==(const SafeBaseName & that) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1989699"></a>

## base::SafeBaseName::SafeBaseName

Source/ThirdParty/WebRTC/5414/Include/base/files/safe_base_name.h, строка 38 · prototype

```
base::SafeBaseName::SafeBaseName(const FilePath &)
```

Комментарий исходника

```
Constructs a new SafeBaseName from the given FilePath.
```

<a id="sym-1989700"></a>

## base::internal::ScopedFDCloseTraits::InvalidValue

Source/ThirdParty/WebRTC/5414/Include/base/files/scoped_file.h, строка 23 · function

```
int base::internal::ScopedFDCloseTraits::InvalidValue()
```

AST · строки 23–23

```
23 Возвращает -1
```

<a id="sym-1989701"></a>

## base::internal::ScopedFDCloseTraits::Free

Source/ThirdParty/WebRTC/5414/Include/base/files/scoped_file.h, строка 24 · prototype

```
void base::internal::ScopedFDCloseTraits::Free(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989702"></a>

## base::internal::ScopedFDCloseTraits::Acquire

Source/ThirdParty/WebRTC/5414/Include/base/files/scoped_file.h, строка 25 · prototype

```
void base::internal::ScopedFDCloseTraits::Acquire(const ScopedGeneric<int,ScopedFDCloseTraits> &,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989703"></a>

## base::internal::ScopedFDCloseTraits::Release

Source/ThirdParty/WebRTC/5414/Include/base/files/scoped_file.h, строка 26 · prototype

```
void base::internal::ScopedFDCloseTraits::Release(const ScopedGeneric<int,ScopedFDCloseTraits> &,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989704"></a>

## base::internal::ScopedFILECloser::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/files/scoped_file.h, строка 49 · function

```
void base::internal::ScopedFILECloser::operator ()(FILE * x) const
```

AST · строки 49–52

```
50 Если (x)
51   Вызывает fclose(x)
```

<a id="sym-1989705"></a>

## base::subtle::EnableFDOwnershipEnforcement

Source/ThirdParty/WebRTC/5414/Include/base/files/scoped_file.h, строка 64 · prototype

```
void BASE_EXPORT base::subtle::EnableFDOwnershipEnforcement(bool enabled)
```

Комментарий исходника

```
Enables or disables enforcement of FD ownership as tracked by ScopedFD
objects. Enforcement is disabled by default since it proves unwieldy in some
test environments, but tracking is always done. It's best to enable this as
early as possible in a process's lifetime.
```

<a id="sym-1989706"></a>

## base::subtle::ResetFDOwnership

Source/ThirdParty/WebRTC/5414/Include/base/files/scoped_file.h, строка 82 · prototype

```
void BASE_EXPORT base::subtle::ResetFDOwnership()
```

Комментарий исходника

```
Resets ownership state of all FDs. The only permissible use of this API is
in a forked child process between the fork() and a subsequent exec() call.

For one issue, it is common to mass-close most open FDs before calling
exec(), to avoid leaking FDs into the new executable's environment. For
processes which have enabled FD ownership enforcement, this reset operation
is necessary before performing such closures.

Furthermore, fork()+exec() may be used in a multithreaded context, and
because fork() is not atomic, the FD ownership state in the child process may
be inconsistent with the actual set of opened file descriptors once fork()
returns in the child process.

It is therefore especially important to call this ASAP after fork() in the
child process if any FD manipulation will be done prior to the subsequent
exec call.
```

<a id="sym-1989707"></a>

## base::IsFDOwned

Source/ThirdParty/WebRTC/5414/Include/base/files/scoped_file.h, строка 110 · prototype

```
bool BASE_EXPORT base::IsFDOwned(int fd)
```

Комментарий исходника

```
Queries the ownership status of an FD, i.e. whether it is currently owned by
a ScopedFD in the calling process.
```

<a id="sym-1989708"></a>

## base::ScopedTempDir::ScopedTempDir

Source/ThirdParty/WebRTC/5414/Include/base/files/scoped_temp_dir.h, строка 28 · prototype

```
base::ScopedTempDir::ScopedTempDir()
```

Комментарий исходника

```
No directory is owned/created initially.
```

<a id="sym-1989709"></a>

## base::ScopedTempDir::ScopedTempDir

Source/ThirdParty/WebRTC/5414/Include/base/files/scoped_temp_dir.h, строка 30 · prototype

```
base::ScopedTempDir::ScopedTempDir(ScopedTempDir &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989710"></a>

## base::ScopedTempDir::operator =

Source/ThirdParty/WebRTC/5414/Include/base/files/scoped_temp_dir.h, строка 31 · prototype

```
ScopedTempDir & base::ScopedTempDir::operator =(ScopedTempDir &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989711"></a>

## base::ScopedTempDir::~ScopedTempDir

Source/ThirdParty/WebRTC/5414/Include/base/files/scoped_temp_dir.h, строка 34 · prototype

```
base::ScopedTempDir::~ScopedTempDir()
```

Комментарий исходника

```
Recursively delete path.
```

<a id="sym-1989712"></a>

## base::ScopedTempDir::CreateUniqueTempDir

Source/ThirdParty/WebRTC/5414/Include/base/files/scoped_temp_dir.h, строка 38 · prototype

```
bool base::ScopedTempDir::CreateUniqueTempDir()
```

Комментарий исходника

```
Creates a unique directory in TempPath, and takes ownership of it.
See file_util::CreateNewTemporaryDirectory.
```

<a id="sym-1989713"></a>

## base::ScopedTempDir::CreateUniqueTempDirUnderPath

Source/ThirdParty/WebRTC/5414/Include/base/files/scoped_temp_dir.h, строка 41 · prototype

```
bool base::ScopedTempDir::CreateUniqueTempDirUnderPath(const FilePath & path)
```

Комментарий исходника

```
Creates a unique directory under a given path, and takes ownership of it.
```

<a id="sym-1989714"></a>

## base::ScopedTempDir::Set

Source/ThirdParty/WebRTC/5414/Include/base/files/scoped_temp_dir.h, строка 45 · prototype

```
bool base::ScopedTempDir::Set(const FilePath & path)
```

Комментарий исходника

```
Takes ownership of directory at |path|, creating it if necessary.
Don't call multiple times unless Take() has been called first.
```

<a id="sym-1989715"></a>

## base::ScopedTempDir::Delete

Source/ThirdParty/WebRTC/5414/Include/base/files/scoped_temp_dir.h, строка 48 · prototype

```
bool base::ScopedTempDir::Delete()
```

Комментарий исходника

```
Deletes the temporary directory wrapped by this object.
```

<a id="sym-1989716"></a>

## base::ScopedTempDir::Take

Source/ThirdParty/WebRTC/5414/Include/base/files/scoped_temp_dir.h, строка 52 · prototype

```
FilePath base::ScopedTempDir::Take()
```

Комментарий исходника

```
Caller takes ownership of the temporary directory so it won't be destroyed
when this object goes out of scope.
```

<a id="sym-1989717"></a>

## base::ScopedTempDir::GetPath

Source/ThirdParty/WebRTC/5414/Include/base/files/scoped_temp_dir.h, строка 56 · prototype

```
const FilePath & base::ScopedTempDir::GetPath() const
```

Комментарий исходника

```
Returns the path to the created directory. Call one of the
CreateUniqueTempDir* methods before getting the path.
```

<a id="sym-1989718"></a>

## base::ScopedTempDir::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/files/scoped_temp_dir.h, строка 59 · prototype

```
bool base::ScopedTempDir::IsValid() const
```

Комментарий исходника

```
Returns true if path_ is non-empty and exists.
```

<a id="sym-1989719"></a>

## base::ScopedTempDir::GetTempDirPrefix

Source/ThirdParty/WebRTC/5414/Include/base/files/scoped_temp_dir.h, строка 63 · prototype

```
const FilePath::CharType * base::ScopedTempDir::GetTempDirPrefix()
```

Комментарий исходника

```
Returns the prefix used for temp directory names generated by
ScopedTempDirs.
```

<a id="sym-1989720"></a>

## base::GetDefaultJob

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/default_job.h, строка 18 · prototype

```
BASE_EXPORT zx::unowned_job base::GetDefaultJob()
```

Комментарий исходника

```
Gets and sets the job object used for creating new child processes,
and looking them up by their process IDs.
zx::job::default_job() will be returned if no job is explicitly set here.
Only valid handles may be passed to SetDefaultJob().
```

<a id="sym-1989721"></a>

## base::SetDefaultJob

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/default_job.h, строка 19 · prototype

```
BASE_EXPORT void base::SetDefaultJob(zx::job job)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989722"></a>

## base::ScopedDefaultJobForTest::ScopedDefaultJobForTest

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/default_job.h, строка 26 · prototype

```
base::ScopedDefaultJobForTest::ScopedDefaultJobForTest(zx::job new_default_job)
```

Вхождение вызова · строки 26–26

```
26 В теле другой функции вызывается ScopedDefaultJobForTest(zx::job new_default_job). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1989723"></a>

## base::ScopedDefaultJobForTest::ScopedDefaultJobForTest

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/default_job.h, строка 28 · prototype

```
base::ScopedDefaultJobForTest::ScopedDefaultJobForTest(const ScopedDefaultJobForTest &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989724"></a>

## base::ScopedDefaultJobForTest::operator =

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/default_job.h, строка 29 · prototype

```
ScopedDefaultJobForTest & base::ScopedDefaultJobForTest::operator =(const ScopedDefaultJobForTest &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989725"></a>

## base::ScopedDefaultJobForTest::~ScopedDefaultJobForTest

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/default_job.h, строка 31 · prototype

```
base::ScopedDefaultJobForTest::~ScopedDefaultJobForTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989726"></a>

## base::OpenDirectoryHandle

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/file_utils.h, строка 29 · prototype

```
BASE_EXPORT fidl::InterfaceHandle<::fuchsia::io::Directory> base::OpenDirectoryHandle(const base::FilePath & path)
```

Комментарий исходника

```
Returns a read-only fuchsia.io.Directory for the specified |path|, or an
invalid InterfaceHandle if the path doesn't exist or it's not a directory.
```

<a id="sym-1989727"></a>

## base::OpenWritableDirectoryHandle

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/file_utils.h, строка 35 · prototype

```
BASE_EXPORT fidl::InterfaceHandle<::fuchsia::io::Directory> base::OpenWritableDirectoryHandle(const base::FilePath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989728"></a>

## base::FilteredServiceDirectory::FilteredServiceDirectory

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/filtered_service_directory.h, строка 26 · prototype

```
base::FilteredServiceDirectory::FilteredServiceDirectory(std::shared_ptr<sys::ServiceDirectory> directory)
```

Комментарий исходника

```
Creates a directory that proxies requests to the specified service
|directory|.
```

<a id="sym-1989729"></a>

## base::FilteredServiceDirectory::FilteredServiceDirectory

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/filtered_service_directory.h, строка 29 · prototype

```
base::FilteredServiceDirectory::FilteredServiceDirectory(const FilteredServiceDirectory &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989730"></a>

## base::FilteredServiceDirectory::operator =

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/filtered_service_directory.h, строка 30 · prototype

```
FilteredServiceDirectory & base::FilteredServiceDirectory::operator =(const FilteredServiceDirectory &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989731"></a>

## base::FilteredServiceDirectory::~FilteredServiceDirectory

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/filtered_service_directory.h, строка 32 · prototype

```
base::FilteredServiceDirectory::~FilteredServiceDirectory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989732"></a>

## base::FilteredServiceDirectory::AddService

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/filtered_service_directory.h, строка 37 · prototype

```
zx_status_t base::FilteredServiceDirectory::AddService(StringPiece service_name)
```

Комментарий исходника

```
Adds the specified service to the list of allowed services.
Returns a status other than ZX_OK if the service cannot be added, e.g.
because it is already in the list of allowed services.
```

<a id="sym-1989733"></a>

## base::FilteredServiceDirectory::ConnectClient

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/filtered_service_directory.h, строка 41 · prototype

```
zx_status_t base::FilteredServiceDirectory::ConnectClient(fidl::InterfaceRequest<::fuchsia::io::Directory> dir_request)
```

Комментарий исходника

```
Connects a directory client. The directory can be passed to a sandboxed
process to be used for /svc namespace.
```

<a id="sym-1989734"></a>

## base::FilteredServiceDirectory::outgoing_directory

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/filtered_service_directory.h, строка 46 · function

```
sys::OutgoingDirectory * base::FilteredServiceDirectory::outgoing_directory()
```

Применяет унарный оператор & к outgoing_directory_ и возвращает результат.

AST · строки 46–46

```
46 Возвращает &outgoing_directory_
```

<a id="sym-1989735"></a>

## logging::ZxLogMessage::ZxLogMessage

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/fuchsia_logging.h, строка 24 · prototype

```
logging::ZxLogMessage::ZxLogMessage(const char * file_path,int line,LogSeverity severity,zx_status_t zx_status)
```

Вхождение вызова · строки 24–27

```
24 В теле другой функции вызывается ZxLogMessage(const char* file_path, int line, LogSeverity severity, zx_status_t zx_status). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1989736"></a>

## logging::ZxLogMessage::ZxLogMessage

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/fuchsia_logging.h, строка 29 · prototype

```
logging::ZxLogMessage::ZxLogMessage(const ZxLogMessage &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989737"></a>

## logging::ZxLogMessage::operator =

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/fuchsia_logging.h, строка 30 · prototype

```
ZxLogMessage & logging::ZxLogMessage::operator =(const ZxLogMessage &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989738"></a>

## base::LogFidlErrorAndExitProcess

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/fuchsia_logging.h, строка 79 · prototype

```
BASE_EXPORT fit::function<void (zx_status_t)> base::LogFidlErrorAndExitProcess(const Location & from_here,StringPiece protocol_name)
```

Комментарий исходника

```
Returns a function suitable for use as error-handler for a FIDL binding or
helper (e.g. ScenicSession) required by the process to function. Typically
it is unhelpful to simply crash on such failures, so the returned handler
will instead log an ERROR and exit the process.
The Location and protocol name string must be kept valid by the caller, for
as long as the returned fit::function<> remains live.
```

<a id="sym-1989739"></a>

## base::FuchsiaIntlProfileWatcher::FuchsiaIntlProfileWatcher

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/intl_profile_watcher.h, строка 26 · prototype

```
base::FuchsiaIntlProfileWatcher::FuchsiaIntlProfileWatcher(ProfileChangeCallback on_profile_changed)
```

Комментарий исходника

```
|on_profile_changed| will be called each time the profile may have changed.
```

<a id="sym-1989740"></a>

## base::FuchsiaIntlProfileWatcher::FuchsiaIntlProfileWatcher

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/intl_profile_watcher.h, строка 28 · prototype

```
base::FuchsiaIntlProfileWatcher::FuchsiaIntlProfileWatcher(const FuchsiaIntlProfileWatcher &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989741"></a>

## base::FuchsiaIntlProfileWatcher::operator =

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/intl_profile_watcher.h, строка 29 · prototype

```
FuchsiaIntlProfileWatcher & base::FuchsiaIntlProfileWatcher::operator =(const FuchsiaIntlProfileWatcher &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989742"></a>

## base::FuchsiaIntlProfileWatcher::~FuchsiaIntlProfileWatcher

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/intl_profile_watcher.h, строка 31 · prototype

```
base::FuchsiaIntlProfileWatcher::~FuchsiaIntlProfileWatcher()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989743"></a>

## base::FuchsiaIntlProfileWatcher::GetPrimaryTimeZoneIdFromProfile

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/intl_profile_watcher.h, строка 35 · prototype

```
std::string base::FuchsiaIntlProfileWatcher::GetPrimaryTimeZoneIdFromProfile(const::fuchsia::intl::Profile & profile)
```

Комментарий исходника

```
Returns the ID of the primary time zone in |profile|.
Returns an empty string if the ID cannot be obtained.
```

<a id="sym-1989744"></a>

## base::FuchsiaIntlProfileWatcher::GetPrimaryTimeZoneIdForIcuInitialization

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/intl_profile_watcher.h, строка 42 · prototype

```
std::string base::FuchsiaIntlProfileWatcher::GetPrimaryTimeZoneIdForIcuInitialization()
```

Комментарий исходника

```
Returns the ID of the primary time zone for the system.
Returns the empty string if the ID cannot be obtained.
This is a synchronous blocking call to the system service and should only
be used for ICU initialization.
```

<a id="sym-1989745"></a>

## base::FuchsiaIntlProfileWatcher::GetPrimaryLocaleIdFromProfile

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/intl_profile_watcher.h, строка 46 · prototype

```
std::string base::FuchsiaIntlProfileWatcher::GetPrimaryLocaleIdFromProfile(const::fuchsia::intl::Profile & profile)
```

Комментарий исходника

```
Returns the ID of the primary locale preference in |profile|.
Returns an empty string if the ID cannot be obtained.
```

<a id="sym-1989746"></a>

## base::FuchsiaIntlProfileWatcher::GetPrimaryLocaleIdForInitialization

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/intl_profile_watcher.h, строка 53 · prototype

```
std::string base::FuchsiaIntlProfileWatcher::GetPrimaryLocaleIdForInitialization()
```

Комментарий исходника

```
Returns the ID of the primary locale preference for the system.
Returns an empty string if the ID cannot be obtained.
This is a synchronous blocking call to the system service, and should only
be used for first value initialization.
```

<a id="sym-1989747"></a>

## base::FuchsiaIntlProfileWatcher::FuchsiaIntlProfileWatcher

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/intl_profile_watcher.h, строка 59 · prototype

```
base::FuchsiaIntlProfileWatcher::FuchsiaIntlProfileWatcher(::fuchsia::intl::PropertyProviderPtr property_provider,ProfileChangeCallback on_profile_changed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989748"></a>

## base::FuchsiaIntlProfileWatcher::GetProfileFromPropertyProvider

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/intl_profile_watcher.h, строка 63 · prototype

```
::fuchsia::intl::Profile base::FuchsiaIntlProfileWatcher::GetProfileFromPropertyProvider(::fuchsia::intl::PropertyProviderSyncPtr property_provider)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989749"></a>

## base::FuchsiaIntlProfileWatcher::GetCurrentProfileSync

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/intl_profile_watcher.h, строка 66 · prototype

```
::fuchsia::intl::Profile base::FuchsiaIntlProfileWatcher::GetCurrentProfileSync()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989750"></a>

## base::GetKoid

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/koid.h, строка 18 · prototype

```
BASE_EXPORT absl::optional<zx_koid_t> base::GetKoid(const zx::object_base & handle)
```

Комментарий исходника

```
Returns the Kernel Object IDentifier for the object referred to by |handle|,
if it is valid.
```

<a id="sym-1989751"></a>

## base::GetRelatedKoid

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/koid.h, строка 22 · prototype

```
BASE_EXPORT absl::optional<zx_koid_t> base::GetRelatedKoid(const zx::object_base & handle)
```

Комментарий исходника

```
Returns the Kernel Object IDentifier for the peer of the paired object (i.e.
a channel, socket, eventpair, etc) referred to by |handle|.
```

<a id="sym-1989752"></a>

## base::ReadUTF8FromVMOAsUTF16

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/mem_buffer_util.h, строка 20 · prototype

```
BASE_EXPORT absl::optional<std::u16string> base::ReadUTF8FromVMOAsUTF16(const fuchsia::mem::Buffer & buffer)
```

Комментарий исходника

```
Returns the contents of `buffer` (which must be a valid UTF-8 string), or
null in case of a conversion error.
```

<a id="sym-1989753"></a>

## base::VmoFromString

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/mem_buffer_util.h, строка 26 · prototype

```
BASE_EXPORT zx::vmo base::VmoFromString(StringPiece data,StringPiece name)
```

Комментарий исходника

```
Creates a Fuchsia VMO from `data`. The size of the resulting virtual memory
object will be set to the size of the string, and it will be given the name
`name`.
```

<a id="sym-1989754"></a>

## base::MemBufferFromString

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/mem_buffer_util.h, строка 32 · prototype

```
BASE_EXPORT fuchsia::mem::Buffer base::MemBufferFromString(StringPiece data,StringPiece name)
```

Комментарий исходника

```
Creates a Fuchsia memory buffer from `data`. The resulting virtual memory
object will be given the name `name`.
`fuchsia::mem::Buffer` is deprecated: for new interfaces, prefer using
a VMO object directly (see `VmoFromString`).
```

<a id="sym-1989755"></a>

## base::MemBufferFromString16

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/mem_buffer_util.h, строка 37 · prototype

```
BASE_EXPORT fuchsia::mem::Buffer base::MemBufferFromString16(StringPiece16 data,StringPiece name)
```

Комментарий исходника

```
Creates a Fuchsia memory buffer from the UTF-16 string `data`. The resulting
virtual memory object will be given the name `name`.
```

<a id="sym-1989756"></a>

## base::StringFromVmo

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/mem_buffer_util.h, строка 41 · prototype

```
BASE_EXPORT absl::optional<std::string> base::StringFromVmo(const zx::vmo & vmo)
```

Комментарий исходника

```
Returns the contents of `data`, or null if the read operation fails.
```

<a id="sym-1989757"></a>

## base::StringFromMemBuffer

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/mem_buffer_util.h, строка 46 · prototype

```
BASE_EXPORT absl::optional<std::string> base::StringFromMemBuffer(const fuchsia::mem::Buffer & buffer)
```

Комментарий исходника

```
Returns the contents of `buffer`, or null if the read operation fails.
`fuchsia::mem::Buffer` is deprecated: for new interfaces, prefer using
a VMO object directly (see `StringFromVmo`).
```

<a id="sym-1989758"></a>

## base::StringFromMemData

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/mem_buffer_util.h, строка 50 · prototype

```
BASE_EXPORT absl::optional<std::string> base::StringFromMemData(const fuchsia::mem::Data & data)
```

Комментарий исходника

```
Returns the contents of `data`, or null if the read operation fails.
```

<a id="sym-1989759"></a>

## base::MemBufferFromFile

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/mem_buffer_util.h, строка 55 · prototype

```
BASE_EXPORT fuchsia::mem::Buffer base::MemBufferFromFile(File file)
```

Комментарий исходника

```
Creates a memory-mapped, read-only Buffer with the contents of `file`. Will
return an empty Buffer if the file could not be opened.
```

<a id="sym-1989760"></a>

## base::CloneBuffer

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/mem_buffer_util.h, строка 59 · prototype

```
BASE_EXPORT fuchsia::mem::Buffer base::CloneBuffer(const fuchsia::mem::Buffer & buffer,StringPiece name)
```

Комментарий исходника

```
Creates a non-resizeable, copy-on-write shared memory clone of `buffer`. The
resulting virtual memory object will be given the name `name`.
```

<a id="sym-1989761"></a>

## base::ComponentContextForProcess

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/process_context.h, строка 19 · prototype

```
BASE_EXPORT sys::ComponentContext * base::ComponentContextForProcess()
```

Комментарий исходника

```
Returns default sys::ComponentContext for the current process.
```

<a id="sym-1989762"></a>

## base::ReplaceComponentContextForProcessForTest

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/process_context.h, строка 26 · prototype

```
BASE_EXPORT std::unique_ptr<sys::ComponentContext> base::ReplaceComponentContextForProcessForTest(std::unique_ptr<sys::ComponentContext> context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989763"></a>

## base::ProcessLifecycle::ProcessLifecycle

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/process_lifecycle.h, строка 26 · prototype

```
base::ProcessLifecycle::ProcessLifecycle(base::OnceClosure on_stop)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989764"></a>

## base::ProcessLifecycle::ProcessLifecycle

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/process_lifecycle.h, строка 29 · prototype

```
base::ProcessLifecycle::ProcessLifecycle(const ProcessLifecycle &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989765"></a>

## base::ProcessLifecycle::operator =

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/process_lifecycle.h, строка 30 · prototype

```
ProcessLifecycle & base::ProcessLifecycle::operator =(const ProcessLifecycle &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989766"></a>

## base::ProcessLifecycle::Stop

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/process_lifecycle.h, строка 33 · prototype

```
void base::ProcessLifecycle::Stop()
```

Комментарий исходника

```
fuchsia::process::lifecycle::Lifecycle implementation.
```

<a id="sym-1989767"></a>

## base::ScopedFxLogger::ScopedFxLogger

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_fx_logger.h, строка 26 · prototype

```
base::ScopedFxLogger::ScopedFxLogger()
```

Вхождение вызова · строки 26–26

```
26 В теле другой функции вызывается ScopedFxLogger(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1989768"></a>

## base::ScopedFxLogger::~ScopedFxLogger

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_fx_logger.h, строка 27 · prototype

```
base::ScopedFxLogger::~ScopedFxLogger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989769"></a>

## base::ScopedFxLogger::ScopedFxLogger

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_fx_logger.h, строка 29 · prototype

```
base::ScopedFxLogger::ScopedFxLogger(ScopedFxLogger && other)
```

Вхождение вызова · строки 29–29

```
29 В теле другой функции вызывается ScopedFxLogger(ScopedFxLogger&& other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1989770"></a>

## base::ScopedFxLogger::operator =

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_fx_logger.h, строка 30 · prototype

```
ScopedFxLogger & base::ScopedFxLogger::operator =(ScopedFxLogger && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989771"></a>

## base::ScopedFxLogger::CreateForProcess

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_fx_logger.h, строка 36 · prototype

```
ScopedFxLogger base::ScopedFxLogger::CreateForProcess(std::vector<base::StringPiece> tags={})
```

Комментарий исходника

```
Returns an instance connected to the process' incoming LogSink service.
The returned instance has a single tag attributing the calling process in
some way (e.g. by Component or process name).
Additional tags may optionally be specified via |tags|.
```

<a id="sym-1989772"></a>

## base::ScopedFxLogger::CreateFromLogSink

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_fx_logger.h, строка 40 · prototype

```
ScopedFxLogger base::ScopedFxLogger::CreateFromLogSink(fuchsia::logger::LogSinkHandle,std::vector<base::StringPiece> tags={})
```

Комментарий исходника

```
Returns an instance connected to the specified LogSink.
```

<a id="sym-1989773"></a>

## base::ScopedFxLogger::LogMessage

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_fx_logger.h, строка 44 · prototype

```
void base::ScopedFxLogger::LogMessage(base::StringPiece file,uint32_t line_number,base::StringPiece msg,FuchsiaLogSeverity severity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989774"></a>

## base::ScopedFxLogger::is_valid

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_fx_logger.h, строка 49 · function

```
bool base::ScopedFxLogger::is_valid() const
```

Возвращает результат socket_.is_valid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает socket_.is_valid()
```

<a id="sym-1989775"></a>

## base::ScopedFxLogger::ScopedFxLogger

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_fx_logger.h, строка 52 · prototype

```
base::ScopedFxLogger::ScopedFxLogger(std::vector<base::StringPiece> tags,zx::socket socket)
```

Вхождение вызова · строки 52–52

```
52 В теле другой функции вызывается ScopedFxLogger(std::vector<base::StringPiece> tags, zx::socket socket). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1989776"></a>

## base::ScopedServiceBinding::ScopedServiceBinding

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_service_binding.h, строка 35 · function

```
base::ScopedServiceBinding::ScopedServiceBinding(sys::OutgoingDirectory * outgoing_directory,Interface * impl,base::StringPiece name=Interface::Name_)
```

AST · строки 35–37

```
37 Инициализирует — : publisher_(outgoing_directory, bindings_.GetHandler(impl), name)
37 Пустое тело функции.
```

<a id="sym-1989777"></a>

## base::ScopedServiceBinding::ScopedServiceBinding

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_service_binding.h, строка 41 · function

```
base::ScopedServiceBinding::ScopedServiceBinding(vfs::PseudoDir * pseudo_dir,Interface * impl,base::StringPiece name=Interface::Name_)
```

AST · строки 41–43

```
43 Инициализирует — : publisher_(pseudo_dir, bindings_.GetHandler(impl), name)
43 Пустое тело функции.
```

<a id="sym-1989778"></a>

## base::ScopedServiceBinding::ScopedServiceBinding

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_service_binding.h, строка 45 · prototype

```
base::ScopedServiceBinding::ScopedServiceBinding(const ScopedServiceBinding &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989779"></a>

## base::ScopedServiceBinding::operator =

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_service_binding.h, строка 46 · prototype

```
ScopedServiceBinding & base::ScopedServiceBinding::operator =(const ScopedServiceBinding &)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989780"></a>

## base::ScopedServiceBinding::~ScopedServiceBinding

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_service_binding.h, строка 48 · prototype

```
base::ScopedServiceBinding::~ScopedServiceBinding()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1989781"></a>

## base::ScopedServiceBinding::SetOnLastClientCallback

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_service_binding.h, строка 52 · function

```
void base::ScopedServiceBinding::SetOnLastClientCallback(base::RepeatingClosure on_last_client_callback)
```

AST · строки 52–55

```
53 Вызывает bindings_.set_empty_set_handler( [callback = std::move(on_last_client_callback)] { callback.Run(); })
```

<a id="sym-1989782"></a>

## base::ScopedServiceBinding::SetOnLastClientCallback::__anonde27f81f0102

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_service_binding.h, строка 54 · function

```
base::ScopedServiceBinding::SetOnLastClientCallback::__anonde27f81f0102
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — [callback = std::move(on_last_client_callback)]
54 Вызывает callback.Run()
```

<a id="sym-1989783"></a>

## base::ScopedServiceBinding::has_clients

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_service_binding.h, строка 57 · function

```
bool base::ScopedServiceBinding::has_clients() const
```

AST · строки 57–57

```
57 Возвращает bindings_.size() != 0
```

<a id="sym-1989784"></a>

## base::ScopedSingleClientServiceBinding::ScopedSingleClientServiceBinding

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_service_binding.h, строка 78 · function

```
base::ScopedSingleClientServiceBinding::ScopedSingleClientServiceBinding(sys::OutgoingDirectory * outgoing_directory,Interface * impl,base::StringPiece name=Interface::Name_)
```

AST · строки 78–88

```
81 Инициализирует — : binding_(impl)
82 Вызывает publisher_.emplace( outgoing_directory, fit::bind_member(this, &ScopedSingleClientServiceBinding::BindClient), name)
86 Вызывает binding_.set_error_handler(fit::bind_member( this, &ScopedSingleClientServiceBinding::OnBindingEmpty))
```

<a id="sym-1989785"></a>

## base::ScopedSingleClientServiceBinding::ScopedSingleClientServiceBinding

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_service_binding.h, строка 90 · prototype

```
base::ScopedSingleClientServiceBinding::ScopedSingleClientServiceBinding(const ScopedSingleClientServiceBinding &)
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989786"></a>

## base::ScopedSingleClientServiceBinding::operator =

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_service_binding.h, строка 92 · prototype

```
ScopedSingleClientServiceBinding & base::ScopedSingleClientServiceBinding::operator =(const ScopedSingleClientServiceBinding &)
```

Явное объявление · строки 92–92

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989787"></a>

## base::ScopedSingleClientServiceBinding::~ScopedSingleClientServiceBinding

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_service_binding.h, строка 95 · prototype

```
base::ScopedSingleClientServiceBinding::~ScopedSingleClientServiceBinding()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1989788"></a>

## base::ScopedSingleClientServiceBinding::events

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_service_binding.h, строка 97 · function

```
Interface::EventSender_ & base::ScopedSingleClientServiceBinding::events()
```

Возвращает результат binding_.events без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 97–97

```
97 Возвращает binding_.events()
```

<a id="sym-1989789"></a>

## base::ScopedSingleClientServiceBinding::SetOnLastClientCallback

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_service_binding.h, строка 102 · function

```
void base::ScopedSingleClientServiceBinding::SetOnLastClientCallback(base::OnceClosure on_last_client_callback)
```

AST · строки 102–104

```
103 Записывает в on_last_client_callback_ значение std::move(on_last_client_callback)
```

<a id="sym-1989790"></a>

## base::ScopedSingleClientServiceBinding::has_clients

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_service_binding.h, строка 106 · function

```
bool base::ScopedSingleClientServiceBinding::has_clients() const
```

Возвращает результат binding_.is_bound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает binding_.is_bound()
```

<a id="sym-1989791"></a>

## base::ScopedSingleClientServiceBinding::BindClient

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_service_binding.h, строка 109 · function

```
void base::ScopedSingleClientServiceBinding::BindClient(fidl::InterfaceRequest<Interface> request)
```

AST · строки 109–118

```
110 Если (Policy == ScopedServiceBindingPolicy::kPreferExisting && binding_.is_bound())
112   Завершает вызов без значения
114 Вызывает binding_.Bind(std::move(request))
115 Если (Policy == ScopedServiceBindingPolicy::kConnectOnce)
116   Вызывает publisher_.reset()
```

<a id="sym-1989792"></a>

## base::ScopedSingleClientServiceBinding::OnBindingEmpty

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_service_binding.h, строка 120 · function

```
void base::ScopedSingleClientServiceBinding::OnBindingEmpty(zx_status_t status)
```

AST · строки 120–124

```
121 Если (on_last_client_callback_)
122   Вызывает std::move(on_last_client_callback_).Run()
```

<a id="sym-1989793"></a>

## base::ScopedServicePublisher::ScopedServicePublisher

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_service_publisher.h, строка 30 · function

```
base::ScopedServicePublisher::ScopedServicePublisher(sys::OutgoingDirectory * outgoing_directory,fidl::InterfaceRequestHandler<Interface> handler,base::StringPiece name=Interface::Name_)
```

AST · строки 30–34

```
33 Инициализирует — : ScopedServicePublisher(outgoing_directory->GetOrCreateDirectory("svc"), std::move(handler), name)
34 Пустое тело функции.
```

<a id="sym-1989794"></a>

## base::ScopedServicePublisher::ScopedServicePublisher

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_service_publisher.h, строка 38 · function

```
base::ScopedServicePublisher::ScopedServicePublisher(vfs::PseudoDir * pseudo_dir,fidl::InterfaceRequestHandler<Interface> handler,base::StringPiece name=Interface::Name_)
```

AST · строки 38–45

```
41 Инициализирует — : pseudo_dir_(pseudo_dir), name_(name)
42 Объявляет — zx_status_t status = pseudo_dir_->AddEntry( name_, std::make_unique<vfs::Service>(std::move(handler)));
44 Операция — ZX_DCHECK(status == ZX_OK, status) << "vfs::PseudoDir::AddEntry"
```

<a id="sym-1989795"></a>

## base::ScopedServicePublisher::ScopedServicePublisher

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_service_publisher.h, строка 47 · prototype

```
base::ScopedServicePublisher::ScopedServicePublisher(const ScopedServicePublisher &)
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989796"></a>

## base::ScopedServicePublisher::operator =

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_service_publisher.h, строка 48 · prototype

```
ScopedServicePublisher & base::ScopedServicePublisher::operator =(const ScopedServicePublisher &)
```

Явное объявление · строки 48–48

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989797"></a>

## base::ScopedServicePublisher::~ScopedServicePublisher

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/scoped_service_publisher.h, строка 50 · function

```
base::ScopedServicePublisher::~ScopedServicePublisher()
```

Передаёт управление pseudo_dir_->RemoveEntry с аргументами name_. Сам вызов записан как отдельная инструкция.

AST · строки 50–50

```
50 Вызывает pseudo_dir_->RemoveEntry(name_)
```

<a id="sym-1989798"></a>

## base::ServiceDirectoryTestBase::ServiceDirectoryTestBase

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/service_directory_test_base.h, строка 24 · prototype

```
base::ServiceDirectoryTestBase::ServiceDirectoryTestBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989799"></a>

## base::ServiceDirectoryTestBase::ServiceDirectoryTestBase

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/service_directory_test_base.h, строка 26 · prototype

```
base::ServiceDirectoryTestBase::ServiceDirectoryTestBase(const ServiceDirectoryTestBase &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989800"></a>

## base::ServiceDirectoryTestBase::operator =

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/service_directory_test_base.h, строка 27 · prototype

```
ServiceDirectoryTestBase & base::ServiceDirectoryTestBase::operator =(const ServiceDirectoryTestBase &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989801"></a>

## base::ServiceDirectoryTestBase::VerifyTestInterface

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/service_directory_test_base.h, строка 31 · prototype

```
void base::ServiceDirectoryTestBase::VerifyTestInterface(fidl::InterfacePtr<testfidl::TestInterface> * stub,zx_status_t expected_error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989802"></a>

## base::ServiceProviderImpl::CreateForOutgoingDirectory

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/service_provider_impl.h, строка 35 · prototype

```
std::unique_ptr<ServiceProviderImpl> base::ServiceProviderImpl::CreateForOutgoingDirectory(sys::OutgoingDirectory * outgoing_directory)
```

Комментарий исходника

```
Constructor that creates ServiceProvider for public services in the
specified OutgoingDirectory.
```

<a id="sym-1989803"></a>

## base::ServiceProviderImpl::ServiceProviderImpl

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/service_provider_impl.h, строка 38 · prototype

```
base::ServiceProviderImpl::ServiceProviderImpl(fidl::InterfaceHandle<::fuchsia::io::Directory> service_directory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989804"></a>

## base::ServiceProviderImpl::ServiceProviderImpl

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/service_provider_impl.h, строка 41 · prototype

```
base::ServiceProviderImpl::ServiceProviderImpl(const ServiceProviderImpl &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989805"></a>

## base::ServiceProviderImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/service_provider_impl.h, строка 42 · prototype

```
ServiceProviderImpl & base::ServiceProviderImpl::operator =(const ServiceProviderImpl &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989806"></a>

## base::ServiceProviderImpl::AddBinding

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/service_provider_impl.h, строка 47 · prototype

```
void base::ServiceProviderImpl::AddBinding(fidl::InterfaceRequest<::fuchsia::sys::ServiceProvider> request)
```

Комментарий исходника

```
Binds a |request| from a new client to be serviced by this ServiceProvider.
```

<a id="sym-1989807"></a>

## base::ServiceProviderImpl::SetOnLastClientDisconnectedClosure

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/service_provider_impl.h, строка 51 · prototype

```
void base::ServiceProviderImpl::SetOnLastClientDisconnectedClosure(base::OnceClosure on_last_client_disconnected)
```

Комментарий исходника

```
Sets a Closure to be invoked when the last client disconnects.
```

<a id="sym-1989808"></a>

## base::ServiceProviderImpl::has_clients

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/service_provider_impl.h, строка 55 · function

```
bool base::ServiceProviderImpl::has_clients() const
```

AST · строки 55–55

```
55 Возвращает bindings_.size() != 0
```

<a id="sym-1989809"></a>

## base::ServiceProviderImpl::ConnectToService

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/service_provider_impl.h, строка 59 · prototype

```
void base::ServiceProviderImpl::ConnectToService(std::string service_name,zx::channel client_handle)
```

Комментарий исходника

```
fuchsia::sys::ServiceProvider implementation.
```

<a id="sym-1989810"></a>

## base::ServiceProviderImpl::OnBindingSetEmpty

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/service_provider_impl.h, строка 62 · prototype

```
void base::ServiceProviderImpl::OnBindingSetEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989811"></a>

## base::StartupContext::StartupContext

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/startup_context.h, строка 32 · prototype

```
base::StartupContext::StartupContext(::fuchsia::component::runner::ComponentStartInfo start_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989812"></a>

## base::StartupContext::~StartupContext

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/startup_context.h, строка 34 · prototype

```
base::StartupContext::~StartupContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989813"></a>

## base::StartupContext::StartupContext

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/startup_context.h, строка 38 · prototype

```
base::StartupContext::StartupContext(::fuchsia::sys::StartupInfo startup_info)
```

Комментарий исходника

```
TODO(https://crbug.com/1065707): Remove this overload once the CFv1
Runner implementations are removed.
```

<a id="sym-1989814"></a>

## base::StartupContext::StartupContext

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/startup_context.h, строка 40 · prototype

```
base::StartupContext::StartupContext(const StartupContext &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989815"></a>

## base::StartupContext::operator =

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/startup_context.h, строка 41 · prototype

```
StartupContext & base::StartupContext::operator =(const StartupContext &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989816"></a>

## base::StartupContext::component_context

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/startup_context.h, строка 44 · function

```
sys::ComponentContext * base::StartupContext::component_context() const
```

Возвращает результат component_context_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–46

```
45 Возвращает component_context_.get()
```

<a id="sym-1989817"></a>

## base::StartupContext::svc

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/startup_context.h, строка 49 · function

```
const sys::ServiceDirectory * base::StartupContext::svc() const
```

AST · строки 49–51

```
50 Возвращает component_context_->svc().get()
```

<a id="sym-1989818"></a>

## base::StartupContext::outgoing

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/startup_context.h, строка 52 · function

```
sys::OutgoingDirectory * base::StartupContext::outgoing() const
```

AST · строки 52–54

```
53 Возвращает component_context_->outgoing().get()
```

<a id="sym-1989819"></a>

## base::StartupContext::ServeOutgoingDirectory

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/startup_context.h, строка 59 · prototype

```
void base::StartupContext::ServeOutgoingDirectory()
```

Комментарий исходника

```
Starts serving outgoing directory in the |component_context()|. Can be
called at most once. All outgoing services should be published in
|component_context()->outgoing()| before calling this function.
```

<a id="sym-1989820"></a>

## base::StartupContext::has_outgoing_directory_request

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/startup_context.h, строка 61 · function

```
bool base::StartupContext::has_outgoing_directory_request()
```

Возвращает результат outgoing_directory_request_.is_valid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–63

```
62 Возвращает outgoing_directory_request_.is_valid()
```

<a id="sym-1989821"></a>

## base::FetchAndCacheSystemInfo

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/system_info.h, строка 22 · prototype

```
BASE_EXPORT void base::FetchAndCacheSystemInfo()
```

Комментарий исходника

```
Makes a blocking call to fetch the info from the system and caches it
before returning. Must be called in each process during the initialization
phase.
```

<a id="sym-1989822"></a>

## base::GetCachedBuildInfo

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/system_info.h, строка 25 · prototype

```
BASE_EXPORT const fuchsia::buildinfo::BuildInfo & base::GetCachedBuildInfo()
```

Комментарий исходника

```
Returns the cached build info.
```

<a id="sym-1989823"></a>

## base::GetProductInfo

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/system_info.h, строка 30 · prototype

```
BASE_EXPORT fuchsia::hwinfo::ProductInfo base::GetProductInfo()
```

Комментарий исходника

```
Synchronously fetches the system ProductInfo.
Returns empty ProductInfo if the required service is unavailable or returns
an error.
```

<a id="sym-1989824"></a>

## base::ClearCachedSystemInfoForTesting

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/system_info.h, строка 34 · prototype

```
BASE_EXPORT void base::ClearCachedSystemInfoForTesting()
```

Комментарий исходника

```
Resets the cached system info to empty so that
FetchAndCacheSystemInfo() can be called again in this process.
```

<a id="sym-1989825"></a>

## base::TestComponentContextForProcess::TestComponentContextForProcess

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_component_context_for_process.h, строка 80 · prototype

```
base::TestComponentContextForProcess::TestComponentContextForProcess(InitialState initial_state=InitialState::kEmpty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989826"></a>

## base::TestComponentContextForProcess::~TestComponentContextForProcess

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_component_context_for_process.h, строка 82 · prototype

```
base::TestComponentContextForProcess::~TestComponentContextForProcess()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989827"></a>

## base::TestComponentContextForProcess::TestComponentContextForProcess

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_component_context_for_process.h, строка 84 · prototype

```
base::TestComponentContextForProcess::TestComponentContextForProcess(const TestComponentContextForProcess &)
```

Явное объявление · строки 84–84

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989828"></a>

## base::TestComponentContextForProcess::operator =

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_component_context_for_process.h, строка 86 · prototype

```
TestComponentContextForProcess & base::TestComponentContextForProcess::operator =(const TestComponentContextForProcess &)
```

Явное объявление · строки 86–86

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989829"></a>

## base::TestComponentContextForProcess::additional_services

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_component_context_for_process.h, строка 91 · prototype

```
sys::OutgoingDirectory * base::TestComponentContextForProcess::additional_services()
```

Комментарий исходника

```
Returns an OutgoingDirectory into which additional services may be
published for use by the code-under test.
```

<a id="sym-1989830"></a>

## base::TestComponentContextForProcess::AddService

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_component_context_for_process.h, строка 95 · prototype

```
void base::TestComponentContextForProcess::AddService(const base::StringPiece service)
```

Комментарий исходника

```
Allows the specified service(s) from the original ComponentContext to be
exposed via the test default ComponentContext.
```

<a id="sym-1989831"></a>

## base::TestComponentContextForProcess::AddServices

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_component_context_for_process.h, строка 96 · prototype

```
void base::TestComponentContextForProcess::AddServices(base::span<const base::StringPiece> services)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989832"></a>

## base::TestComponentContextForProcess::published_services

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_component_context_for_process.h, строка 100 · function

```
sys::ServiceDirectory * base::TestComponentContextForProcess::published_services() const
```

Возвращает результат published_services_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–102

```
101 Возвращает published_services_.get()
```

<a id="sym-1989833"></a>

## base::TestComponentController::TestComponentController

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_component_controller.h, строка 18 · prototype

```
base::TestComponentController::TestComponentController()
```

Вхождение вызова · строки 18–18

```
18 В теле другой функции вызывается TestComponentController(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1989834"></a>

## base::TestComponentController::~TestComponentController

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_component_controller.h, строка 19 · prototype

```
base::TestComponentController::~TestComponentController()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989835"></a>

## base::TestComponentController::TestComponentController

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_component_controller.h, строка 21 · prototype

```
base::TestComponentController::TestComponentController(TestComponentController &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989836"></a>

## base::TestComponentController::operator =

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_component_controller.h, строка 22 · prototype

```
TestComponentController & base::TestComponentController::operator =(TestComponentController &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989837"></a>

## base::TestComponentController::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_component_controller.h, строка 24 · function

```
base::TestComponentController::operator bool() const
```

Возвращает результат ptr_.is_bound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 24–24

```
24 Возвращает ptr_.is_bound()
```

<a id="sym-1989838"></a>

## base::TestComponentController::ptr

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_component_controller.h, строка 26 · function

```
::fuchsia::sys::ComponentControllerPtr & base::TestComponentController::ptr()
```

Границы Ctags · строки 26–26

```
26 Возвращает ptr_
```

<a id="sym-1989839"></a>

## base::TestComponentController::KillAndRunUntilDisconnect

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_component_controller.h, строка 28 · prototype

```
void base::TestComponentController::KillAndRunUntilDisconnect()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989840"></a>

## base::TestInterfaceImpl::TestInterfaceImpl

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_interface_impl.h, строка 17 · prototype

```
base::TestInterfaceImpl::TestInterfaceImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989841"></a>

## base::TestInterfaceImpl::Add

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_interface_impl.h, строка 21 · prototype

```
void base::TestInterfaceImpl::Add(int32_t a,int32_t b,AddCallback callback)
```

Комментарий исходника

```
TestInterface implementation:
```

<a id="sym-1989842"></a>

## base::TestInterfaceImpl::bindings

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_interface_impl.h, строка 23 · function

```
fidl::BindingSet<testfidl::TestInterface> * base::TestInterfaceImpl::bindings()
```

Применяет унарный оператор & к bindings_ и возвращает результат.

AST · строки 23–23

```
23 Возвращает &bindings_
```

<a id="sym-1989843"></a>

## base::TestLogListenerSafe::TestLogListenerSafe

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_log_listener_safe.h, строка 35 · prototype

```
base::TestLogListenerSafe::TestLogListenerSafe()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989844"></a>

## base::TestLogListenerSafe::TestLogListenerSafe

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_log_listener_safe.h, строка 38 · prototype

```
base::TestLogListenerSafe::TestLogListenerSafe(const TestLogListenerSafe &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989845"></a>

## base::TestLogListenerSafe::operator =

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_log_listener_safe.h, строка 39 · prototype

```
TestLogListenerSafe & base::TestLogListenerSafe::operator =(const TestLogListenerSafe &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989846"></a>

## base::TestLogListenerSafe::set_on_log_message

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_log_listener_safe.h, строка 42 · prototype

```
void base::TestLogListenerSafe::set_on_log_message(OnLogMessageCallback callback)
```

Комментарий исходника

```
Sets a callback to be invoked with every message received via Log().
```

<a id="sym-1989847"></a>

## base::TestLogListenerSafe::Log

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_log_listener_safe.h, строка 46 · prototype

```
void base::TestLogListenerSafe::Log(fuchsia::logger::LogMessage message,LogCallback callback)
```

Комментарий исходника

```
LogListenerSafe implementation.
```

<a id="sym-1989848"></a>

## base::TestLogListenerSafe::LogMany

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_log_listener_safe.h, строка 47 · prototype

```
void base::TestLogListenerSafe::LogMany(std::vector<fuchsia::logger::LogMessage> messages,LogManyCallback callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989849"></a>

## base::TestLogListenerSafe::Done

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_log_listener_safe.h, строка 49 · prototype

```
void base::TestLogListenerSafe::Done()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989850"></a>

## base::TestLogListenerSafe::NotImplemented_

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_log_listener_safe.h, строка 50 · prototype

```
void base::TestLogListenerSafe::NotImplemented_(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1989851"></a>

## base::SimpleTestLogListener::SimpleTestLogListener

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_log_listener_safe.h, строка 61 · prototype

```
base::SimpleTestLogListener::SimpleTestLogListener()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989852"></a>

## base::SimpleTestLogListener::~SimpleTestLogListener

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_log_listener_safe.h, строка 62 · prototype

```
base::SimpleTestLogListener::~SimpleTestLogListener()
```

Реализация для этой записи пока не установлена.

<a id="sym-1989853"></a>

## base::SimpleTestLogListener::SimpleTestLogListener

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_log_listener_safe.h, строка 64 · prototype

```
base::SimpleTestLogListener::SimpleTestLogListener(const SimpleTestLogListener &)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989854"></a>

## base::SimpleTestLogListener::operator =

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_log_listener_safe.h, строка 65 · prototype

```
SimpleTestLogListener & base::SimpleTestLogListener::operator =(const SimpleTestLogListener &)
```

Явное объявление · строки 65–65

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989855"></a>

## base::SimpleTestLogListener::ListenToLog

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_log_listener_safe.h, строка 68 · prototype

```
void base::SimpleTestLogListener::ListenToLog(fuchsia::logger::Log * log,std::unique_ptr<fuchsia::logger::LogFilterOptions> options)
```

Комментарий исходника

```
Attaches this instance to receive data matching |options|, from |log|.
```

<a id="sym-1989856"></a>

## base::SimpleTestLogListener::RunUntilMessageReceived

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_log_listener_safe.h, строка 74 · prototype

```
absl::optional<fuchsia::logger::LogMessage> base::SimpleTestLogListener::RunUntilMessageReceived(base::StringPiece expected_string)
```

Комментарий исходника

```
Runs the message loop until a log message containing |expected_string| is
received, and returns it. Returns |absl::nullopt| if |binding_| disconnects
without the |expected_string| having been logged.
```

<a id="sym-1989857"></a>

## base::SimpleTestLogListener::PushLoggedMessage

Source/ThirdParty/WebRTC/5414/Include/base/fuchsia/test_log_listener_safe.h, строка 79 · prototype

```
void base::SimpleTestLogListener::PushLoggedMessage(const fuchsia::logger::LogMessage & message)
```

Комментарий исходника

```
Pushes |message| to the |logged_messages_| queue, or to |on_log_message_|.
```

<a id="sym-1989858"></a>

## base::BindOnce

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind.h, строка 62 · function

```
OnceCallback<internal::MakeUnboundRunType<Functor,Args...>> base::BindOnce(Functor && functor,Args &&...args)
```

AST · строки 62–77

```
65 Операция — static_assert(!internal::IsOnceCallback<std::decay_t<Functor>>() || (std::is_rvalue_reference<Functor&&>() && !std::is_const<std::remove_reference_t<Functor>>()), "BindOnce requires non-const rvalue for OnceCallback binding." " I.e.: base::BindOnce(std::move(callback)).");
70 Операция — static_assert( std::conjunction< internal::AssertBindArgIsNotBasePassed<std::decay_t<Args>>...>::value, "Use std::move() instead of base::Passed() with base::BindOnce()");
75 Возвращает internal::BindImpl<OnceCallback>(std::forward<Functor>(functor), std::forward<Args>(args)...)
```

<a id="sym-1989859"></a>

## base::BindRepeating

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind.h, строка 82 · function

```
RepeatingCallback<internal::MakeUnboundRunType<Functor,Args...>> base::BindRepeating(Functor && functor,Args &&...args)
```

AST · строки 82–89

```
83 Операция — static_assert( !internal::IsOnceCallback<std::decay_t<Functor>>(), "BindRepeating cannot bind OnceCallback. Use BindOnce with std::move().");
87 Возвращает internal::BindImpl<RepeatingCallback>(std::forward<Functor>(functor), std::forward<Args>(args)...)
```

<a id="sym-1989860"></a>

## base::BindOnce

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind.h, строка 116 · prototype

```
BindFailedCheckPreviousErrors base::BindOnce(...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 83](symbols-1989.md#sym-1988758) · [строка 73](symbols-1990.md#sym-1989961) · [строка 77](symbols-1996.md#sym-1995293) · [строка 74](symbols-1996.md#sym-1995301)

<a id="sym-1989861"></a>

## base::BindRepeating

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind.h, строка 117 · prototype

```
BindFailedCheckPreviousErrors base::BindRepeating(...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 109](symbols-1988.md#sym-1987621) · [строка 78](symbols-1990.md#sym-1989961) · [строка 99](symbols-1996.md#sym-1995294) · [строка 136](symbols-1998.md#sym-1997780)

<a id="sym-1989862"></a>

## base::Unretained

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind.h, строка 173 · function

```
internal::UnretainedWrapper<T> base::Unretained(T * o)
```

AST · строки 173–175

```
174 Возвращает internal::UnretainedWrapper<T>(o)
```

<a id="sym-1989863"></a>

## base::Unretained

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind.h, строка 178 · function

```
internal::UnretainedWrapper<T> base::Unretained(const raw_ptr<T,I> & o)
```

AST · строки 178–180

```
179 Возвращает internal::UnretainedWrapper<T>(o)
```

<a id="sym-1989864"></a>

## base::Unretained

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind.h, строка 183 · function

```
internal::UnretainedWrapper<T> base::Unretained(raw_ptr<T,I> && o)
```

AST · строки 183–185

```
184 Возвращает internal::UnretainedWrapper<T>(std::move(o))
```

<a id="sym-1989865"></a>

## base::Unretained

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind.h, строка 188 · function

```
auto base::Unretained(const raw_ref<T,I> & o)
```

Возвращает результат internal::UnretainedRefWrapper с аргументами o. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–190

```
189 Возвращает internal::UnretainedRefWrapper(o)
```

<a id="sym-1989866"></a>

## base::Unretained

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind.h, строка 193 · function

```
auto base::Unretained(raw_ref<T,I> && o)
```

AST · строки 193–195

```
194 Возвращает internal::UnretainedRefWrapper(std::move(o))
```

<a id="sym-1989867"></a>

## base::UnsafeDangling

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind.h, строка 233 · function

```
internal::UnretainedWrapper<T,DisableDanglingPtrDetection> base::UnsafeDangling(T * o)
```

AST · строки 233–235

```
234 Возвращает internal::UnretainedWrapper<T, DisableDanglingPtrDetection>(o)
```

<a id="sym-1989868"></a>

## base::UnsafeDangling

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind.h, строка 238 · function

```
internal::UnretainedWrapper<T,DisableDanglingPtrDetection> base::UnsafeDangling(const raw_ptr<T,I> & o)
```

AST · строки 238–241

```
240 Возвращает internal::UnretainedWrapper<T, DisableDanglingPtrDetection>(o)
```

<a id="sym-1989869"></a>

## base::UnsafeDangling

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind.h, строка 244 · function

```
internal::UnretainedWrapper<T,DisableDanglingPtrDetection> base::UnsafeDangling(raw_ptr<T,I> && o)
```

AST · строки 244–248

```
246 Возвращает internal::UnretainedWrapper<T, DisableDanglingPtrDetection>( std::move(o))
```

<a id="sym-1989870"></a>

## base::UnsafeDanglingUntriaged

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind.h, строка 256 · function

```
internal::UnretainedWrapper<T,DanglingUntriaged> base::UnsafeDanglingUntriaged(T * o)
```

AST · строки 256–258

```
257 Возвращает internal::UnretainedWrapper<T, DanglingUntriaged>(o)
```

<a id="sym-1989871"></a>

## base::UnsafeDanglingUntriaged

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind.h, строка 261 · function

```
internal::UnretainedWrapper<T,DanglingUntriaged> base::UnsafeDanglingUntriaged(const raw_ptr<T,I> & o)
```

AST · строки 261–264

```
263 Возвращает internal::UnretainedWrapper<T, DanglingUntriaged>(o)
```

<a id="sym-1989872"></a>

## base::UnsafeDanglingUntriaged

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind.h, строка 267 · function

```
internal::UnretainedWrapper<T,DanglingUntriaged> base::UnsafeDanglingUntriaged(raw_ptr<T,I> && o)
```

AST · строки 267–270

```
269 Возвращает internal::UnretainedWrapper<T, DanglingUntriaged>(std::move(o))
```

<a id="sym-1989873"></a>

## base::RetainedRef

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind.h, строка 288 · function

```
internal::RetainedRefWrapper<T> base::RetainedRef(T * o)
```

AST · строки 288–290

```
289 Возвращает internal::RetainedRefWrapper<T>(o)
```

<a id="sym-1989874"></a>

## base::RetainedRef

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind.h, строка 292 · function

```
internal::RetainedRefWrapper<T> base::RetainedRef(scoped_refptr<T> o)
```

AST · строки 292–294

```
293 Возвращает internal::RetainedRefWrapper<T>(std::move(o))
```

<a id="sym-1989875"></a>

## base::Owned

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind.h, строка 317 · function

```
internal::OwnedWrapper<T> base::Owned(T * o)
```

AST · строки 317–319

```
318 Возвращает internal::OwnedWrapper<T>(o)
```

<a id="sym-1989876"></a>

## base::Owned

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind.h, строка 322 · function

```
internal::OwnedWrapper<T,Deleter> base::Owned(std::unique_ptr<T,Deleter> && ptr)
```

AST · строки 322–325

```
324 Возвращает internal::OwnedWrapper<T, Deleter>(std::move(ptr))
```

<a id="sym-1989877"></a>

## base::OwnedRef

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind.h, строка 354 · function

```
internal::OwnedRefWrapper<std::decay_t<T>> base::OwnedRef(T && t)
```

AST · строки 354–356

```
355 Возвращает internal::OwnedRefWrapper<std::decay_t<T>>(std::forward<T>(t))
```

<a id="sym-1989878"></a>

## base::Passed

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind.h, строка 401 · function

```
internal::PassedWrapper<T> base::Passed(T && scoper)
```

AST · строки 401–403

```
402 Возвращает internal::PassedWrapper<T>(std::move(scoper))
```

<a id="sym-1989879"></a>

## base::Passed

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind.h, строка 405 · function

```
internal::PassedWrapper<T> base::Passed(T * scoper)
```

AST · строки 405–407

```
406 Возвращает internal::PassedWrapper<T>(std::move(*scoper))
```

<a id="sym-1989880"></a>

## base::IgnoreResult

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind.h, строка 425 · function

```
internal::IgnoreResultHelper<T> base::IgnoreResult(T data)
```

AST · строки 425–427

```
426 Возвращает internal::IgnoreResultHelper<T>(std::move(data))
```

<a id="sym-1989881"></a>

## base::internal::UnretainedWrapper::UnretainedWrapper

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 93 · function

```
base::internal::UnretainedWrapper::UnretainedWrapper(T * o)
```

AST · строки 93–93

```
93 Инициализирует — : ptr_(o)
93 Пустое тело функции.
```

<a id="sym-1989882"></a>

## base::internal::UnretainedWrapper::UnretainedWrapper

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 101 · function

```
base::internal::UnretainedWrapper::UnretainedWrapper(const raw_ptr<U,I> & o)
```

AST · строки 101–101

```
101 Инициализирует — : ptr_(o)
101 Пустое тело функции.
```

<a id="sym-1989883"></a>

## base::internal::UnretainedWrapper::UnretainedWrapper

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 103 · function

```
base::internal::UnretainedWrapper::UnretainedWrapper(raw_ptr<U,I> && o)
```

AST · строки 103–103

```
103 Инициализирует — : ptr_(std::move(o))
103 Пустое тело функции.
```

<a id="sym-1989884"></a>

## base::internal::UnretainedWrapper::ReportIfDangling

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 106 · function

```
void base::internal::UnretainedWrapper::ReportIfDangling(const raw_ptr<U,I> & ptr)
```

AST · строки 106–111

```
107 Если (std::is_same_v<RawPtrType, base::RawPtrBanDanglingIfSupported>)
109   Вызывает ptr.ReportIfDangling()
```

<a id="sym-1989885"></a>

## base::internal::UnretainedWrapper::ReportIfDangling

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 113 · function

```
void base::internal::UnretainedWrapper::ReportIfDangling(U * ptr)
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-1989886"></a>

## base::internal::UnretainedWrapper::get

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 115 · function

```
T * base::internal::UnretainedWrapper::get() const
```

AST · строки 115–120

```
118 Вызывает ReportIfDangling(ptr_)
119 Возвращает ptr_
```

<a id="sym-1989887"></a>

## base::internal::UnretainedRefWrapper::UnretainedRefWrapper

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 164 · function

```
base::internal::UnretainedRefWrapper::UnretainedRefWrapper(T & o)
```

AST · строки 164–164

```
164 Инициализирует — : ref_(o)
164 Пустое тело функции.
```

<a id="sym-1989888"></a>

## base::internal::UnretainedRefWrapper::get

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 165 · function

```
T & base::internal::UnretainedRefWrapper::get() const
```

Границы Ctags · строки 165–165

```
165 Возвращает ref_
```

<a id="sym-1989889"></a>

## base::internal::UnretainedRefWrapper::UnretainedRefWrapper

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 176 · function

```
base::internal::UnretainedRefWrapper::UnretainedRefWrapper(T & o)
```

AST · строки 176–176

```
176 Инициализирует — : ref_(o)
176 Пустое тело функции.
```

<a id="sym-1989890"></a>

## base::internal::UnretainedRefWrapper::get

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 177 · function

```
T & base::internal::UnretainedRefWrapper::get() const
```

Возвращает результат ref_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 177–184

```
183 Возвращает ref_.get()
```

<a id="sym-1989891"></a>

## base::internal::UnretainedRefWrapper::UnretainedRefWrapper

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 194 · function

```
base::internal::UnretainedRefWrapper::UnretainedRefWrapper(const raw_ref<T,I> & ref)
```

AST · строки 194–194

```
194 Инициализирует — : ref_(ref)
194 Пустое тело функции.
```

<a id="sym-1989892"></a>

## base::internal::UnretainedRefWrapper::UnretainedRefWrapper

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 195 · function

```
base::internal::UnretainedRefWrapper::UnretainedRefWrapper(raw_ref<T,I> && ref)
```

AST · строки 195–195

```
195 Инициализирует — : ref_(std::move(ref))
195 Пустое тело функции.
```

<a id="sym-1989893"></a>

## base::internal::UnretainedRefWrapper::get

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 196 · function

```
T & base::internal::UnretainedRefWrapper::get() const
```

Возвращает результат ref_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 196–203

```
202 Возвращает ref_.get()
```

<a id="sym-1989894"></a>

## base::internal::RetainedRefWrapper::RetainedRefWrapper

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 213 · function

```
base::internal::RetainedRefWrapper::RetainedRefWrapper(T * o)
```

AST · строки 213–213

```
213 Инициализирует — : ptr_(o)
213 Пустое тело функции.
```

<a id="sym-1989895"></a>

## base::internal::RetainedRefWrapper::RetainedRefWrapper

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 214 · function

```
base::internal::RetainedRefWrapper::RetainedRefWrapper(scoped_refptr<T> o)
```

AST · строки 214–214

```
214 Инициализирует — : ptr_(std::move(o))
214 Пустое тело функции.
```

<a id="sym-1989896"></a>

## base::internal::RetainedRefWrapper::get

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 215 · function

```
T * base::internal::RetainedRefWrapper::get() const
```

Возвращает результат ptr_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает ptr_.get()
```

<a id="sym-1989897"></a>

## base::internal::IgnoreResultHelper::IgnoreResultHelper

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 223 · function

```
base::internal::IgnoreResultHelper::IgnoreResultHelper(T functor)
```

AST · строки 223–223

```
223 Инициализирует — : functor_(std::move(functor))
223 Пустое тело функции.
```

<a id="sym-1989898"></a>

## base::internal::IgnoreResultHelper::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 224 · function

```
base::internal::IgnoreResultHelper::operator bool() const
```

Границы Ctags · строки 224–224

```
224 Возвращает !!functor_
```

<a id="sym-1989899"></a>

## base::internal::OwnedWrapper::OwnedWrapper

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 232 · function

```
base::internal::OwnedWrapper::OwnedWrapper(T * o)
```

AST · строки 232–232

```
232 Инициализирует — : ptr_(o)
232 Пустое тело функции.
```

<a id="sym-1989900"></a>

## base::internal::OwnedWrapper::OwnedWrapper

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 233 · function

```
base::internal::OwnedWrapper::OwnedWrapper(std::unique_ptr<T,Deleter> && ptr)
```

AST · строки 233–234

```
234 Инициализирует — : ptr_(std::move(ptr))
234 Пустое тело функции.
```

<a id="sym-1989901"></a>

## base::internal::OwnedWrapper::get

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 235 · function

```
T * base::internal::OwnedWrapper::get() const
```

Возвращает результат ptr_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–235

```
235 Возвращает ptr_.get()
```

<a id="sym-1989902"></a>

## base::internal::OwnedRefWrapper::OwnedRefWrapper

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 244 · function

```
base::internal::OwnedRefWrapper::OwnedRefWrapper(const T & t)
```

AST · строки 244–244

```
244 Инициализирует — : t_(t)
244 Пустое тело функции.
```

<a id="sym-1989903"></a>

## base::internal::OwnedRefWrapper::OwnedRefWrapper

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 245 · function

```
base::internal::OwnedRefWrapper::OwnedRefWrapper(T && t)
```

AST · строки 245–245

```
245 Инициализирует — : t_(std::move(t))
245 Пустое тело функции.
```

<a id="sym-1989904"></a>

## base::internal::OwnedRefWrapper::get

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 246 · function

```
T & base::internal::OwnedRefWrapper::get() const
```

Границы Ctags · строки 246–246

```
246 Возвращает t_
```

<a id="sym-1989905"></a>

## base::internal::PassedWrapper::PassedWrapper

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 278 · function

```
base::internal::PassedWrapper::PassedWrapper(T && scoper)
```

AST · строки 278–278

```
278 Инициализирует — : scoper_(std::move(scoper))
278 Пустое тело функции.
```

<a id="sym-1989906"></a>

## base::internal::PassedWrapper::PassedWrapper

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 279 · function

```
base::internal::PassedWrapper::PassedWrapper(PassedWrapper && other)
```

AST · строки 279–280

```
280 Инициализирует — : is_valid_(other.is_valid_), scoper_(std::move(other.scoper_))
280 Пустое тело функции.
```

<a id="sym-1989907"></a>

## base::internal::PassedWrapper::Take

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 281 · function

```
T base::internal::PassedWrapper::Take() const
```

AST · строки 281–285

```
282 Вызывает CHECK(is_valid_)
283 Записывает в is_valid_ значение false
284 Возвращает std::move(scoper_)
```

<a id="sym-1989908"></a>

## base::internal::Unwrap

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 296 · function

```
decltype(auto) base::internal::Unwrap(T && o)
```

AST · строки 296–298

```
297 Возвращает Unwrapper<T>::Unwrap(std::forward<T>(o))
```

<a id="sym-1989909"></a>

## base::internal::FunctorTraits::Invoke

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 519 · function

```
ExtractReturnType<RunType> base::internal::FunctorTraits::Invoke(RunFunctor && functor,RunArgs &&...args)
```

AST · строки 519–522

```
521 Возвращает std::forward<RunFunctor>(functor)(std::forward<RunArgs>(args)...)
```

<a id="sym-1989910"></a>

## base::internal::FunctorTraits::Invoke

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 535 · function

```
R base::internal::FunctorTraits::Invoke(Function && function,RunArgs &&...args)
```

AST · строки 535–537

```
536 Возвращает std::forward<Function>(function)(std::forward<RunArgs>(args)...)
```

<a id="sym-1989911"></a>

## base::internal::FunctorTraits::Invoke

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 552 · function

```
R base::internal::FunctorTraits::Invoke(R (__stdcall * function)(Args...),RunArgs &&...args)
```

AST · строки 552–554

```
553 Возвращает function(std::forward<RunArgs>(args)...)
```

<a id="sym-1989912"></a>

## base::internal::FunctorTraits::Invoke

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 567 · function

```
R base::internal::FunctorTraits::Invoke(R (__fastcall * function)(Args...),RunArgs &&...args)
```

AST · строки 567–569

```
568 Возвращает function(std::forward<RunArgs>(args)...)
```

<a id="sym-1989913"></a>

## base::internal::FunctorTraits::Invoke

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 598 · function

```
R base::internal::FunctorTraits::Invoke(BlockType && block,RunArgs &&...args)
```

AST с фрагментами · строки 598–607

```
605 Объявляет — __attribute__((objc_precise_lifetime)) R (^scoped_block)(Args...) = block;
606 Возвращает scoped_block(std::forward<RunArgs>(args)...)
```

<a id="sym-1989914"></a>

## base::internal::FunctorTraits::Invoke

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 621 · function

```
R base::internal::FunctorTraits::Invoke(BlockType && block,RunArgs &&...args)
```

AST с фрагментами · строки 621–627

```
625 Объявляет — base::mac::ScopedBlock<R (^)(Args...)> scoped_block(block);
626 Возвращает scoped_block.get()(std::forward<RunArgs>(args)...)
```

<a id="sym-1989915"></a>

## base::internal::FunctorTraits::Invoke

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 643 · function

```
R base::internal::FunctorTraits::Invoke(Method method,ReceiverPtr && receiver_ptr,RunArgs &&...args)
```

AST · строки 643–647

```
646 Возвращает ((*receiver_ptr).*method)(std::forward<RunArgs>(args)...)
```

<a id="sym-1989916"></a>

## base::internal::FunctorTraits::Invoke

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 660 · function

```
R base::internal::FunctorTraits::Invoke(Method method,ReceiverPtr && receiver_ptr,RunArgs &&...args)
```

AST · строки 660–664

```
663 Возвращает ((*receiver_ptr).*method)(std::forward<RunArgs>(args)...)
```

<a id="sym-1989917"></a>

## base::internal::FunctorTraits::Invoke

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 679 · function

```
R base::internal::FunctorTraits::Invoke(Method method,ReceiverPtr && receiver_ptr,RunArgs &&...args)
```

AST · строки 679–683

```
682 Возвращает ((*receiver_ptr).*method)(std::forward<RunArgs>(args)...)
```

<a id="sym-1989918"></a>

## base::internal::FunctorTraits::Invoke

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 696 · function

```
R base::internal::FunctorTraits::Invoke(Method method,ReceiverPtr && receiver_ptr,RunArgs &&...args)
```

AST · строки 696–700

```
699 Возвращает ((*receiver_ptr).*method)(std::forward<RunArgs>(args)...)
```

<a id="sym-1989919"></a>

## base::internal::FunctorTraits::Invoke

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 729 · function

```
void base::internal::FunctorTraits::Invoke(IgnoreResultType && ignore_result_helper,RunArgs &&...args)
```

AST · строки 729–734

```
731 Вызывает FunctorTraits<T>::Invoke( std::forward<IgnoreResultType>(ignore_result_helper).functor_, std::forward<RunArgs>(args)...)
```

<a id="sym-1989920"></a>

## base::internal::FunctorTraits::Invoke

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 747 · function

```
R base::internal::FunctorTraits::Invoke(CallbackType && callback,RunArgs &&...args)
```

AST · строки 747–751

```
748 Вызывает DCHECK(!callback.is_null())
749 Возвращает std::forward<CallbackType>(callback).Run( std::forward<RunArgs>(args)...)
```

<a id="sym-1989921"></a>

## base::internal::FunctorTraits::Invoke

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 764 · function

```
R base::internal::FunctorTraits::Invoke(CallbackType && callback,RunArgs &&...args)
```

AST · строки 764–768

```
765 Вызывает DCHECK(!callback.is_null())
766 Возвращает std::forward<CallbackType>(callback).Run( std::forward<RunArgs>(args)...)
```

<a id="sym-1989922"></a>

## base::internal::InvokeHelper::MakeItSo

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 821 · function

```
ReturnType base::internal::InvokeHelper::MakeItSo(Functor && functor,BoundArgsTuple && bound,RunArgs &&...args)
```

AST · строки 821–829

```
824 Операция — using Traits = MakeFunctorTraits<Functor>;
825 Возвращает Traits::Invoke( std::forward<Functor>(functor), Unwrap(std::get<indices>(std::forward<BoundArgsTuple>(bound)))..., std::forward<RunArgs>(args)...)
```

<a id="sym-1989923"></a>

## base::internal::InvokeHelper::MakeItSo

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 841 · function

```
void base::internal::InvokeHelper::MakeItSo(Functor && functor,BoundArgsTuple && bound,RunArgs &&...args)
```

AST · строки 841–851

```
844 Если (!std::get<0>(bound))
845   Завершает вызов без значения
846 Операция — using Traits = MakeFunctorTraits<Functor>;
847 Вызывает Traits::Invoke( std::forward<Functor>(functor), Unwrap(std::get<indices>(std::forward<BoundArgsTuple>(bound)))..., std::forward<RunArgs>(args)...)
```

<a id="sym-1989924"></a>

## base::internal::Invoker::RunOnce

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 862 · function

```
R base::internal::Invoker::RunOnce(BindStateBase * base,PassingType<UnboundArgs>...unbound_args)
```

AST · строки 862–874

```
867 Объявляет — StorageType* storage = static_cast<StorageType*>(base);
868 Объявляет — static constexpr size_t num_bound_args = std::tuple_size_v<decltype(storage->bound_args_)>;
870 Возвращает RunImpl(std::move(storage->functor_), std::move(storage->bound_args_), std::make_index_sequence<num_bound_args>(), std::forward<UnboundArgs>(unbound_args)...)
```

<a id="sym-1989925"></a>

## base::internal::Invoker::Run

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 876 · function

```
R base::internal::Invoker::Run(BindStateBase * base,PassingType<UnboundArgs>...unbound_args)
```

AST · строки 876–886

```
880 Объявляет — const StorageType* storage = static_cast<StorageType*>(base);
881 Объявляет — static constexpr size_t num_bound_args = std::tuple_size_v<decltype(storage->bound_args_)>;
883 Возвращает RunImpl(storage->functor_, storage->bound_args_, std::make_index_sequence<num_bound_args>(), std::forward<UnboundArgs>(unbound_args)...)
```

<a id="sym-1989926"></a>

## base::internal::Invoker::RunImpl

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 890 · function

```
R base::internal::Invoker::RunImpl(Functor && functor,BoundArgsTuple && bound,std::index_sequence<indices...> seq,UnboundArgs &&...unbound_args)
```

AST · строки 890–922

```
894 Объявляет — static constexpr bool is_method = MakeFunctorTraits<Functor>::is_method;
896 Операция — using DecayedArgsTuple = std::decay_t<BoundArgsTuple>;
898 Ветка препроцессора — #if BUILDFLAG(USE_ASAN_BACKUP_REF_PTR)
899   Объявляет — RawPtrAsanBoundArgTracker raw_ptr_asan_bound_arg_tracker;
900   Вызывает raw_ptr_asan_bound_arg_tracker.AddArgs( std::get<indices>(std::forward<BoundArgsTuple>(bound))..., std::forward<UnboundArgs>(unbound_args)...)
905 Объявляет — static constexpr bool is_weak_call = IsWeakMethod<is_method, std::tuple_element_t<indices, DecayedArgsTuple>...>();
919 Возвращает InvokeHelper<is_weak_call, R, indices...>::MakeItSo( std::forward<Functor>(functor), std::forward<BoundArgsTuple>(bound), std::forward<UnboundArgs>(unbound_args)...)
```

<a id="sym-1989927"></a>

## base::internal::IsNull

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 955 · function

```
std::enable_if_t<FunctorTraits<Functor>::is_nullable,bool> base::internal::IsNull(const Functor & functor)
```

Возвращает результат применения оператора ! к functor.

AST · строки 955–958

```
957 Возвращает !functor
```

<a id="sym-1989928"></a>

## base::internal::IsNull

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 961 · function

```
std::enable_if_t<!FunctorTraits<Functor>::is_nullable,bool> base::internal::IsNull(const Functor &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 961–964

```
963 Возвращает false
```

<a id="sym-1989929"></a>

## base::internal::QueryCancellationTraitsImpl

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 968 · function

```
bool base::internal::QueryCancellationTraitsImpl(BindStateBase::CancellationQueryMode mode,const Functor & functor,const BoundArgsTuple & bound_args,std::index_sequence<indices...>)
```

AST · строки 968–982

```
972 Выбор ветви — switch (mode)
973   Ветка BindStateBase::IS_CANCELLED
974     Возвращает CallbackCancellationTraits<Functor, BoundArgsTuple>::IsCancelled( functor, std::get<indices>(bound_args)...)
976   Ветка BindStateBase::MAYBE_VALID
977     Возвращает CallbackCancellationTraits<Functor, BoundArgsTuple>::MaybeValid( functor, std::get<indices>(bound_args)...)
980 Вызывает NOTREACHED()
981 Возвращает false
```

<a id="sym-1989930"></a>

## base::internal::QueryCancellationTraits

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 987 · function

```
bool base::internal::QueryCancellationTraits(const BindStateBase * base,BindStateBase::CancellationQueryMode mode)
```

AST · строки 987–995

```
989 Объявляет — const BindStateType* storage = static_cast<const BindStateType*>(base);
990 Объявляет — static constexpr size_t num_bound_args = std::tuple_size_v<decltype(storage->bound_args_)>;
992 Возвращает QueryCancellationTraitsImpl( mode, storage->functor_, storage->bound_args_, std::make_index_sequence<num_bound_args>())
```

<a id="sym-1989931"></a>

## base::internal::BanUnconstructedRefCountedReceiver

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1003 · function

```
std::enable_if_t<!(MakeFunctorTraits<Functor>::is_method && IsPointerV<std::decay_t<Receiver>> && IsRefCountedType<RemovePointerT<std::decay_t<Receiver>>>::value)> base::internal::BanUnconstructedRefCountedReceiver(const Receiver & receiver,Unused &&...)
```

AST · строки 1003–1003

```
1003 Пустое тело функции.
```

<a id="sym-1989932"></a>

## base::internal::BanUnconstructedRefCountedReceiver

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1006 · function

```
void base::internal::BanUnconstructedRefCountedReceiver()
```

AST · строки 1006–1006

```
1006 Пустое тело функции.
```

<a id="sym-1989933"></a>

## base::internal::BanUnconstructedRefCountedReceiver

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1014 · function

```
base::internal::BanUnconstructedRefCountedReceiver(const Receiver & receiver,Unused &&...)
```

AST · строки 1014–1047

```
1015 Вызывает DCHECK(receiver)
1046 Вызывает DCHECK(receiver->HasAtLeastOneRef())
```

<a id="sym-1989934"></a>

## base::internal::BindState::Create

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1058 · function

```
BindState * base::internal::BindState::Create(BindStateBase::InvokeFuncStorage invoke_func,ForwardFunctor && functor,ForwardBoundArgs &&...bound_args)
```

AST · строки 1058–1071

```
1063 Вызывает BanUnconstructedRefCountedReceiver<ForwardFunctor>(bound_args...)
1068 Возвращает new BindState(IsCancellable{}, invoke_func, std::forward<ForwardFunctor>(functor), std::forward<ForwardBoundArgs>(bound_args)...)
```

<a id="sym-1989935"></a>

## base::internal::BindState::BindState

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1081 · function

```
base::internal::BindState::BindState(std::true_type,BindStateBase::InvokeFuncStorage invoke_func,ForwardFunctor && functor,ForwardBoundArgs &&...bound_args)
```

AST · строки 1081–1099

```
1085 Инициализирует — : BindStateBase(invoke_func, &Destroy, &QueryCancellationTraits<BindState>), functor_(std::forward<ForwardFunctor>(functor)), bound_args_(std::forward<ForwardBoundArgs>(bound_args)...)
1094 Если (is_nested_callback)
1095   Вызывает CHECK(!IsNull(functor_))
1096 Иначе
1097   Вызывает DCHECK(!IsNull(functor_))
```

<a id="sym-1989936"></a>

## base::internal::BindState::BindState

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1102 · function

```
base::internal::BindState::BindState(std::false_type,BindStateBase::InvokeFuncStorage invoke_func,ForwardFunctor && functor,ForwardBoundArgs &&...bound_args)
```

AST · строки 1102–1115

```
1106 Инициализирует — : BindStateBase(invoke_func, &Destroy), functor_(std::forward<ForwardFunctor>(functor)), bound_args_(std::forward<ForwardBoundArgs>(bound_args)...)
1110 Если (is_nested_callback)
1111   Вызывает CHECK(!IsNull(functor_))
1112 Иначе
1113   Вызывает DCHECK(!IsNull(functor_))
```

<a id="sym-1989937"></a>

## base::internal::BindState::~BindState

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1117 · prototype

```
base::internal::BindState::~BindState()
```

Явное объявление · строки 1117–1117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1989938"></a>

## base::internal::BindState::Destroy

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1119 · function

```
void base::internal::BindState::Destroy(const BindStateBase * self)
```

AST · строки 1119–1121

```
1120 Операция — delete static_cast<const BindState*>(self)
```

<a id="sym-1989939"></a>

## base::internal::BindImpl

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1393 · function

```
decltype(auto) base::internal::BindImpl(Functor && functor,Args &&...args)
```

AST · строки 1393–1434

```
1397 Объявляет — static constexpr bool kIsOnce = IsOnceCallback<CallbackT<void()>>::value;
1398 Операция — using Helper = BindTypeHelper<Functor, Args...>;
1399 Операция — using FunctorTraits = typename Helper::FunctorTraits;
1400 Операция — using BoundArgsList = typename Helper::BoundArgsList;
1401 Операция — using UnwrappedArgsList = MakeUnwrappedTypeList<kIsOnce, FunctorTraits::is_method, Args&&...>;
1403 Операция — using BoundParamsList = typename Helper::BoundParamsList;
1404 Операция — static_assert( MakeFunctorTraits<Functor>::is_stateless, "Capturing lambdas and stateful lambdas are intentionally not supported. " "Please use base::Bind{Once,Repeating} directly to bind arguments.");
1408 Операция — static_assert( AssertBindArgsValidity<std::make_index_sequence<Helper::num_bounds>, BoundArgsList, UnwrappedArgsList, BoundParamsList>::ok, "The bound args need to be convertible to the target params.");
1414 Операция — using BindState = MakeBindStateType<Functor, Args...>;
1415 Операция — using UnboundRunType = MakeUnboundRunType<Functor, Args...>;
1416 Операция — using Invoker = Invoker<BindState, UnboundRunType>;
1417 Операция — using CallbackType = CallbackT<UnboundRunType>;
1422 Операция — using PolymorphicInvoke = typename CallbackType::PolymorphicInvoke;
1423 Объявляет — PolymorphicInvoke invoke_func;
1424 Если (kIsOnce)
1425   Записывает в invoke_func значение Invoker::RunOnce
1426 Иначе
1427   Записывает в invoke_func значение Invoker::Run
1430 Операция — using InvokeFuncStorage = BindStateBase::InvokeFuncStorage;
1431 Возвращает CallbackType(BindState::Create( reinterpret_cast<InvokeFuncStorage>(invoke_func), std::forward<Functor>(functor), std::forward<Args>(args)...))
```

<a id="sym-1989940"></a>

## base::internal::BindImpl

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1444 · function

```
OnceCallback<Signature> base::internal::BindImpl(OnceCallback<Signature> callback)
```

AST · строки 1444–1447

```
1445 Вызывает CHECK(callback)
1446 Возвращает callback
```

<a id="sym-1989941"></a>

## base::internal::BindImpl

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1453 · function

```
OnceCallback<Signature> base::internal::BindImpl(RepeatingCallback<Signature> callback)
```

AST · строки 1453–1456

```
1454 Вызывает CHECK(callback)
1455 Возвращает callback
```

<a id="sym-1989942"></a>

## base::internal::BindImpl

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1463 · function

```
RepeatingCallback<Signature> base::internal::BindImpl(RepeatingCallback<Signature> callback)
```

AST · строки 1463–1466

```
1464 Вызывает CHECK(callback)
1465 Возвращает callback
```

<a id="sym-1989943"></a>

## base::internal::BindImpl

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1469 · function

```
auto base::internal::BindImpl(absl::FunctionRef<Signature>,...)
```

AST · строки 1469–1476

```
1470 Операция — static_assert( AlwaysFalse<Signature>, "base::Bind{Once,Repeating} require strong ownership: non-owning " "function references may not bound as the functor due to potential " "lifetime issues.");
1475 Возвращает nullptr
```

<a id="sym-1989944"></a>

## base::internal::BindImpl

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1479 · function

```
auto base::internal::BindImpl(FunctionRef<Signature>,...)
```

AST · строки 1479–1486

```
1480 Операция — static_assert( AlwaysFalse<Signature>, "base::Bind{Once,Repeating} require strong ownership: non-owning " "function references may not bound as the functor due to potential " "lifetime issues.");
1485 Возвращает nullptr
```

<a id="sym-1989945"></a>

## base::MaybeValidTraits::MaybeValid

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1515 · function

```
bool base::MaybeValidTraits::MaybeValid(const T & o)
```

Возвращает результат o.MaybeValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1515–1517

```
1516 Возвращает o.MaybeValid()
```

<a id="sym-1989946"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1526 · function

```
T && base::BindUnwrapTraits::Unwrap(T && o)
```

Границы Ctags · строки 1526–1528

```
1527 Возвращает std::forward<T>(o)
```

<a id="sym-1989947"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1533 · function

```
T * base::BindUnwrapTraits::Unwrap(const internal::UnretainedWrapper<T,ImplType> & o)
```

Возвращает результат o.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1533–1535

```
1534 Возвращает o.get()
```

<a id="sym-1989948"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1540 · function

```
T & base::BindUnwrapTraits::Unwrap(const internal::UnretainedRefWrapper<T> & o)
```

Возвращает результат o.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1540–1542

```
1541 Возвращает o.get()
```

<a id="sym-1989949"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1547 · function

```
T * base::BindUnwrapTraits::Unwrap(const internal::RetainedRefWrapper<T> & o)
```

Возвращает результат o.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1547–1547

```
1547 Возвращает o.get()
```

<a id="sym-1989950"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1552 · function

```
T * base::BindUnwrapTraits::Unwrap(const internal::OwnedWrapper<T,Deleter> & o)
```

Возвращает результат o.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1552–1554

```
1553 Возвращает o.get()
```

<a id="sym-1989951"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1559 · function

```
T & base::BindUnwrapTraits::Unwrap(const internal::OwnedRefWrapper<T> & o)
```

Возвращает результат o.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1559–1559

```
1559 Возвращает o.get()
```

<a id="sym-1989952"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1564 · function

```
T base::BindUnwrapTraits::Unwrap(const internal::PassedWrapper<T> & o)
```

Возвращает результат o.Take без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1564–1564

```
1564 Возвращает o.Take()
```

<a id="sym-1989953"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1570 · function

```
T * base::BindUnwrapTraits::Unwrap(const Microsoft::WRL::ComPtr<T> & ptr)
```

Возвращает результат ptr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1570–1570

```
1570 Возвращает ptr.Get()
```

<a id="sym-1989954"></a>

## base::CallbackCancellationTraits::IsCancelled

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1594 · function

```
bool base::CallbackCancellationTraits::IsCancelled(const Functor &,const Receiver & receiver,const Args &...)
```

Возвращает результат применения оператора ! к receiver.

AST · строки 1594–1598

```
1597 Возвращает !receiver
```

<a id="sym-1989955"></a>

## base::CallbackCancellationTraits::MaybeValid

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1601 · function

```
bool base::CallbackCancellationTraits::MaybeValid(const Functor &,const Receiver & receiver,const Args &...)
```

AST · строки 1601–1605

```
1604 Возвращает MaybeValidTraits<Receiver>::MaybeValid(receiver)
```

<a id="sym-1989956"></a>

## base::CallbackCancellationTraits::IsCancelled

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1615 · function

```
bool base::CallbackCancellationTraits::IsCancelled(const Functor & functor,const BoundArgs &...)
```

Возвращает результат functor.IsCancelled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1615–1617

```
1616 Возвращает functor.IsCancelled()
```

<a id="sym-1989957"></a>

## base::CallbackCancellationTraits::MaybeValid

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1620 · function

```
bool base::CallbackCancellationTraits::MaybeValid(const Functor & functor,const BoundArgs &...)
```

AST · строки 1620–1622

```
1621 Возвращает MaybeValidTraits<Functor>::MaybeValid(functor)
```

<a id="sym-1989958"></a>

## base::CallbackCancellationTraits::IsCancelled

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1631 · function

```
bool base::CallbackCancellationTraits::IsCancelled(const Functor & functor,const BoundArgs &...)
```

Возвращает результат functor.IsCancelled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1631–1633

```
1632 Возвращает functor.IsCancelled()
```

<a id="sym-1989959"></a>

## base::CallbackCancellationTraits::MaybeValid

Source/ThirdParty/WebRTC/5414/Include/base/functional/bind_internal.h, строка 1636 · function

```
bool base::CallbackCancellationTraits::MaybeValid(const Functor & functor,const BoundArgs &...)
```

AST · строки 1636–1638

```
1637 Возвращает MaybeValidTraits<Functor>::MaybeValid(functor)
```

<a id="sym-1989960"></a>

## base::internal::ToDoNothingCallback

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 69 · function

```
std::conditional_t<is_once,OnceCallback<R (UnboundArgs...)>,RepeatingCallback<R (UnboundArgs...)>> base::internal::ToDoNothingCallback(DoNothingCallbackTag::WithBoundArguments<BoundArgs...> t)
```

AST · строки 69–85

```
70 Возвращает std::apply( [](auto&&... args) { if constexpr (is_once) { return base::BindOnce( [](TransformToUnwrappedType<is_once, BoundArgs>..., UnboundArgs...) {}, std::move(args)...); } else { return base::BindRepeating( [](TransformToUnwrappedType<is_once, BoundArgs>..., UnboundArgs...) {}, std::move(args)...); } }, std::move(t.bound_args))
```

<a id="sym-1989961"></a>

## base::internal::ToDoNothingCallback::__anonc4b2c6b40102

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 71 · function

```
base::internal::ToDoNothingCallback::__anonc4b2c6b40102(auto&&... args)
```

Лямбда AST · строки 71–83

```
71 Захват лямбды — []
72 Если (is_once)
73   Возвращает base::BindOnce( [](TransformToUnwrappedType<is_once, BoundArgs>..., UnboundArgs...) {}, std::move(args)...)
77 Иначе
78   Возвращает base::BindRepeating( [](TransformToUnwrappedType<is_once, BoundArgs>..., UnboundArgs...) {}, std::move(args)...)
```

<a id="sym-1989962"></a>

## base::internal::ToDoNothingCallback::__anonc4b2c6b40102::__anonc4b2c6b40202

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 75 · function

```
base::internal::ToDoNothingCallback::__anonc4b2c6b40102::__anonc4b2c6b40202(TransformToUnwrappedType<is_once, BoundArgs>..., UnboundArgs...)
```

Лямбда AST · строки 75–75

```
74 Захват лямбды — []
75 Пустое тело функции.
```

<a id="sym-1989963"></a>

## base::internal::ToDoNothingCallback::__anonc4b2c6b40102::__anonc4b2c6b40302

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 80 · function

```
base::internal::ToDoNothingCallback::__anonc4b2c6b40102::__anonc4b2c6b40302(TransformToUnwrappedType<is_once, BoundArgs>..., UnboundArgs...)
```

Лямбда AST · строки 80–80

```
79 Захват лямбды — []
80 Пустое тело функции.
```

<a id="sym-1989964"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 97 · prototype

```
base::OnceCallback::OnceCallback()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1989965"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 98 · prototype

```
base::OnceCallback::OnceCallback(std::nullptr_t)
```

Явное объявление · строки 98–98

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989966"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 100 · function

```
base::OnceCallback::OnceCallback(internal::NullCallbackTag)
```

AST · строки 100–100

```
100 Инициализирует — : OnceCallback()
100 Пустое тело функции.
```

<a id="sym-1989967"></a>

## base::OnceCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 101 · function

```
OnceCallback & base::OnceCallback::operator =(internal::NullCallbackTag)
```

Границы Ctags · строки 101–104

```
102 Записывает в *this значение OnceCallback()
103 Возвращает *this
```

<a id="sym-1989968"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 106 · function

```
base::OnceCallback::OnceCallback(internal::NullCallbackTag::WithSignature<RunType>)
```

AST · строки 106–107

```
107 Инициализирует — : OnceCallback(internal::NullCallbackTag())
107 Пустое тело функции.
```

<a id="sym-1989969"></a>

## base::OnceCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 108 · function

```
OnceCallback & base::OnceCallback::operator =(internal::NullCallbackTag::WithSignature<RunType>)
```

Границы Ctags · строки 108–112

```
110 Записывает в *this значение internal::NullCallbackTag()
111 Возвращает *this
```

<a id="sym-1989970"></a>

## base::OnceCallback::__anonc4b2c6b40402

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 115 · function

```
base::OnceCallback::__anonc4b2c6b40402(Args... args)
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — []
115 Пустое тело функции.
```

<a id="sym-1989971"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 114 · function

```
base::OnceCallback::OnceCallback(internal::DoNothingCallbackTag)
```

AST · строки 114–115

```
115 Инициализирует — : OnceCallback(BindOnce([](Args... args) {}))
115 Пустое тело функции.
```

<a id="sym-1989972"></a>

## base::OnceCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 116 · function

```
OnceCallback & base::OnceCallback::operator =(internal::DoNothingCallbackTag)
```

Границы Ctags · строки 116–119

```
117 Записывает в *this значение BindOnce([](Args... args) {})
118 Возвращает *this
```

<a id="sym-1989973"></a>

## base::OnceCallback::operator =::__anonc4b2c6b40502

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 117 · function

```
base::OnceCallback::operator =::__anonc4b2c6b40502(Args... args)
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — []
117 Пустое тело функции.
```

<a id="sym-1989974"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 121 · function

```
base::OnceCallback::OnceCallback(internal::DoNothingCallbackTag::WithSignature<RunType>)
```

AST · строки 121–122

```
122 Инициализирует — : OnceCallback(internal::DoNothingCallbackTag())
122 Пустое тело функции.
```

<a id="sym-1989975"></a>

## base::OnceCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 123 · function

```
OnceCallback & base::OnceCallback::operator =(internal::DoNothingCallbackTag::WithSignature<RunType>)
```

Границы Ctags · строки 123–127

```
125 Записывает в *this значение internal::DoNothingCallbackTag()
126 Возвращает *this
```

<a id="sym-1989976"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 131 · function

```
base::OnceCallback::OnceCallback(internal::DoNothingCallbackTag::WithBoundArguments<BoundArgs...> tag)
```

AST · строки 131–134

```
133 Инициализирует — : OnceCallback( internal::ToDoNothingCallback<true, R, Args...>(std::move(tag)))
134 Пустое тело функции.
```

<a id="sym-1989977"></a>

## base::OnceCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 136 · function

```
OnceCallback & base::OnceCallback::operator =(internal::DoNothingCallbackTag::WithBoundArguments<BoundArgs...> tag)
```

Границы Ctags · строки 136–140

```
138 Записывает в *this значение internal::ToDoNothingCallback<true, R, Args...>(std::move(tag))
139 Возвращает *this
```

<a id="sym-1989978"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 142 · function

```
base::OnceCallback::OnceCallback(internal::BindStateBase * bind_state)
```

AST · строки 142–143

```
143 Инициализирует — : internal::CallbackBase(bind_state)
143 Пустое тело функции.
```

<a id="sym-1989979"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 145 · prototype

```
base::OnceCallback::OnceCallback(const OnceCallback &)
```

Явное объявление · строки 145–145

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989980"></a>

## base::OnceCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 146 · prototype

```
OnceCallback & base::OnceCallback::operator =(const OnceCallback &)
```

Явное объявление · строки 146–146

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1989981"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 148 · prototype

```
base::OnceCallback::OnceCallback(OnceCallback &&)
```

Явное объявление · строки 148–148

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1989982"></a>

## base::OnceCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 149 · prototype

```
OnceCallback & base::OnceCallback::operator =(OnceCallback &&)
```

Явное объявление · строки 149–149

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1989983"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 151 · function

```
base::OnceCallback::OnceCallback(RepeatingCallback<RunType> other)
```

AST · строки 151–152

```
152 Инициализирует — : internal::CallbackBase(std::move(other))
152 Пустое тело функции.
```

<a id="sym-1989984"></a>

## base::OnceCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 154 · function

```
OnceCallback & base::OnceCallback::operator =(RepeatingCallback<RunType> other)
```

Границы Ctags · строки 154–157

```
155 Записывает в static_cast<internal::CallbackBase&>(*this) значение std::move(other)
156 Возвращает *this
```

<a id="sym-1989985"></a>

## base::OnceCallback::Run

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 159 · function

```
R base::OnceCallback::Run(Args...args) const
```

AST · строки 159–164

```
160 Операция — static_assert(!sizeof(*this), "OnceCallback::Run() may only be invoked on a non-const " "rvalue, i.e. std::move(callback).Run().");
163 Вызывает NOTREACHED()
```

<a id="sym-1989986"></a>

## base::OnceCallback::Run

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 166 · function

```
R base::OnceCallback::Run(Args...args)
```

AST · строки 166–175

```
171 Объявляет — OnceCallback cb = std::move(*this);
172 Объявляет — PolymorphicInvoke f = reinterpret_cast<PolymorphicInvoke>(cb.polymorphic_invoke());
174 Возвращает f(cb.bind_state_.get(), std::forward<Args>(args)...)
```

<a id="sym-1989987"></a>

## base::OnceCallback::Then

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 188 · function

```
OnceCallback<ThenR (Args...)> base::OnceCallback::Then(OnceCallback<ThenR (ThenArgs...)> then)
```

AST · строки 188–194

```
189 Вызывает CHECK(then)
190 Возвращает BindOnce( internal::ThenHelper< OnceCallback, OnceCallback<ThenR(ThenArgs...)>>::CreateTrampoline(), std::move(*this), std::move(then))
```

<a id="sym-1989988"></a>

## base::OnceCallback::Then

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 200 · function

```
OnceCallback<ThenR (Args...)> base::OnceCallback::Then(RepeatingCallback<ThenR (ThenArgs...)> then)
```

AST · строки 200–208

```
202 Вызывает CHECK(then)
203 Возвращает BindOnce( internal::ThenHelper< OnceCallback, RepeatingCallback<ThenR(ThenArgs...)>>::CreateTrampoline(), std::move(*this), std::move(then))
```

<a id="sym-1989989"></a>

## base::OnceCallback::operator FunctionRef<Signature>

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 212 · function

```
base::OnceCallback::operator FunctionRef<Signature>()
```

Границы Ctags · строки 212–217

```
213 Операция — static_assert( AlwaysFalse<Signature>, "need to convert a base::OnceCallback to base::FunctionRef? " "Please bring up this use case on #cxx (Slack) or cxx@chromium.org.");
```

<a id="sym-1989990"></a>

## base::OnceCallback::operator FunctionRef<Signature>

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 221 · function

```
base::OnceCallback::operator FunctionRef<Signature>()
```

Границы Ctags · строки 221–227

```
222 Операция — static_assert( AlwaysFalse<Signature>, "using base::BindOnce() is not necessary with base::FunctionRef; is it " "possible to use a capturing lambda directly? If not, please bring up " "this use case on #cxx (Slack) or cxx@chromium.org.");
```

<a id="sym-1989991"></a>

## base::RepeatingCallback::RepeatingCallback

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 238 · prototype

```
base::RepeatingCallback::RepeatingCallback()
```

Явное объявление · строки 238–238

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1989992"></a>

## base::RepeatingCallback::RepeatingCallback

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 239 · prototype

```
base::RepeatingCallback::RepeatingCallback(std::nullptr_t)
```

Явное объявление · строки 239–239

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1989993"></a>

## base::RepeatingCallback::RepeatingCallback

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 241 · function

```
base::RepeatingCallback::RepeatingCallback(internal::NullCallbackTag)
```

AST · строки 241–242

```
242 Инициализирует — : RepeatingCallback()
242 Пустое тело функции.
```

<a id="sym-1989994"></a>

## base::RepeatingCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 243 · function

```
RepeatingCallback & base::RepeatingCallback::operator =(internal::NullCallbackTag)
```

Границы Ctags · строки 243–246

```
244 Записывает в *this значение RepeatingCallback()
245 Возвращает *this
```

<a id="sym-1989995"></a>

## base::RepeatingCallback::RepeatingCallback

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 248 · function

```
base::RepeatingCallback::RepeatingCallback(internal::NullCallbackTag::WithSignature<RunType>)
```

AST · строки 248–249

```
249 Инициализирует — : RepeatingCallback(internal::NullCallbackTag())
249 Пустое тело функции.
```

<a id="sym-1989996"></a>

## base::RepeatingCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 250 · function

```
RepeatingCallback & base::RepeatingCallback::operator =(internal::NullCallbackTag::WithSignature<RunType>)
```

Границы Ctags · строки 250–254

```
252 Записывает в *this значение internal::NullCallbackTag()
253 Возвращает *this
```

<a id="sym-1989997"></a>

## base::RepeatingCallback::__anonc4b2c6b40602

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 257 · function

```
base::RepeatingCallback::__anonc4b2c6b40602(Args... args)
```

Лямбда AST · строки 257–257

```
257 Захват лямбды — []
257 Пустое тело функции.
```

<a id="sym-1989998"></a>

## base::RepeatingCallback::RepeatingCallback

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 256 · function

```
base::RepeatingCallback::RepeatingCallback(internal::DoNothingCallbackTag)
```

AST · строки 256–257

```
257 Инициализирует — : RepeatingCallback(BindRepeating([](Args... args) {}))
257 Пустое тело функции.
```

<a id="sym-1989999"></a>

## base::RepeatingCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 258 · function

```
RepeatingCallback & base::RepeatingCallback::operator =(internal::DoNothingCallbackTag)
```

Границы Ctags · строки 258–261

```
259 Записывает в *this значение BindRepeating([](Args... args) {})
260 Возвращает *this
```

<a id="sym-1990000"></a>

## base::RepeatingCallback::operator =::__anonc4b2c6b40702

Source/ThirdParty/WebRTC/5414/Include/base/functional/callback.h, строка 259 · function

```
base::RepeatingCallback::operator =::__anonc4b2c6b40702(Args... args)
```

Лямбда AST · строки 259–259

```
259 Захват лямбды — []
259 Пустое тело функции.
```

