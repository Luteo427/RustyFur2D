# Записи 1992001–1993000

[По модулям](README.md) · [Предыдущий том](symbols-1992.md) · [Следующий том](symbols-1994.md)

<a id="sym-1992001"></a>

## base::MessagePumpForIO::IOHandler::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 236 · prototype

```
IOHandler & base::MessagePumpForIO::IOHandler::operator =(const IOHandler &)
```

Явное объявление · строки 236–236

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992002"></a>

## base::MessagePumpForIO::IOHandler::OnIOCompleted

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 242 · prototype

```
void base::MessagePumpForIO::IOHandler::OnIOCompleted(IOContext * context,DWORD bytes_transfered,DWORD error)
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992003"></a>

## base::MessagePumpForIO::IOHandler::io_handler_location

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 246 · function

```
const Location & base::MessagePumpForIO::IOHandler::io_handler_location()
```

Границы Ctags · строки 246–246

```
246 Возвращает io_handler_location_
```

<a id="sym-1992004"></a>

## base::MessagePumpForIO::MessagePumpForIO

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 252 · prototype

```
base::MessagePumpForIO::MessagePumpForIO()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992005"></a>

## base::MessagePumpForIO::ScheduleWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 256 · prototype

```
void base::MessagePumpForIO::ScheduleWork()
```

Комментарий исходника

```
MessagePump methods:
```

<a id="sym-1992006"></a>

## base::MessagePumpForIO::ScheduleDelayedWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 257 · prototype

```
void base::MessagePumpForIO::ScheduleDelayedWork(const Delegate::NextWorkInfo & next_work_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992007"></a>

## base::MessagePumpForIO::RegisterIOHandler

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 263 · prototype

```
HRESULT base::MessagePumpForIO::RegisterIOHandler(HANDLE file_handle,IOHandler * handler)
```

Комментарий исходника

```
Register the handler to be used when asynchronous IO for the given file
completes. The registration persists as long as |file_handle| is valid, so
|handler| must be valid as long as there is pending IO for the given file.
```

<a id="sym-1992008"></a>

## base::MessagePumpForIO::RegisterJobObject

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 269 · prototype

```
bool base::MessagePumpForIO::RegisterJobObject(HANDLE job_handle,IOHandler * handler)
```

Комментарий исходника

```
Register the handler to be used to process job events. The registration
persists as long as the job object is live, so |handler| must be valid
until the job object is destroyed. Returns true if the registration
succeeded, and false otherwise.
```

<a id="sym-1992009"></a>

## base::MessagePumpForIO::DoRunLoop

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 279 · prototype

```
void base::MessagePumpForIO::DoRunLoop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992010"></a>

## base::MessagePumpForIO::WaitForWork

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 281 · prototype

```
NOINLINE void NOT_TAIL_CALLED base::MessagePumpForIO::WaitForWork(Delegate::NextWorkInfo next_work_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992011"></a>

## base::MessagePumpForIO::GetIOItem

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 282 · prototype

```
bool base::MessagePumpForIO::GetIOItem(DWORD timeout,IOItem * item)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992012"></a>

## base::MessagePumpForIO::ProcessInternalIOItem

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 283 · prototype

```
bool base::MessagePumpForIO::ProcessInternalIOItem(const IOItem & item)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992013"></a>

## base::MessagePumpForIO::WaitForIOCompletion

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/message_pump_win.h, строка 288 · prototype

```
bool base::MessagePumpForIO::WaitForIOCompletion(DWORD timeout)
```

Комментарий исходника

```
Waits for the next IO completion for up to |timeout| milliseconds.
Return true if any IO operation completed, and false if the timeout
expired. If the completion port received any messages, the associated
handlers will have been invoked before returning from this code.
```

<a id="sym-1992014"></a>

## base::WatchableIOMessagePumpPosix::FdWatcher::OnFileCanReadWithoutBlocking

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/watchable_io_message_pump_posix.h, строка 18 · prototype

```
void base::WatchableIOMessagePumpPosix::FdWatcher::OnFileCanReadWithoutBlocking(int fd)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992015"></a>

## base::WatchableIOMessagePumpPosix::FdWatcher::OnFileCanWriteWithoutBlocking

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/watchable_io_message_pump_posix.h, строка 19 · prototype

```
void base::WatchableIOMessagePumpPosix::FdWatcher::OnFileCanWriteWithoutBlocking(int fd)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992016"></a>

## base::WatchableIOMessagePumpPosix::FdWatcher::~FdWatcher

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/watchable_io_message_pump_posix.h, строка 22 · prototype

```
base::WatchableIOMessagePumpPosix::FdWatcher::~FdWatcher()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1992017"></a>

## base::WatchableIOMessagePumpPosix::FdWatchControllerInterface::FdWatchControllerInterface

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/watchable_io_message_pump_posix.h, строка 27 · prototype

```
base::WatchableIOMessagePumpPosix::FdWatchControllerInterface::FdWatchControllerInterface(const Location & from_here)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992018"></a>

## base::WatchableIOMessagePumpPosix::FdWatchControllerInterface::FdWatchControllerInterface

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/watchable_io_message_pump_posix.h, строка 29 · prototype

```
base::WatchableIOMessagePumpPosix::FdWatchControllerInterface::FdWatchControllerInterface(const FdWatchControllerInterface &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992019"></a>

## base::WatchableIOMessagePumpPosix::FdWatchControllerInterface::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/watchable_io_message_pump_posix.h, строка 30 · prototype

```
FdWatchControllerInterface & base::WatchableIOMessagePumpPosix::FdWatchControllerInterface::operator =(const FdWatchControllerInterface &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992020"></a>

## base::WatchableIOMessagePumpPosix::FdWatchControllerInterface::~FdWatchControllerInterface

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/watchable_io_message_pump_posix.h, строка 37 · prototype

```
base::WatchableIOMessagePumpPosix::FdWatchControllerInterface::~FdWatchControllerInterface()
```

Комментарий исходника

```
Subclasses must call StopWatchingFileDescriptor() in their destructor
(this parent class cannot generically do it for them as it must usually
be invoked before they destroy their state which happens before the
parent destructor is invoked).
```

<a id="sym-1992021"></a>

## base::WatchableIOMessagePumpPosix::FdWatchControllerInterface::StopWatchingFileDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/watchable_io_message_pump_posix.h, строка 47 · prototype

```
bool base::WatchableIOMessagePumpPosix::FdWatchControllerInterface::StopWatchingFileDescriptor()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992022"></a>

## base::WatchableIOMessagePumpPosix::FdWatchControllerInterface::created_from_location

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/watchable_io_message_pump_posix.h, строка 49 · function

```
const Location & base::WatchableIOMessagePumpPosix::FdWatchControllerInterface::created_from_location() const
```

Границы Ctags · строки 49–51

```
50 Возвращает created_from_location_
```

<a id="sym-1992023"></a>

## base::WorkIdProvider::GetForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/work_id_provider.h, строка 35 · prototype

```
WorkIdProvider * base::WorkIdProvider::GetForCurrentThread()
```

Комментарий исходника

```
Returns the WorkIdProvider for the current thread. Allocates a
WorkIdProvider in TLS if not already present.
```

<a id="sym-1992024"></a>

## base::WorkIdProvider::GetWorkId

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/work_id_provider.h, строка 43 · prototype

```
unsigned int base::WorkIdProvider::GetWorkId()
```

Комментарий исходника

```
Returns the work id for the thread to which this WorkIdProvider
belongs. The work id is 0 before calls to IncrementWorkId() and always
non-zero after that point. The implementation supports being invoked while
other threads are suspended, and thus is guaranteed to take no locks,
directly or indirectly. May be called from any thread, as long as the
owning thread hasn't been destroyed.
```

<a id="sym-1992025"></a>

## base::WorkIdProvider::~WorkIdProvider

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/work_id_provider.h, строка 46 · prototype

```
base::WorkIdProvider::~WorkIdProvider()
```

Комментарий исходника

```
Public to support unique_ptr<WorkIdProvider>.
```

<a id="sym-1992026"></a>

## base::WorkIdProvider::SetCurrentWorkIdForTesting

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/work_id_provider.h, строка 48 · prototype

```
void base::WorkIdProvider::SetCurrentWorkIdForTesting(unsigned int id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992027"></a>

## base::WorkIdProvider::IncrementWorkIdForTesting

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/work_id_provider.h, строка 49 · prototype

```
void base::WorkIdProvider::IncrementWorkIdForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992028"></a>

## base::WorkIdProvider::WorkIdProvider

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/work_id_provider.h, строка 51 · prototype

```
base::WorkIdProvider::WorkIdProvider(const WorkIdProvider &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992029"></a>

## base::WorkIdProvider::operator =

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/work_id_provider.h, строка 52 · prototype

```
WorkIdProvider & base::WorkIdProvider::operator =(const WorkIdProvider &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992030"></a>

## base::WorkIdProvider::WorkIdProvider

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/work_id_provider.h, строка 58 · prototype

```
base::WorkIdProvider::WorkIdProvider()
```

Вхождение вызова · строки 58–58

```
58 В теле другой функции вызывается WorkIdProvider(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1992031"></a>

## base::WorkIdProvider::IncrementWorkId

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/work_id_provider.h, строка 60 · prototype

```
void base::WorkIdProvider::IncrementWorkId()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992032"></a>

## base::WorkIdProvider::THREAD_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/message_loop/work_id_provider.h, строка 64 · prototype

```
base::WorkIdProvider::THREAD_CHECKER(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1873)

<a id="sym-1992033"></a>

## base::BucketRanges::BucketRanges

Source/ThirdParty/WebRTC/5414/Include/base/metrics/bucket_ranges.h, строка 37 · prototype

```
base::BucketRanges::BucketRanges(size_t num_ranges)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992034"></a>

## base::BucketRanges::BucketRanges

Source/ThirdParty/WebRTC/5414/Include/base/metrics/bucket_ranges.h, строка 39 · prototype

```
base::BucketRanges::BucketRanges(const BucketRanges &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992035"></a>

## base::BucketRanges::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/bucket_ranges.h, строка 40 · prototype

```
BucketRanges & base::BucketRanges::operator =(const BucketRanges &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992036"></a>

## base::BucketRanges::~BucketRanges

Source/ThirdParty/WebRTC/5414/Include/base/metrics/bucket_ranges.h, строка 42 · prototype

```
base::BucketRanges::~BucketRanges()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992037"></a>

## base::BucketRanges::size

Source/ThirdParty/WebRTC/5414/Include/base/metrics/bucket_ranges.h, строка 44 · function

```
size_t base::BucketRanges::size() const
```

Возвращает результат ranges_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает ranges_.size()
```

<a id="sym-1992038"></a>

## base::BucketRanges::range

Source/ThirdParty/WebRTC/5414/Include/base/metrics/bucket_ranges.h, строка 45 · function

```
HistogramBase::Sample base::BucketRanges::range(size_t i) const
```

Возвращает результат индексирования ranges_ значением i. Проверка допустимости индекса внутри оператора [] зависит от типа ranges_.

AST · строки 45–45

```
45 Возвращает ranges_[i]
```

<a id="sym-1992039"></a>

## base::BucketRanges::set_range

Source/ThirdParty/WebRTC/5414/Include/base/metrics/bucket_ranges.h, строка 46 · function

```
void base::BucketRanges::set_range(size_t i,HistogramBase::Sample value)
```

AST · строки 46–50

```
47 Вызывает DCHECK_LT(i, ranges_.size())
48 Вызывает DCHECK_GE(value, 0)
49 Записывает в ranges_[i] значение value
```

<a id="sym-1992040"></a>

## base::BucketRanges::checksum

Source/ThirdParty/WebRTC/5414/Include/base/metrics/bucket_ranges.h, строка 51 · function

```
uint32_t base::BucketRanges::checksum() const
```

AST · строки 51–51

```
51 Возвращает checksum_
```

<a id="sym-1992041"></a>

## base::BucketRanges::set_checksum

Source/ThirdParty/WebRTC/5414/Include/base/metrics/bucket_ranges.h, строка 52 · function

```
void base::BucketRanges::set_checksum(uint32_t checksum)
```

Выполняет присваивание checksum_ из checksum. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–52

```
52 Записывает в checksum_ значение checksum
```

<a id="sym-1992042"></a>

## base::BucketRanges::bucket_count

Source/ThirdParty/WebRTC/5414/Include/base/metrics/bucket_ranges.h, строка 58 · function

```
size_t base::BucketRanges::bucket_count() const
```

AST · строки 58–58

```
58 Возвращает ranges_.size() - 1
```

<a id="sym-1992043"></a>

## base::BucketRanges::CalculateChecksum

Source/ThirdParty/WebRTC/5414/Include/base/metrics/bucket_ranges.h, строка 62 · prototype

```
uint32_t base::BucketRanges::CalculateChecksum() const
```

Комментарий исходника

```
Checksum methods to verify whether the ranges are corrupted (e.g. bad
memory access).
```

<a id="sym-1992044"></a>

## base::BucketRanges::HasValidChecksum

Source/ThirdParty/WebRTC/5414/Include/base/metrics/bucket_ranges.h, строка 63 · prototype

```
bool base::BucketRanges::HasValidChecksum() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992045"></a>

## base::BucketRanges::ResetChecksum

Source/ThirdParty/WebRTC/5414/Include/base/metrics/bucket_ranges.h, строка 64 · prototype

```
void base::BucketRanges::ResetChecksum()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992046"></a>

## base::BucketRanges::Equals

Source/ThirdParty/WebRTC/5414/Include/base/metrics/bucket_ranges.h, строка 67 · prototype

```
bool base::BucketRanges::Equals(const BucketRanges * other) const
```

Комментарий исходника

```
Return true iff |other| object has same ranges_ as |this| object's ranges_.
```

<a id="sym-1992047"></a>

## base::BucketRanges::set_persistent_reference

Source/ThirdParty/WebRTC/5414/Include/base/metrics/bucket_ranges.h, строка 73 · function

```
void base::BucketRanges::set_persistent_reference(uint32_t ref) const
```

Передаёт управление persistent_reference_.store с аргументами ref, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 73–75

```
74 Вызывает persistent_reference_.store(ref, std::memory_order_release)
```

<a id="sym-1992048"></a>

## base::BucketRanges::persistent_reference

Source/ThirdParty/WebRTC/5414/Include/base/metrics/bucket_ranges.h, строка 76 · function

```
uint32_t base::BucketRanges::persistent_reference() const
```

Возвращает результат persistent_reference_.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–78

```
77 Возвращает persistent_reference_.load(std::memory_order_acquire)
```

<a id="sym-1992049"></a>

## base::Crc32

Source/ThirdParty/WebRTC/5414/Include/base/metrics/crc32.h, строка 20 · prototype

```
BASE_EXPORT uint32_t base::Crc32(uint32_t sum,const void * data,size_t size)
```

Комментарий исходника

```
This provides a simple, fast CRC-32 calculation that can be used for checking
the integrity of data.  It is not a "secure" calculation!  |sum| can start
with any seed or be used to continue an operation began with previous data.
```

<a id="sym-1992050"></a>

## base::DummyHistogram::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/metrics/dummy_histogram.h, строка 24 · prototype

```
DummyHistogram * base::DummyHistogram::GetInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992051"></a>

## base::DummyHistogram::DummyHistogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/dummy_histogram.h, строка 26 · prototype

```
base::DummyHistogram::DummyHistogram(const DummyHistogram &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992052"></a>

## base::DummyHistogram::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/dummy_histogram.h, строка 27 · prototype

```
DummyHistogram & base::DummyHistogram::operator =(const DummyHistogram &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992053"></a>

## base::DummyHistogram::CheckName

Source/ThirdParty/WebRTC/5414/Include/base/metrics/dummy_histogram.h, строка 30 · function

```
void base::DummyHistogram::CheckName(const StringPiece & name) const
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1992054"></a>

## base::DummyHistogram::name_hash

Source/ThirdParty/WebRTC/5414/Include/base/metrics/dummy_histogram.h, строка 31 · prototype

```
uint64_t base::DummyHistogram::name_hash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992055"></a>

## base::DummyHistogram::GetHistogramType

Source/ThirdParty/WebRTC/5414/Include/base/metrics/dummy_histogram.h, строка 32 · prototype

```
HistogramType base::DummyHistogram::GetHistogramType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992056"></a>

## base::DummyHistogram::HasConstructionArguments

Source/ThirdParty/WebRTC/5414/Include/base/metrics/dummy_histogram.h, строка 33 · prototype

```
bool base::DummyHistogram::HasConstructionArguments(Sample expected_minimum,Sample expected_maximum,size_t expected_bucket_count) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992057"></a>

## base::DummyHistogram::Add

Source/ThirdParty/WebRTC/5414/Include/base/metrics/dummy_histogram.h, строка 36 · function

```
void base::DummyHistogram::Add(Sample value)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1992058"></a>

## base::DummyHistogram::AddCount

Source/ThirdParty/WebRTC/5414/Include/base/metrics/dummy_histogram.h, строка 37 · function

```
void base::DummyHistogram::AddCount(Sample value,int count)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1992059"></a>

## base::DummyHistogram::AddSamples

Source/ThirdParty/WebRTC/5414/Include/base/metrics/dummy_histogram.h, строка 38 · function

```
void base::DummyHistogram::AddSamples(const HistogramSamples & samples)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1992060"></a>

## base::DummyHistogram::AddSamplesFromPickle

Source/ThirdParty/WebRTC/5414/Include/base/metrics/dummy_histogram.h, строка 39 · prototype

```
bool base::DummyHistogram::AddSamplesFromPickle(PickleIterator * iter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992061"></a>

## base::DummyHistogram::SnapshotSamples

Source/ThirdParty/WebRTC/5414/Include/base/metrics/dummy_histogram.h, строка 40 · prototype

```
std::unique_ptr<HistogramSamples> base::DummyHistogram::SnapshotSamples() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992062"></a>

## base::DummyHistogram::SnapshotDelta

Source/ThirdParty/WebRTC/5414/Include/base/metrics/dummy_histogram.h, строка 41 · prototype

```
std::unique_ptr<HistogramSamples> base::DummyHistogram::SnapshotDelta()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992063"></a>

## base::DummyHistogram::SnapshotFinalDelta

Source/ThirdParty/WebRTC/5414/Include/base/metrics/dummy_histogram.h, строка 42 · prototype

```
std::unique_ptr<HistogramSamples> base::DummyHistogram::SnapshotFinalDelta() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992064"></a>

## base::DummyHistogram::WriteAscii

Source/ThirdParty/WebRTC/5414/Include/base/metrics/dummy_histogram.h, строка 43 · function

```
void base::DummyHistogram::WriteAscii(std::string * output) const
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1992065"></a>

## base::DummyHistogram::ToGraphDict

Source/ThirdParty/WebRTC/5414/Include/base/metrics/dummy_histogram.h, строка 44 · prototype

```
Value::Dict base::DummyHistogram::ToGraphDict() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992066"></a>

## base::DummyHistogram::SerializeInfoImpl

Source/ThirdParty/WebRTC/5414/Include/base/metrics/dummy_histogram.h, строка 48 · function

```
void base::DummyHistogram::SerializeInfoImpl(Pickle * pickle) const
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1992067"></a>

## base::DummyHistogram::GetParameters

Source/ThirdParty/WebRTC/5414/Include/base/metrics/dummy_histogram.h, строка 49 · prototype

```
Value::Dict base::DummyHistogram::GetParameters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992068"></a>

## base::DummyHistogram::DummyHistogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/dummy_histogram.h, строка 54 · function

```
base::DummyHistogram::DummyHistogram()
```

AST · строки 54–54

```
54 Инициализирует — : HistogramBase("dummy_histogram")
54 Пустое тело функции.
```

<a id="sym-1992069"></a>

## base::DummyHistogram::~DummyHistogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/dummy_histogram.h, строка 55 · function

```
base::DummyHistogram::~DummyHistogram()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1992070"></a>

## base::FieldTrial::EntropyProvider::~EntropyProvider

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 95 · prototype

```
base::FieldTrial::EntropyProvider::~EntropyProvider()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992071"></a>

## base::FieldTrial::EntropyProvider::GetEntropyForTrial

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 102 · prototype

```
double base::FieldTrial::EntropyProvider::GetEntropyForTrial(StringPiece trial_name,uint32_t randomization_seed) const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992072"></a>

## base::FieldTrial::EntropyProvider::GetPseudorandomValue

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 107 · prototype

```
uint32_t base::FieldTrial::EntropyProvider::GetPseudorandomValue(uint32_t salt,uint32_t output_range) const
```

Комментарий исходника

```
Returns a pseudorandom integer in [0, output_range).
|salt| is a data parameter for the pseudorandom function.
```

<a id="sym-1992073"></a>

## base::FieldTrial::PickleState::PickleState

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 132 · prototype

```
base::FieldTrial::PickleState::PickleState()
```

Вхождение вызова · строки 132–132

```
132 В теле другой функции вызывается PickleState(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1992074"></a>

## base::FieldTrial::PickleState::PickleState

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 133 · prototype

```
base::FieldTrial::PickleState::PickleState(const PickleState & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992075"></a>

## base::FieldTrial::PickleState::~PickleState

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 134 · prototype

```
base::FieldTrial::PickleState::~PickleState()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992076"></a>

## base::FieldTrial::FieldTrialEntry::GetTrialAndGroupName

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 164 · prototype

```
bool base::FieldTrial::FieldTrialEntry::GetTrialAndGroupName(StringPiece * trial_name,StringPiece * group_name) const
```

Комментарий исходника

```
Calling this is only valid when the entry is initialized. That is, it
resides in shared memory and has a pickle containing the trial name and
group name following it.
```

<a id="sym-1992077"></a>

## base::FieldTrial::FieldTrialEntry::GetParams

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 170 · prototype

```
bool base::FieldTrial::FieldTrialEntry::GetParams(std::map<std::string,std::string> * params) const
```

Комментарий исходника

```
Calling this is only valid when the entry is initialized as well. Reads
the parameters following the trial and group name and stores them as
key-value mappings in |params|.
```

<a id="sym-1992078"></a>

## base::FieldTrial::FieldTrialEntry::GetPickleIterator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 174 · prototype

```
PickleIterator base::FieldTrial::FieldTrialEntry::GetPickleIterator() const
```

Комментарий исходника

```
Returns an iterator over the data containing names and params.
```

<a id="sym-1992079"></a>

## base::FieldTrial::FieldTrialEntry::ReadStringPair

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 178 · prototype

```
bool base::FieldTrial::FieldTrialEntry::ReadStringPair(PickleIterator * iter,StringPiece * trial_name,StringPiece * group_name) const
```

Комментарий исходника

```
Takes the iterator and writes out the first two items into |trial_name|
and |group_name|.
```

<a id="sym-1992080"></a>

## base::FieldTrial::FieldTrial

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 189 · prototype

```
base::FieldTrial::FieldTrial(const FieldTrial &)
```

Явное объявление · строки 189–189

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992081"></a>

## base::FieldTrial::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 190 · prototype

```
FieldTrial & base::FieldTrial::operator =(const FieldTrial &)
```

Явное объявление · строки 190–190

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992082"></a>

## base::FieldTrial::AppendGroup

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 198 · prototype

```
void base::FieldTrial::AppendGroup(const std::string & name,Probability group_probability)
```

Комментарий исходника

```
Establishes the name and probability of the next group in this trial.
Sometimes, based on construction randomization, this call may cause the
provided group to be *THE* group selected for use in this instance.
AppendGroup can be called after calls to group() but it should be avoided
if possible. Doing so may be confusing since it won't change the group
selection.
```

<a id="sym-1992083"></a>

## base::FieldTrial::trial_name

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 201 · function

```
const std::string & base::FieldTrial::trial_name() const
```

Границы Ctags · строки 201–201

```
201 Возвращает trial_name_
```

<a id="sym-1992084"></a>

## base::FieldTrial::Activate

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 207 · prototype

```
void base::FieldTrial::Activate()
```

Комментарий исходника

```
Finalizes the group assignment and notifies any/all observers. This is a
no-op if the trial is already active. Note this will force an instance to
participate, and make it illegal to attempt to probabilistically add any
other groups to the trial.
```

<a id="sym-1992085"></a>

## base::FieldTrial::group_name

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 211 · prototype

```
const std::string & base::FieldTrial::group_name()
```

Комментарий исходника

```
If the group's name is empty, a string version containing the group number
is used as the group name. This causes a winner to be chosen if none was.
```

<a id="sym-1992086"></a>

## base::FieldTrial::GetGroupNameWithoutActivation

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 216 · prototype

```
const std::string & base::FieldTrial::GetGroupNameWithoutActivation()
```

Комментарий исходника

```
Finalizes the group choice and returns the chosen group, but does not mark
the trial as active - so its state will not be reported until group_name()
or similar is called.
```

<a id="sym-1992087"></a>

## base::FieldTrial::SetForced

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 226 · prototype

```
void base::FieldTrial::SetForced()
```

Комментарий исходника

```
Set the field trial as forced, meaning that it was setup earlier than
the hard coded registration of the field trial to override it.
This allows the code that was hard coded to register the field trial to
still succeed even though the field trial has already been registered.
This must be called after appending all the groups, since we will make
the group choice here. Note that this is a NOOP for already forced trials.
And, as the rest of the FieldTrial code, this is not thread safe and must
be done from the UI thread.
```

<a id="sym-1992088"></a>

## base::FieldTrial::EnableBenchmarking

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 229 · prototype

```
void base::FieldTrial::EnableBenchmarking()
```

Комментарий исходника

```
Supports benchmarking by causing field trials' default groups to be chosen.
```

<a id="sym-1992089"></a>

## base::FieldTrial::CreateSimulatedFieldTrial

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 241 · prototype

```
FieldTrial * base::FieldTrial::CreateSimulatedFieldTrial(StringPiece trial_name,Probability total_probability,StringPiece default_group_name,double entropy_value)
```

Комментарий исходника

```
Creates a FieldTrial object with the specified parameters, to be used for
simulation of group assignment without actually affecting global field
trial state in the running process. Group assignment will be done based on
|entropy_value|, which must have a range of [0, 1).

Note: Using this function will not register the field trial globally in the
running process - for that, use FieldTrialList::FactoryGetFieldTrial().

The ownership of the returned FieldTrial is transfered to the caller which
is responsible for deref'ing it (e.g. by using scoped_refptr<FieldTrial>).
```

<a id="sym-1992090"></a>

## base::FieldTrial::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 248 · prototype

```
base::FieldTrial::FRIEND_TEST_ALL_PREFIXES(FieldTrialTest,Registration)
```

[Одноимённые определения макроса](macros.md#macro-561)

Комментарий исходника

```
Allow tests to access our innards for testing purposes.
```

<a id="sym-1992091"></a>

## base::FieldTrial::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 249 · prototype

```
base::FieldTrial::FRIEND_TEST_ALL_PREFIXES(FieldTrialTest,AbsoluteProbabilities)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992092"></a>

## base::FieldTrial::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 250 · prototype

```
base::FieldTrial::FRIEND_TEST_ALL_PREFIXES(FieldTrialTest,RemainingProbability)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992093"></a>

## base::FieldTrial::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 251 · prototype

```
base::FieldTrial::FRIEND_TEST_ALL_PREFIXES(FieldTrialTest,FiftyFiftyProbability)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992094"></a>

## base::FieldTrial::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 252 · prototype

```
base::FieldTrial::FRIEND_TEST_ALL_PREFIXES(FieldTrialTest,MiddleProbabilities)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992095"></a>

## base::FieldTrial::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 253 · prototype

```
base::FieldTrial::FRIEND_TEST_ALL_PREFIXES(FieldTrialTest,OneWinner)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992096"></a>

## base::FieldTrial::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 254 · prototype

```
base::FieldTrial::FRIEND_TEST_ALL_PREFIXES(FieldTrialTest,DisableProbability)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992097"></a>

## base::FieldTrial::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 255 · prototype

```
base::FieldTrial::FRIEND_TEST_ALL_PREFIXES(FieldTrialTest,ActiveGroups)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992098"></a>

## base::FieldTrial::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 256 · prototype

```
base::FieldTrial::FRIEND_TEST_ALL_PREFIXES(FieldTrialTest,AllGroups)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992099"></a>

## base::FieldTrial::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 257 · prototype

```
base::FieldTrial::FRIEND_TEST_ALL_PREFIXES(FieldTrialTest,ActiveGroupsNotFinalized)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992100"></a>

## base::FieldTrial::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 258 · prototype

```
base::FieldTrial::FRIEND_TEST_ALL_PREFIXES(FieldTrialTest,Save)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992101"></a>

## base::FieldTrial::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 259 · prototype

```
base::FieldTrial::FRIEND_TEST_ALL_PREFIXES(FieldTrialTest,SaveAll)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992102"></a>

## base::FieldTrial::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 260 · prototype

```
base::FieldTrial::FRIEND_TEST_ALL_PREFIXES(FieldTrialTest,DuplicateRestore)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992103"></a>

## base::FieldTrial::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 261 · prototype

```
base::FieldTrial::FRIEND_TEST_ALL_PREFIXES(FieldTrialTest,SetForcedTurnFeatureOff)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992104"></a>

## base::FieldTrial::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 262 · prototype

```
base::FieldTrial::FRIEND_TEST_ALL_PREFIXES(FieldTrialTest,SetForcedTurnFeatureOn)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992105"></a>

## base::FieldTrial::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 263 · prototype

```
base::FieldTrial::FRIEND_TEST_ALL_PREFIXES(FieldTrialTest,SetForcedChangeDefault_Default)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992106"></a>

## base::FieldTrial::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 264 · prototype

```
base::FieldTrial::FRIEND_TEST_ALL_PREFIXES(FieldTrialTest,SetForcedChangeDefault_NonDefault)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992107"></a>

## base::FieldTrial::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 265 · prototype

```
base::FieldTrial::FRIEND_TEST_ALL_PREFIXES(FieldTrialTest,ObserveReentrancy)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992108"></a>

## base::FieldTrial::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 266 · prototype

```
base::FieldTrial::FRIEND_TEST_ALL_PREFIXES(FieldTrialTest,FloatBoundariesGiveEqualGroupSizes)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992109"></a>

## base::FieldTrial::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 267 · prototype

```
base::FieldTrial::FRIEND_TEST_ALL_PREFIXES(FieldTrialTest,DoesNotSurpassTotalProbability)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992110"></a>

## base::FieldTrial::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 268 · prototype

```
base::FieldTrial::FRIEND_TEST_ALL_PREFIXES(FieldTrialListTest,DoNotAddSimulatedFieldTrialsToAllocator)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992111"></a>

## base::FieldTrial::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 270 · prototype

```
base::FieldTrial::FRIEND_TEST_ALL_PREFIXES(FieldTrialListTest,ClearParamsFromSharedMemory)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992112"></a>

## base::FieldTrial::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 271 · prototype

```
base::FieldTrial::FRIEND_TEST_ALL_PREFIXES(FieldTrialListTest,TestGetRandomizedFieldTrialCount)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992113"></a>

## base::FieldTrial::FieldTrial

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 287 · prototype

```
base::FieldTrial::FieldTrial(StringPiece trial_name,Probability total_probability,StringPiece default_group_name,double entropy_value)
```

Комментарий исходника

```
Creates a field trial with the specified parameters. Group assignment will
be done based on |entropy_value|, which must have a range of [0, 1).
```

<a id="sym-1992114"></a>

## base::FieldTrial::~FieldTrial

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 292 · prototype

```
base::FieldTrial::~FieldTrial()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992115"></a>

## base::FieldTrial::default_group_name

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 295 · function

```
const std::string & base::FieldTrial::default_group_name() const
```

Границы Ctags · строки 295–295

```
295 Возвращает default_group_name_
```

<a id="sym-1992116"></a>

## base::FieldTrial::SetTrialRegistered

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 299 · prototype

```
void base::FieldTrial::SetTrialRegistered()
```

Комментарий исходника

```
Marks this trial as having been registered with the FieldTrialList. Must be
called no more than once and before any |group()| calls have occurred.
```

<a id="sym-1992117"></a>

## base::FieldTrial::SetGroupChoice

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 302 · prototype

```
void base::FieldTrial::SetGroupChoice(const std::string & group_name,int number)
```

Комментарий исходника

```
Sets the chosen group name and number.
```

<a id="sym-1992118"></a>

## base::FieldTrial::FinalizeGroupChoice

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 307 · prototype

```
void base::FieldTrial::FinalizeGroupChoice()
```

Комментарий исходника

```
Ensures that a group is chosen, if it hasn't yet been. The field trial
might yet be disabled, so this call will *not* notify observers of the
status.
```

<a id="sym-1992119"></a>

## base::FieldTrial::GetActiveGroup

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 315 · prototype

```
bool base::FieldTrial::GetActiveGroup(ActiveGroup * active_group) const
```

Комментарий исходника

```
Returns the trial name and selected group name for this field trial via
the output parameter |active_group|, but only if the group has already
been chosen and has been externally observed via |group()| and the trial
has not been disabled. In that case, true is returned and |active_group|
is filled in; otherwise, the result is false and |active_group| is left
untouched.
```

<a id="sym-1992120"></a>

## base::FieldTrial::GetStateWhileLocked

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 319 · prototype

```
void base::FieldTrial::GetStateWhileLocked(PickleState * field_trial_state)
```

Комментарий исходника

```
Returns the trial name and selected group name for this field trial via
the output parameter |field_trial_state| for all the studies.
```

<a id="sym-1992121"></a>

## base::FieldTrial::group_name_internal

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 322 · function

```
const std::string & base::FieldTrial::group_name_internal() const
```

Границы Ctags · строки 322–322

```
322 Возвращает group_name_
```

<a id="sym-1992122"></a>

## base::FieldTrialList::Observer::OnFieldTrialGroupFinalized

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 389 · prototype

```
void base::FieldTrialList::Observer::OnFieldTrialGroupFinalized(const std::string & trial_name,const std::string & group_name)
```

Явное объявление · строки 389–389

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992123"></a>

## base::FieldTrialList::Observer::~Observer

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 393 · prototype

```
base::FieldTrialList::Observer::~Observer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992124"></a>

## base::FieldTrialList::FieldTrialList

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 397 · prototype

```
base::FieldTrialList::FieldTrialList()
```

Комментарий исходника

```
This singleton holds the global list of registered FieldTrials.
```

<a id="sym-1992125"></a>

## base::FieldTrialList::FieldTrialList

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 398 · prototype

```
base::FieldTrialList::FieldTrialList(const FieldTrialList &)
```

Явное объявление · строки 398–398

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992126"></a>

## base::FieldTrialList::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 399 · prototype

```
FieldTrialList & base::FieldTrialList::operator =(const FieldTrialList &)
```

Явное объявление · строки 399–399

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992127"></a>

## base::FieldTrialList::~FieldTrialList

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 402 · prototype

```
base::FieldTrialList::~FieldTrialList()
```

Комментарий исходника

```
Destructor Release()'s references to all registered FieldTrial instances.
```

<a id="sym-1992128"></a>

## base::FieldTrialList::FactoryGetFieldTrial

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 424 · prototype

```
FieldTrial * base::FieldTrialList::FactoryGetFieldTrial(StringPiece trial_name,FieldTrial::Probability total_probability,StringPiece default_group_name,const FieldTrial::EntropyProvider & entropy_provider,uint32_t randomization_seed=0)
```

Комментарий исходника

```
Gets a FieldTrial instance from the factory.

|trial_name| (a) is used to register the instance with the FieldTrialList
class and (b) can be used to find the trial (only one trial can be present
for each name). |default_group_name| is the name of the group that is
chosen if none of the subsequent appended groups are chosen. Note that the
default group is also chosen whenever |enable_benchmarking_| is true.

Group probabilities that are later supplied must sum to less than or equal
to the |total_probability|.

The |entropy_provider| is used for randomizing group selection. The
|randomization_seed| will be passed to the EntropyProvider in addition
to the trial name, and it's handling is defined by the EntropyProvider.
* SessionEntropyProvider requires it to be 0 by DCHECK.
* SHA1 and NormalizedMurmurHash providers will use a non-zero value as a
salt _instead_ of using the trial name.

This static method can be used to get a startup-randomized FieldTrial or a
previously created forced FieldTrial.
```

<a id="sym-1992129"></a>

## base::FieldTrialList::Find

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 433 · prototype

```
FieldTrial * base::FieldTrialList::Find(StringPiece trial_name)
```

Комментарий исходника

```
The Find() method can be used to test to see if a named trial was already
registered, or to retrieve a pointer to it from the global map.
```

<a id="sym-1992130"></a>

## base::FieldTrialList::FindValue

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 437 · prototype

```
int base::FieldTrialList::FindValue(StringPiece trial_name)
```

Комментарий исходника

```
Returns the group number chosen for the named trial, or
FieldTrial::kNotFinalized if the trial does not exist.
```

<a id="sym-1992131"></a>

## base::FieldTrialList::FindFullName

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 445 · prototype

```
std::string base::FieldTrialList::FindFullName(StringPiece trial_name)
```

Комментарий исходника

```
Returns the group name chosen for the named trial, or the empty string if
the trial does not exist. The first call of this function on a given field
trial will mark it as active, so that its state will be reported with usage
metrics, crashes, etc.
Note: Direct use of this function and related FieldTrial functions is
generally discouraged - instead please use base::Feature when possible.
```

<a id="sym-1992132"></a>

## base::FieldTrialList::TrialExists

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 448 · prototype

```
bool base::FieldTrialList::TrialExists(StringPiece trial_name)
```

Комментарий исходника

```
Returns true if the named trial has been registered.
```

<a id="sym-1992133"></a>

## base::FieldTrialList::IsTrialActive

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 451 · prototype

```
bool base::FieldTrialList::IsTrialActive(StringPiece trial_name)
```

Комментарий исходника

```
Returns true if the named trial exists and has been activated.
```

<a id="sym-1992134"></a>

## base::FieldTrialList::StatesToString

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 461 · prototype

```
void base::FieldTrialList::StatesToString(std::string * output)
```

Комментарий исходника

```
Creates a persistent representation of active FieldTrial instances for
resurrection in another process. This allows randomization to be done in
one process, and secondary processes can be synchronized on the result.
The resulting string contains the name and group name pairs of all
registered FieldTrials for which the group has been chosen and externally
observed (via |group()|) and which have not been disabled, with "/" used
to separate all names and to terminate the string. This string is parsed
by |CreateTrialsFromString()|.
```

<a id="sym-1992135"></a>

## base::FieldTrialList::AllStatesToString

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 471 · prototype

```
void base::FieldTrialList::AllStatesToString(std::string * output)
```

Комментарий исходника

```
Creates a persistent representation of all FieldTrial instances for
resurrection in another process. This allows randomization to be done in
one process, and secondary processes can be synchronized on the result.
The resulting string contains the name and group name pairs of all
registered FieldTrials,
with "/" used to separate all names and to terminate the string. All
activated trials have their name prefixed with "*". This string is parsed
by |CreateTrialsFromString()|.
```

<a id="sym-1992136"></a>

## base::FieldTrialList::AllParamsToString

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 480 · prototype

```
std::string base::FieldTrialList::AllParamsToString(EscapeDataFunc encode_data_func)
```

Комментарий исходника

```
Creates a persistent representation of all FieldTrial params for
resurrection in another process. The returned string contains the trial
name and group name pairs of all registered FieldTrials. The pair is
followed by ':' separator and list of param name and values separated by
'/'. It also takes |encode_data_func| function pointer for encodeing
special characters. This string is parsed by
|AssociateParamsFromString()|.
```

<a id="sym-1992137"></a>

## base::FieldTrialList::GetActiveFieldTrialGroups

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 486 · prototype

```
void base::FieldTrialList::GetActiveFieldTrialGroups(FieldTrial::ActiveGroups * active_groups)
```

Комментарий исходника

```
Fills in the supplied vector |active_groups| (which must be empty when
called) with a snapshot of all registered FieldTrials for which the group
has been chosen and externally observed (via |group()|) and which have
not been disabled.
```

<a id="sym-1992138"></a>

## base::FieldTrialList::GetActiveFieldTrialGroupsFromString

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 490 · prototype

```
void base::FieldTrialList::GetActiveFieldTrialGroupsFromString(const std::string & trials_string,FieldTrial::ActiveGroups * active_groups)
```

Комментарий исходника

```
Returns the field trials that are marked active in |trials_string|.
```

<a id="sym-1992139"></a>

## base::FieldTrialList::GetInitiallyActiveFieldTrials

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 498 · prototype

```
void base::FieldTrialList::GetInitiallyActiveFieldTrials(const CommandLine & command_line,FieldTrial::ActiveGroups * active_groups)
```

Комментарий исходника

```
Returns the field trials that were active when the process was
created. Either parses the field trial string or the shared memory
holding field trial information.
Must be called only after a call to CreateTrialsFromCommandLine().
```

<a id="sym-1992140"></a>

## base::FieldTrialList::CreateTrialsFromString

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 510 · prototype

```
bool base::FieldTrialList::CreateTrialsFromString(const std::string & trials_string)
```

Комментарий исходника

```
Use a state string (re: StatesToString()) to augment the current list of
field trials to include the supplied trials, and using a 100% probability
for each trial, force them to have the same group string. This is commonly
used in a non-browser process, to carry randomly selected state in a
browser process into this non-browser process, but could also be invoked
through a command line argument to the browser process. Created field
trials will be marked "used" for the purposes of active trial reporting
if they are prefixed with |kActivationMarker|.
```

<a id="sym-1992141"></a>

## base::FieldTrialList::CreateTrialsFromCommandLine

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 521 · prototype

```
void base::FieldTrialList::CreateTrialsFromCommandLine(const CommandLine & cmd_line,uint32_t fd_key)
```

Комментарий исходника

```
Achieves the same thing as CreateTrialsFromString, except wraps the logic
by taking in the trials from the command line, either via shared memory
handle or command line argument.
On non-Mac POSIX platforms, we simply get the trials from opening |fd_key|
if using shared memory. The argument is needed here since //base can't
depend on //content. |fd_key| is unused on other platforms.
On other platforms, we expect the |cmd_line| switch for kFieldTrialHandle
to contain the shared memory handle that contains the field trial
allocator.
```

<a id="sym-1992142"></a>

## base::FieldTrialList::CreateFeaturesFromCommandLine

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 526 · prototype

```
void base::FieldTrialList::CreateFeaturesFromCommandLine(const CommandLine & command_line,FeatureList * feature_list)
```

Комментарий исходника

```
Creates base::Feature overrides from the command line by first trying to
use shared memory and then falling back to the command line if it fails.
```

<a id="sym-1992143"></a>

## base::FieldTrialList::PopulateLaunchOptionsWithFieldTrialState

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 533 · prototype

```
void base::FieldTrialList::PopulateLaunchOptionsWithFieldTrialState(CommandLine * command_line,LaunchOptions * launch_options)
```

Комментарий исходника

```
Populates |command_line| and |launch_options| with the handles and command
line arguments necessary for a child process to inherit the shared-memory
object containing the FieldTrial configuration.
```

<a id="sym-1992144"></a>

## base::FieldTrialList::GetFieldTrialDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 543 · prototype

```
int base::FieldTrialList::GetFieldTrialDescriptor()
```

Комментарий исходника

```
On POSIX, we also need to explicitly pass down this file descriptor that
should be shared with the child process. Returns -1 if it was not
initialized properly. The current process remains the onwer of the passed
descriptor.
```

<a id="sym-1992145"></a>

## base::FieldTrialList::DuplicateFieldTrialSharedMemoryForTesting

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 546 · prototype

```
ReadOnlySharedMemoryRegion base::FieldTrialList::DuplicateFieldTrialSharedMemoryForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992146"></a>

## base::FieldTrialList::CreateFieldTrial

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 554 · prototype

```
FieldTrial * base::FieldTrialList::CreateFieldTrial(StringPiece name,StringPiece group_name)
```

Комментарий исходника

```
Create a FieldTrial with the given |name| and using 100% probability for
the FieldTrial, force FieldTrial to have the same group string as
|group_name|. This is commonly used in a non-browser process, to carry
randomly selected state in a browser process into this non-browser process.
It returns NULL if there is a FieldTrial that is already registered with
the same |name| but has different finalized group string (|group_name|).
```

<a id="sym-1992147"></a>

## base::FieldTrialList::AddObserver

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 561 · prototype

```
bool base::FieldTrialList::AddObserver(Observer * observer)
```

Комментарий исходника

```
Add an observer to be notified when a field trial is irrevocably committed
to being part of some specific field_group (and hence the group_name is
also finalized for that field_trial). Returns false and does nothing if
there is no FieldTrialList singleton. The observer can be notified on any
sequence; it must be thread-safe.
```

<a id="sym-1992148"></a>

## base::FieldTrialList::RemoveObserver

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 566 · prototype

```
void base::FieldTrialList::RemoveObserver(Observer * observer)
```

Комментарий исходника

```
Remove an observer. This cannot be invoked concurrently with
FieldTrial::group() (typically, this means that no other thread should be
running when this is invoked).
```

<a id="sym-1992149"></a>

## base::FieldTrialList::NotifyFieldTrialGroupSelection

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 569 · prototype

```
void base::FieldTrialList::NotifyFieldTrialGroupSelection(FieldTrial * field_trial)
```

Комментарий исходника

```
Notify all observers that a group has been finalized for |field_trial|.
```

<a id="sym-1992150"></a>

## base::FieldTrialList::GetFieldTrialCount

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 572 · prototype

```
size_t base::FieldTrialList::GetFieldTrialCount()
```

Комментарий исходника

```
Return the number of active field trials.
```

<a id="sym-1992151"></a>

## base::FieldTrialList::GetRandomizedFieldTrialCount

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 577 · prototype

```
size_t base::FieldTrialList::GetRandomizedFieldTrialCount()
```

Комментарий исходника

```
Return the number of active field trials registered as randomized trials.
Trials created using the CreateFieldTrial() do not count towards this
total.
```

<a id="sym-1992152"></a>

## base::FieldTrialList::GetParamsFromSharedMemory

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 582 · prototype

```
bool base::FieldTrialList::GetParamsFromSharedMemory(FieldTrial * field_trial,std::map<std::string,std::string> * params)
```

Комментарий исходника

```
Gets the parameters for |field_trial| from shared memory and stores them in
|params|. This is only exposed for use by FieldTrialParamAssociator and
shouldn't be used by anything else.
```

<a id="sym-1992153"></a>

## base::FieldTrialList::ClearParamsFromSharedMemoryForTesting

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 587 · prototype

```
void base::FieldTrialList::ClearParamsFromSharedMemoryForTesting()
```

Комментарий исходника

```
Clears all the params in the allocator.
```

<a id="sym-1992154"></a>

## base::FieldTrialList::DumpAllFieldTrialsToPersistentAllocator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 591 · prototype

```
void base::FieldTrialList::DumpAllFieldTrialsToPersistentAllocator(PersistentMemoryAllocator * allocator)
```

Комментарий исходника

```
Dumps field trial state to an allocator so that it can be analyzed after a
crash.
```

<a id="sym-1992155"></a>

## base::FieldTrialList::GetAllFieldTrialsFromPersistentAllocator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 598 · prototype

```
std::vector<const FieldTrial::FieldTrialEntry * > base::FieldTrialList::GetAllFieldTrialsFromPersistentAllocator(PersistentMemoryAllocator const & allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992156"></a>

## base::FieldTrialList::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 604 · prototype

```
FieldTrialList * base::FieldTrialList::GetInstance()
```

Комментарий исходника

```
Returns a pointer to the global instance. This is exposed so that it can
be used in a DCHECK in FeatureList and ScopedFeatureList test-only logic
and is not intended to be used widely beyond those cases.
```

<a id="sym-1992157"></a>

## base::FieldTrialList::BackupInstanceForTesting

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 607 · prototype

```
FieldTrialList * base::FieldTrialList::BackupInstanceForTesting()
```

Комментарий исходника

```
For testing, sets the global instance to null and returns the previous one.
```

<a id="sym-1992158"></a>

## base::FieldTrialList::RestoreInstanceForTesting

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 610 · prototype

```
void base::FieldTrialList::RestoreInstanceForTesting(FieldTrialList * instance)
```

Комментарий исходника

```
For testing, sets the global instance to |instance|.
```

<a id="sym-1992159"></a>

## base::FieldTrialList::GetAllFieldTrialStates

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 615 · prototype

```
std::vector<FieldTrial::State> base::FieldTrialList::GetAllFieldTrialStates(PassKey<test::ScopedFeatureList>)
```

Комментарий исходника

```
Creates a list of FieldTrial::State for all FieldTrial instances.
StringPiece members are bound to the lifetime of the corresponding
FieldTrial.
```

<a id="sym-1992160"></a>

## base::FieldTrialList::CreateTrialsFromFieldTrialStates

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 629 · prototype

```
bool base::FieldTrialList::CreateTrialsFromFieldTrialStates(PassKey<test::ScopedFeatureList>,const std::vector<FieldTrial::State> & entries)
```

Комментарий исходника

```
Create FieldTrials from a list of FieldTrial::State. This method is only
available to ScopedFeatureList for testing. The most typical usescase is:
(1) AllStatesToFieldTrialStates(&field_trials);
(2) backup_ = BackupInstanceForTesting();
// field_trials depends on backup_'s lifetype.
(3) field_trial_list_ = new FieldTrialList();
(4) CreateTrialsFromFieldTrialStates(field_trials);
// Copy backup_'s fieldtrials to the new field_trial_list_ while
// backup_ is alive.
For resurrestion in another process, need to use AllStatesToString and
CreateFieldTrialsFromString.
```

<a id="sym-1992161"></a>

## base::FieldTrialList::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 635 · prototype

```
base::FieldTrialList::FRIEND_TEST_ALL_PREFIXES(FieldTrialListTest,InstantiateAllocator)
```

[Одноимённые определения макроса](macros.md#macro-561)

Комментарий исходника

```
Allow tests to access our innards for testing purposes.
```

<a id="sym-1992162"></a>

## base::FieldTrialList::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 636 · prototype

```
base::FieldTrialList::FRIEND_TEST_ALL_PREFIXES(FieldTrialListTest,AddTrialsToAllocator)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992163"></a>

## base::FieldTrialList::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 637 · prototype

```
base::FieldTrialList::FRIEND_TEST_ALL_PREFIXES(FieldTrialListTest,DoNotAddSimulatedFieldTrialsToAllocator)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992164"></a>

## base::FieldTrialList::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 639 · prototype

```
base::FieldTrialList::FRIEND_TEST_ALL_PREFIXES(FieldTrialListTest,AssociateFieldTrialParams)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992165"></a>

## base::FieldTrialList::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 640 · prototype

```
base::FieldTrialList::FRIEND_TEST_ALL_PREFIXES(FieldTrialListTest,ClearParamsFromSharedMemory)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992166"></a>

## base::FieldTrialList::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 641 · prototype

```
base::FieldTrialList::FRIEND_TEST_ALL_PREFIXES(FieldTrialListTest,SerializeSharedMemoryRegionMetadata)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992167"></a>

## base::FieldTrialList::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 644 · prototype

```
base::FieldTrialList::FRIEND_TEST_ALL_PREFIXES(FieldTrialListTest,CheckReadOnlySharedMemoryRegion)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992168"></a>

## base::FieldTrialList::SerializeSharedMemoryRegionMetadata

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 657 · prototype

```
std::string base::FieldTrialList::SerializeSharedMemoryRegionMetadata(const ReadOnlySharedMemoryRegion & shm,LaunchOptions * launch_options)
```

Комментарий исходника

```
Serialization is used to pass information about the shared memory handle
to child processes. This is achieved by passing a stringified reference to
the relevant OS resources to the child process.

Serialization populates |launch_options| with the relevant OS handles to
transfer or copy to the child process and returns serialized information
to be passed to the kFieldTrialHandle command-line switch.
Note: On non-Mac POSIX platforms, it is necessary to pass down the file
descriptor for the shared memory separately. It can be accessed via the
GetFieldTrialDescriptor() API.
```

<a id="sym-1992169"></a>

## base::FieldTrialList::DeserializeSharedMemoryRegionMetadata

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 666 · prototype

```
ReadOnlySharedMemoryRegion base::FieldTrialList::DeserializeSharedMemoryRegionMetadata(const std::string & switch_value,int fd)
```

Комментарий исходника

```
Deserialization instantiates the shared memory region for FieldTrials from
the serialized information contained in |switch_value|. Returns an invalid
ReadOnlySharedMemoryRegion on failure.
|fd| is used on non-Mac POSIX platforms to instantiate the shared memory
region via a file descriptor.
```

<a id="sym-1992170"></a>

## base::FieldTrialList::CreateTrialsFromSwitchValue

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 676 · prototype

```
bool base::FieldTrialList::CreateTrialsFromSwitchValue(const std::string & switch_value,uint32_t fd_key)
```

Комментарий исходника

```
Takes in |handle_switch| from the command line which represents the shared
memory handle for field trials, parses it, and creates the field trials.
Returns true on success, false on failure.
|switch_value| also contains the serialized GUID.
|fd_key| is used on non-Mac POSIX platforms as the file descriptor passed
down to the child process for the shared memory region.
```

<a id="sym-1992171"></a>

## base::FieldTrialList::CreateTrialsFromSharedMemoryRegion

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 683 · prototype

```
bool base::FieldTrialList::CreateTrialsFromSharedMemoryRegion(const ReadOnlySharedMemoryRegion & shm_region)
```

Комментарий исходника

```
Takes an unmapped ReadOnlySharedMemoryRegion, maps it with the correct size
and creates field trials via CreateTrialsFromSharedMemoryMapping(). Returns
true if successful and false otherwise.
```

<a id="sym-1992172"></a>

## base::FieldTrialList::CreateTrialsFromSharedMemoryMapping

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 691 · prototype

```
bool base::FieldTrialList::CreateTrialsFromSharedMemoryMapping(ReadOnlySharedMemoryMapping shm_mapping)
```

Комментарий исходника

```
Expects a mapped piece of shared memory |shm_mapping| that was created from
the browser process's field_trial_allocator and shared via the command
line. This function recreates the allocator, iterates through all the field
trials in it, and creates them via CreateFieldTrial(). Returns true if
successful and false otherwise.
```

<a id="sym-1992173"></a>

## base::FieldTrialList::InstantiateFieldTrialAllocatorIfNeeded

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 697 · prototype

```
void base::FieldTrialList::InstantiateFieldTrialAllocatorIfNeeded()
```

Комментарий исходника

```
Instantiate the field trial allocator, add all existing field trials to it,
and duplicates its handle to a read-only handle, which gets stored in
|readonly_allocator_handle|.
```

<a id="sym-1992174"></a>

## base::FieldTrialList::AddToAllocatorWhileLocked

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 701 · prototype

```
void base::FieldTrialList::AddToAllocatorWhileLocked(PersistentMemoryAllocator * allocator,FieldTrial * field_trial)
```

Комментарий исходника

```
Adds the field trial to the allocator. Caller must hold a lock before
calling this.
```

<a id="sym-1992175"></a>

## base::FieldTrialList::ActivateFieldTrialEntryWhileLocked

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 705 · prototype

```
void base::FieldTrialList::ActivateFieldTrialEntryWhileLocked(FieldTrial * field_trial)
```

Комментарий исходника

```
Activate the corresponding field trial entry struct in shared memory.
```

<a id="sym-1992176"></a>

## base::FieldTrialList::PreLockedFind

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 711 · prototype

```
FieldTrial * base::FieldTrialList::PreLockedFind(StringPiece name)
```

Комментарий исходника

```
Helper function should be called only while holding lock_.
```

<a id="sym-1992177"></a>

## base::FieldTrialList::Register

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 719 · prototype

```
void base::FieldTrialList::Register(FieldTrial * trial,bool is_randomized_trial)
```

Комментарий исходника

```
Register() stores a pointer to the given trial in a global map.
This method also AddRef's the indicated trial.
This should always be called after creating a new FieldTrial instance.
If the caller wants to select the instance's group randomly,
|is_randomized_trial| should be true to count the number of randomized
trials correctly. Otherwise, false.
```

<a id="sym-1992178"></a>

## base::FieldTrialList::GetRegisteredTrials

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 722 · prototype

```
RegistrationMap base::FieldTrialList::GetRegisteredTrials()
```

Комментарий исходника

```
Returns all the registered trials.
```

<a id="sym-1992179"></a>

## base::FieldTrialList::CreateTrialsFromFieldTrialStatesInternal

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 727 · prototype

```
bool base::FieldTrialList::CreateTrialsFromFieldTrialStatesInternal(const std::vector<FieldTrial::State> & entries)
```

Комментарий исходника

```
Create field trials from a list of FieldTrial::State.
CreateTrialsFromString() and CreateTrialsFromFieldTrialStates() use this
method internally.
```

<a id="sym-1992180"></a>

## base::FieldTrialList::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 741 · prototype

```
RegistrationMap registered_ base::FieldTrialList::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1992181"></a>

## base::FieldTrialList::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 744 · prototype

```
size_t num_registered_randomized_trials_ base::FieldTrialList::GUARDED_BY(lock_)
```

Явное объявление · строки 744–744

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992182"></a>

## base::FieldTrialList::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial.h, строка 747 · prototype

```
std::vector<Observer * > observers_ base::FieldTrialList::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
List of observers to be notified when a group is selected for a FieldTrial.
```

<a id="sym-1992183"></a>

## base::FieldTrialParamAssociator::FieldTrialParamAssociator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_param_associator.h, строка 24 · prototype

```
base::FieldTrialParamAssociator::FieldTrialParamAssociator()
```

Вхождение вызова · строки 24–24

```
24 В теле другой функции вызывается FieldTrialParamAssociator(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1992184"></a>

## base::FieldTrialParamAssociator::FieldTrialParamAssociator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_param_associator.h, строка 26 · prototype

```
base::FieldTrialParamAssociator::FieldTrialParamAssociator(const FieldTrialParamAssociator &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992185"></a>

## base::FieldTrialParamAssociator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_param_associator.h, строка 27 · prototype

```
FieldTrialParamAssociator & base::FieldTrialParamAssociator::operator =(const FieldTrialParamAssociator &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992186"></a>

## base::FieldTrialParamAssociator::~FieldTrialParamAssociator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_param_associator.h, строка 30 · prototype

```
base::FieldTrialParamAssociator::~FieldTrialParamAssociator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992187"></a>

## base::FieldTrialParamAssociator::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_param_associator.h, строка 33 · prototype

```
FieldTrialParamAssociator * base::FieldTrialParamAssociator::GetInstance()
```

Комментарий исходника

```
Retrieve the singleton.
```

<a id="sym-1992188"></a>

## base::FieldTrialParamAssociator::AssociateFieldTrialParams

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_param_associator.h, строка 36 · prototype

```
bool base::FieldTrialParamAssociator::AssociateFieldTrialParams(const std::string & trial_name,const std::string & group_name,const FieldTrialParams & params)
```

Комментарий исходника

```
Sets parameters for the given field trial name and group.
```

<a id="sym-1992189"></a>

## base::FieldTrialParamAssociator::GetFieldTrialParams

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_param_associator.h, строка 43 · prototype

```
bool base::FieldTrialParamAssociator::GetFieldTrialParams(FieldTrial * field_trial,FieldTrialParams * params)
```

Комментарий исходника

```
Gets the parameters for a field trial and its chosen group. If not found in
field_trial_params_, then tries to looks it up in shared memory. Returns
false if no params are available or the passed |field_trial| is null.
```

<a id="sym-1992190"></a>

## base::FieldTrialParamAssociator::GetFieldTrialParamsWithoutFallback

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_param_associator.h, строка 49 · prototype

```
bool base::FieldTrialParamAssociator::GetFieldTrialParamsWithoutFallback(const std::string & trial_name,const std::string & group_name,FieldTrialParams * params)
```

Комментарий исходника

```
Gets the parameters for a field trial and its chosen group. Does not
fallback to looking it up in shared memory. This should only be used if you
know for sure the params are in the mapping, like if you're in the browser
process, and even then you should probably just use GetFieldTrialParams().
```

<a id="sym-1992191"></a>

## base::FieldTrialParamAssociator::ClearAllParamsForTesting

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_param_associator.h, строка 55 · prototype

```
void base::FieldTrialParamAssociator::ClearAllParamsForTesting()
```

Комментарий исходника

```
Clears the internal field_trial_params_ mapping, plus removes all params in
shared memory.
```

<a id="sym-1992192"></a>

## base::FieldTrialParamAssociator::ClearParamsForTesting

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_param_associator.h, строка 59 · prototype

```
void base::FieldTrialParamAssociator::ClearParamsForTesting(const std::string & trial_name,const std::string & group_name)
```

Комментарий исходника

```
Clears a single field trial param.
Note: this does NOT remove the param in shared memory.
```

<a id="sym-1992193"></a>

## base::FieldTrialParamAssociator::ClearAllCachedParamsForTesting

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_param_associator.h, строка 63 · prototype

```
void base::FieldTrialParamAssociator::ClearAllCachedParamsForTesting()
```

Комментарий исходника

```
Clears the internal field_trial_params_ mapping.
```

<a id="sym-1992194"></a>

## base::UnescapeValue

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_params.h, строка 28 · prototype

```
BASE_EXPORT std::string base::UnescapeValue(const std::string & value)
```

Комментарий исходника

```
Unescapes special characters from the given string. Used in
AssociateFieldTrialParamsFromString() as one of the feature params decoding
functions.
```

<a id="sym-1992195"></a>

## base::AssociateFieldTrialParams

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_params.h, строка 34 · prototype

```
BASE_EXPORT bool base::AssociateFieldTrialParams(const std::string & trial_name,const std::string & group_name,const FieldTrialParams & params)
```

Комментарий исходника

```
Associates the specified set of key-value |params| with the field trial
specified by |trial_name| and |group_name|. Fails and returns false if the
specified field trial already has params associated with it or the trial
is already active (group() has been called on it). Thread safe.
```

<a id="sym-1992196"></a>

## base::AssociateFieldTrialParamsFromString

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_params.h, строка 41 · prototype

```
BASE_EXPORT bool base::AssociateFieldTrialParamsFromString(const std::string & params_string,FieldTrialParamsDecodeStringFunc decode_data_func)
```

Комментарий исходника

```
Provides a mechanism to associate multiple set of params to multiple groups
with a formatted string as returned by FieldTrialList::AllParamsToString().
|decode_data_func| allows specifying a custom decoding function.
```

<a id="sym-1992197"></a>

## base::GetFieldTrialParams

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_params.h, строка 51 · prototype

```
BASE_EXPORT bool base::GetFieldTrialParams(const std::string & trial_name,FieldTrialParams * params)
```

Комментарий исходника

```
Retrieves the set of key-value |params| for the specified field trial, based
on its selected group. If the field trial does not exist or its selected
group does not have any parameters associated with it, returns false and
does not modify |params|. Calling this function will result in the field
trial being marked as active if found (i.e. group() will be called on it),
if it wasn't already. Thread safe.
```

<a id="sym-1992198"></a>

## base::GetFieldTrialParamsByFeature

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_params.h, строка 61 · prototype

```
BASE_EXPORT bool base::GetFieldTrialParamsByFeature(const base::Feature & feature,FieldTrialParams * params)
```

Комментарий исходника

```
Retrieves the set of key-value |params| for the field trial associated with
the specified |feature|. A feature is associated with at most one field
trial and selected group. See  base/feature_list.h for more information on
features. If the feature is not enabled, or if there's no associated params,
returns false and does not modify |params|. Calling this function will
result in the associated field trial being marked as active if found (i.e.
group() will be called on it), if it wasn't already. Thread safe.
```

<a id="sym-1992199"></a>

## base::GetFieldTrialParamValue

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_params.h, строка 70 · prototype

```
BASE_EXPORT std::string base::GetFieldTrialParamValue(const std::string & trial_name,const std::string & param_name)
```

Комментарий исходника

```
Retrieves a specific parameter value corresponding to |param_name| for the
specified field trial, based on its selected group. If the field trial does
not exist or the specified parameter does not exist, returns an empty
string. Calling this function will result in the field trial being marked as
active if found (i.e. group() will be called on it), if it wasn't already.
Thread safe.
```

<a id="sym-1992200"></a>

## base::GetFieldTrialParamValueByFeature

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_params.h, строка 80 · prototype

```
BASE_EXPORT std::string base::GetFieldTrialParamValueByFeature(const base::Feature & feature,const std::string & param_name)
```

Комментарий исходника

```
Retrieves a specific parameter value corresponding to |param_name| for the
field trial associated with the specified |feature|. A feature is associated
with at most one field trial and selected group. See base/feature_list.h for
more information on features. If the feature is not enabled, or the
specified parameter does not exist, returns an empty string. Calling this
function will result in the associated field trial being marked as active if
found (i.e. group() will be called on it), if it wasn't already. Thread safe.
```

<a id="sym-1992201"></a>

## base::GetFieldTrialParamByFeatureAsInt

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_params.h, строка 88 · prototype

```
BASE_EXPORT int base::GetFieldTrialParamByFeatureAsInt(const base::Feature & feature,const std::string & param_name,int default_value)
```

Комментарий исходника

```
Same as GetFieldTrialParamValueByFeature(). On top of that, it converts the
string value into an int using base::StringToInt() and returns it, if
successful. Otherwise, it returns |default_value|. If the string value is not
empty and the conversion does not succeed, it produces a warning to LOG.
```

<a id="sym-1992202"></a>

## base::GetFieldTrialParamByFeatureAsDouble

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_params.h, строка 96 · prototype

```
BASE_EXPORT double base::GetFieldTrialParamByFeatureAsDouble(const base::Feature & feature,const std::string & param_name,double default_value)
```

Комментарий исходника

```
Same as GetFieldTrialParamValueByFeature(). On top of that, it converts the
string value into a double using base::StringToDouble() and returns it, if
successful. Otherwise, it returns |default_value|. If the string value is not
empty and the conversion does not succeed, it produces a warning to LOG.
```

<a id="sym-1992203"></a>

## base::GetFieldTrialParamByFeatureAsBool

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_params.h, строка 106 · prototype

```
BASE_EXPORT bool base::GetFieldTrialParamByFeatureAsBool(const base::Feature & feature,const std::string & param_name,bool default_value)
```

Комментарий исходника

```
Same as GetFieldTrialParamValueByFeature(). On top of that, it converts the
string value into a boolean and returns it, if successful. Otherwise, it
returns |default_value|. The only string representations accepted here are
"true" and "false". If the string value is not empty and the conversion does
not succeed, it produces a warning to LOG.
```

<a id="sym-1992204"></a>

## base::FeatureParam::FeatureParam

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_params.h, строка 143 · function

```
base::FeatureParam::FeatureParam(const Feature * feature,const char * name,const char * default_value)
```

AST · строки 143–146

```
146 Инициализирует — : feature(feature), name(name), default_value(default_value)
146 Пустое тело функции.
```

<a id="sym-1992205"></a>

## base::FeatureParam::Get

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_params.h, строка 150 · prototype

```
BASE_EXPORT std::string base::FeatureParam::Get() const
```

Комментарий исходника

```
Calling Get() will activate the field trial associated with |feature|. See
GetFieldTrialParamValueByFeature() for more details.
```

<a id="sym-1992206"></a>

## base::FeatureParam::FeatureParam

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_params.h, строка 166 · function

```
base::FeatureParam::FeatureParam(const Feature * feature,const char * name,double default_value)
```

AST · строки 166–169

```
169 Инициализирует — : feature(feature), name(name), default_value(default_value)
169 Пустое тело функции.
```

<a id="sym-1992207"></a>

## base::FeatureParam::Get

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_params.h, строка 173 · prototype

```
BASE_EXPORT double base::FeatureParam::Get() const
```

Комментарий исходника

```
Calling Get() will activate the field trial associated with |feature|. See
GetFieldTrialParamValueByFeature() for more details.
```

<a id="sym-1992208"></a>

## base::FeatureParam::FeatureParam

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_params.h, строка 189 · function

```
base::FeatureParam::FeatureParam(const Feature * feature,const char * name,int default_value)
```

AST · строки 189–192

```
192 Инициализирует — : feature(feature), name(name), default_value(default_value)
192 Пустое тело функции.
```

<a id="sym-1992209"></a>

## base::FeatureParam::Get

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_params.h, строка 196 · prototype

```
BASE_EXPORT int base::FeatureParam::Get() const
```

Комментарий исходника

```
Calling Get() will activate the field trial associated with |feature|. See
GetFieldTrialParamValueByFeature() for more details.
```

<a id="sym-1992210"></a>

## base::FeatureParam::FeatureParam

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_params.h, строка 212 · function

```
base::FeatureParam::FeatureParam(const Feature * feature,const char * name,bool default_value)
```

AST · строки 212–215

```
215 Инициализирует — : feature(feature), name(name), default_value(default_value)
215 Пустое тело функции.
```

<a id="sym-1992211"></a>

## base::FeatureParam::Get

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_params.h, строка 219 · prototype

```
BASE_EXPORT bool base::FeatureParam::Get() const
```

Комментарий исходника

```
Calling Get() will activate the field trial associated with |feature|. See
GetFieldTrialParamValueByFeature() for more details.
```

<a id="sym-1992212"></a>

## base::FeatureParam::FeatureParam

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_params.h, строка 235 · function

```
base::FeatureParam::FeatureParam(const Feature * feature,const char * name,base::TimeDelta default_value)
```

AST · строки 235–238

```
238 Инициализирует — : feature(feature), name(name), default_value(default_value)
238 Пустое тело функции.
```

<a id="sym-1992213"></a>

## base::FeatureParam::Get

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_params.h, строка 242 · prototype

```
BASE_EXPORT base::TimeDelta base::FeatureParam::Get() const
```

Комментарий исходника

```
Calling Get() will activate the field trial associated with |feature|. See
GetFieldTrialParamValueByFeature() for more details.
```

<a id="sym-1992214"></a>

## base::LogInvalidEnumValue

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_params.h, строка 249 · prototype

```
BASE_EXPORT void base::LogInvalidEnumValue(const Feature & feature,const std::string & param_name,const std::string & value_as_string,int default_value_as_int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992215"></a>

## base::FeatureParam::Option::Option

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_params.h, строка 270 · function

```
base::FeatureParam::Option::Option(Enum value,const char * name)
```

AST · строки 270–270

```
270 Инициализирует — : value(value), name(name)
270 Пустое тело функции.
```

<a id="sym-1992216"></a>

## base::FeatureParam::FeatureParam

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_params.h, строка 277 · function

```
base::FeatureParam::FeatureParam(const Feature * feature,const char * name,const Enum default_value,const Option (* options)[option_count])
```

AST · строки 277–287

```
281 Инициализирует — : feature(feature), name(name), default_value(default_value), options(*options), option_count(option_count)
286 Операция — static_assert(option_count >= 1, "FeatureParam<enum> has no options");
```

<a id="sym-1992217"></a>

## base::FeatureParam::Get

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_params.h, строка 291 · function

```
Enum base::FeatureParam::Get() const
```

AST · строки 291–301

```
292 Объявляет — std::string value = GetFieldTrialParamValueByFeature(*feature, name);
293 Если (value.empty())
294   Возвращает default_value
295 Цикл — for (size_t i = 0; i < option_count; ++i)
296   Если (value == options[i].name)
297     Возвращает options[i].value
299 Вызывает LogInvalidEnumValue(*feature, name, value, static_cast<int>(default_value))
300 Возвращает default_value
```

<a id="sym-1992218"></a>

## base::FeatureParam::GetName

Source/ThirdParty/WebRTC/5414/Include/base/metrics/field_trial_params.h, строка 304 · function

```
std::string base::FeatureParam::GetName(Enum value) const
```

AST · строки 304–311

```
305 Цикл — for (size_t i = 0; i < option_count; ++i)
306   Если (value == options[i].value)
307     Возвращает options[i].name
309 Вызывает NOTREACHED()
310 Возвращает ""
```

<a id="sym-1992219"></a>

## base::Histogram::Histogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 111 · prototype

```
base::Histogram::Histogram(const Histogram &)
```

Явное объявление · строки 111–111

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992220"></a>

## base::Histogram::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 112 · prototype

```
Histogram & base::Histogram::operator =(const Histogram &)
```

Явное объявление · строки 112–112

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992221"></a>

## base::Histogram::FactoryGet

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 126 · prototype

```
HistogramBase * base::Histogram::FactoryGet(const std::string & name,Sample minimum,Sample maximum,size_t bucket_count,int32_t flags)
```

Комментарий исходника

```
----------------------------------------------------------------------------
For a valid histogram, input should follow these restrictions:
minimum > 0 (if a minimum below 1 is specified, it will implicitly be
normalized up to 1)
maximum > minimum
buckets > 2 [minimum buckets needed: underflow, overflow and the range]
Additionally,
buckets <= (maximum - minimum + 2) - this is to ensure that we don't have
more buckets than the range of numbers; having more buckets than 1 per
value in the range would be nonsensical.
```

<a id="sym-1992222"></a>

## base::Histogram::FactoryTimeGet

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 131 · prototype

```
HistogramBase * base::Histogram::FactoryTimeGet(const std::string & name,base::TimeDelta minimum,base::TimeDelta maximum,size_t bucket_count,int32_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992223"></a>

## base::Histogram::FactoryMicrosecondsTimeGet

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 136 · prototype

```
HistogramBase * base::Histogram::FactoryMicrosecondsTimeGet(const std::string & name,base::TimeDelta minimum,base::TimeDelta maximum,size_t bucket_count,int32_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992224"></a>

## base::Histogram::FactoryGet

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 145 · prototype

```
HistogramBase * base::Histogram::FactoryGet(const char * name,Sample minimum,Sample maximum,size_t bucket_count,int32_t flags)
```

Комментарий исходника

```
Overloads of the above functions that take a const char* |name| param, to
avoid code bloat from the std::string constructor being inlined into call
sites.
```

<a id="sym-1992225"></a>

## base::Histogram::FactoryTimeGet

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 150 · prototype

```
HistogramBase * base::Histogram::FactoryTimeGet(const char * name,base::TimeDelta minimum,base::TimeDelta maximum,size_t bucket_count,int32_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992226"></a>

## base::Histogram::FactoryMicrosecondsTimeGet

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 155 · prototype

```
HistogramBase * base::Histogram::FactoryMicrosecondsTimeGet(const char * name,base::TimeDelta minimum,base::TimeDelta maximum,size_t bucket_count,int32_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992227"></a>

## base::Histogram::PersistentCreate

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 162 · prototype

```
std::unique_ptr<HistogramBase> base::Histogram::PersistentCreate(const char * name,const BucketRanges * ranges,const DelayedPersistentAllocation & counts,const DelayedPersistentAllocation & logged_counts,HistogramSamples::Metadata * meta,HistogramSamples::Metadata * logged_meta)
```

Комментарий исходника

```
Create a histogram using data in persistent storage.
```

<a id="sym-1992228"></a>

## base::Histogram::InitializeBucketRanges

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 170 · prototype

```
void base::Histogram::InitializeBucketRanges(Sample minimum,Sample maximum,BucketRanges * ranges)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992229"></a>

## base::Histogram::FindCorruption

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 189 · prototype

```
uint32_t base::Histogram::FindCorruption(const HistogramSamples & samples) const
```

Комментарий исходника

```
Check to see if bucket ranges, counts and tallies in the snapshot are
consistent with the bucket ranges and checksums in our histogram.  This can
produce a false-alarm if a race occurred in the reading of the data during
a SnapShot process, but should otherwise be false at all times (unless we
have memory over-writes, or DRAM failures). Flag definitions are located
under "enum Inconsistency" in base/metrics/histogram_base.h.
```

<a id="sym-1992230"></a>

## base::Histogram::bucket_ranges

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 194 · prototype

```
const BucketRanges * base::Histogram::bucket_ranges() const
```

Комментарий исходника

```
----------------------------------------------------------------------------
Accessors for factory construction, serialization and testing.
----------------------------------------------------------------------------
```

<a id="sym-1992231"></a>

## base::Histogram::declared_min

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 195 · prototype

```
Sample base::Histogram::declared_min() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992232"></a>

## base::Histogram::declared_max

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 196 · prototype

```
Sample base::Histogram::declared_max() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992233"></a>

## base::Histogram::ranges

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 197 · prototype

```
Sample base::Histogram::ranges(size_t i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992234"></a>

## base::Histogram::bucket_count

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 198 · prototype

```
size_t base::Histogram::bucket_count() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992235"></a>

## base::Histogram::InspectConstructionArguments

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 205 · prototype

```
bool base::Histogram::InspectConstructionArguments(StringPiece name,Sample * minimum,Sample * maximum,size_t * bucket_count)
```

Комментарий исходника

```
This function validates histogram construction arguments. It returns false
if some of the arguments are bad but also corrects them so they should
function on non-dcheck builds without crashing.
Note. Currently it allow some bad input, e.g. 0 as minimum, but silently
converts it to good input: 1.
```

<a id="sym-1992236"></a>

## base::Histogram::name_hash

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 211 · prototype

```
uint64_t base::Histogram::name_hash() const
```

Комментарий исходника

```
HistogramBase implementation:
```

<a id="sym-1992237"></a>

## base::Histogram::GetHistogramType

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 212 · prototype

```
HistogramType base::Histogram::GetHistogramType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992238"></a>

## base::Histogram::HasConstructionArguments

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 213 · prototype

```
bool base::Histogram::HasConstructionArguments(Sample expected_minimum,Sample expected_maximum,size_t expected_bucket_count) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992239"></a>

## base::Histogram::Add

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 216 · prototype

```
void base::Histogram::Add(Sample value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992240"></a>

## base::Histogram::AddCount

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 217 · prototype

```
void base::Histogram::AddCount(Sample value,int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992241"></a>

## base::Histogram::SnapshotSamples

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 218 · prototype

```
std::unique_ptr<HistogramSamples> base::Histogram::SnapshotSamples() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992242"></a>

## base::Histogram::SnapshotDelta

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 219 · prototype

```
std::unique_ptr<HistogramSamples> base::Histogram::SnapshotDelta()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992243"></a>

## base::Histogram::SnapshotFinalDelta

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 220 · prototype

```
std::unique_ptr<HistogramSamples> base::Histogram::SnapshotFinalDelta() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992244"></a>

## base::Histogram::AddSamples

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 221 · prototype

```
void base::Histogram::AddSamples(const HistogramSamples & samples)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992245"></a>

## base::Histogram::AddSamplesFromPickle

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 222 · prototype

```
bool base::Histogram::AddSamplesFromPickle(base::PickleIterator * iter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992246"></a>

## base::Histogram::ToGraphDict

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 223 · prototype

```
base::Value::Dict base::Histogram::ToGraphDict() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992247"></a>

## base::Histogram::Histogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 235 · prototype

```
base::Histogram::Histogram(const char * name,const BucketRanges * ranges)
```

Комментарий исходника

```
|ranges| should contain the underflow and overflow buckets. See top
comments for example.
```

<a id="sym-1992248"></a>

## base::Histogram::Histogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 243 · prototype

```
base::Histogram::Histogram(const char * name,const BucketRanges * ranges,const DelayedPersistentAllocation & counts,const DelayedPersistentAllocation & logged_counts,HistogramSamples::Metadata * meta,HistogramSamples::Metadata * logged_meta)
```

Комментарий исходника

```
Traditionally, histograms allocate their own memory for the bucket
vector but "shared" histograms use memory regions allocated from a
special memory segment that is passed in here.  It is assumed that
the life of this memory is managed externally and exceeds the lifetime
of this object. Practically, this memory is never released until the
process exits and the OS cleans it up.
```

<a id="sym-1992249"></a>

## base::Histogram::SerializeInfoImpl

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 251 · prototype

```
void base::Histogram::SerializeInfoImpl(base::Pickle * pickle) const
```

Комментарий исходника

```
HistogramBase implementation:
```

<a id="sym-1992250"></a>

## base::Histogram::GetAsciiBucketRange

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 256 · prototype

```
const std::string base::Histogram::GetAsciiBucketRange(size_t it) const
```

Комментарий исходника

```
Return a string description of what goes in a given bucket.
Most commonly this is the numeric value, but in derived classes it may
be a name (or string description) given to the bucket.
```

<a id="sym-1992251"></a>

## base::Histogram::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 261 · prototype

```
base::Histogram::FRIEND_TEST_ALL_PREFIXES(HistogramTest,BoundsTest)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992252"></a>

## base::Histogram::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 262 · prototype

```
base::Histogram::FRIEND_TEST_ALL_PREFIXES(HistogramTest,BucketPlacementTest)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992253"></a>

## base::Histogram::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 263 · prototype

```
base::Histogram::FRIEND_TEST_ALL_PREFIXES(HistogramTest,CorruptSampleCounts)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992254"></a>

## base::Histogram::DeserializeInfoImpl

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 270 · prototype

```
HistogramBase * base::Histogram::DeserializeInfoImpl(base::PickleIterator * iter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992255"></a>

## base::Histogram::SnapshotAllSamples

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 275 · prototype

```
std::unique_ptr<SampleVector> base::Histogram::SnapshotAllSamples() const
```

Комментарий исходника

```
Create a snapshot containing all samples (both logged and unlogged).
Implementation of SnapshotSamples method with a more specific type for
internal use.
```

<a id="sym-1992256"></a>

## base::Histogram::SnapshotUnloggedSamples

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 278 · prototype

```
std::unique_ptr<SampleVector> base::Histogram::SnapshotUnloggedSamples() const
```

Комментарий исходника

```
Create a copy of unlogged samples.
```

<a id="sym-1992257"></a>

## base::Histogram::GetParameters

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 282 · prototype

```
Value::Dict base::Histogram::GetParameters() const
```

Комментарий исходника

```
Writes the type, min, max, and bucket count information of the histogram in
|params|.
```

<a id="sym-1992258"></a>

## base::LinearHistogram::LinearHistogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 303 · prototype

```
base::LinearHistogram::LinearHistogram(const LinearHistogram &)
```

Явное объявление · строки 303–303

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992259"></a>

## base::LinearHistogram::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 304 · prototype

```
LinearHistogram & base::LinearHistogram::operator =(const LinearHistogram &)
```

Явное объявление · строки 304–304

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992260"></a>

## base::LinearHistogram::FactoryGet

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 310 · prototype

```
HistogramBase * base::LinearHistogram::FactoryGet(const std::string & name,Sample minimum,Sample maximum,size_t bucket_count,int32_t flags)
```

Комментарий исходника

```
minimum should start from 1. 0 is as minimum is invalid. 0 is an implicit
default underflow bucket.
```

<a id="sym-1992261"></a>

## base::LinearHistogram::FactoryTimeGet

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 315 · prototype

```
HistogramBase * base::LinearHistogram::FactoryTimeGet(const std::string & name,TimeDelta minimum,TimeDelta maximum,size_t bucket_count,int32_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992262"></a>

## base::LinearHistogram::FactoryGet

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 324 · prototype

```
HistogramBase * base::LinearHistogram::FactoryGet(const char * name,Sample minimum,Sample maximum,size_t bucket_count,int32_t flags)
```

Комментарий исходника

```
Overloads of the above two functions that take a const char* |name| param,
to avoid code bloat from the std::string constructor being inlined into
call sites.
```

<a id="sym-1992263"></a>

## base::LinearHistogram::FactoryTimeGet

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 329 · prototype

```
HistogramBase * base::LinearHistogram::FactoryTimeGet(const char * name,TimeDelta minimum,TimeDelta maximum,size_t bucket_count,int32_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992264"></a>

## base::LinearHistogram::PersistentCreate

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 336 · prototype

```
std::unique_ptr<HistogramBase> base::LinearHistogram::PersistentCreate(const char * name,const BucketRanges * ranges,const DelayedPersistentAllocation & counts,const DelayedPersistentAllocation & logged_counts,HistogramSamples::Metadata * meta,HistogramSamples::Metadata * logged_meta)
```

Комментарий исходника

```
Create a histogram using data in persistent storage.
```

<a id="sym-1992265"></a>

## base::LinearHistogram::FactoryGetWithRangeDescription

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 354 · prototype

```
HistogramBase * base::LinearHistogram::FactoryGetWithRangeDescription(const std::string & name,Sample minimum,Sample maximum,size_t bucket_count,int32_t flags,const DescriptionPair descriptions[])
```

Комментарий исходника

```
Create a LinearHistogram and store a list of number/text values for use in
writing the histogram graph.
|descriptions| can be NULL, which means no special descriptions to set. If
it's not NULL, the last element in the array must has a NULL in its
"description" field.
```

<a id="sym-1992266"></a>

## base::LinearHistogram::InitializeBucketRanges

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 362 · prototype

```
void base::LinearHistogram::InitializeBucketRanges(Sample minimum,Sample maximum,BucketRanges * ranges)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992267"></a>

## base::LinearHistogram::GetHistogramType

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 367 · prototype

```
HistogramType base::LinearHistogram::GetHistogramType() const
```

Комментарий исходника

```
Overridden from Histogram:
```

<a id="sym-1992268"></a>

## base::LinearHistogram::LinearHistogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 372 · prototype

```
base::LinearHistogram::LinearHistogram(const char * name,const BucketRanges * ranges)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992269"></a>

## base::LinearHistogram::LinearHistogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 374 · prototype

```
base::LinearHistogram::LinearHistogram(const char * name,const BucketRanges * ranges,const DelayedPersistentAllocation & counts,const DelayedPersistentAllocation & logged_counts,HistogramSamples::Metadata * meta,HistogramSamples::Metadata * logged_meta)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992270"></a>

## base::LinearHistogram::GetAsciiBucketRange

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 383 · prototype

```
const std::string base::LinearHistogram::GetAsciiBucketRange(size_t i) const
```

Комментарий исходника

```
If we have a description for a bucket, then return that.  Otherwise
let parent class provide a (numeric) description.
```

<a id="sym-1992271"></a>

## base::LinearHistogram::DeserializeInfoImpl

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 388 · prototype

```
HistogramBase * base::LinearHistogram::DeserializeInfoImpl(base::PickleIterator * iter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992272"></a>

## base::ScaledLinearHistogram::ScaledLinearHistogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 413 · prototype

```
base::ScaledLinearHistogram::ScaledLinearHistogram(const char * name,Sample minimum,Sample maximum,size_t bucket_count,int32_t scale,int32_t flags)
```

Комментарий исходника

```
Currently only works with "exact" linear histograms: minimum=1, maximum=N,
and bucket_count=N+1.
```

<a id="sym-1992273"></a>

## base::ScaledLinearHistogram::ScaledLinearHistogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 419 · prototype

```
base::ScaledLinearHistogram::ScaledLinearHistogram(const std::string & name,Sample minimum,Sample maximum,size_t bucket_count,int32_t scale,int32_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992274"></a>

## base::ScaledLinearHistogram::ScaledLinearHistogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 426 · prototype

```
base::ScaledLinearHistogram::ScaledLinearHistogram(const ScaledLinearHistogram &)
```

Явное объявление · строки 426–426

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992275"></a>

## base::ScaledLinearHistogram::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 427 · prototype

```
ScaledLinearHistogram & base::ScaledLinearHistogram::operator =(const ScaledLinearHistogram &)
```

Явное объявление · строки 427–427

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992276"></a>

## base::ScaledLinearHistogram::~ScaledLinearHistogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 429 · prototype

```
base::ScaledLinearHistogram::~ScaledLinearHistogram()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992277"></a>

## base::ScaledLinearHistogram::AddScaledCount

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 434 · prototype

```
void base::ScaledLinearHistogram::AddScaledCount(Sample value,int count)
```

Комментарий исходника

```
Like AddCount() but actually accumulates |count|/|scale| and increments
the accumulated remainder by |count|%|scale|. An additional increment
is done when the remainder has grown sufficiently large.
```

<a id="sym-1992278"></a>

## base::ScaledLinearHistogram::scale

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 436 · function

```
int32_t base::ScaledLinearHistogram::scale() const
```

AST · строки 436–436

```
436 Возвращает scale_
```

<a id="sym-1992279"></a>

## base::ScaledLinearHistogram::histogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 437 · function

```
HistogramBase * base::ScaledLinearHistogram::histogram()
```

AST · строки 437–437

```
437 Возвращает histogram_
```

<a id="sym-1992280"></a>

## base::BooleanHistogram::FactoryGet

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 459 · prototype

```
HistogramBase * base::BooleanHistogram::FactoryGet(const std::string & name,int32_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992281"></a>

## base::BooleanHistogram::FactoryGet

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 464 · prototype

```
HistogramBase * base::BooleanHistogram::FactoryGet(const char * name,int32_t flags)
```

Комментарий исходника

```
Overload of the above function that takes a const char* |name| param,
to avoid code bloat from the std::string constructor being inlined into
call sites.
```

<a id="sym-1992282"></a>

## base::BooleanHistogram::BooleanHistogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 466 · prototype

```
base::BooleanHistogram::BooleanHistogram(const BooleanHistogram &)
```

Явное объявление · строки 466–466

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992283"></a>

## base::BooleanHistogram::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 467 · prototype

```
BooleanHistogram & base::BooleanHistogram::operator =(const BooleanHistogram &)
```

Явное объявление · строки 467–467

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992284"></a>

## base::BooleanHistogram::PersistentCreate

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 470 · prototype

```
std::unique_ptr<HistogramBase> base::BooleanHistogram::PersistentCreate(const char * name,const BucketRanges * ranges,const DelayedPersistentAllocation & counts,const DelayedPersistentAllocation & logged_counts,HistogramSamples::Metadata * meta,HistogramSamples::Metadata * logged_meta)
```

Комментарий исходника

```
Create a histogram using data in persistent storage.
```

<a id="sym-1992285"></a>

## base::BooleanHistogram::GetHistogramType

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 478 · prototype

```
HistogramType base::BooleanHistogram::GetHistogramType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992286"></a>

## base::BooleanHistogram::BooleanHistogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 484 · prototype

```
base::BooleanHistogram::BooleanHistogram(const char * name,const BucketRanges * ranges)
```

Вхождение вызова · строки 484–484

```
484 В теле другой функции вызывается BooleanHistogram(const char* name, const BucketRanges* ranges). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1992287"></a>

## base::BooleanHistogram::BooleanHistogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 485 · prototype

```
base::BooleanHistogram::BooleanHistogram(const char * name,const BucketRanges * ranges,const DelayedPersistentAllocation & counts,const DelayedPersistentAllocation & logged_counts,HistogramSamples::Metadata * meta,HistogramSamples::Metadata * logged_meta)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992288"></a>

## base::BooleanHistogram::DeserializeInfoImpl

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 494 · prototype

```
HistogramBase * base::BooleanHistogram::DeserializeInfoImpl(base::PickleIterator * iter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992289"></a>

## base::CustomHistogram::FactoryGet

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 506 · prototype

```
HistogramBase * base::CustomHistogram::FactoryGet(const std::string & name,const std::vector<Sample> & custom_ranges,int32_t flags)
```

Комментарий исходника

```
|custom_ranges| contains a vector of limits on ranges. Each limit should be
> 0 and < kSampleType_MAX. (Currently 0 is still accepted for backward
compatibility). The limits can be unordered or contain duplication, but
client should not depend on this.
```

<a id="sym-1992290"></a>

## base::CustomHistogram::FactoryGet

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 513 · prototype

```
HistogramBase * base::CustomHistogram::FactoryGet(const char * name,const std::vector<Sample> & custom_ranges,int32_t flags)
```

Комментарий исходника

```
Overload of the above function that takes a const char* |name| param,
to avoid code bloat from the std::string constructor being inlined into
call sites.
```

<a id="sym-1992291"></a>

## base::CustomHistogram::CustomHistogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 517 · prototype

```
base::CustomHistogram::CustomHistogram(const CustomHistogram &)
```

Явное объявление · строки 517–517

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992292"></a>

## base::CustomHistogram::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 518 · prototype

```
CustomHistogram & base::CustomHistogram::operator =(const CustomHistogram &)
```

Явное объявление · строки 518–518

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992293"></a>

## base::CustomHistogram::PersistentCreate

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 521 · prototype

```
std::unique_ptr<HistogramBase> base::CustomHistogram::PersistentCreate(const char * name,const BucketRanges * ranges,const DelayedPersistentAllocation & counts,const DelayedPersistentAllocation & logged_counts,HistogramSamples::Metadata * meta,HistogramSamples::Metadata * logged_meta)
```

Комментарий исходника

```
Create a histogram using data in persistent storage.
```

<a id="sym-1992294"></a>

## base::CustomHistogram::GetHistogramType

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 530 · prototype

```
HistogramType base::CustomHistogram::GetHistogramType() const
```

Комментарий исходника

```
Overridden from Histogram:
```

<a id="sym-1992295"></a>

## base::CustomHistogram::ArrayToCustomEnumRanges

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 537 · prototype

```
std::vector<Sample> base::CustomHistogram::ArrayToCustomEnumRanges(base::span<const Sample> values)
```

Комментарий исходника

```
Helper method for transforming an array of valid enumeration values
to the std::vector<int> expected by UMA_HISTOGRAM_CUSTOM_ENUMERATION.
This function ensures that a guard bucket exists right after any
valid sample value (unless the next higher sample is also a valid value),
so that invalid samples never fall into the same bucket as valid samples.
```

<a id="sym-1992296"></a>

## base::CustomHistogram::CustomHistogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 543 · prototype

```
base::CustomHistogram::CustomHistogram(const char * name,const BucketRanges * ranges)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992297"></a>

## base::CustomHistogram::CustomHistogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 545 · prototype

```
base::CustomHistogram::CustomHistogram(const char * name,const BucketRanges * ranges,const DelayedPersistentAllocation & counts,const DelayedPersistentAllocation & logged_counts,HistogramSamples::Metadata * meta,HistogramSamples::Metadata * logged_meta)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992298"></a>

## base::CustomHistogram::SerializeInfoImpl

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 553 · prototype

```
void base::CustomHistogram::SerializeInfoImpl(base::Pickle * pickle) const
```

Комментарий исходника

```
HistogramBase implementation:
```

<a id="sym-1992299"></a>

## base::CustomHistogram::DeserializeInfoImpl

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 558 · prototype

```
HistogramBase * base::CustomHistogram::DeserializeInfoImpl(base::PickleIterator * iter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992300"></a>

## base::CustomHistogram::ValidateCustomRanges

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram.h, строка 560 · prototype

```
bool base::CustomHistogram::ValidateCustomRanges(const std::vector<Sample> & custom_ranges)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992301"></a>

## base::HistogramTypeToString

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 54 · prototype

```
std::string base::HistogramTypeToString(HistogramType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992302"></a>

## base::DeserializeHistogramInfo

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 91 · prototype

```
BASE_EXPORT HistogramBase * base::DeserializeHistogramInfo(base::PickleIterator * iter)
```

Комментарий исходника

```
Create or find existing histogram that matches the pickled info.
Returns NULL if the pickled data has problems.
```

<a id="sym-1992303"></a>

## base::HistogramBase::HistogramBase

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 148 · prototype

```
base::HistogramBase::HistogramBase(const char * name)
```

Комментарий исходника

```
Construct the base histogram. The name is not copied; it's up to the
caller to ensure that it lives at least as long as this object.
```

<a id="sym-1992304"></a>

## base::HistogramBase::HistogramBase

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 150 · prototype

```
base::HistogramBase::HistogramBase(const HistogramBase &)
```

Явное объявление · строки 150–150

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992305"></a>

## base::HistogramBase::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 151 · prototype

```
HistogramBase & base::HistogramBase::operator =(const HistogramBase &)
```

Явное объявление · строки 151–151

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992306"></a>

## base::HistogramBase::~HistogramBase

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 153 · prototype

```
base::HistogramBase::~HistogramBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992307"></a>

## base::HistogramBase::histogram_name

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 155 · function

```
const char * base::HistogramBase::histogram_name() const
```

AST · строки 155–155

```
155 Возвращает histogram_name_
```

<a id="sym-1992308"></a>

## base::HistogramBase::CheckName

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 160 · prototype

```
void base::HistogramBase::CheckName(const StringPiece & name) const
```

Комментарий исходника

```
Compares |name| to the histogram name and triggers a DCHECK if they do not
match. This is a helper function used by histogram macros, which results in
in more compact machine code being generated by the macros.
```

<a id="sym-1992309"></a>

## base::HistogramBase::name_hash

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 163 · prototype

```
uint64_t base::HistogramBase::name_hash() const
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992310"></a>

## base::HistogramBase::flags

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 166 · function

```
int32_t base::HistogramBase::flags() const
```

Возвращает результат flags_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает flags_.load(std::memory_order_relaxed)
```

<a id="sym-1992311"></a>

## base::HistogramBase::SetFlags

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 167 · prototype

```
void base::HistogramBase::SetFlags(int32_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992312"></a>

## base::HistogramBase::ClearFlags

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 168 · prototype

```
void base::HistogramBase::ClearFlags(int32_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992313"></a>

## base::HistogramBase::GetHistogramType

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 170 · prototype

```
HistogramType base::HistogramBase::GetHistogramType() const
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992314"></a>

## base::HistogramBase::HasConstructionArguments

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 175 · prototype

```
bool base::HistogramBase::HasConstructionArguments(Sample expected_minimum,Sample expected_maximum,size_t expected_bucket_count) const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992315"></a>

## base::HistogramBase::Add

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 179 · prototype

```
void base::HistogramBase::Add(Sample value)
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992316"></a>

## base::HistogramBase::AddCount

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 185 · prototype

```
void base::HistogramBase::AddCount(Sample value,int count)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992317"></a>

## base::HistogramBase::AddScaled

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 192 · prototype

```
void base::HistogramBase::AddScaled(Sample value,int count,int scale)
```

Комментарий исходника

```
Similar to above but divides |count| by the |scale| amount. Probabilistic
rounding is used to yield a reasonably accurate total when many samples
are added. Methods for common cases of scales 1000 and 1024 are included.
The ScaledLinearHistogram (which can also used be for enumerations) may be
a better (and faster) solution.
```

<a id="sym-1992318"></a>

## base::HistogramBase::AddKilo

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 193 · prototype

```
void base::HistogramBase::AddKilo(Sample value,int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992319"></a>

## base::HistogramBase::AddKiB

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 194 · prototype

```
void base::HistogramBase::AddKiB(Sample value,int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992320"></a>

## base::HistogramBase::AddTime

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 197 · function

```
void base::HistogramBase::AddTime(const TimeDelta & time)
```

Передаёт управление AddTimeMillisecondsGranularity с аргументами time. Сам вызов записан как отдельная инструкция.

AST · строки 197–197

```
197 Вызывает AddTimeMillisecondsGranularity(time)
```

<a id="sym-1992321"></a>

## base::HistogramBase::AddTimeMillisecondsGranularity

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 198 · prototype

```
void base::HistogramBase::AddTimeMillisecondsGranularity(const TimeDelta & time)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 197](symbols-1993.md#sym-1992320)

<a id="sym-1992322"></a>

## base::HistogramBase::AddTimeMicrosecondsGranularity

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 201 · prototype

```
void base::HistogramBase::AddTimeMicrosecondsGranularity(const TimeDelta & time)
```

Комментарий исходника

```
Note: AddTimeMicrosecondsGranularity() drops the report if this client
doesn't have a high-resolution clock.
```

<a id="sym-1992323"></a>

## base::HistogramBase::AddBoolean

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 202 · prototype

```
void base::HistogramBase::AddBoolean(bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992324"></a>

## base::HistogramBase::AddSamples

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 204 · prototype

```
void base::HistogramBase::AddSamples(const HistogramSamples & samples)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992325"></a>

## base::HistogramBase::AddSamplesFromPickle

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 205 · prototype

```
bool base::HistogramBase::AddSamplesFromPickle(base::PickleIterator * iter)
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992326"></a>

## base::HistogramBase::SerializeInfo

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 210 · prototype

```
void base::HistogramBase::SerializeInfo(base::Pickle * pickle) const
```

Комментарий исходника

```
Serialize the histogram info into |pickle|.
Note: This only serializes the construction arguments of the histogram, but
does not serialize the samples.
```

<a id="sym-1992327"></a>

## base::HistogramBase::FindCorruption

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 214 · prototype

```
uint32_t base::HistogramBase::FindCorruption(const HistogramSamples & samples) const
```

Комментарий исходника

```
Try to find out data corruption from histogram and the samples.
The returned value is a combination of Inconsistency enum.
```

<a id="sym-1992328"></a>

## base::HistogramBase::SnapshotSamples

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 231 · prototype

```
std::unique_ptr<HistogramSamples> base::HistogramBase::SnapshotSamples() const
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992329"></a>

## base::HistogramBase::SnapshotDelta

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 238 · prototype

```
std::unique_ptr<HistogramSamples> base::HistogramBase::SnapshotDelta()
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992330"></a>

## base::HistogramBase::SnapshotFinalDelta

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 249 · prototype

```
std::unique_ptr<HistogramSamples> base::HistogramBase::SnapshotFinalDelta() const
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992331"></a>

## base::HistogramBase::WriteAscii

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 252 · prototype

```
void base::HistogramBase::WriteAscii(std::string * output) const
```

Комментарий исходника

```
The following method provides graphical histogram displays.
```

<a id="sym-1992332"></a>

## base::HistogramBase::ToGraphDict

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 258 · prototype

```
base::Value::Dict base::HistogramBase::ToGraphDict() const
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992333"></a>

## base::HistogramBase::ValidateHistogramContents

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 261 · prototype

```
void base::HistogramBase::ValidateHistogramContents() const
```

Комментарий исходника

```
TODO(bcwhite): Remove this after https://crbug/836875.
```

<a id="sym-1992334"></a>

## base::HistogramBase::WriteJSON

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 267 · prototype

```
void base::HistogramBase::WriteJSON(std::string * output,JSONVerbosityLevel verbosity_level) const
```

Комментарий исходника

```
Produce a JSON representation of the histogram with |verbosity_level| as
the serialization verbosity. This is implemented with the help of
GetParameters and GetCountAndBucketData; overwrite them to customize the
output.
```

<a id="sym-1992335"></a>

## base::HistogramBase::CountAndBucketData::CountAndBucketData

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 277 · prototype

```
base::HistogramBase::CountAndBucketData::CountAndBucketData(Count count,int64_t sum,Value::List buckets)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992336"></a>

## base::HistogramBase::CountAndBucketData::~CountAndBucketData

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 278 · prototype

```
base::HistogramBase::CountAndBucketData::~CountAndBucketData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992337"></a>

## base::HistogramBase::CountAndBucketData::CountAndBucketData

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 280 · prototype

```
base::HistogramBase::CountAndBucketData::CountAndBucketData(CountAndBucketData && other)
```

Вхождение вызова · строки 280–280

```
280 В теле другой функции вызывается CountAndBucketData(CountAndBucketData&& other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1992338"></a>

## base::HistogramBase::CountAndBucketData::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 281 · prototype

```
CountAndBucketData & base::HistogramBase::CountAndBucketData::operator =(CountAndBucketData && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992339"></a>

## base::HistogramBase::SerializeInfoImpl

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 285 · prototype

```
void base::HistogramBase::SerializeInfoImpl(base::Pickle * pickle) const
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992340"></a>

## base::HistogramBase::GetParameters

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 288 · prototype

```
Value::Dict base::HistogramBase::GetParameters() const
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992341"></a>

## base::HistogramBase::GetCountAndBucketData

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 293 · prototype

```
CountAndBucketData base::HistogramBase::GetCountAndBucketData() const
```

Комментарий исходника

```
Returns information about the current (non-empty) buckets and their sample
counts to |buckets|, the total sample count to |count| and the total sum
to |sum|.
```

<a id="sym-1992342"></a>

## base::HistogramBase::WriteAsciiBucketGraph

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 296 · prototype

```
void base::HistogramBase::WriteAsciiBucketGraph(double x_count,int line_length,std::string * output) const
```

Комментарий исходника

```
Produces an actual graph (set of blank vs non blank char's) for a bucket.
```

<a id="sym-1992343"></a>

## base::HistogramBase::GetSimpleAsciiBucketRange

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 301 · prototype

```
const std::string base::HistogramBase::GetSimpleAsciiBucketRange(Sample sample) const
```

Комментарий исходника

```
Return a string description of what goes in a given bucket.
```

<a id="sym-1992344"></a>

## base::HistogramBase::WriteAsciiBucketValue

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 305 · prototype

```
void base::HistogramBase::WriteAsciiBucketValue(Count current,double scaled_sum,std::string * output) const
```

Комментарий исходника

```
Write textual description of the bucket contents (relative to histogram).
Output is the count in the buckets, as well as the percentage.
```

<a id="sym-1992345"></a>

## base::HistogramBase::FindAndRunCallbacks

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 311 · prototype

```
void base::HistogramBase::FindAndRunCallbacks(Sample sample) const
```

Комментарий исходника

```
Retrieves the registered callbacks for this histogram, if any, and runs
them passing |sample| as the parameter.
```

<a id="sym-1992346"></a>

## base::HistogramBase::GetPermanentName

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_base.h, строка 315 · prototype

```
const char * base::HistogramBase::GetPermanentName(const std::string & name)
```

Комментарий исходника

```
Gets a permanent string that can be used for histogram objects when the
original is not a code constant or held in persistent memory.
```

<a id="sym-1992347"></a>

## base::HistogramDeltaSerialization::HistogramDeltaSerialization

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_delta_serialization.h, строка 26 · prototype

```
base::HistogramDeltaSerialization::HistogramDeltaSerialization(const std::string & caller_name)
```

Комментарий исходника

```
|caller_name| is string used in histograms for counting inconsistencies.
```

<a id="sym-1992348"></a>

## base::HistogramDeltaSerialization::HistogramDeltaSerialization

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_delta_serialization.h, строка 28 · prototype

```
base::HistogramDeltaSerialization::HistogramDeltaSerialization(const HistogramDeltaSerialization &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992349"></a>

## base::HistogramDeltaSerialization::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_delta_serialization.h, строка 29 · prototype

```
HistogramDeltaSerialization & base::HistogramDeltaSerialization::operator =(const HistogramDeltaSerialization &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992350"></a>

## base::HistogramDeltaSerialization::PrepareAndSerializeDeltas

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_delta_serialization.h, строка 40 · prototype

```
void base::HistogramDeltaSerialization::PrepareAndSerializeDeltas(std::vector<std::string> * serialized_deltas,bool include_persistent)
```

Комментарий исходника

```
Computes deltas in histogram bucket counts relative to the previous call to
this method. Stores the deltas in serialized form into |serialized_deltas|.
If |serialized_deltas| is null, no data is serialized, though the next call
will compute the deltas relative to this one. Setting |include_persistent|
will include histograms held in persistent memory (and thus may be reported
elsewhere); otherwise only histograms local to this process are serialized.
```

<a id="sym-1992351"></a>

## base::HistogramDeltaSerialization::DeserializeAndAddSamples

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_delta_serialization.h, строка 45 · prototype

```
void base::HistogramDeltaSerialization::DeserializeAndAddSamples(const std::vector<std::string> & serialized_deltas)
```

Комментарий исходника

```
Deserialize deltas and add samples to corresponding histograms, creating
them if necessary. Silently ignores errors in |serialized_deltas|.
```

<a id="sym-1992352"></a>

## base::HistogramDeltaSerialization::RecordDelta

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_delta_serialization.h, строка 50 · prototype

```
void base::HistogramDeltaSerialization::RecordDelta(const HistogramBase & histogram,const HistogramSamples & snapshot)
```

Комментарий исходника

```
HistogramFlattener implementation.
```

<a id="sym-1992353"></a>

## base::HistogramFlattener::HistogramFlattener

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_flattener.h, строка 19 · prototype

```
base::HistogramFlattener::HistogramFlattener(const HistogramFlattener &)
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992354"></a>

## base::HistogramFlattener::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_flattener.h, строка 20 · prototype

```
HistogramFlattener & base::HistogramFlattener::operator =(const HistogramFlattener &)
```

Явное объявление · строки 20–20

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992355"></a>

## base::HistogramFlattener::~HistogramFlattener

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_flattener.h, строка 21 · prototype

```
base::HistogramFlattener::~HistogramFlattener()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1992356"></a>

## base::HistogramFlattener::RecordDelta

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_flattener.h, строка 23 · prototype

```
void base::HistogramFlattener::RecordDelta(const HistogramBase & histogram,const HistogramSamples & snapshot)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992357"></a>

## base::HistogramFlattener::HistogramFlattener

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_flattener.h, строка 27 · prototype

```
base::HistogramFlattener::HistogramFlattener()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1992358"></a>

## base::UmaHistogramExactLinear

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 47 · prototype

```
BASE_EXPORT void base::UmaHistogramExactLinear(const std::string & name,int sample,int exclusive_max)
```

Употребления имени в той же области · [строка 77](symbols-1993.md#sym-1992360) · [строка 91](symbols-1993.md#sym-1992361) · [строка 116](symbols-1993.md#sym-1992362) · [строка 125](symbols-1993.md#sym-1992363)

Комментарий исходника

```
For numeric measurements where you want exact integer values up to
|exclusive_max|. |exclusive_max| itself is included in the overflow bucket.
Therefore, if you want an accurate measure up to kMax, then |exclusive_max|
should be set to kMax + 1.

|exclusive_max| should be 101 or less. If you need to capture a larger range,
we recommend the use of the COUNT histograms below.

Sample usage:
base::UmaHistogramExactLinear("Histogram.Linear", sample, kMax + 1);
In this case, buckets are 1, 2, .., kMax, kMax+1, where the kMax+1 bucket
captures everything kMax+1 and above.
```

<a id="sym-1992359"></a>

## base::UmaHistogramExactLinear

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 50 · prototype

```
BASE_EXPORT void base::UmaHistogramExactLinear(const char * name,int sample,int exclusive_max)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 77](symbols-1993.md#sym-1992360) · [строка 91](symbols-1993.md#sym-1992361) · [строка 116](symbols-1993.md#sym-1992362) · [строка 125](symbols-1993.md#sym-1992363)

<a id="sym-1992360"></a>

## base::UmaHistogramEnumeration

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 68 · function

```
void base::UmaHistogramEnumeration(const std::string & name,T sample)
```

AST · строки 68–79

```
69 Операция — static_assert(std::is_enum<T>::value, "T is not an enum.");
72 Операция — static_assert(static_cast<uintmax_t>(T::kMaxValue) <= static_cast<uintmax_t>(INT_MAX) - 1, "Enumeration's kMaxValue is out of range of INT_MAX!");
75 Вызывает DCHECK_LE(static_cast<uintmax_t>(sample), static_cast<uintmax_t>(T::kMaxValue))
77 Возвращает UmaHistogramExactLinear(name, static_cast<int>(sample), static_cast<int>(T::kMaxValue) + 1)
```

<a id="sym-1992361"></a>

## base::UmaHistogramEnumeration

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 82 · function

```
void base::UmaHistogramEnumeration(const char * name,T sample)
```

AST · строки 82–93

```
83 Операция — static_assert(std::is_enum<T>::value, "T is not an enum.");
86 Операция — static_assert(static_cast<uintmax_t>(T::kMaxValue) <= static_cast<uintmax_t>(INT_MAX) - 1, "Enumeration's kMaxValue is out of range of INT_MAX!");
89 Вызывает DCHECK_LE(static_cast<uintmax_t>(sample), static_cast<uintmax_t>(T::kMaxValue))
91 Возвращает UmaHistogramExactLinear(name, static_cast<int>(sample), static_cast<int>(T::kMaxValue) + 1)
```

<a id="sym-1992362"></a>

## base::UmaHistogramEnumeration

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 112 · function

```
void base::UmaHistogramEnumeration(const std::string & name,T sample,T enum_size)
```

AST · строки 112–118

```
113 Операция — static_assert(std::is_enum<T>::value, "T is not an enum.");
114 Вызывает DCHECK_LE(static_cast<uintmax_t>(enum_size), static_cast<uintmax_t>(INT_MAX))
115 Вызывает DCHECK_LT(static_cast<uintmax_t>(sample), static_cast<uintmax_t>(enum_size))
116 Возвращает UmaHistogramExactLinear(name, static_cast<int>(sample), static_cast<int>(enum_size))
```

<a id="sym-1992363"></a>

## base::UmaHistogramEnumeration

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 121 · function

```
void base::UmaHistogramEnumeration(const char * name,T sample,T enum_size)
```

AST · строки 121–127

```
122 Операция — static_assert(std::is_enum<T>::value, "T is not an enum.");
123 Вызывает DCHECK_LE(static_cast<uintmax_t>(enum_size), static_cast<uintmax_t>(INT_MAX))
124 Вызывает DCHECK_LT(static_cast<uintmax_t>(sample), static_cast<uintmax_t>(enum_size))
125 Возвращает UmaHistogramExactLinear(name, static_cast<int>(sample), static_cast<int>(enum_size))
```

<a id="sym-1992364"></a>

## base::UmaHistogramBoolean

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 132 · prototype

```
BASE_EXPORT void base::UmaHistogramBoolean(const std::string & name,bool sample)
```

Комментарий исходника

```
For adding boolean sample to histogram.
Sample usage:
base::UmaHistogramBoolean("My.Boolean", true)
```

<a id="sym-1992365"></a>

## base::UmaHistogramBoolean

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 133 · prototype

```
BASE_EXPORT void base::UmaHistogramBoolean(const char * name,bool sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992366"></a>

## base::UmaHistogramPercentage

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 139 · prototype

```
BASE_EXPORT void base::UmaHistogramPercentage(const std::string & name,int percent)
```

Комментарий исходника

```
For adding histogram sample denoting a percentage.
Percents are integers between 1 and 100, inclusively.
Sample usage:
base::UmaHistogramPercentage("My.Percent", 69)
```

<a id="sym-1992367"></a>

## base::UmaHistogramPercentage

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 140 · prototype

```
BASE_EXPORT void base::UmaHistogramPercentage(const char * name,int percent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992368"></a>

## base::UmaHistogramPercentageObsoleteDoNotUse

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 143 · prototype

```
BASE_EXPORT void base::UmaHistogramPercentageObsoleteDoNotUse(const std::string & name,int percent)
```

Комментарий исходника

```
Obsolete. Use |UmaHistogramPercentage| instead. See crbug/1121318.
```

<a id="sym-1992369"></a>

## base::UmaHistogramPercentageObsoleteDoNotUse

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 145 · prototype

```
BASE_EXPORT void base::UmaHistogramPercentageObsoleteDoNotUse(const char * name,int percent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992370"></a>

## base::UmaHistogramCustomCounts

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 151 · prototype

```
BASE_EXPORT void base::UmaHistogramCustomCounts(const std::string & name,int sample,int min,int exclusive_max,size_t buckets)
```

Комментарий исходника

```
For adding counts histogram.
Sample usage:
base::UmaHistogramCustomCounts("My.Counts", some_value, 1, 600, 30)
```

<a id="sym-1992371"></a>

## base::UmaHistogramCustomCounts

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 156 · prototype

```
BASE_EXPORT void base::UmaHistogramCustomCounts(const char * name,int sample,int min,int exclusive_max,size_t buckets)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992372"></a>

## base::UmaHistogramCounts100

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 163 · prototype

```
BASE_EXPORT void base::UmaHistogramCounts100(const std::string & name,int sample)
```

Комментарий исходника

```
Counts specialization for maximum counts 100, 1000, 10k, 100k, 1M and 10M.
```

<a id="sym-1992373"></a>

## base::UmaHistogramCounts100

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 164 · prototype

```
BASE_EXPORT void base::UmaHistogramCounts100(const char * name,int sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992374"></a>

## base::UmaHistogramCounts1000

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 165 · prototype

```
BASE_EXPORT void base::UmaHistogramCounts1000(const std::string & name,int sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992375"></a>

## base::UmaHistogramCounts1000

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 166 · prototype

```
BASE_EXPORT void base::UmaHistogramCounts1000(const char * name,int sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992376"></a>

## base::UmaHistogramCounts10000

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 167 · prototype

```
BASE_EXPORT void base::UmaHistogramCounts10000(const std::string & name,int sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992377"></a>

## base::UmaHistogramCounts10000

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 168 · prototype

```
BASE_EXPORT void base::UmaHistogramCounts10000(const char * name,int sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992378"></a>

## base::UmaHistogramCounts100000

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 169 · prototype

```
BASE_EXPORT void base::UmaHistogramCounts100000(const std::string & name,int sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992379"></a>

## base::UmaHistogramCounts100000

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 170 · prototype

```
BASE_EXPORT void base::UmaHistogramCounts100000(const char * name,int sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992380"></a>

## base::UmaHistogramCounts1M

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 171 · prototype

```
BASE_EXPORT void base::UmaHistogramCounts1M(const std::string & name,int sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992381"></a>

## base::UmaHistogramCounts1M

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 172 · prototype

```
BASE_EXPORT void base::UmaHistogramCounts1M(const char * name,int sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992382"></a>

## base::UmaHistogramCounts10M

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 173 · prototype

```
BASE_EXPORT void base::UmaHistogramCounts10M(const std::string & name,int sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992383"></a>

## base::UmaHistogramCounts10M

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 174 · prototype

```
BASE_EXPORT void base::UmaHistogramCounts10M(const char * name,int sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992384"></a>

## base::UmaHistogramCustomTimes

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 177 · prototype

```
BASE_EXPORT void base::UmaHistogramCustomTimes(const std::string & name,TimeDelta sample,TimeDelta min,TimeDelta max,size_t buckets)
```

Комментарий исходника

```
For histograms storing times. It uses milliseconds granularity.
```

<a id="sym-1992385"></a>

## base::UmaHistogramCustomTimes

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 182 · prototype

```
BASE_EXPORT void base::UmaHistogramCustomTimes(const char * name,TimeDelta sample,TimeDelta min,TimeDelta max,size_t buckets)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992386"></a>

## base::UmaHistogramTimes

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 188 · prototype

```
BASE_EXPORT void base::UmaHistogramTimes(const std::string & name,TimeDelta sample)
```

Комментарий исходника

```
For short timings from 1 ms up to 10 seconds (50 buckets).
```

<a id="sym-1992387"></a>

## base::UmaHistogramTimes

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 189 · prototype

```
BASE_EXPORT void base::UmaHistogramTimes(const char * name,TimeDelta sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992388"></a>

## base::UmaHistogramMediumTimes

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 191 · prototype

```
BASE_EXPORT void base::UmaHistogramMediumTimes(const std::string & name,TimeDelta sample)
```

Комментарий исходника

```
For medium timings up to 3 minutes (50 buckets).
```

<a id="sym-1992389"></a>

## base::UmaHistogramMediumTimes

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 193 · prototype

```
BASE_EXPORT void base::UmaHistogramMediumTimes(const char * name,TimeDelta sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992390"></a>

## base::UmaHistogramLongTimes

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 195 · prototype

```
BASE_EXPORT void base::UmaHistogramLongTimes(const std::string & name,TimeDelta sample)
```

Комментарий исходника

```
For time intervals up to 1 hr (50 buckets).
```

<a id="sym-1992391"></a>

## base::UmaHistogramLongTimes

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 197 · prototype

```
BASE_EXPORT void base::UmaHistogramLongTimes(const char * name,TimeDelta sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992392"></a>

## base::UmaHistogramLongTimes100

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 200 · prototype

```
BASE_EXPORT void base::UmaHistogramLongTimes100(const std::string & name,TimeDelta sample)
```

Комментарий исходника

```
For time intervals up to 1 hr (100 buckets).
```

<a id="sym-1992393"></a>

## base::UmaHistogramLongTimes100

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 202 · prototype

```
BASE_EXPORT void base::UmaHistogramLongTimes100(const char * name,TimeDelta sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992394"></a>

## base::UmaHistogramCustomMicrosecondsTimes

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 205 · prototype

```
BASE_EXPORT void base::UmaHistogramCustomMicrosecondsTimes(const std::string & name,TimeDelta sample,TimeDelta min,TimeDelta max,size_t buckets)
```

Комментарий исходника

```
For histograms storing times with microseconds granularity.
```

<a id="sym-1992395"></a>

## base::UmaHistogramCustomMicrosecondsTimes

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 210 · prototype

```
BASE_EXPORT void base::UmaHistogramCustomMicrosecondsTimes(const char * name,TimeDelta sample,TimeDelta min,TimeDelta max,size_t buckets)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992396"></a>

## base::UmaHistogramMicrosecondsTimes

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 217 · prototype

```
BASE_EXPORT void base::UmaHistogramMicrosecondsTimes(const std::string & name,TimeDelta sample)
```

Комментарий исходника

```
For microseconds timings from 1 microsecond up to 10 seconds (50 buckets).
```

<a id="sym-1992397"></a>

## base::UmaHistogramMicrosecondsTimes

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 219 · prototype

```
BASE_EXPORT void base::UmaHistogramMicrosecondsTimes(const char * name,TimeDelta sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992398"></a>

## base::UmaHistogramMemoryKB

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 224 · prototype

```
BASE_EXPORT void base::UmaHistogramMemoryKB(const std::string & name,int sample)
```

Комментарий исходника

```
For recording memory related histograms.
Used to measure common KB-granularity memory stats. Range is up to 500M.
```

<a id="sym-1992399"></a>

## base::UmaHistogramMemoryKB

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 225 · prototype

```
BASE_EXPORT void base::UmaHistogramMemoryKB(const char * name,int sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992400"></a>

## base::UmaHistogramMemoryMB

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 227 · prototype

```
BASE_EXPORT void base::UmaHistogramMemoryMB(const std::string & name,int sample)
```

Комментарий исходника

```
Used to measure common MB-granularity memory stats. Range is up to ~1G.
```

<a id="sym-1992401"></a>

## base::UmaHistogramMemoryMB

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 228 · prototype

```
BASE_EXPORT void base::UmaHistogramMemoryMB(const char * name,int sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992402"></a>

## base::UmaHistogramMemoryLargeMB

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 230 · prototype

```
BASE_EXPORT void base::UmaHistogramMemoryLargeMB(const std::string & name,int sample)
```

Комментарий исходника

```
Used to measure common MB-granularity memory stats. Range is up to ~64G.
```

<a id="sym-1992403"></a>

## base::UmaHistogramMemoryLargeMB

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 231 · prototype

```
BASE_EXPORT void base::UmaHistogramMemoryLargeMB(const char * name,int sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992404"></a>

## base::UmaHistogramSparse

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 260 · prototype

```
BASE_EXPORT void base::UmaHistogramSparse(const std::string & name,int sample)
```

Комментарий исходника

```
For recording sparse histograms.
The |sample| can be a negative or non-negative number.

Sparse histograms are well suited for recording counts of exact sample values
that are sparsely distributed over a relatively large range, in cases where
ultra-fast performance is not critical. For instance, Sqlite.Version.* are
sparse because for any given database, there's going to be exactly one
version logged.

Performance:
------------
Sparse histograms are typically more memory-efficient but less time-efficient
than other histograms. Essentially, they sparse histograms use a map rather
than a vector for their backing storage; they also require lock acquisition
to increment a sample, whereas other histogram do not. Hence, each increment
operation is a bit slower than for other histograms. But, if the data is
sparse, then they use less memory client-side, because they allocate buckets
on demand rather than preallocating.

Data size:
----------
Note that server-side, we still need to load all buckets, across all users,
at once. Thus, please avoid exploding such histograms, i.e. uploading many
many distinct values to the server (across all users). Concretely, keep the
number of distinct values <= 100 ideally, definitely <= 1000. If you have no
guarantees on the range of your data, use clamping, e.g.:
UmaHistogramSparse("My.Histogram", base::clamp(value, 0, 200));
```

<a id="sym-1992405"></a>

## base::UmaHistogramSparse

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_functions.h, строка 261 · prototype

```
BASE_EXPORT void base::UmaHistogramSparse(const char * name,int sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992406"></a>

## base::internal::EnumSizeTraits::Count

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_macros_internal.h, строка 30 · function

```
Enum base::internal::EnumSizeTraits::Count()
```

AST · строки 30–35

```
31 Операция — static_assert( sizeof(Enum) == 0, "enumerator must define kMaxValue enumerator to use this macro!");
34 Возвращает Enum()
```

<a id="sym-1992407"></a>

## base::internal::EnumSizeTraits::Count

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_macros_internal.h, строка 44 · function

```
Enum base::internal::EnumSizeTraits::Count()
```

AST · строки 44–51

```
49 Возвращает static_cast<Enum>( static_cast<std::underlying_type_t<Enum>>(Enum::kMaxValue) + 1)
```

<a id="sym-1992408"></a>

## base::HistogramSamples::AtomicSingleSample::AtomicSingleSample

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 52 · function

```
base::HistogramSamples::AtomicSingleSample::AtomicSingleSample()
```

AST · строки 52–52

```
52 Инициализирует — : as_atomic(0)
52 Пустое тело функции.
```

<a id="sym-1992409"></a>

## base::HistogramSamples::AtomicSingleSample::AtomicSingleSample

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 53 · function

```
base::HistogramSamples::AtomicSingleSample::AtomicSingleSample(subtle::Atomic32 rhs)
```

AST · строки 53–53

```
53 Инициализирует — : as_atomic(rhs)
53 Пустое тело функции.
```

<a id="sym-1992410"></a>

## base::HistogramSamples::AtomicSingleSample::Load

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 58 · prototype

```
SingleSample base::HistogramSamples::AtomicSingleSample::Load() const
```

Комментарий исходника

```
Returns the single sample in an atomic manner. This in an "acquire"
load. The returned sample isn't shared and thus its fields can be safely
accessed.
```

<a id="sym-1992411"></a>

## base::HistogramSamples::AtomicSingleSample::Extract

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 63 · prototype

```
SingleSample base::HistogramSamples::AtomicSingleSample::Extract(bool disable)
```

Комментарий исходника

```
Extracts the single sample in an atomic manner. If |disable| is true
then this object will be set so it will never accumulate another value.
This is "no barrier" so doesn't enforce ordering with other atomic ops.
```

<a id="sym-1992412"></a>

## base::HistogramSamples::AtomicSingleSample::Accumulate

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 68 · prototype

```
bool base::HistogramSamples::AtomicSingleSample::Accumulate(size_t bucket,HistogramBase::Count count)
```

Комментарий исходника

```
Adds a given count to the held bucket. If not possible, it returns false
and leaves the parts unchanged. Once extracted/disabled, this always
returns false. This in an "acquire/release" operation.
```

<a id="sym-1992413"></a>

## base::HistogramSamples::AtomicSingleSample::IsDisabled

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 72 · prototype

```
bool base::HistogramSamples::AtomicSingleSample::IsDisabled() const
```

Комментарий исходника

```
Returns if the sample has been "disabled" (via Extract) and thus not
allowed to accept further accumulation.
```

<a id="sym-1992414"></a>

## base::HistogramSamples::LocalMetadata::LocalMetadata

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 130 · prototype

```
base::HistogramSamples::LocalMetadata::LocalMetadata()
```

Вхождение вызова · строки 130–130

```
130 В теле другой функции вызывается LocalMetadata(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1992415"></a>

## base::HistogramSamples::HistogramSamples

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 133 · prototype

```
base::HistogramSamples::HistogramSamples(const HistogramSamples &)
```

Явное объявление · строки 133–133

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992416"></a>

## base::HistogramSamples::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 134 · prototype

```
HistogramSamples & base::HistogramSamples::operator =(const HistogramSamples &)
```

Явное объявление · строки 134–134

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992417"></a>

## base::HistogramSamples::~HistogramSamples

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 135 · prototype

```
base::HistogramSamples::~HistogramSamples()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992418"></a>

## base::HistogramSamples::Accumulate

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 137 · prototype

```
void base::HistogramSamples::Accumulate(HistogramBase::Sample value,HistogramBase::Count count)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992419"></a>

## base::HistogramSamples::GetCount

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 139 · prototype

```
HistogramBase::Count base::HistogramSamples::GetCount(HistogramBase::Sample value) const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992420"></a>

## base::HistogramSamples::TotalCount

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 140 · prototype

```
HistogramBase::Count base::HistogramSamples::TotalCount() const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992421"></a>

## base::HistogramSamples::Add

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 142 · prototype

```
void base::HistogramSamples::Add(const HistogramSamples & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992422"></a>

## base::HistogramSamples::AddFromPickle

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 145 · prototype

```
bool base::HistogramSamples::AddFromPickle(PickleIterator * iter)
```

Комментарий исходника

```
Add from serialized samples.
```

<a id="sym-1992423"></a>

## base::HistogramSamples::Subtract

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 147 · prototype

```
void base::HistogramSamples::Subtract(const HistogramSamples & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992424"></a>

## base::HistogramSamples::Iterator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 149 · prototype

```
std::unique_ptr<SampleCountIterator> base::HistogramSamples::Iterator() const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992425"></a>

## base::HistogramSamples::Serialize

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 150 · prototype

```
void base::HistogramSamples::Serialize(Pickle * pickle) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992426"></a>

## base::HistogramSamples::ToGraphDict

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 155 · prototype

```
base::Value::Dict base::HistogramSamples::ToGraphDict(StringPiece histogram_name,int32_t flags) const
```

Комментарий исходника

```
Returns ASCII representation of histograms data for histogram samples.
The dictionary returned will be of the form
{"name":<string>, "header":<string>, "body": <string>}
```

<a id="sym-1992427"></a>

## base::HistogramSamples::id

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 159 · function

```
uint64_t base::HistogramSamples::id() const
```

AST · строки 159–159

```
159 Возвращает meta_->id
```

<a id="sym-1992428"></a>

## base::HistogramSamples::sum

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 160 · function

```
int64_t base::HistogramSamples::sum() const
```

AST · строки 160–166

```
161 Ветка препроцессора — #ifdef ARCH_CPU_64_BITS
162   Возвращает subtle::NoBarrier_Load(&meta_->sum)
163   Ветка препроцессора — #else
164     Возвращает meta_->sum
```

<a id="sym-1992429"></a>

## base::HistogramSamples::redundant_count

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 167 · function

```
HistogramBase::Count base::HistogramSamples::redundant_count() const
```

Возвращает результат subtle::NoBarrier_Load с аргументами &meta_->redundant_count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–169

```
168 Возвращает subtle::NoBarrier_Load(&meta_->redundant_count)
```

<a id="sym-1992430"></a>

## base::HistogramSamples::HistogramSamples

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 185 · prototype

```
base::HistogramSamples::HistogramSamples(uint64_t id,Metadata * meta)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992431"></a>

## base::HistogramSamples::HistogramSamples

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 186 · prototype

```
base::HistogramSamples::HistogramSamples(uint64_t id,std::unique_ptr<Metadata> meta)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992432"></a>

## base::HistogramSamples::AddSubtractImpl

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 190 · prototype

```
bool base::HistogramSamples::AddSubtractImpl(SampleCountIterator * iter,Operator op)
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992433"></a>

## base::HistogramSamples::AccumulateSingleSample

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 195 · prototype

```
bool base::HistogramSamples::AccumulateSingleSample(HistogramBase::Sample value,HistogramBase::Count count,size_t bucket)
```

Комментарий исходника

```
Accumulates to the embedded single-sample field if possible. Returns true
on success, false otherwise. Sum and redundant-count are also updated in
the success case.
```

<a id="sym-1992434"></a>

## base::HistogramSamples::IncreaseSumAndCount

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 200 · prototype

```
void base::HistogramSamples::IncreaseSumAndCount(int64_t sum,HistogramBase::Count count)
```

Комментарий исходника

```
Atomically adjust the sum and redundant-count.
```

<a id="sym-1992435"></a>

## base::HistogramSamples::RecordNegativeSample

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 203 · prototype

```
void base::HistogramSamples::RecordNegativeSample(NegativeSampleReason reason,HistogramBase::Count increment)
```

Комментарий исходника

```
Record a negative-sample observation and the reason why.
```

<a id="sym-1992436"></a>

## base::HistogramSamples::single_sample

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 206 · function

```
AtomicSingleSample & base::HistogramSamples::single_sample()
```

Границы Ctags · строки 206–206

```
206 Возвращает meta_->single_sample
```

<a id="sym-1992437"></a>

## base::HistogramSamples::single_sample

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 207 · function

```
const AtomicSingleSample & base::HistogramSamples::single_sample() const
```

Границы Ctags · строки 207–209

```
208 Возвращает meta_->single_sample
```

<a id="sym-1992438"></a>

## base::HistogramSamples::WriteAsciiBucketGraph

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 212 · prototype

```
void base::HistogramSamples::WriteAsciiBucketGraph(double x_count,int line_length,std::string * output) const
```

Комментарий исходника

```
Produces an actual graph (set of blank vs non blank char's) for a bucket.
```

<a id="sym-1992439"></a>

## base::HistogramSamples::WriteAsciiBucketValue

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 218 · prototype

```
void base::HistogramSamples::WriteAsciiBucketValue(HistogramBase::Count current,double scaled_sum,std::string * output) const
```

Комментарий исходника

```
Writes textual description of the bucket contents (relative to histogram).
Output is the count in the buckets, as well as the percentage.
```

<a id="sym-1992440"></a>

## base::HistogramSamples::GetAsciiBody

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 223 · prototype

```
std::string base::HistogramSamples::GetAsciiBody() const
```

Комментарий исходника

```
Gets a body for this histogram samples.
```

<a id="sym-1992441"></a>

## base::HistogramSamples::GetAsciiHeader

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 226 · prototype

```
std::string base::HistogramSamples::GetAsciiHeader(StringPiece histogram_name,int32_t flags) const
```

Комментарий исходника

```
Gets a header message describing this histogram samples.
```

<a id="sym-1992442"></a>

## base::HistogramSamples::GetSimpleAsciiBucketRange

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 230 · prototype

```
const std::string base::HistogramSamples::GetSimpleAsciiBucketRange(HistogramBase::Sample sample) const
```

Комментарий исходника

```
Returns a string description of what goes in a given bucket.
```

<a id="sym-1992443"></a>

## base::HistogramSamples::meta

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 233 · function

```
Metadata * base::HistogramSamples::meta()
```

AST · строки 233–233

```
233 Возвращает meta_
```

<a id="sym-1992444"></a>

## base::SampleCountIterator::~SampleCountIterator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 247 · prototype

```
base::SampleCountIterator::~SampleCountIterator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992445"></a>

## base::SampleCountIterator::Done

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 249 · prototype

```
bool base::SampleCountIterator::Done() const
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992446"></a>

## base::SampleCountIterator::Next

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 250 · prototype

```
void base::SampleCountIterator::Next()
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992447"></a>

## base::SampleCountIterator::Get

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 258 · prototype

```
void base::SampleCountIterator::Get(HistogramBase::Sample * min,int64_t * max,HistogramBase::Count * count) const
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992448"></a>

## base::SampleCountIterator::GetBucketIndex

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 268 · prototype

```
bool base::SampleCountIterator::GetBucketIndex(size_t * index) const
```

Комментарий исходника

```
Get the index of current histogram bucket.
For histograms that don't use predefined buckets, it returns false.
Requires: !Done();
```

<a id="sym-1992449"></a>

## base::SingleSampleIterator::SingleSampleIterator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 273 · prototype

```
base::SingleSampleIterator::SingleSampleIterator(HistogramBase::Sample min,int64_t max,HistogramBase::Count count)
```

Вхождение вызова · строки 273–275

```
273 В теле другой функции вызывается SingleSampleIterator(HistogramBase::Sample min, int64_t max, HistogramBase::Count count). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1992450"></a>

## base::SingleSampleIterator::SingleSampleIterator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 276 · prototype

```
base::SingleSampleIterator::SingleSampleIterator(HistogramBase::Sample min,int64_t max,HistogramBase::Count count,size_t bucket_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992451"></a>

## base::SingleSampleIterator::Done

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 283 · prototype

```
bool base::SingleSampleIterator::Done() const
```

Комментарий исходника

```
SampleCountIterator:
```

<a id="sym-1992452"></a>

## base::SingleSampleIterator::Next

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 284 · prototype

```
void base::SingleSampleIterator::Next()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992453"></a>

## base::SingleSampleIterator::Get

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 285 · prototype

```
void base::SingleSampleIterator::Get(HistogramBase::Sample * min,int64_t * max,HistogramBase::Count * count) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992454"></a>

## base::SingleSampleIterator::GetBucketIndex

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_samples.h, строка 290 · prototype

```
bool base::SingleSampleIterator::GetBucketIndex(size_t * index) const
```

Комментарий исходника

```
SampleVector uses predefined buckets so iterator can return bucket index.
```

<a id="sym-1992455"></a>

## base::HistogramSnapshotManager::HistogramSnapshotManager

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_snapshot_manager.h, строка 34 · prototype

```
base::HistogramSnapshotManager::HistogramSnapshotManager(HistogramFlattener * histogram_flattener)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992456"></a>

## base::HistogramSnapshotManager::HistogramSnapshotManager

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_snapshot_manager.h, строка 36 · prototype

```
base::HistogramSnapshotManager::HistogramSnapshotManager(const HistogramSnapshotManager &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992457"></a>

## base::HistogramSnapshotManager::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_snapshot_manager.h, строка 37 · prototype

```
HistogramSnapshotManager & base::HistogramSnapshotManager::operator =(const HistogramSnapshotManager &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992458"></a>

## base::HistogramSnapshotManager::~HistogramSnapshotManager

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_snapshot_manager.h, строка 39 · prototype

```
base::HistogramSnapshotManager::~HistogramSnapshotManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992459"></a>

## base::HistogramSnapshotManager::PrepareDeltas

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_snapshot_manager.h, строка 46 · prototype

```
void base::HistogramSnapshotManager::PrepareDeltas(const std::vector<HistogramBase * > & histograms,HistogramBase::Flags flags_to_set,HistogramBase::Flags required_flags)
```

Комментарий исходника

```
Snapshots all histograms and asks |histogram_flattener_| to record the
delta. |flags_to_set| is used to set flags for each histogram.
|required_flags| is used to select which histograms to record. Only
histograms with all of the required flags are selected. If all histograms
should be recorded, use |Histogram::kNoFlags| as the required flag.
```

<a id="sym-1992460"></a>

## base::HistogramSnapshotManager::PrepareDelta

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_snapshot_manager.h, строка 55 · prototype

```
void base::HistogramSnapshotManager::PrepareDelta(HistogramBase * histogram)
```

Комментарий исходника

```
When the collection is not so simple as can be done using a single
iterator, the steps can be performed separately. Call PerpareDelta()
as many times as necessary. PrepareFinalDelta() works like PrepareDelta()
except that it does not update the previous logged values and can thus
be used with read-only files.
```

<a id="sym-1992461"></a>

## base::HistogramSnapshotManager::PrepareFinalDelta

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_snapshot_manager.h, строка 56 · prototype

```
void base::HistogramSnapshotManager::PrepareFinalDelta(const HistogramBase * histogram)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992462"></a>

## base::HistogramSnapshotManager::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_snapshot_manager.h, строка 59 · prototype

```
base::HistogramSnapshotManager::FRIEND_TEST_ALL_PREFIXES(HistogramSnapshotManagerTest,CheckMerge)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992463"></a>

## base::HistogramSnapshotManager::PrepareSamples

Source/ThirdParty/WebRTC/5414/Include/base/metrics/histogram_snapshot_manager.h, строка 72 · prototype

```
void base::HistogramSnapshotManager::PrepareSamples(const HistogramBase * histogram,std::unique_ptr<HistogramSamples> samples)
```

Комментарий исходника

```
Capture and hold samples from a histogram. This does all the heavy
lifting for PrepareDelta() and PrepareAbsolute().
```

<a id="sym-1992464"></a>

## base::HashMetricName

Source/ThirdParty/WebRTC/5414/Include/base/metrics/metrics_hashes.h, строка 17 · prototype

```
BASE_EXPORT uint64_t base::HashMetricName(base::StringPiece name)
```

Комментарий исходника

```
Computes a uint64_t hash of a given string based on its MD5 hash. Suitable
for metric names.
```

<a id="sym-1992465"></a>

## base::HashMetricNameAs32Bits

Source/ThirdParty/WebRTC/5414/Include/base/metrics/metrics_hashes.h, строка 21 · prototype

```
BASE_EXPORT uint32_t base::HashMetricNameAs32Bits(base::StringPiece name)
```

Комментарий исходника

```
Computes a uint32_t hash of a given string based on its MD5 hash. This
can be more suitable for contexts where memory use is a concern.
```

<a id="sym-1992466"></a>

## base::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 34 · prototype

```
BASE_EXPORT base::BASE_DECLARE_FEATURE(kPersistentHistogramsFeature)
```

[Одноимённые определения макроса](macros.md#macro-42)

Комментарий исходника

```
Feature definition for enabling histogram persistence.
```

<a id="sym-1992467"></a>

## base::PersistentSparseHistogramDataManager::PersistentSparseHistogramDataManager

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 48 · prototype

```
base::PersistentSparseHistogramDataManager::PersistentSparseHistogramDataManager(PersistentMemoryAllocator * allocator)
```

Комментарий исходника

```
Constructs the data manager. The allocator must live longer than any
managers that reference it.
```

<a id="sym-1992468"></a>

## base::PersistentSparseHistogramDataManager::PersistentSparseHistogramDataManager

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 51 · prototype

```
base::PersistentSparseHistogramDataManager::PersistentSparseHistogramDataManager(const PersistentSparseHistogramDataManager &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992469"></a>

## base::PersistentSparseHistogramDataManager::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 53 · prototype

```
PersistentSparseHistogramDataManager & base::PersistentSparseHistogramDataManager::operator =(const PersistentSparseHistogramDataManager &)
```

Явное объявление · строки 53–53

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992470"></a>

## base::PersistentSparseHistogramDataManager::~PersistentSparseHistogramDataManager

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 56 · prototype

```
base::PersistentSparseHistogramDataManager::~PersistentSparseHistogramDataManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992471"></a>

## base::PersistentSparseHistogramDataManager::UseSampleMapRecords

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 63 · prototype

```
PersistentSampleMapRecords * base::PersistentSparseHistogramDataManager::UseSampleMapRecords(uint64_t id,const void * user)
```

Комментарий исходника

```
Returns the object that manages the persistent-sample-map records for a
given |id|. Only one |user| of this data is allowed at a time. This does
an automatic Acquire() on the records. The user must call Release() on
the returned object when it is finished with it. Ownership of the records
object stays with this manager.
```

<a id="sym-1992472"></a>

## base::PersistentSparseHistogramDataManager::GetAsObject

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 69 · function

```
T * base::PersistentSparseHistogramDataManager::GetAsObject(PersistentMemoryAllocator::Reference ref)
```

AST · строки 69–71

```
70 Возвращает allocator_->GetAsObject<T>(ref)
```

<a id="sym-1992473"></a>

## base::PersistentSparseHistogramDataManager::GetSampleMapRecordsWhileLocked

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 77 · prototype

```
PersistentSampleMapRecords * base::PersistentSparseHistogramDataManager::GetSampleMapRecordsWhileLocked(uint64_t id)
```

Комментарий исходника

```
Gets the object holding records for a given sample-map id.
```

<a id="sym-1992474"></a>

## base::PersistentSparseHistogramDataManager::LoadRecords

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 86 · prototype

```
bool base::PersistentSparseHistogramDataManager::LoadRecords(PersistentSampleMapRecords * sample_map_records)
```

Комментарий исходника

```
Loads sample-map records looking for those belonging to the specified
|load_id|. Records found for other sample-maps are held for later use
without having to iterate again. This should be called only from a
PersistentSampleMapRecords object because those objects have a contract
that there are no other threads accessing the internal records_ field
of the object that is passed in.
```

<a id="sym-1992475"></a>

## base::PersistentSparseHistogramDataManager::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 92 · prototype

```
PersistentMemoryAllocator::Iterator record_iterator_ base::PersistentSparseHistogramDataManager::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
Iterator within the allocator for finding sample records.
```

<a id="sym-1992476"></a>

## base::PersistentSparseHistogramDataManager::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 96 · prototype

```
std::map<uint64_t,std::unique_ptr<PersistentSampleMapRecords>> sample_records_ base::PersistentSparseHistogramDataManager::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1992477"></a>

## base::PersistentSampleMapRecords::PersistentSampleMapRecords

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 113 · prototype

```
base::PersistentSampleMapRecords::PersistentSampleMapRecords(PersistentSparseHistogramDataManager * data_manager,uint64_t sample_map_id)
```

Комментарий исходника

```
Constructs an instance of this class. The manager object must live longer
than all instances of this class that reference it, which is not usually
a problem since these objects are generally managed from within that
manager instance.
```

<a id="sym-1992478"></a>

## base::PersistentSampleMapRecords::PersistentSampleMapRecords

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 116 · prototype

```
base::PersistentSampleMapRecords::PersistentSampleMapRecords(const PersistentSampleMapRecords &)
```

Явное объявление · строки 116–116

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992479"></a>

## base::PersistentSampleMapRecords::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 117 · prototype

```
PersistentSampleMapRecords & base::PersistentSampleMapRecords::operator =(const PersistentSampleMapRecords &)
```

Явное объявление · строки 117–117

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992480"></a>

## base::PersistentSampleMapRecords::~PersistentSampleMapRecords

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 120 · prototype

```
base::PersistentSampleMapRecords::~PersistentSampleMapRecords()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992481"></a>

## base::PersistentSampleMapRecords::Acquire

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 124 · prototype

```
PersistentSampleMapRecords * base::PersistentSampleMapRecords::Acquire(const void * user)
```

Комментарий исходника

```
Resets the internal state for a new object using this data. The return
value is "this" as a convenience.
```

<a id="sym-1992482"></a>

## base::PersistentSampleMapRecords::Release

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 127 · prototype

```
void base::PersistentSampleMapRecords::Release(const void * user)
```

Комментарий исходника

```
Indicates that the using object is done with this data.
```

<a id="sym-1992483"></a>

## base::PersistentSampleMapRecords::GetNext

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 132 · prototype

```
PersistentMemoryAllocator::Reference base::PersistentSampleMapRecords::GetNext()
```

Комментарий исходника

```
Gets the next reference to a persistent sample-map record. The type and
layout of the data being referenced is defined entirely within the
PersistentSampleMap class.
```

<a id="sym-1992484"></a>

## base::PersistentSampleMapRecords::CreateNew

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 136 · prototype

```
PersistentMemoryAllocator::Reference base::PersistentSampleMapRecords::CreateNew(HistogramBase::Sample value)
```

Комментарий исходника

```
Creates a new persistent sample-map record for sample |value| and returns
a reference to it.
```

<a id="sym-1992485"></a>

## base::PersistentSampleMapRecords::GetAsObject

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 145 · function

```
T * base::PersistentSampleMapRecords::GetAsObject(PersistentMemoryAllocator::Reference ref)
```

AST · строки 145–147

```
146 Возвращает data_manager_->GetAsObject<T>(ref)
```

<a id="sym-1992486"></a>

## base::PersistentHistogramAllocator::Iterator::Iterator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 195 · prototype

```
base::PersistentHistogramAllocator::Iterator::Iterator(PersistentHistogramAllocator * allocator)
```

Комментарий исходника

```
Constructs an iterator on a given |allocator|, starting at the beginning.
The allocator must live beyond the lifetime of the iterator.
```

<a id="sym-1992487"></a>

## base::PersistentHistogramAllocator::Iterator::Iterator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 197 · prototype

```
base::PersistentHistogramAllocator::Iterator::Iterator(const Iterator &)
```

Явное объявление · строки 197–197

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992488"></a>

## base::PersistentHistogramAllocator::Iterator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 198 · prototype

```
Iterator & base::PersistentHistogramAllocator::Iterator::operator =(const Iterator &)
```

Явное объявление · строки 198–198

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992489"></a>

## base::PersistentHistogramAllocator::Iterator::GetNext

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 203 · function

```
std::unique_ptr<HistogramBase> base::PersistentHistogramAllocator::Iterator::GetNext()
```

Возвращает результат GetNextWithIgnore с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает GetNextWithIgnore(0)
```

<a id="sym-1992490"></a>

## base::PersistentHistogramAllocator::Iterator::GetNextWithIgnore

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 207 · prototype

```
std::unique_ptr<HistogramBase> base::PersistentHistogramAllocator::Iterator::GetNextWithIgnore(Reference ignore)
```

Комментарий исходника

```
Gets the next histogram from persistent memory, ignoring one particular
reference in the process. Pass |ignore| of zero (0) to ignore nothing.
```

<a id="sym-1992491"></a>

## base::PersistentHistogramAllocator::PersistentHistogramAllocator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 220 · prototype

```
base::PersistentHistogramAllocator::PersistentHistogramAllocator(std::unique_ptr<PersistentMemoryAllocator> memory)
```

Комментарий исходника

```
A PersistentHistogramAllocator is constructed from a PersistentMemory-
Allocator object of which it takes ownership.
```

<a id="sym-1992492"></a>

## base::PersistentHistogramAllocator::PersistentHistogramAllocator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 223 · prototype

```
base::PersistentHistogramAllocator::PersistentHistogramAllocator(const PersistentHistogramAllocator &)
```

Явное объявление · строки 223–223

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992493"></a>

## base::PersistentHistogramAllocator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 224 · prototype

```
PersistentHistogramAllocator & base::PersistentHistogramAllocator::operator =(const PersistentHistogramAllocator &)
```

Явное объявление · строки 224–224

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992494"></a>

## base::PersistentHistogramAllocator::~PersistentHistogramAllocator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 227 · prototype

```
base::PersistentHistogramAllocator::~PersistentHistogramAllocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992495"></a>

## base::PersistentHistogramAllocator::memory_allocator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 232 · function

```
PersistentMemoryAllocator * base::PersistentHistogramAllocator::memory_allocator()
```

Возвращает результат memory_allocator_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–234

```
233 Возвращает memory_allocator_.get()
```

<a id="sym-1992496"></a>

## base::PersistentHistogramAllocator::Id

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 238 · function

```
uint64_t base::PersistentHistogramAllocator::Id() const
```

Возвращает результат memory_allocator_->Id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает memory_allocator_->Id()
```

<a id="sym-1992497"></a>

## base::PersistentHistogramAllocator::Name

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 239 · function

```
const char * base::PersistentHistogramAllocator::Name() const
```

Возвращает результат memory_allocator_->Name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–239

```
239 Возвращает memory_allocator_->Name()
```

<a id="sym-1992498"></a>

## base::PersistentHistogramAllocator::data

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 240 · function

```
const void * base::PersistentHistogramAllocator::data() const
```

Возвращает результат memory_allocator_->data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–240

```
240 Возвращает memory_allocator_->data()
```

<a id="sym-1992499"></a>

## base::PersistentHistogramAllocator::length

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 241 · function

```
size_t base::PersistentHistogramAllocator::length() const
```

Возвращает результат memory_allocator_->length без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–241

```
241 Возвращает memory_allocator_->length()
```

<a id="sym-1992500"></a>

## base::PersistentHistogramAllocator::size

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 242 · function

```
size_t base::PersistentHistogramAllocator::size() const
```

Возвращает результат memory_allocator_->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–242

```
242 Возвращает memory_allocator_->size()
```

<a id="sym-1992501"></a>

## base::PersistentHistogramAllocator::used

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 243 · function

```
size_t base::PersistentHistogramAllocator::used() const
```

Возвращает результат memory_allocator_->used без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–243

```
243 Возвращает memory_allocator_->used()
```

<a id="sym-1992502"></a>

## base::PersistentHistogramAllocator::GetHistogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 250 · prototype

```
std::unique_ptr<HistogramBase> base::PersistentHistogramAllocator::GetHistogram(Reference ref)
```

Комментарий исходника

```
Recreate a Histogram from data held in persistent memory. Though this
object will be local to the current process, the sample data will be
shared with all other threads referencing it. This method takes a |ref|
to where the top-level histogram data may be found in this allocator.
This method will return null if any problem is detected with the data.
```

<a id="sym-1992503"></a>

## base::PersistentHistogramAllocator::AllocateHistogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 254 · prototype

```
std::unique_ptr<HistogramBase> base::PersistentHistogramAllocator::AllocateHistogram(HistogramType histogram_type,const std::string & name,int minimum,int maximum,const BucketRanges * bucket_ranges,int32_t flags,Reference * ref_ptr)
```

Комментарий исходника

```
Allocate a new persistent histogram. The returned histogram will not
be able to be located by other allocators until it is "finalized".
```

<a id="sym-1992504"></a>

## base::PersistentHistogramAllocator::FinalizeHistogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 266 · prototype

```
void base::PersistentHistogramAllocator::FinalizeHistogram(Reference ref,bool registered)
```

Комментарий исходника

```
Finalize the creation of the histogram, making it available to other
processes if |registered| (as in: added to the StatisticsRecorder) is
True, forgetting it otherwise.
```

<a id="sym-1992505"></a>

## base::PersistentHistogramAllocator::MergeHistogramDeltaToStatisticsRecorder

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 272 · prototype

```
void base::PersistentHistogramAllocator::MergeHistogramDeltaToStatisticsRecorder(HistogramBase * histogram)
```

Комментарий исходника

```
Merges the data in a persistent histogram with one held globally by the
StatisticsRecorder, updating the "logged" samples within the passed
object so that repeated merges are allowed. Don't call this on a "global"
allocator because histograms created there will already be in the SR.
```

<a id="sym-1992506"></a>

## base::PersistentHistogramAllocator::MergeHistogramFinalDeltaToStatisticsRecorder

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 278 · prototype

```
void base::PersistentHistogramAllocator::MergeHistogramFinalDeltaToStatisticsRecorder(const HistogramBase * histogram)
```

Комментарий исходника

```
As above but merge the "final" delta. No update of "logged" samples is
done which means it can operate on read-only objects. It's essential,
however, not to call this more than once or those final samples will
get recorded again.
```

<a id="sym-1992507"></a>

## base::PersistentHistogramAllocator::UseSampleMapRecords

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 286 · prototype

```
PersistentSampleMapRecords * base::PersistentHistogramAllocator::UseSampleMapRecords(uint64_t id,const void * user)
```

Комментарий исходника

```
Returns the object that manages the persistent-sample-map records for a
given |id|. Only one |user| of this data is allowed at a time. This does
an automatic Acquire() on the records. The user must call Release() on
the returned object when it is finished with it. Ownership stays with
this allocator.
```

<a id="sym-1992508"></a>

## base::PersistentHistogramAllocator::CreateTrackingHistograms

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 298 · prototype

```
void base::PersistentHistogramAllocator::CreateTrackingHistograms(StringPiece name)
```

Комментарий исходника

```
Create internal histograms for tracking memory use and allocation sizes
for allocator of |name| (which can simply be the result of Name()). This
is done seperately from construction for situations such as when the
histograms will be backed by memory provided by this very allocator.

IMPORTANT: tools/metrics/histograms/metadata/uma/histograms.xml must
be updated with the following histograms for each |name| param:
UMA.PersistentAllocator.name.Errors
UMA.PersistentAllocator.name.UsedPct
```

<a id="sym-1992509"></a>

## base::PersistentHistogramAllocator::UpdateTrackingHistograms

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 299 · prototype

```
void base::PersistentHistogramAllocator::UpdateTrackingHistograms()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992510"></a>

## base::PersistentHistogramAllocator::SetRangesManager

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 303 · prototype

```
void base::PersistentHistogramAllocator::SetRangesManager(RangesManager * ranges_manager)
```

Комментарий исходника

```
Sets the internal |ranges_manager_|, which will be used by the allocator to
register BucketRanges. Takes ownership of the passed |ranges_manager|.
```

<a id="sym-1992511"></a>

## base::PersistentHistogramAllocator::ClearLastCreatedReferenceForTesting

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 307 · prototype

```
void base::PersistentHistogramAllocator::ClearLastCreatedReferenceForTesting()
```

Комментарий исходника

```
Clears the internal |last_created_| reference so testing can validate
operation without that optimization.
```

<a id="sym-1992512"></a>

## base::PersistentHistogramAllocator::last_created

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 316 · function

```
Reference base::PersistentHistogramAllocator::last_created()
```

Возвращает результат last_created_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–318

```
317 Возвращает last_created_.load(std::memory_order_relaxed)
```

<a id="sym-1992513"></a>

## base::PersistentHistogramAllocator::GetNextHistogramWithIgnore

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 322 · prototype

```
std::unique_ptr<HistogramBase> base::PersistentHistogramAllocator::GetNextHistogramWithIgnore(Iterator * iter,Reference ignore)
```

Комментарий исходника

```
Gets the next histogram in persistent data based on iterator while
ignoring a particular reference if it is found.
```

<a id="sym-1992514"></a>

## base::PersistentHistogramAllocator::CreateHistogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 327 · prototype

```
std::unique_ptr<HistogramBase> base::PersistentHistogramAllocator::CreateHistogram(PersistentHistogramData * histogram_data_ptr)
```

Комментарий исходника

```
Create a histogram based on saved (persistent) information about it.
```

<a id="sym-1992515"></a>

## base::PersistentHistogramAllocator::GetOrCreateStatisticsRecorderHistogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 333 · prototype

```
HistogramBase * base::PersistentHistogramAllocator::GetOrCreateStatisticsRecorderHistogram(const HistogramBase * histogram)
```

Комментарий исходника

```
Gets or creates an object in the global StatisticsRecorder matching
the |histogram| passed. Null is returned if one was not found and
one could not be created.
```

<a id="sym-1992516"></a>

## base::GlobalHistogramAllocator::GlobalHistogramAllocator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 362 · prototype

```
base::GlobalHistogramAllocator::GlobalHistogramAllocator(const GlobalHistogramAllocator &)
```

Явное объявление · строки 362–362

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992517"></a>

## base::GlobalHistogramAllocator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 363 · prototype

```
GlobalHistogramAllocator & base::GlobalHistogramAllocator::operator =(const GlobalHistogramAllocator &)
```

Явное объявление · строки 363–363

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992518"></a>

## base::GlobalHistogramAllocator::CreateWithPersistentMemory

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 369 · prototype

```
void base::GlobalHistogramAllocator::CreateWithPersistentMemory(void * base,size_t size,size_t page_size,uint64_t id,StringPiece name)
```

Комментарий исходника

```
Create a global allocator using the passed-in memory |base|, |size|, and
other parameters. Ownership of the memory segment remains with the caller.
```

<a id="sym-1992519"></a>

## base::GlobalHistogramAllocator::CreateWithLocalMemory

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 377 · prototype

```
void base::GlobalHistogramAllocator::CreateWithLocalMemory(size_t size,uint64_t id,StringPiece name)
```

Комментарий исходника

```
Create a global allocator using an internal block of memory of the
specified |size| taken from the heap.
```

<a id="sym-1992520"></a>

## base::GlobalHistogramAllocator::CreateWithFile

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 386 · prototype

```
bool base::GlobalHistogramAllocator::CreateWithFile(const FilePath & file_path,size_t size,uint64_t id,StringPiece name,bool exclusive_write=false)
```

Комментарий исходника

```
Create a global allocator by memory-mapping a |file|. If the file does
not exist, it will be created with the specified |size|. If the file does
exist, the allocator will use and add to its contents, ignoring the passed
size in favor of the existing size. Returns whether the global allocator
was set. If |exclusive_write| is true, the file will be opened in a mode
that disallows multiple concurrent writers (no effect on non-Windows).
```

<a id="sym-1992521"></a>

## base::GlobalHistogramAllocator::CreateWithActiveFile

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 397 · prototype

```
bool base::GlobalHistogramAllocator::CreateWithActiveFile(const FilePath & base_path,const FilePath & active_path,const FilePath & spare_path,size_t size,uint64_t id,StringPiece name)
```

Комментарий исходника

```
Creates a new file at |active_path|. If it already exists, it will first be
moved to |base_path|. In all cases, any old file at |base_path| will be
removed. If |spare_path| is non-empty and exists, that will be renamed and
used as the active file. Otherwise, the file will be created using the
given size, id, and name. Returns whether the global allocator was set.
```

<a id="sym-1992522"></a>

## base::GlobalHistogramAllocator::CreateWithActiveFileInDir

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 408 · prototype

```
bool base::GlobalHistogramAllocator::CreateWithActiveFileInDir(const FilePath & dir,size_t size,uint64_t id,StringPiece name)
```

Комментарий исходника

```
Uses ConstructBaseActivePairFilePaths() to build a pair of file names which
are then used for CreateWithActiveFile(). |name| is used for both the
internal name for the allocator and also for the name of the file inside
|dir|.
```

<a id="sym-1992523"></a>

## base::GlobalHistogramAllocator::ConstructFilePath

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 414 · prototype

```
FilePath base::GlobalHistogramAllocator::ConstructFilePath(const FilePath & dir,StringPiece name)
```

Комментарий исходника

```
Constructs a filename using a name.
```

<a id="sym-1992524"></a>

## base::GlobalHistogramAllocator::ConstructFilePathForActiveFile

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 417 · prototype

```
FilePath base::GlobalHistogramAllocator::ConstructFilePathForActiveFile(const FilePath & dir,StringPiece name)
```

Комментарий исходника

```
Constructs a filename using a name for an "active" file.
```

<a id="sym-1992525"></a>

## base::GlobalHistogramAllocator::ConstructFilePathForUploadDir

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 421 · prototype

```
FilePath base::GlobalHistogramAllocator::ConstructFilePathForUploadDir(const FilePath & dir,StringPiece name,base::Time stamp,ProcessId pid)
```

Комментарий исходника

```
Like above but with timestamp and pid for use in upload directories.
```

<a id="sym-1992526"></a>

## base::GlobalHistogramAllocator::ConstructFilePathForUploadDir

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 427 · prototype

```
FilePath base::GlobalHistogramAllocator::ConstructFilePathForUploadDir(const FilePath & dir,StringPiece name)
```

Комментарий исходника

```
Override that uses the current time stamp and current process id.
```

<a id="sym-1992527"></a>

## base::GlobalHistogramAllocator::ParseFilePath

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 431 · prototype

```
bool base::GlobalHistogramAllocator::ParseFilePath(const FilePath & path,std::string * out_name,Time * out_stamp,ProcessId * out_pid)
```

Комментарий исходника

```
Parses a filename to extract name, timestamp, and pid.
```

<a id="sym-1992528"></a>

## base::GlobalHistogramAllocator::CreateSpareFile

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 438 · prototype

```
bool base::GlobalHistogramAllocator::CreateSpareFile(const FilePath & spare_path,size_t size)
```

Комментарий исходника

```
Create a "spare" file that can later be made the "active" file. This
should be done on a background thread if possible.
```

<a id="sym-1992529"></a>

## base::GlobalHistogramAllocator::CreateWithSharedMemoryRegion

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 445 · prototype

```
void base::GlobalHistogramAllocator::CreateWithSharedMemoryRegion(const WritableSharedMemoryRegion & region)
```

Комментарий исходника

```
Create a global allocator using a block of shared memory accessed
through the given |region|. The allocator maps the shared memory into
current process's virtual address space and frees it upon destruction.
The memory will continue to live if other processes have access to it.
```

<a id="sym-1992530"></a>

## base::GlobalHistogramAllocator::Set

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 454 · prototype

```
void base::GlobalHistogramAllocator::Set(std::unique_ptr<GlobalHistogramAllocator> allocator)
```

Комментарий исходника

```
Sets a GlobalHistogramAllocator for globally storing histograms in
a space that can be persisted or shared between processes. There is only
ever one allocator for all such histograms created by a single process.
This takes ownership of the object and should be called as soon as
possible during startup to capture as many histograms as possible and
while operating single-threaded so there are no race-conditions.
```

<a id="sym-1992531"></a>

## base::GlobalHistogramAllocator::Get

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 458 · prototype

```
GlobalHistogramAllocator * base::GlobalHistogramAllocator::Get()
```

Комментарий исходника

```
Gets a pointer to the global histogram allocator. Returns null if none
exists.
```

<a id="sym-1992532"></a>

## base::GlobalHistogramAllocator::ReleaseForTesting

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 464 · prototype

```
std::unique_ptr<GlobalHistogramAllocator> base::GlobalHistogramAllocator::ReleaseForTesting()
```

Комментарий исходника

```
This access to the persistent allocator is only for testing; it extracts
the current allocator completely. This allows easy creation of histograms
within persistent memory segments which can then be extracted and used in
other ways.
```

<a id="sym-1992533"></a>

## base::GlobalHistogramAllocator::SetPersistentLocation

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 468 · prototype

```
void base::GlobalHistogramAllocator::SetPersistentLocation(const FilePath & location)
```

Комментарий исходника

```
Stores a pathname to which the contents of this allocator should be saved
in order to persist the data for a later use.
```

<a id="sym-1992534"></a>

## base::GlobalHistogramAllocator::GetPersistentLocation

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 472 · prototype

```
const FilePath & base::GlobalHistogramAllocator::GetPersistentLocation() const
```

Комментарий исходника

```
Retrieves a previously set pathname to which the contents of this allocator
are to be saved.
```

<a id="sym-1992535"></a>

## base::GlobalHistogramAllocator::WriteToPersistentLocation

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 478 · prototype

```
bool base::GlobalHistogramAllocator::WriteToPersistentLocation()
```

Комментарий исходника

```
Writes the internal data to a previously set location. This is generally
called when a process is exiting from a section of code that may not know
the filesystem. The data is written in an atomic manner. The return value
indicates success.
```

<a id="sym-1992536"></a>

## base::GlobalHistogramAllocator::DeletePersistentLocation

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 482 · prototype

```
void base::GlobalHistogramAllocator::DeletePersistentLocation()
```

Комментарий исходника

```
If there is a global metrics file being updated on disk, mark it to be
deleted when the process exits.
```

<a id="sym-1992537"></a>

## base::GlobalHistogramAllocator::GlobalHistogramAllocator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 488 · prototype

```
base::GlobalHistogramAllocator::GlobalHistogramAllocator(std::unique_ptr<PersistentMemoryAllocator> memory)
```

Комментарий исходника

```
Creates a new global histogram allocator.
```

<a id="sym-1992538"></a>

## base::GlobalHistogramAllocator::ImportHistogramsToStatisticsRecorder

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 497 · prototype

```
void base::GlobalHistogramAllocator::ImportHistogramsToStatisticsRecorder()
```

Комментарий исходника

```
Import new histograms from the global histogram allocator. It's possible
for other processes to create histograms in the active memory segment;
this adds those to the internal list of known histograms to avoid creating
duplicates that would have to be merged during reporting. Every call to
this method resumes from the last entry it saw; it costs nothing if
nothing new has been added.
```

<a id="sym-1992539"></a>

## base::GlobalHistogramAllocator::MakeMetricsFilePath

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_allocator.h, строка 500 · prototype

```
FilePath base::GlobalHistogramAllocator::MakeMetricsFilePath(const FilePath & dir,StringPiece name)
```

Комментарий исходника

```
Builds a FilePath for a metrics file.
```

<a id="sym-1992540"></a>

## base::PersistentHistogramStorage::PersistentHistogramStorage

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_storage.h, строка 34 · prototype

```
base::PersistentHistogramStorage::PersistentHistogramStorage(StringPiece allocator_name,StorageDirManagement storage_dir_management)
```

Комментарий исходника

```
Creates a process-wide storage location for histograms that will be written
to a file within a directory provided by |set_storage_base_dir()| on
destruction.
The |allocator_name| is used both as an internal name for the allocator,
well as the leaf directory name for the file to which the histograms are
persisted. The string must be ASCII.
|storage_dir_management| specifies if this instance reuses an existing
storage directory, or is responsible for creating one.
```

<a id="sym-1992541"></a>

## base::PersistentHistogramStorage::PersistentHistogramStorage

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_storage.h, строка 37 · prototype

```
base::PersistentHistogramStorage::PersistentHistogramStorage(const PersistentHistogramStorage &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992542"></a>

## base::PersistentHistogramStorage::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_storage.h, строка 38 · prototype

```
PersistentHistogramStorage & base::PersistentHistogramStorage::operator =(const PersistentHistogramStorage &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992543"></a>

## base::PersistentHistogramStorage::~PersistentHistogramStorage

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_storage.h, строка 41 · prototype

```
base::PersistentHistogramStorage::~PersistentHistogramStorage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992544"></a>

## base::PersistentHistogramStorage::set_storage_base_dir

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_storage.h, строка 46 · function

```
void base::PersistentHistogramStorage::set_storage_base_dir(const FilePath & storage_base_dir)
```

Выполняет присваивание storage_base_dir_ из storage_base_dir. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–48

```
47 Записывает в storage_base_dir_ значение storage_base_dir
```

<a id="sym-1992545"></a>

## base::PersistentHistogramStorage::Disable

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_histogram_storage.h, строка 51 · function

```
void base::PersistentHistogramStorage::Disable()
```

Выполняет присваивание disabled_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в disabled_ значение true
```

<a id="sym-1992546"></a>

## base::PersistentMemoryAllocator::Iterator::Iterator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 145 · prototype

```
base::PersistentMemoryAllocator::Iterator::Iterator(const PersistentMemoryAllocator * allocator)
```

Комментарий исходника

```
Constructs an iterator on a given |allocator|, starting at the beginning.
The allocator must live beyond the lifetime of the iterator. This class
has read-only access to the allocator (hence "const") but the returned
references can be used on a read/write version, too.
```

<a id="sym-1992547"></a>

## base::PersistentMemoryAllocator::Iterator::Iterator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 152 · prototype

```
base::PersistentMemoryAllocator::Iterator::Iterator(const PersistentMemoryAllocator * allocator,Reference starting_after)
```

Комментарий исходника

```
As above but resuming from the |starting_after| reference. The first call
to GetNext() will return the next object found after that reference. The
reference must be to an "iterable" object; references to non-iterable
objects (those that never had MakeIterable() called for them) will cause
a run-time error.
```

<a id="sym-1992548"></a>

## base::PersistentMemoryAllocator::Iterator::Iterator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 155 · prototype

```
base::PersistentMemoryAllocator::Iterator::Iterator(const Iterator &)
```

Явное объявление · строки 155–155

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992549"></a>

## base::PersistentMemoryAllocator::Iterator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 156 · prototype

```
Iterator & base::PersistentMemoryAllocator::Iterator::operator =(const Iterator &)
```

Явное объявление · строки 156–156

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992550"></a>

## base::PersistentMemoryAllocator::Iterator::~Iterator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 158 · prototype

```
base::PersistentMemoryAllocator::Iterator::~Iterator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992551"></a>

## base::PersistentMemoryAllocator::Iterator::Reset

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 161 · prototype

```
void base::PersistentMemoryAllocator::Iterator::Reset()
```

Комментарий исходника

```
Resets the iterator back to the beginning.
```

<a id="sym-1992552"></a>

## base::PersistentMemoryAllocator::Iterator::Reset

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 164 · prototype

```
void base::PersistentMemoryAllocator::Iterator::Reset(Reference starting_after)
```

Комментарий исходника

```
Resets the iterator, resuming from the |starting_after| reference.
```

<a id="sym-1992553"></a>

## base::PersistentMemoryAllocator::Iterator::GetLast

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 169 · prototype

```
Reference base::PersistentMemoryAllocator::Iterator::GetLast()
```

Комментарий исходника

```
Returns the previously retrieved reference, or kReferenceNull if none.
If constructor or reset with a starting_after location, this will return
that value.
```

<a id="sym-1992554"></a>

## base::PersistentMemoryAllocator::Iterator::GetNext

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 175 · prototype

```
Reference base::PersistentMemoryAllocator::Iterator::GetNext(uint32_t * type_return)
```

Комментарий исходника

```
Gets the next iterable, storing that type in |type_return|. The actual
return value is a reference to the allocation inside the allocator or
zero if there are no more. GetNext() may still be called again at a
later time to retrieve any new allocations that have been added.
```

<a id="sym-1992555"></a>

## base::PersistentMemoryAllocator::Iterator::GetNextOfType

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 181 · prototype

```
Reference base::PersistentMemoryAllocator::Iterator::GetNextOfType(uint32_t type_match)
```

Комментарий исходника

```
Similar to above but gets the next iterable of a specific |type_match|.
This should not be mixed with calls to GetNext() because any allocations
skipped here due to a type mis-match will never be returned by later
calls to GetNext() meaning it's possible to completely miss entries.
```

<a id="sym-1992556"></a>

## base::PersistentMemoryAllocator::Iterator::GetNextOfType

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 185 · function

```
Reference base::PersistentMemoryAllocator::Iterator::GetNextOfType()
```

Возвращает результат GetNextOfType с аргументами T::kPersistentTypeId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–187

```
186 Возвращает GetNextOfType(T::kPersistentTypeId)
```

<a id="sym-1992557"></a>

## base::PersistentMemoryAllocator::Iterator::GetNextOfObject

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 191 · function

```
const T * base::PersistentMemoryAllocator::Iterator::GetNextOfObject()
```

AST · строки 191–193

```
192 Возвращает GetAsObject<T>(GetNextOfType<T>())
```

<a id="sym-1992558"></a>

## base::PersistentMemoryAllocator::Iterator::GetAsObject

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 203 · function

```
const T * base::PersistentMemoryAllocator::Iterator::GetAsObject(Reference ref) const
```

AST · строки 203–205

```
204 Возвращает allocator_->GetAsObject<T>(ref)
```

<a id="sym-1992559"></a>

## base::PersistentMemoryAllocator::Iterator::GetAsArray

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 209 · function

```
const T * base::PersistentMemoryAllocator::Iterator::GetAsArray(Reference ref,uint32_t type_id,size_t count) const
```

AST · строки 209–211

```
210 Возвращает allocator_->GetAsArray<T>(ref, type_id, count)
```

<a id="sym-1992560"></a>

## base::PersistentMemoryAllocator::Iterator::GetAsReference

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 216 · function

```
Reference base::PersistentMemoryAllocator::Iterator::GetAsReference(const void * memory,uint32_t type_id) const
```

Возвращает результат allocator_->GetAsReference с аргументами memory, type_id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–218

```
217 Возвращает allocator_->GetAsReference(memory, type_id)
```

<a id="sym-1992561"></a>

## base::PersistentMemoryAllocator::Iterator::GetAsReference

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 222 · function

```
Reference base::PersistentMemoryAllocator::Iterator::GetAsReference(const T * obj) const
```

Возвращает результат allocator_->GetAsReference с аргументами obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–224

```
223 Возвращает allocator_->GetAsReference(obj)
```

<a id="sym-1992562"></a>

## base::PersistentMemoryAllocator::PersistentMemoryAllocator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 292 · prototype

```
base::PersistentMemoryAllocator::PersistentMemoryAllocator(void * base,size_t size,size_t page_size,uint64_t id,base::StringPiece name,bool readonly)
```

Комментарий исходника

```
The allocator operates on any arbitrary block of memory. Creation and
persisting or sharing of that block with another process is the
responsibility of the caller. The allocator needs to know only the
block's |base| address, the total |size| of the block, and any internal
|page| size (zero if not paged) across which allocations should not span.
The |id| is an arbitrary value the caller can use to identify a
particular memory segment. It will only be loaded during the initial
creation of the segment and can be checked by the caller for consistency.
The |name|, if provided, is used to distinguish histograms for this
allocator. Only the primary owner of the segment should define this value;
other processes can learn it from the shared state. If the underlying
memory is |readonly| then no changes will be made to it. The resulting
object should be stored as a "const" pointer.

PersistentMemoryAllocator does NOT take ownership of the memory block.
The caller must manage it and ensure it stays available throughout the
lifetime of this object.

Memory segments for sharing must have had an allocator attached to them
before actually being shared. If the memory segment was just created, it
should be zeroed before being passed here. If it was an existing segment,
the values here will be compared to copies stored in the shared segment
as a guard against corruption.

Make sure that the memory segment is acceptable (see IsMemoryAcceptable()
method below) before construction if the definition of the segment can
vary in any way at run-time. Invalid memory segments will cause a crash.
```

<a id="sym-1992563"></a>

## base::PersistentMemoryAllocator::PersistentMemoryAllocator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 296 · prototype

```
base::PersistentMemoryAllocator::PersistentMemoryAllocator(const PersistentMemoryAllocator &)
```

Явное объявление · строки 296–296

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992564"></a>

## base::PersistentMemoryAllocator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 297 · prototype

```
PersistentMemoryAllocator & base::PersistentMemoryAllocator::operator =(const PersistentMemoryAllocator &)
```

Явное объявление · строки 297–297

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992565"></a>

## base::PersistentMemoryAllocator::~PersistentMemoryAllocator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 300 · prototype

```
base::PersistentMemoryAllocator::~PersistentMemoryAllocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992566"></a>

## base::PersistentMemoryAllocator::IsMemoryAcceptable

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 307 · prototype

```
bool base::PersistentMemoryAllocator::IsMemoryAcceptable(const void * data,size_t size,size_t page_size,bool readonly)
```

Комментарий исходника

```
Check if memory segment is acceptable for creation of an Allocator. This
doesn't do any analysis of the data and so doesn't guarantee that the
contents are valid, just that the paramaters won't cause the program to
abort. The IsCorrupt() method will report detection of data problems
found during construction and general operation.
```

<a id="sym-1992567"></a>

## base::PersistentMemoryAllocator::Id

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 311 · prototype

```
uint64_t base::PersistentMemoryAllocator::Id() const
```

Комментарий исходника

```
Get the internal identifier for this persistent memory segment.
```

<a id="sym-1992568"></a>

## base::PersistentMemoryAllocator::Name

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 314 · prototype

```
const char * base::PersistentMemoryAllocator::Name() const
```

Комментарий исходника

```
Get the internal name of this allocator (possibly an empty string).
```

<a id="sym-1992569"></a>

## base::PersistentMemoryAllocator::IsReadonly

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 317 · function

```
bool base::PersistentMemoryAllocator::IsReadonly() const
```

AST · строки 317–317

```
317 Возвращает readonly_
```

<a id="sym-1992570"></a>

## base::PersistentMemoryAllocator::SetMemoryState

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 320 · prototype

```
void base::PersistentMemoryAllocator::SetMemoryState(uint8_t memory_state)
```

Комментарий исходника

```
Manage the saved state of the memory.
```

<a id="sym-1992571"></a>

## base::PersistentMemoryAllocator::GetMemoryState

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 321 · prototype

```
uint8_t base::PersistentMemoryAllocator::GetMemoryState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992572"></a>

## base::PersistentMemoryAllocator::CreateTrackingHistograms

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 332 · prototype

```
void base::PersistentMemoryAllocator::CreateTrackingHistograms(base::StringPiece name)
```

Комментарий исходника

```
Create internal histograms for tracking memory use and allocation sizes
for allocator of |name| (which can simply be the result of Name()). This
is done seperately from construction for situations such as when the
histograms will be backed by memory provided by this very allocator.

IMPORTANT: tools/metrics/histograms/metadata/uma/histograms.xml must
be updated with the following histograms for each |name| param:
UMA.PersistentAllocator.name.Errors
UMA.PersistentAllocator.name.UsedPct
```

<a id="sym-1992573"></a>

## base::PersistentMemoryAllocator::Flush

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 344 · prototype

```
void base::PersistentMemoryAllocator::Flush(bool sync)
```

Комментарий исходника

```
Flushes the persistent memory to any backing store. This typically does
nothing but is used by the FilePersistentMemoryAllocator to inform the
OS that all the data should be sent to the disk immediately. This is
useful in the rare case where something has just been stored that needs
to survive a hard shutdown of the machine like from a power failure.
The |sync| parameter indicates if this call should block until the flush
is complete but is only advisory and may or may not have an effect
depending on the capabilities of the OS. Synchronous flushes are allowed
only from theads that are allowed to do I/O but since |sync| is only
advisory, all flushes should be done on IO-capable threads.
```

<a id="sym-1992574"></a>

## base::PersistentMemoryAllocator::data

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 349 · function

```
const void * base::PersistentMemoryAllocator::data() const
```

AST · строки 349–349

```
349 Возвращает const_cast<const char*>(mem_base_)
```

<a id="sym-1992575"></a>

## base::PersistentMemoryAllocator::length

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 350 · function

```
size_t base::PersistentMemoryAllocator::length() const
```

AST · строки 350–350

```
350 Возвращает mem_size_
```

<a id="sym-1992576"></a>

## base::PersistentMemoryAllocator::size

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 351 · function

```
size_t base::PersistentMemoryAllocator::size() const
```

AST · строки 351–351

```
351 Возвращает mem_size_
```

<a id="sym-1992577"></a>

## base::PersistentMemoryAllocator::used

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 352 · prototype

```
size_t base::PersistentMemoryAllocator::used() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992578"></a>

## base::PersistentMemoryAllocator::GetAsObject

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 396 · function

```
T * base::PersistentMemoryAllocator::GetAsObject(Reference ref)
```

AST · строки 396–402

```
397 Операция — static_assert(std::is_standard_layout<T>::value, "only standard objects");
398 Операция — static_assert(!std::is_array<T>::value, "use GetAsArray<>()");
399 Операция — static_assert(T::kExpectedInstanceSize == sizeof(T), "inconsistent size");
400 Возвращает const_cast<T*>(reinterpret_cast<volatile T*>( GetBlockData(ref, T::kPersistentTypeId, sizeof(T))))
```

<a id="sym-1992579"></a>

## base::PersistentMemoryAllocator::GetAsObject

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 404 · function

```
const T * base::PersistentMemoryAllocator::GetAsObject(Reference ref) const
```

AST · строки 404–410

```
405 Операция — static_assert(std::is_standard_layout<T>::value, "only standard objects");
406 Операция — static_assert(!std::is_array<T>::value, "use GetAsArray<>()");
407 Операция — static_assert(T::kExpectedInstanceSize == sizeof(T), "inconsistent size");
408 Возвращает const_cast<const T*>(reinterpret_cast<const volatile T*>( GetBlockData(ref, T::kPersistentTypeId, sizeof(T))))
```

<a id="sym-1992580"></a>

## base::PersistentMemoryAllocator::GetAsArray

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 424 · function

```
T * base::PersistentMemoryAllocator::GetAsArray(Reference ref,uint32_t type_id,size_t count)
```

AST · строки 424–428

```
425 Операция — static_assert(std::is_fundamental<T>::value, "use GetAsObject<>()");
426 Возвращает const_cast<T*>(reinterpret_cast<volatile T*>( GetBlockData(ref, type_id, count * sizeof(T))))
```

<a id="sym-1992581"></a>

## base::PersistentMemoryAllocator::GetAsArray

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 430 · function

```
const T * base::PersistentMemoryAllocator::GetAsArray(Reference ref,uint32_t type_id,size_t count) const
```

AST · строки 430–434

```
431 Операция — static_assert(std::is_fundamental<T>::value, "use GetAsObject<>()");
432 Возвращает const_cast<const char*>(reinterpret_cast<const volatile T*>( GetBlockData(ref, type_id, count * sizeof(T))))
```

<a id="sym-1992582"></a>

## base::PersistentMemoryAllocator::GetAsReference

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 439 · prototype

```
Reference base::PersistentMemoryAllocator::GetAsReference(const void * memory,uint32_t type_id) const
```

Комментарий исходника

```
Get the corresponding reference for an object held in persistent memory.
If the |memory| is not valid or the type does not match, a kReferenceNull
result will be returned.
```

<a id="sym-1992583"></a>

## base::PersistentMemoryAllocator::GetAllocSize

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 445 · prototype

```
size_t base::PersistentMemoryAllocator::GetAllocSize(Reference ref) const
```

Комментарий исходника

```
Get the number of bytes allocated to a block. This is useful when storing
arrays in order to validate the ending boundary. The returned value will
include any padding added to achieve the required alignment and so could
be larger than given in the original Allocate() request.
```

<a id="sym-1992584"></a>

## base::PersistentMemoryAllocator::GetType

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 463 · prototype

```
uint32_t base::PersistentMemoryAllocator::GetType(Reference ref) const
```

Комментарий исходника

```
Access the internal "type" of an object. This generally isn't necessary
but can be used to "clear" the type and so effectively mark it as deleted
even though the memory stays valid and allocated. Changing the type is
an atomic compare/exchange and so requires knowing the existing value.
It will return false if the existing type is not what is expected.

Changing the type doesn't mean the data is compatible with the new type.
Passing true for |clear| will zero the memory after the type has been
changed away from |from_type_id| but before it becomes |to_type_id| meaning
that it is done in a manner that is thread-safe. Memory is guaranteed to
be zeroed atomically by machine-word in a monotonically increasing order.

It will likely be necessary to reconstruct the type before it can be used.
Changing the type WILL NOT invalidate existing pointers to the data, either
in this process or others, so changing the data structure could have
unpredicatable results. USE WITH CARE!
```

<a id="sym-1992585"></a>

## base::PersistentMemoryAllocator::ChangeType

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 464 · prototype

```
bool base::PersistentMemoryAllocator::ChangeType(Reference ref,uint32_t to_type_id,uint32_t from_type_id,bool clear)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992586"></a>

## base::PersistentMemoryAllocator::MakeIterable

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 477 · prototype

```
void base::PersistentMemoryAllocator::MakeIterable(Reference ref)
```

Комментарий исходника

```
Allocated objects can be added to an internal list that can then be
iterated over by other processes. If an allocated object can be found
another way, such as by having its reference within a different object
that will be made iterable, then this call is not necessary. This always
succeeds unless corruption is detected; check IsCorrupted() to find out.
Once an object is made iterable, its position in iteration can never
change; new iterable objects will always be added after it in the series.
Changing the type does not alter its "iterable" status.
```

<a id="sym-1992587"></a>

## base::PersistentMemoryAllocator::GetMemoryInfo

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 483 · prototype

```
void base::PersistentMemoryAllocator::GetMemoryInfo(MemoryInfo * meminfo) const
```

Комментарий исходника

```
Get the information about the amount of free space in the allocator. The
amount of free space should be treated as approximate due to extras from
alignment and metadata. Concurrent allocations from other threads will
also make the true amount less than what is reported.
```

<a id="sym-1992588"></a>

## base::PersistentMemoryAllocator::SetCorrupt

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 488 · prototype

```
void base::PersistentMemoryAllocator::SetCorrupt() const
```

Комментарий исходника

```
If there is some indication that the memory has become corrupted,
calling this will attempt to prevent further damage by indicating to
all processes that something is not as expected.
```

<a id="sym-1992589"></a>

## base::PersistentMemoryAllocator::IsCorrupt

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 493 · prototype

```
bool base::PersistentMemoryAllocator::IsCorrupt() const
```

Комментарий исходника

```
This can be called to determine if corruption has been detected in the
segment, possibly my a malicious actor. Once detected, future allocations
will fail and iteration may not locate all objects.
```

<a id="sym-1992590"></a>

## base::PersistentMemoryAllocator::IsFull

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 496 · prototype

```
bool base::PersistentMemoryAllocator::IsFull() const
```

Комментарий исходника

```
Flag set if an allocation has failed because the memory segment was full.
```

<a id="sym-1992591"></a>

## base::PersistentMemoryAllocator::UpdateTrackingHistograms

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 501 · prototype

```
void base::PersistentMemoryAllocator::UpdateTrackingHistograms()
```

Комментарий исходника

```
Update those "tracking" histograms which do not get updates during regular
operation, such as how much memory is currently used. This should be
called before such information is to be displayed or uploaded.
```

<a id="sym-1992592"></a>

## base::PersistentMemoryAllocator::Allocate

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 511 · prototype

```
Reference base::PersistentMemoryAllocator::Allocate(size_t size,uint32_t type_id)
```

Комментарий исходника

```
Reserve space in the memory segment of the desired |size| and |type_id|.
A return value of zero indicates the allocation failed, otherwise the
returned reference can be used by any process to get a real pointer via
the GetAsObject() or GetAsArray calls. The actual allocated size may be
larger and will always be a multiple of 8 bytes (64 bits).
```

<a id="sym-1992593"></a>

## base::PersistentMemoryAllocator::New

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 520 · function

```
T * base::PersistentMemoryAllocator::New(size_t size)
```

AST · строки 520–530

```
521 Если (size < sizeof(T))
522   Записывает в size значение sizeof(T)
523 Объявляет — Reference ref = Allocate(size, T::kPersistentTypeId);
524 Объявляет — void* mem = const_cast<void*>(GetBlockData(ref, T::kPersistentTypeId, size));
526 Если (!mem)
527   Возвращает nullptr
528 Вызывает DCHECK_EQ(0U, reinterpret_cast<uintptr_t>(mem) & (alignof(T) - 1))
529 Возвращает new (mem) T()
```

<a id="sym-1992594"></a>

## base::PersistentMemoryAllocator::New

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 532 · function

```
T * base::PersistentMemoryAllocator::New()
```

AST · строки 532–534

```
533 Возвращает New<T>(sizeof(T))
```

<a id="sym-1992595"></a>

## base::PersistentMemoryAllocator::New

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 546 · function

```
T * base::PersistentMemoryAllocator::New(Reference ref,uint32_t from_type_id,bool clear)
```

AST · строки 546–573

```
547 Операция — DCHECK_LE(sizeof(T), GetAllocSize(ref)) << "alloc not big enough for obj"
551 Объявляет — void* mem = const_cast<void*>(GetBlockData(ref, 0, sizeof(T)));
552 Если (!mem)
553   Возвращает nullptr
556 Вызывает DCHECK_EQ(0U, reinterpret_cast<uintptr_t>(mem) & (alignof(T) - 1))
562 Если (!ChangeType(ref, kTypeIdTransitioning, from_type_id, clear))
563   Возвращает nullptr
566 Объявляет — T* obj = new (mem) T();
569 Объявляет — bool success = ChangeType(ref, T::kPersistentTypeId, kTypeIdTransitioning, false);
571 Вызывает DCHECK(success)
572 Возвращает obj
```

<a id="sym-1992596"></a>

## base::PersistentMemoryAllocator::Delete

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 578 · function

```
void base::PersistentMemoryAllocator::Delete(T * obj,uint32_t new_type)
```

AST · строки 578–593

```
580 Объявляет — Reference ref = GetAsReference<T>(obj);
585 Если (!ChangeType(ref, kTypeIdTransitioning, T::kPersistentTypeId, false))
586   Завершает вызов без значения
588 Вызывает obj->~T()
591 Объявляет — bool success = ChangeType(ref, new_type, kTypeIdTransitioning, false);
592 Вызывает DCHECK(success)
```

<a id="sym-1992597"></a>

## base::PersistentMemoryAllocator::Delete

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 595 · function

```
void base::PersistentMemoryAllocator::Delete(T * obj)
```

AST · строки 595–597

```
596 Вызывает Delete<T>(obj, 0)
```

<a id="sym-1992598"></a>

## base::PersistentMemoryAllocator::GetAsReference

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 601 · function

```
Reference base::PersistentMemoryAllocator::GetAsReference(const T * obj) const
```

Возвращает результат GetAsReference с аргументами obj, T::kPersistentTypeId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 601–603

```
602 Возвращает GetAsReference(obj, T::kPersistentTypeId)
```

<a id="sym-1992599"></a>

## base::PersistentMemoryAllocator::MakeIterable

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 607 · function

```
void base::PersistentMemoryAllocator::MakeIterable(const T * obj)
```

AST · строки 607–609

```
608 Вызывает MakeIterable(GetAsReference<T>(obj))
```

<a id="sym-1992600"></a>

## base::PersistentMemoryAllocator::Memory::Memory

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 621 · function

```
base::PersistentMemoryAllocator::Memory::Memory(void * b,MemoryType t)
```

AST · строки 621–621

```
621 Инициализирует — : base(b), type(t)
621 Пустое тело функции.
```

<a id="sym-1992601"></a>

## base::PersistentMemoryAllocator::PersistentMemoryAllocator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 630 · prototype

```
base::PersistentMemoryAllocator::PersistentMemoryAllocator(Memory memory,size_t size,size_t page_size,uint64_t id,base::StringPiece name,bool readonly)
```

Комментарий исходника

```
Constructs the allocator. Everything is the same as the public allocator
except |memory| which is a structure with additional information besides
the base address.
```

<a id="sym-1992602"></a>

## base::PersistentMemoryAllocator::FlushPartial

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 635 · prototype

```
void base::PersistentMemoryAllocator::FlushPartial(size_t length,bool sync)
```

Комментарий исходника

```
Implementation of Flush that accepts how much to flush.
```

<a id="sym-1992603"></a>

## base::PersistentMemoryAllocator::shared_meta

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 662 · function

```
const SharedMetadata * base::PersistentMemoryAllocator::shared_meta() const
```

AST · строки 662–665

```
663 Возвращает reinterpret_cast<const SharedMetadata*>( const_cast<const char*>(mem_base_))
```

<a id="sym-1992604"></a>

## base::PersistentMemoryAllocator::shared_meta

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 666 · function

```
SharedMetadata * base::PersistentMemoryAllocator::shared_meta()
```

AST · строки 666–668

```
667 Возвращает reinterpret_cast<SharedMetadata*>(const_cast<char*>(mem_base_))
```

<a id="sym-1992605"></a>

## base::PersistentMemoryAllocator::AllocateImpl

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 671 · prototype

```
Reference base::PersistentMemoryAllocator::AllocateImpl(size_t size,uint32_t type_id)
```

Комментарий исходника

```
Actual method for doing the allocation.
```

<a id="sym-1992606"></a>

## base::PersistentMemoryAllocator::GetBlock

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 674 · prototype

```
const volatile BlockHeader * base::PersistentMemoryAllocator::GetBlock(Reference ref,uint32_t type_id,size_t size,bool queue_ok,bool free_ok) const
```

Комментарий исходника

```
Get the block header associated with a specific reference.
```

<a id="sym-1992607"></a>

## base::PersistentMemoryAllocator::GetBlock

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 679 · function

```
volatile BlockHeader * base::PersistentMemoryAllocator::GetBlock(Reference ref,uint32_t type_id,size_t size,bool queue_ok,bool free_ok)
```

AST · строки 679–687

```
684 Возвращает const_cast<volatile BlockHeader*>( const_cast<const PersistentMemoryAllocator*>(this)->GetBlock( ref, type_id, size, queue_ok, free_ok))
```

<a id="sym-1992608"></a>

## base::PersistentMemoryAllocator::GetBlockData

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 690 · prototype

```
const volatile void * base::PersistentMemoryAllocator::GetBlockData(Reference ref,uint32_t type_id,size_t size) const
```

Комментарий исходника

```
Get the actual data within a block associated with a specific reference.
```

<a id="sym-1992609"></a>

## base::PersistentMemoryAllocator::GetBlockData

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 693 · function

```
volatile void * base::PersistentMemoryAllocator::GetBlockData(Reference ref,uint32_t type_id,size_t size)
```

AST · строки 693–697

```
694 Возвращает const_cast<volatile void*>( const_cast<const PersistentMemoryAllocator*>(this)->GetBlockData( ref, type_id, size))
```

<a id="sym-1992610"></a>

## base::PersistentMemoryAllocator::RecordError

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 700 · prototype

```
void base::PersistentMemoryAllocator::RecordError(int error) const
```

Комментарий исходника

```
Record an error in the internal histogram.
```

<a id="sym-1992611"></a>

## base::PersistentMemoryAllocator::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 710 · prototype

```
base::PersistentMemoryAllocator::FRIEND_TEST_ALL_PREFIXES(PersistentMemoryAllocatorTest,AllocateAndIterate)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992612"></a>

## base::LocalPersistentMemoryAllocator::LocalPersistentMemoryAllocator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 721 · prototype

```
base::LocalPersistentMemoryAllocator::LocalPersistentMemoryAllocator(size_t size,uint64_t id,base::StringPiece name)
```

Вхождение вызова · строки 721–722

```
721 В теле другой функции вызывается LocalPersistentMemoryAllocator(size_t size, uint64_t id, base::StringPiece name). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1992613"></a>

## base::LocalPersistentMemoryAllocator::LocalPersistentMemoryAllocator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 724 · prototype

```
base::LocalPersistentMemoryAllocator::LocalPersistentMemoryAllocator(const LocalPersistentMemoryAllocator &)
```

Явное объявление · строки 724–724

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992614"></a>

## base::LocalPersistentMemoryAllocator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 726 · prototype

```
LocalPersistentMemoryAllocator & base::LocalPersistentMemoryAllocator::operator =(const LocalPersistentMemoryAllocator &)
```

Явное объявление · строки 726–726

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992615"></a>

## base::LocalPersistentMemoryAllocator::AllocateLocalMemory

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 735 · prototype

```
Memory base::LocalPersistentMemoryAllocator::AllocateLocalMemory(size_t size)
```

Комментарий исходника

```
Allocates a block of local memory of the specified |size|, ensuring that
the memory will not be physically allocated until accessed and will read
as zero when that happens.
```

<a id="sym-1992616"></a>

## base::LocalPersistentMemoryAllocator::DeallocateLocalMemory

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 738 · prototype

```
void base::LocalPersistentMemoryAllocator::DeallocateLocalMemory(void * memory,size_t size,MemoryType type)
```

Комментарий исходника

```
Deallocates a block of local |memory| of the specified |size|.
```

<a id="sym-1992617"></a>

## base::WritableSharedPersistentMemoryAllocator::WritableSharedPersistentMemoryAllocator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 747 · prototype

```
base::WritableSharedPersistentMemoryAllocator::WritableSharedPersistentMemoryAllocator(base::WritableSharedMemoryMapping memory,uint64_t id,base::StringPiece name)
```

Вхождение вызова · строки 747–750

```
747 В теле другой функции вызывается WritableSharedPersistentMemoryAllocator( base::WritableSharedMemoryMapping memory, uint64_t id, base::StringPiece name). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1992618"></a>

## base::WritableSharedPersistentMemoryAllocator::WritableSharedPersistentMemoryAllocator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 752 · prototype

```
base::WritableSharedPersistentMemoryAllocator::WritableSharedPersistentMemoryAllocator(const WritableSharedPersistentMemoryAllocator &)
```

Явное объявление · строки 752–752

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992619"></a>

## base::WritableSharedPersistentMemoryAllocator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 754 · prototype

```
WritableSharedPersistentMemoryAllocator & base::WritableSharedPersistentMemoryAllocator::operator =(const WritableSharedPersistentMemoryAllocator &)
```

Явное объявление · строки 754–754

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992620"></a>

## base::WritableSharedPersistentMemoryAllocator::IsSharedMemoryAcceptable

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 763 · prototype

```
bool base::WritableSharedPersistentMemoryAllocator::IsSharedMemoryAcceptable(const base::WritableSharedMemoryMapping & memory)
```

Комментарий исходника

```
Ensure that the memory isn't so invalid that it would crash when passing it
to the allocator. This doesn't guarantee the data is valid, just that it
won't cause the program to abort. The existing IsCorrupt() call will handle
the rest.
```

<a id="sym-1992621"></a>

## base::ReadOnlySharedPersistentMemoryAllocator::ReadOnlySharedPersistentMemoryAllocator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 775 · prototype

```
base::ReadOnlySharedPersistentMemoryAllocator::ReadOnlySharedPersistentMemoryAllocator(base::ReadOnlySharedMemoryMapping memory,uint64_t id,base::StringPiece name)
```

Вхождение вызова · строки 775–778

```
775 В теле другой функции вызывается ReadOnlySharedPersistentMemoryAllocator( base::ReadOnlySharedMemoryMapping memory, uint64_t id, base::StringPiece name). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1992622"></a>

## base::ReadOnlySharedPersistentMemoryAllocator::ReadOnlySharedPersistentMemoryAllocator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 780 · prototype

```
base::ReadOnlySharedPersistentMemoryAllocator::ReadOnlySharedPersistentMemoryAllocator(const ReadOnlySharedPersistentMemoryAllocator &)
```

Явное объявление · строки 780–780

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992623"></a>

## base::ReadOnlySharedPersistentMemoryAllocator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 782 · prototype

```
ReadOnlySharedPersistentMemoryAllocator & base::ReadOnlySharedPersistentMemoryAllocator::operator =(const ReadOnlySharedPersistentMemoryAllocator &)
```

Явное объявление · строки 782–782

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992624"></a>

## base::ReadOnlySharedPersistentMemoryAllocator::IsSharedMemoryAcceptable

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 791 · prototype

```
bool base::ReadOnlySharedPersistentMemoryAllocator::IsSharedMemoryAcceptable(const base::ReadOnlySharedMemoryMapping & memory)
```

Комментарий исходника

```
Ensure that the memory isn't so invalid that it would crash when passing it
to the allocator. This doesn't guarantee the data is valid, just that it
won't cause the program to abort. The existing IsCorrupt() call will handle
the rest.
```

<a id="sym-1992625"></a>

## base::FilePersistentMemoryAllocator::FilePersistentMemoryAllocator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 808 · prototype

```
base::FilePersistentMemoryAllocator::FilePersistentMemoryAllocator(std::unique_ptr<MemoryMappedFile> file,size_t max_size,uint64_t id,base::StringPiece name,bool read_only)
```

Комментарий исходника

```
A |max_size| of zero will use the length of the file as the maximum
size. The |file| object must have been already created with sufficient
permissions (read, read/write, or read/write/extend).
```

<a id="sym-1992626"></a>

## base::FilePersistentMemoryAllocator::FilePersistentMemoryAllocator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 814 · prototype

```
base::FilePersistentMemoryAllocator::FilePersistentMemoryAllocator(const FilePersistentMemoryAllocator &)
```

Явное объявление · строки 814–814

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992627"></a>

## base::FilePersistentMemoryAllocator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 815 · prototype

```
FilePersistentMemoryAllocator & base::FilePersistentMemoryAllocator::operator =(const FilePersistentMemoryAllocator &)
```

Явное объявление · строки 815–815

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992628"></a>

## base::FilePersistentMemoryAllocator::IsFileAcceptable

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 824 · prototype

```
bool base::FilePersistentMemoryAllocator::IsFileAcceptable(const MemoryMappedFile & file,bool read_only)
```

Комментарий исходника

```
Ensure that the file isn't so invalid that it would crash when passing it
to the allocator. This doesn't guarantee the file is valid, just that it
won't cause the program to abort. The existing IsCorrupt() call will handle
the rest.
```

<a id="sym-1992629"></a>

## base::FilePersistentMemoryAllocator::Cache

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 832 · prototype

```
void base::FilePersistentMemoryAllocator::Cache()
```

Комментарий исходника

```
Load all or a portion of the file into memory for fast access. This can
be used to force the disk access to be done on a background thread and
then have the data available to be read on the main thread with a greatly
reduced risk of blocking due to I/O. The risk isn't eliminated completely
because the system could always release the memory when under pressure
but this can happen to any block of memory (i.e. swapped out).
```

<a id="sym-1992630"></a>

## base::FilePersistentMemoryAllocator::FlushPartial

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 836 · prototype

```
void base::FilePersistentMemoryAllocator::FlushPartial(size_t length,bool sync)
```

Комментарий исходника

```
PersistentMemoryAllocator:
```

<a id="sym-1992631"></a>

## base::DelayedPersistentAllocation::DelayedPersistentAllocation

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 871 · prototype

```
base::DelayedPersistentAllocation::DelayedPersistentAllocation(PersistentMemoryAllocator * allocator,std::atomic<Reference> * ref,uint32_t type,size_t size,bool make_iterable)
```

Комментарий исходника

```
Creates a delayed allocation using the specified |allocator|. When
needed, the memory will be allocated using the specified |type| and
|size|. If |offset| is given, the returned pointer will be at that
offset into the segment; this allows combining allocations into a
single persistent segment to reduce overhead and means an "all or
nothing" request. Note that |size| is always the total memory size
and |offset| is just indicating the start of a block within it.  If
|make_iterable| was true, the allocation will made iterable when it
is created; already existing allocations are not changed.

Once allocated, a reference to the segment will be stored at |ref|.
This shared location must be initialized to zero (0); it is checked
with every Get() request to see if the allocation has already been
done. If reading |ref| outside of this object, be sure to do an
"acquire" load. Don't write to it -- leave that to this object.
```

<a id="sym-1992632"></a>

## base::DelayedPersistentAllocation::DelayedPersistentAllocation

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 876 · prototype

```
base::DelayedPersistentAllocation::DelayedPersistentAllocation(PersistentMemoryAllocator * allocator,std::atomic<Reference> * ref,uint32_t type,size_t size,size_t offset,bool make_iterable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992633"></a>

## base::DelayedPersistentAllocation::~DelayedPersistentAllocation

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 882 · prototype

```
base::DelayedPersistentAllocation::~DelayedPersistentAllocation()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992634"></a>

## base::DelayedPersistentAllocation::Get

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 892 · prototype

```
void * base::DelayedPersistentAllocation::Get() const
```

Комментарий исходника

```
Gets a pointer to the defined allocation. This will realize the request
and update the reference provided during construction. The memory will
be zeroed the first time it is returned, after that it is shared with
all other Get() requests and so shows any changes made to it elsewhere.

If the allocation fails for any reason, null will be returned. This works
even on "const" objects because the allocation is already defined, just
delayed.
```

<a id="sym-1992635"></a>

## base::DelayedPersistentAllocation::reference

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_memory_allocator.h, строка 898 · function

```
Reference base::DelayedPersistentAllocation::reference() const
```

Возвращает результат reference_->load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 898–900

```
899 Возвращает reference_->load(std::memory_order_relaxed)
```

<a id="sym-1992636"></a>

## base::PersistentSampleMap::PersistentSampleMap

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_sample_map.h, строка 35 · prototype

```
base::PersistentSampleMap::PersistentSampleMap(uint64_t id,PersistentHistogramAllocator * allocator,Metadata * meta)
```

Комментарий исходника

```
Constructs a persistent sample map using a PersistentHistogramAllocator
as the data source for persistent records.
```

<a id="sym-1992637"></a>

## base::PersistentSampleMap::PersistentSampleMap

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_sample_map.h, строка 39 · prototype

```
base::PersistentSampleMap::PersistentSampleMap(const PersistentSampleMap &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992638"></a>

## base::PersistentSampleMap::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_sample_map.h, строка 40 · prototype

```
PersistentSampleMap & base::PersistentSampleMap::operator =(const PersistentSampleMap &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992639"></a>

## base::PersistentSampleMap::Accumulate

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_sample_map.h, строка 45 · prototype

```
void base::PersistentSampleMap::Accumulate(HistogramBase::Sample value,HistogramBase::Count count)
```

Комментарий исходника

```
HistogramSamples:
```

<a id="sym-1992640"></a>

## base::PersistentSampleMap::GetCount

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_sample_map.h, строка 47 · prototype

```
HistogramBase::Count base::PersistentSampleMap::GetCount(HistogramBase::Sample value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992641"></a>

## base::PersistentSampleMap::TotalCount

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_sample_map.h, строка 48 · prototype

```
HistogramBase::Count base::PersistentSampleMap::TotalCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992642"></a>

## base::PersistentSampleMap::Iterator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_sample_map.h, строка 49 · prototype

```
std::unique_ptr<SampleCountIterator> base::PersistentSampleMap::Iterator() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992643"></a>

## base::PersistentSampleMap::GetNextPersistentRecord

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_sample_map.h, строка 54 · prototype

```
PersistentMemoryAllocator::Reference base::PersistentSampleMap::GetNextPersistentRecord(PersistentMemoryAllocator::Iterator & iterator,uint64_t * sample_map_id)
```

Комментарий исходника

```
Uses a persistent-memory |iterator| to locate and return information about
the next record holding information for a PersistentSampleMap. The record
could be for any Map so return the |sample_map_id| as well.
```

<a id="sym-1992644"></a>

## base::PersistentSampleMap::CreatePersistentRecord

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_sample_map.h, строка 60 · prototype

```
PersistentMemoryAllocator::Reference base::PersistentSampleMap::CreatePersistentRecord(PersistentMemoryAllocator * allocator,uint64_t sample_map_id,HistogramBase::Sample value)
```

Комментарий исходника

```
Creates a new record in an |allocator| storing count information for a
specific sample |value| of a histogram with the given |sample_map_id|.
```

<a id="sym-1992645"></a>

## base::PersistentSampleMap::AddSubtractImpl

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_sample_map.h, строка 67 · prototype

```
bool base::PersistentSampleMap::AddSubtractImpl(SampleCountIterator * iter,Operator op)
```

Комментарий исходника

```
Performs arithemetic. |op| is ADD or SUBTRACT.
```

<a id="sym-1992646"></a>

## base::PersistentSampleMap::GetSampleCountStorage

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_sample_map.h, строка 71 · prototype

```
HistogramBase::Count * base::PersistentSampleMap::GetSampleCountStorage(HistogramBase::Sample value)
```

Комментарий исходника

```
Gets a pointer to a "count" corresponding to a given |value|. Returns NULL
if sample does not exist.
```

<a id="sym-1992647"></a>

## base::PersistentSampleMap::GetOrCreateSampleCountStorage

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_sample_map.h, строка 75 · prototype

```
HistogramBase::Count * base::PersistentSampleMap::GetOrCreateSampleCountStorage(HistogramBase::Sample value)
```

Комментарий исходника

```
Gets a pointer to a "count" corresponding to a given |value|, creating
the sample (initialized to zero) if it does not already exists.
```

<a id="sym-1992648"></a>

## base::PersistentSampleMap::GetRecords

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_sample_map.h, строка 81 · prototype

```
PersistentSampleMapRecords * base::PersistentSampleMap::GetRecords()
```

Комментарий исходника

```
Gets the object that manages persistent records. This returns the
|records_| member after first initializing it if necessary.
```

<a id="sym-1992649"></a>

## base::PersistentSampleMap::ImportSamples

Source/ThirdParty/WebRTC/5414/Include/base/metrics/persistent_sample_map.h, строка 90 · prototype

```
HistogramBase::Count * base::PersistentSampleMap::ImportSamples(HistogramBase::Sample until_value,bool import_everything)
```

Комментарий исходника

```
Imports samples from persistent memory by iterating over all sample
records found therein, adding them to the sample_counts_ map. If a
count for the sample |until_value| is found, stop the import and return
a pointer to that counter. If that value is not found, null will be
returned after all currently available samples have been loaded. Pass
true for |import_everything| to force the importing of all available
samples even if a match is found.
```

<a id="sym-1992650"></a>

## base::RangesManager::RangesManager

Source/ThirdParty/WebRTC/5414/Include/base/metrics/ranges_manager.h, строка 22 · prototype

```
base::RangesManager::RangesManager()
```

Вхождение вызова · строки 22–22

```
22 В теле другой функции вызывается RangesManager(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1992651"></a>

## base::RangesManager::RangesManager

Source/ThirdParty/WebRTC/5414/Include/base/metrics/ranges_manager.h, строка 24 · prototype

```
base::RangesManager::RangesManager(const RangesManager &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992652"></a>

## base::RangesManager::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/ranges_manager.h, строка 25 · prototype

```
RangesManager & base::RangesManager::operator =(const RangesManager &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992653"></a>

## base::RangesManager::~RangesManager

Source/ThirdParty/WebRTC/5414/Include/base/metrics/ranges_manager.h, строка 27 · prototype

```
base::RangesManager::~RangesManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992654"></a>

## base::RangesManager::RegisterOrDeleteDuplicateRanges

Source/ThirdParty/WebRTC/5414/Include/base/metrics/ranges_manager.h, строка 34 · prototype

```
const BucketRanges * base::RangesManager::RegisterOrDeleteDuplicateRanges(const BucketRanges * ranges)
```

Комментарий исходника

```
Registers a BucketRanges. If an equivalent BucketRanges is already
registered, then the argument |ranges| will be deleted. The returned value
is always the registered BucketRanges (either the argument, or the
pre-existing one). Registering a BucketRanges passes the ownership, and
will be released when the RangesManager is released.
```

<a id="sym-1992655"></a>

## base::RangesManager::GetBucketRanges

Source/ThirdParty/WebRTC/5414/Include/base/metrics/ranges_manager.h, строка 39 · prototype

```
std::vector<const BucketRanges * > base::RangesManager::GetBucketRanges()
```

Комментарий исходника

```
Gets all registered BucketRanges. The order of returned BucketRanges is not
guaranteed.
```

<a id="sym-1992656"></a>

## base::RangesManager::DoNotReleaseRangesOnDestroyForTesting

Source/ThirdParty/WebRTC/5414/Include/base/metrics/ranges_manager.h, строка 46 · prototype

```
void base::RangesManager::DoNotReleaseRangesOnDestroyForTesting()
```

Комментарий исходника

```
Some tests may instantiate temporary StatisticsRecorders, each having their
own RangesManager. During the tests, ranges may get registered with a
recorder that later gets released, which would release the ranges as well.
Calling this method prevents this, as the tests may not expect them to be
deleted.
```

<a id="sym-1992657"></a>

## base::RangesManager::ReleaseBucketRanges

Source/ThirdParty/WebRTC/5414/Include/base/metrics/ranges_manager.h, строка 51 · prototype

```
void base::RangesManager::ReleaseBucketRanges()
```

Комментарий исходника

```
Removes all registered BucketRanges and destroys them. This is called in
the destructor.
```

<a id="sym-1992658"></a>

## base::RangesManager::BucketRangesHash::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/metrics/ranges_manager.h, строка 55 · prototype

```
size_t base::RangesManager::BucketRangesHash::operator ()(const BucketRanges * a) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992659"></a>

## base::RangesManager::BucketRangesEqual::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/metrics/ranges_manager.h, строка 60 · prototype

```
bool base::RangesManager::BucketRangesEqual::operator ()(const BucketRanges * a,const BucketRanges * b) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992660"></a>

## base::RecordHistogramChecker::~RecordHistogramChecker

Source/ThirdParty/WebRTC/5414/Include/base/metrics/record_histogram_checker.h, строка 18 · prototype

```
base::RecordHistogramChecker::~RecordHistogramChecker()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1992661"></a>

## base::RecordHistogramChecker::ShouldRecord

Source/ThirdParty/WebRTC/5414/Include/base/metrics/record_histogram_checker.h, строка 23 · prototype

```
bool base::RecordHistogramChecker::ShouldRecord(uint32_t histogram_hash) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992662"></a>

## base::SampleMap::SampleMap

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_map.h, строка 27 · prototype

```
base::SampleMap::SampleMap()
```

Вхождение вызова · строки 27–27

```
27 В теле другой функции вызывается SampleMap(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1992663"></a>

## base::SampleMap::SampleMap

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_map.h, строка 28 · prototype

```
base::SampleMap::SampleMap(uint64_t id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992664"></a>

## base::SampleMap::SampleMap

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_map.h, строка 30 · prototype

```
base::SampleMap::SampleMap(const SampleMap &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992665"></a>

## base::SampleMap::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_map.h, строка 31 · prototype

```
SampleMap & base::SampleMap::operator =(const SampleMap &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992666"></a>

## base::SampleMap::Accumulate

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_map.h, строка 36 · prototype

```
void base::SampleMap::Accumulate(HistogramBase::Sample value,HistogramBase::Count count)
```

Комментарий исходника

```
HistogramSamples:
```

<a id="sym-1992667"></a>

## base::SampleMap::GetCount

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_map.h, строка 38 · prototype

```
HistogramBase::Count base::SampleMap::GetCount(HistogramBase::Sample value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992668"></a>

## base::SampleMap::TotalCount

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_map.h, строка 39 · prototype

```
HistogramBase::Count base::SampleMap::TotalCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992669"></a>

## base::SampleMap::Iterator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_map.h, строка 40 · prototype

```
std::unique_ptr<SampleCountIterator> base::SampleMap::Iterator() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992670"></a>

## base::SampleMap::AddSubtractImpl

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_map.h, строка 44 · prototype

```
bool base::SampleMap::AddSubtractImpl(SampleCountIterator * iter,Operator op)
```

Комментарий исходника

```
Performs arithemetic. |op| is ADD or SUBTRACT.
```

<a id="sym-1992671"></a>

## base::SampleVectorBase::SampleVectorBase

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 34 · prototype

```
base::SampleVectorBase::SampleVectorBase(const SampleVectorBase &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992672"></a>

## base::SampleVectorBase::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 35 · prototype

```
SampleVectorBase & base::SampleVectorBase::operator =(const SampleVectorBase &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992673"></a>

## base::SampleVectorBase::Accumulate

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 39 · prototype

```
void base::SampleVectorBase::Accumulate(HistogramBase::Sample value,HistogramBase::Count count)
```

Комментарий исходника

```
HistogramSamples:
```

<a id="sym-1992674"></a>

## base::SampleVectorBase::GetCount

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 41 · prototype

```
HistogramBase::Count base::SampleVectorBase::GetCount(HistogramBase::Sample value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992675"></a>

## base::SampleVectorBase::TotalCount

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 42 · prototype

```
HistogramBase::Count base::SampleVectorBase::TotalCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992676"></a>

## base::SampleVectorBase::Iterator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 43 · prototype

```
std::unique_ptr<SampleCountIterator> base::SampleVectorBase::Iterator() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992677"></a>

## base::SampleVectorBase::GetCountAtIndex

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 46 · prototype

```
HistogramBase::Count base::SampleVectorBase::GetCountAtIndex(size_t bucket_index) const
```

Комментарий исходника

```
Get count of a specific bucket.
```

<a id="sym-1992678"></a>

## base::SampleVectorBase::bucket_ranges

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 49 · function

```
const BucketRanges * base::SampleVectorBase::bucket_ranges() const
```

AST · строки 49–49

```
49 Возвращает bucket_ranges_
```

<a id="sym-1992679"></a>

## base::SampleVectorBase::SampleVectorBase

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 52 · prototype

```
base::SampleVectorBase::SampleVectorBase(uint64_t id,Metadata * meta,const BucketRanges * bucket_ranges)
```

Вхождение вызова · строки 52–54

```
52 В теле другой функции вызывается SampleVectorBase(uint64_t id, Metadata* meta, const BucketRanges* bucket_ranges). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1992680"></a>

## base::SampleVectorBase::SampleVectorBase

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 55 · prototype

```
base::SampleVectorBase::SampleVectorBase(uint64_t id,std::unique_ptr<Metadata> meta,const BucketRanges * bucket_ranges)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992681"></a>

## base::SampleVectorBase::AddSubtractImpl

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 59 · prototype

```
bool base::SampleVectorBase::AddSubtractImpl(SampleCountIterator * iter,HistogramSamples::Operator op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992682"></a>

## base::SampleVectorBase::GetBucketIndex

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 63 · prototype

```
size_t base::SampleVectorBase::GetBucketIndex(HistogramBase::Sample value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992683"></a>

## base::SampleVectorBase::MoveSingleSampleToCounts

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 66 · prototype

```
void base::SampleVectorBase::MoveSingleSampleToCounts()
```

Комментарий исходника

```
Moves the single-sample value to a mounted "counts" array.
```

<a id="sym-1992684"></a>

## base::SampleVectorBase::MountCountsStorageAndMoveSingleSample

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 70 · prototype

```
void base::SampleVectorBase::MountCountsStorageAndMoveSingleSample()
```

Комментарий исходника

```
Mounts (creating if necessary) an array of "counts" for multi-value
storage.
```

<a id="sym-1992685"></a>

## base::SampleVectorBase::MountExistingCountsStorage

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 75 · prototype

```
bool base::SampleVectorBase::MountExistingCountsStorage() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992686"></a>

## base::SampleVectorBase::CreateCountsStorageWhileLocked

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 80 · prototype

```
HistogramBase::Count * base::SampleVectorBase::CreateCountsStorageWhileLocked()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992687"></a>

## base::SampleVectorBase::counts

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 82 · function

```
HistogramBase::AtomicCount * base::SampleVectorBase::counts()
```

Возвращает результат counts_.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–84

```
83 Возвращает counts_.load(std::memory_order_acquire)
```

<a id="sym-1992688"></a>

## base::SampleVectorBase::counts

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 86 · function

```
const HistogramBase::AtomicCount * base::SampleVectorBase::counts() const
```

Возвращает результат counts_.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–88

```
87 Возвращает counts_.load(std::memory_order_acquire)
```

<a id="sym-1992689"></a>

## base::SampleVectorBase::set_counts

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 90 · function

```
void base::SampleVectorBase::set_counts(HistogramBase::AtomicCount * counts) const
```

Передаёт управление counts_.store с аргументами counts, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 90–92

```
91 Вызывает counts_.store(counts, std::memory_order_release)
```

<a id="sym-1992690"></a>

## base::SampleVectorBase::counts_size

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 94 · function

```
size_t base::SampleVectorBase::counts_size() const
```

Возвращает результат bucket_ranges_->bucket_count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает bucket_ranges_->bucket_count()
```

<a id="sym-1992691"></a>

## base::SampleVectorBase::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 98 · prototype

```
base::SampleVectorBase::FRIEND_TEST_ALL_PREFIXES(HistogramTest,CorruptSampleCounts)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992692"></a>

## base::SampleVectorBase::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 99 · prototype

```
base::SampleVectorBase::FRIEND_TEST_ALL_PREFIXES(SharedHistogramTest,CorruptSampleCounts)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992693"></a>

## base::SampleVector::SampleVector

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 121 · prototype

```
base::SampleVector::SampleVector(const BucketRanges * bucket_ranges)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992694"></a>

## base::SampleVector::SampleVector

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 122 · prototype

```
base::SampleVector::SampleVector(uint64_t id,const BucketRanges * bucket_ranges)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992695"></a>

## base::SampleVector::SampleVector

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 123 · prototype

```
base::SampleVector::SampleVector(const SampleVector &)
```

Явное объявление · строки 123–123

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992696"></a>

## base::SampleVector::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 124 · prototype

```
SampleVector & base::SampleVector::operator =(const SampleVector &)
```

Явное объявление · строки 124–124

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992697"></a>

## base::SampleVector::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 128 · prototype

```
base::SampleVector::FRIEND_TEST_ALL_PREFIXES(SampleVectorTest,GetPeakBucketSize)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992698"></a>

## base::SampleVector::GetAsciiBody

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 131 · prototype

```
std::string base::SampleVector::GetAsciiBody() const
```

Комментарий исходника

```
HistogramSamples:
```

<a id="sym-1992699"></a>

## base::SampleVector::GetAsciiHeader

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 132 · prototype

```
std::string base::SampleVector::GetAsciiHeader(StringPiece histogram_name,int32_t flags) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992700"></a>

## base::SampleVector::MountExistingCountsStorage

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 136 · prototype

```
bool base::SampleVector::MountExistingCountsStorage() const
```

Комментарий исходника

```
SampleVectorBase:
```

<a id="sym-1992701"></a>

## base::SampleVector::CreateCountsStorageWhileLocked

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 137 · prototype

```
HistogramBase::Count * base::SampleVector::CreateCountsStorageWhileLocked()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992702"></a>

## base::SampleVector::WriteAsciiBucketContext

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 141 · prototype

```
void base::SampleVector::WriteAsciiBucketContext(int64_t past,HistogramBase::Count current,int64_t remaining,uint32_t current_bucket_index,std::string * output) const
```

Комментарий исходника

```
Writes cumulative percentage information based on the number
of past, current, and remaining bucket samples.
```

<a id="sym-1992703"></a>

## base::SampleVector::GetPeakBucketSize

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 148 · prototype

```
double base::SampleVector::GetPeakBucketSize() const
```

Комментарий исходника

```
Finds out how large (graphically) the largest bucket will appear to be.
```

<a id="sym-1992704"></a>

## base::SampleVector::bucket_count

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 150 · function

```
size_t base::SampleVector::bucket_count() const
```

AST · строки 150–150

```
150 Возвращает bucket_ranges()->bucket_count()
```

<a id="sym-1992705"></a>

## base::PersistentSampleVector::PersistentSampleVector

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 159 · prototype

```
base::PersistentSampleVector::PersistentSampleVector(uint64_t id,const BucketRanges * bucket_ranges,Metadata * meta,const DelayedPersistentAllocation & counts)
```

Вхождение вызова · строки 159–162

```
159 В теле другой функции вызывается PersistentSampleVector(uint64_t id, const BucketRanges* bucket_ranges, Metadata* meta, const DelayedPersistentAllocation& counts). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1992706"></a>

## base::PersistentSampleVector::PersistentSampleVector

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 163 · prototype

```
base::PersistentSampleVector::PersistentSampleVector(const PersistentSampleVector &)
```

Явное объявление · строки 163–163

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992707"></a>

## base::PersistentSampleVector::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 164 · prototype

```
PersistentSampleVector & base::PersistentSampleVector::operator =(const PersistentSampleVector &)
```

Явное объявление · строки 164–164

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992708"></a>

## base::PersistentSampleVector::MountExistingCountsStorage

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 169 · prototype

```
bool base::PersistentSampleVector::MountExistingCountsStorage() const
```

Комментарий исходника

```
SampleVectorBase:
```

<a id="sym-1992709"></a>

## base::PersistentSampleVector::CreateCountsStorageWhileLocked

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 170 · prototype

```
HistogramBase::Count * base::PersistentSampleVector::CreateCountsStorageWhileLocked()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992710"></a>

## base::SampleVectorIterator::SampleVectorIterator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 180 · prototype

```
base::SampleVectorIterator::SampleVectorIterator(const std::vector<HistogramBase::AtomicCount> * counts,const BucketRanges * bucket_ranges)
```

Вхождение вызова · строки 180–181

```
180 В теле другой функции вызывается SampleVectorIterator(const std::vector<HistogramBase::AtomicCount>* counts, const BucketRanges* bucket_ranges). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1992711"></a>

## base::SampleVectorIterator::SampleVectorIterator

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 182 · prototype

```
base::SampleVectorIterator::SampleVectorIterator(const HistogramBase::AtomicCount * counts,size_t counts_size,const BucketRanges * bucket_ranges)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992712"></a>

## base::SampleVectorIterator::Done

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 188 · prototype

```
bool base::SampleVectorIterator::Done() const
```

Комментарий исходника

```
SampleCountIterator implementation:
```

<a id="sym-1992713"></a>

## base::SampleVectorIterator::Next

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 189 · prototype

```
void base::SampleVectorIterator::Next()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992714"></a>

## base::SampleVectorIterator::Get

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 190 · prototype

```
void base::SampleVectorIterator::Get(HistogramBase::Sample * min,int64_t * max,HistogramBase::Count * count) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992715"></a>

## base::SampleVectorIterator::GetBucketIndex

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 195 · prototype

```
bool base::SampleVectorIterator::GetBucketIndex(size_t * index) const
```

Комментарий исходника

```
SampleVector uses predefined buckets, so iterator can return bucket index.
```

<a id="sym-1992716"></a>

## base::SampleVectorIterator::SkipEmptyBuckets

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sample_vector.h, строка 198 · prototype

```
void base::SampleVectorIterator::SkipEmptyBuckets()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992717"></a>

## base::SingleSampleMetric::~SingleSampleMetric

Source/ThirdParty/WebRTC/5414/Include/base/metrics/single_sample_metrics.h, строка 21 · prototype

```
base::SingleSampleMetric::~SingleSampleMetric()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1992718"></a>

## base::SingleSampleMetric::SetSample

Source/ThirdParty/WebRTC/5414/Include/base/metrics/single_sample_metrics.h, строка 23 · prototype

```
void base::SingleSampleMetric::SetSample(HistogramBase::Sample sample)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992719"></a>

## base::SingleSampleMetricsFactory::~SingleSampleMetricsFactory

Source/ThirdParty/WebRTC/5414/Include/base/metrics/single_sample_metrics.h, строка 38 · prototype

```
base::SingleSampleMetricsFactory::~SingleSampleMetricsFactory()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1992720"></a>

## base::SingleSampleMetricsFactory::Get

Source/ThirdParty/WebRTC/5414/Include/base/metrics/single_sample_metrics.h, строка 43 · prototype

```
SingleSampleMetricsFactory * base::SingleSampleMetricsFactory::Get()
```

Комментарий исходника

```
Returns the factory provided by SetFactory(), or if no factory has been set
a default factory will be provided (future calls to SetFactory() will fail
if the default factory is ever vended).
```

<a id="sym-1992721"></a>

## base::SingleSampleMetricsFactory::SetFactory

Source/ThirdParty/WebRTC/5414/Include/base/metrics/single_sample_metrics.h, строка 44 · prototype

```
void base::SingleSampleMetricsFactory::SetFactory(std::unique_ptr<SingleSampleMetricsFactory> factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992722"></a>

## base::SingleSampleMetricsFactory::DeleteFactoryForTesting

Source/ThirdParty/WebRTC/5414/Include/base/metrics/single_sample_metrics.h, строка 48 · prototype

```
void base::SingleSampleMetricsFactory::DeleteFactoryForTesting()
```

Комментарий исходника

```
The factory normally persists until process shutdown, but in testing we
should avoid leaking it since it sets a global.
```

<a id="sym-1992723"></a>

## base::SingleSampleMetricsFactory::CreateCustomCountsMetric

Source/ThirdParty/WebRTC/5414/Include/base/metrics/single_sample_metrics.h, строка 54 · prototype

```
std::unique_ptr<SingleSampleMetric> base::SingleSampleMetricsFactory::CreateCustomCountsMetric(const std::string & histogram_name,HistogramBase::Sample min,HistogramBase::Sample max,uint32_t bucket_count)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992724"></a>

## base::DefaultSingleSampleMetricsFactory::DefaultSingleSampleMetricsFactory

Source/ThirdParty/WebRTC/5414/Include/base/metrics/single_sample_metrics.h, строка 67 · prototype

```
base::DefaultSingleSampleMetricsFactory::DefaultSingleSampleMetricsFactory()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1992725"></a>

## base::DefaultSingleSampleMetricsFactory::DefaultSingleSampleMetricsFactory

Source/ThirdParty/WebRTC/5414/Include/base/metrics/single_sample_metrics.h, строка 68 · prototype

```
base::DefaultSingleSampleMetricsFactory::DefaultSingleSampleMetricsFactory(const DefaultSingleSampleMetricsFactory &)
```

Явное объявление · строки 68–68

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992726"></a>

## base::DefaultSingleSampleMetricsFactory::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/single_sample_metrics.h, строка 70 · prototype

```
DefaultSingleSampleMetricsFactory & base::DefaultSingleSampleMetricsFactory::operator =(const DefaultSingleSampleMetricsFactory &)
```

Явное объявление · строки 70–70

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992727"></a>

## base::DefaultSingleSampleMetricsFactory::~DefaultSingleSampleMetricsFactory

Source/ThirdParty/WebRTC/5414/Include/base/metrics/single_sample_metrics.h, строка 72 · prototype

```
base::DefaultSingleSampleMetricsFactory::~DefaultSingleSampleMetricsFactory()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1992728"></a>

## base::DefaultSingleSampleMetricsFactory::CreateCustomCountsMetric

Source/ThirdParty/WebRTC/5414/Include/base/metrics/single_sample_metrics.h, строка 75 · prototype

```
std::unique_ptr<SingleSampleMetric> base::DefaultSingleSampleMetricsFactory::CreateCustomCountsMetric(const std::string & histogram_name,HistogramBase::Sample min,HistogramBase::Sample max,uint32_t bucket_count)
```

Комментарий исходника

```
SingleSampleMetricsFactory:
```

<a id="sym-1992729"></a>

## base::DefaultSingleSampleMetric::DefaultSingleSampleMetric

Source/ThirdParty/WebRTC/5414/Include/base/metrics/single_sample_metrics.h, строка 84 · prototype

```
base::DefaultSingleSampleMetric::DefaultSingleSampleMetric(const std::string & histogram_name,HistogramBase::Sample min,HistogramBase::Sample max,uint32_t bucket_count,int32_t flags)
```

Вхождение вызова · строки 84–88

```
84 В теле другой функции вызывается DefaultSingleSampleMetric(const std::string& histogram_name, HistogramBase::Sample min, HistogramBase::Sample max, uint32_t bucket_count, int32_t flags). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1992730"></a>

## base::DefaultSingleSampleMetric::DefaultSingleSampleMetric

Source/ThirdParty/WebRTC/5414/Include/base/metrics/single_sample_metrics.h, строка 90 · prototype

```
base::DefaultSingleSampleMetric::DefaultSingleSampleMetric(const DefaultSingleSampleMetric &)
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992731"></a>

## base::DefaultSingleSampleMetric::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/single_sample_metrics.h, строка 91 · prototype

```
DefaultSingleSampleMetric & base::DefaultSingleSampleMetric::operator =(const DefaultSingleSampleMetric &)
```

Явное объявление · строки 91–91

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992732"></a>

## base::DefaultSingleSampleMetric::SetSample

Source/ThirdParty/WebRTC/5414/Include/base/metrics/single_sample_metrics.h, строка 97 · prototype

```
void base::DefaultSingleSampleMetric::SetSample(HistogramBase::Sample sample)
```

Комментарий исходника

```
SingleSampleMetric:
```

<a id="sym-1992733"></a>

## base::SparseHistogram::FactoryGet

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sparse_histogram.h, строка 32 · prototype

```
HistogramBase * base::SparseHistogram::FactoryGet(const std::string & name,int32_t flags)
```

Комментарий исходника

```
If there's one with same name, return the existing one. If not, create a
new one.
```

<a id="sym-1992734"></a>

## base::SparseHistogram::PersistentCreate

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sparse_histogram.h, строка 36 · prototype

```
std::unique_ptr<HistogramBase> base::SparseHistogram::PersistentCreate(PersistentHistogramAllocator * allocator,const char * name,HistogramSamples::Metadata * meta,HistogramSamples::Metadata * logged_meta)
```

Комментарий исходника

```
Create a histogram using data in persistent storage. The allocator must
live longer than the created sparse histogram.
```

<a id="sym-1992735"></a>

## base::SparseHistogram::SparseHistogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sparse_histogram.h, строка 42 · prototype

```
base::SparseHistogram::SparseHistogram(const SparseHistogram &)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992736"></a>

## base::SparseHistogram::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sparse_histogram.h, строка 43 · prototype

```
SparseHistogram & base::SparseHistogram::operator =(const SparseHistogram &)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992737"></a>

## base::SparseHistogram::name_hash

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sparse_histogram.h, строка 48 · prototype

```
uint64_t base::SparseHistogram::name_hash() const
```

Комментарий исходника

```
HistogramBase implementation:
```

<a id="sym-1992738"></a>

## base::SparseHistogram::GetHistogramType

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sparse_histogram.h, строка 49 · prototype

```
HistogramType base::SparseHistogram::GetHistogramType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992739"></a>

## base::SparseHistogram::HasConstructionArguments

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sparse_histogram.h, строка 50 · prototype

```
bool base::SparseHistogram::HasConstructionArguments(Sample expected_minimum,Sample expected_maximum,size_t expected_bucket_count) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992740"></a>

## base::SparseHistogram::Add

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sparse_histogram.h, строка 53 · prototype

```
void base::SparseHistogram::Add(Sample value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992741"></a>

## base::SparseHistogram::AddCount

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sparse_histogram.h, строка 54 · prototype

```
void base::SparseHistogram::AddCount(Sample value,int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992742"></a>

## base::SparseHistogram::AddSamples

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sparse_histogram.h, строка 55 · prototype

```
void base::SparseHistogram::AddSamples(const HistogramSamples & samples)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992743"></a>

## base::SparseHistogram::AddSamplesFromPickle

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sparse_histogram.h, строка 56 · prototype

```
bool base::SparseHistogram::AddSamplesFromPickle(base::PickleIterator * iter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992744"></a>

## base::SparseHistogram::SnapshotSamples

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sparse_histogram.h, строка 57 · prototype

```
std::unique_ptr<HistogramSamples> base::SparseHistogram::SnapshotSamples() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992745"></a>

## base::SparseHistogram::SnapshotDelta

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sparse_histogram.h, строка 58 · prototype

```
std::unique_ptr<HistogramSamples> base::SparseHistogram::SnapshotDelta()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992746"></a>

## base::SparseHistogram::SnapshotFinalDelta

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sparse_histogram.h, строка 59 · prototype

```
std::unique_ptr<HistogramSamples> base::SparseHistogram::SnapshotFinalDelta() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992747"></a>

## base::SparseHistogram::ToGraphDict

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sparse_histogram.h, строка 60 · prototype

```
base::Value::Dict base::SparseHistogram::ToGraphDict() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1992748"></a>

## base::SparseHistogram::SerializeInfoImpl

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sparse_histogram.h, строка 64 · prototype

```
void base::SparseHistogram::SerializeInfoImpl(base::Pickle * pickle) const
```

Комментарий исходника

```
HistogramBase implementation:
```

<a id="sym-1992749"></a>

## base::SparseHistogram::SparseHistogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sparse_histogram.h, строка 68 · prototype

```
base::SparseHistogram::SparseHistogram(const char * name)
```

Комментарий исходника

```
Clients should always use FactoryGet to create SparseHistogram.
```

<a id="sym-1992750"></a>

## base::SparseHistogram::SparseHistogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sparse_histogram.h, строка 70 · prototype

```
base::SparseHistogram::SparseHistogram(PersistentHistogramAllocator * allocator,const char * name,HistogramSamples::Metadata * meta,HistogramSamples::Metadata * logged_meta)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992751"></a>

## base::SparseHistogram::DeserializeInfoImpl

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sparse_histogram.h, строка 77 · prototype

```
HistogramBase * base::SparseHistogram::DeserializeInfoImpl(base::PickleIterator * iter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992752"></a>

## base::SparseHistogram::GetParameters

Source/ThirdParty/WebRTC/5414/Include/base/metrics/sparse_histogram.h, строка 80 · prototype

```
Value::Dict base::SparseHistogram::GetParameters() const
```

Комментарий исходника

```
Writes the type of the sparse histogram in the |params|.
```

<a id="sym-1992753"></a>

## base::StatisticsRecorder::HistogramProvider::MergeHistogramDeltas

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 60 · prototype

```
void base::StatisticsRecorder::HistogramProvider::MergeHistogramDeltas()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1992754"></a>

## base::StatisticsRecorder::ScopedHistogramSampleObserver::ScopedHistogramSampleObserver

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 81 · prototype

```
base::StatisticsRecorder::ScopedHistogramSampleObserver::ScopedHistogramSampleObserver(const std::string & histogram_name,OnSampleCallback callback)
```

Комментарий исходника

```
Constructor. Called with the desired histogram name and the callback to
be invoked when a sample is recorded.
```

<a id="sym-1992755"></a>

## base::StatisticsRecorder::ScopedHistogramSampleObserver::~ScopedHistogramSampleObserver

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 83 · prototype

```
base::StatisticsRecorder::ScopedHistogramSampleObserver::~ScopedHistogramSampleObserver()
```

Реализация для этой записи пока не установлена.

<a id="sym-1992756"></a>

## base::StatisticsRecorder::ScopedHistogramSampleObserver::RunCallback

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 89 · prototype

```
void base::StatisticsRecorder::ScopedHistogramSampleObserver::RunCallback(const char * histogram_name,uint64_t name_hash,HistogramBase::Sample sample)
```

Комментарий исходника

```
Runs the callback.
```

<a id="sym-1992757"></a>

## base::StatisticsRecorder::StatisticsRecorder

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 103 · prototype

```
base::StatisticsRecorder::StatisticsRecorder(const StatisticsRecorder &)
```

Явное объявление · строки 103–103

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992758"></a>

## base::StatisticsRecorder::operator =

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 104 · prototype

```
StatisticsRecorder & base::StatisticsRecorder::operator =(const StatisticsRecorder &)
```

Явное объявление · строки 104–104

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992759"></a>

## base::StatisticsRecorder::~StatisticsRecorder

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 115 · prototype

```
base::StatisticsRecorder::~StatisticsRecorder()
```

Комментарий исходника

```
Restores the previous global recorder.

When several temporary recorders are created using
CreateTemporaryForTesting(), these recorders must be deleted in reverse
order of creation.

This method is thread safe.

Precondition: The recorder being deleted is the current global recorder.
```

<a id="sym-1992760"></a>

## base::StatisticsRecorder::RegisterHistogramProvider

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 122 · prototype

```
void base::StatisticsRecorder::RegisterHistogramProvider(const WeakPtr<HistogramProvider> & provider)
```

Комментарий исходника

```
Registers a provider of histograms that can be called to merge those into
the global recorder. Calls to ImportProvidedHistograms() will fetch from
registered providers.

This method is thread safe.
```

<a id="sym-1992761"></a>

## base::StatisticsRecorder::RegisterOrDeleteDuplicate

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 131 · prototype

```
HistogramBase * base::StatisticsRecorder::RegisterOrDeleteDuplicate(HistogramBase * histogram)
```

Комментарий исходника

```
Registers or adds a new histogram to the collection of statistics. If an
identically named histogram is already registered, then the argument
|histogram| will be deleted. The returned value is always the registered
histogram (either the argument, or the pre-existing registered histogram).

This method is thread safe.
```

<a id="sym-1992762"></a>

## base::StatisticsRecorder::RegisterOrDeleteDuplicateRanges

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 139 · prototype

```
const BucketRanges * base::StatisticsRecorder::RegisterOrDeleteDuplicateRanges(const BucketRanges * ranges)
```

Комментарий исходника

```
Registers or adds a new BucketRanges. If an equivalent BucketRanges is
already registered, then the argument |ranges| will be deleted. The
returned value is always the registered BucketRanges (either the argument,
or the pre-existing one).

This method is thread safe.
```

<a id="sym-1992763"></a>

## base::StatisticsRecorder::WriteGraph

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 147 · prototype

```
void base::StatisticsRecorder::WriteGraph(const std::string & query,std::string * output)
```

Комментарий исходника

```
A method for appending histogram data to a string. Only histograms which
have |query| as a substring are written to |output| (an empty string will
process all registered histograms).

This method is thread safe.
```

<a id="sym-1992764"></a>

## base::StatisticsRecorder::ToJSON

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 153 · prototype

```
std::string base::StatisticsRecorder::ToJSON(JSONVerbosityLevel verbosity_level)
```

Комментарий исходника

```
Returns the histograms with |verbosity_level| as the serialization
verbosity.

This method is thread safe.
```

<a id="sym-1992765"></a>

## base::StatisticsRecorder::GetHistograms

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 162 · prototype

```
Histograms base::StatisticsRecorder::GetHistograms()
```

Комментарий исходника

```
Gets existing histograms.

The order of returned histograms is not guaranteed.

Ownership of the individual histograms remains with the StatisticsRecorder.

This method is thread safe.
```

<a id="sym-1992766"></a>

## base::StatisticsRecorder::GetBucketRanges

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 168 · prototype

```
std::vector<const BucketRanges * > base::StatisticsRecorder::GetBucketRanges()
```

Комментарий исходника

```
Gets BucketRanges used by all histograms registered. The order of returned
BucketRanges is not guaranteed.

This method is thread safe.
```

<a id="sym-1992767"></a>

## base::StatisticsRecorder::FindHistogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 174 · prototype

```
HistogramBase * base::StatisticsRecorder::FindHistogram(base::StringPiece name)
```

Комментарий исходника

```
Finds a histogram by name. Matches the exact name. Returns a null pointer
if a matching histogram is not found.

This method is thread safe.
```

<a id="sym-1992768"></a>

## base::StatisticsRecorder::ImportProvidedHistograms

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 179 · prototype

```
void base::StatisticsRecorder::ImportProvidedHistograms()
```

Комментарий исходника

```
Imports histograms from providers.

This method must be called on the UI thread.
```

<a id="sym-1992769"></a>

## base::StatisticsRecorder::PrepareDeltas

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 187 · prototype

```
void base::StatisticsRecorder::PrepareDeltas(bool include_persistent,HistogramBase::Flags flags_to_set,HistogramBase::Flags required_flags,HistogramSnapshotManager * snapshot_manager)
```

Комментарий исходника

```
Snapshots all histograms via |snapshot_manager|. |include_persistent|
determines whether histograms held in persistent storage are
snapshotted. |flags_to_set| is used to set flags for each histogram.
|required_flags| is used to select which histograms to record. Only
histograms with all required flags are selected. If all histograms should
be recorded, use |Histogram::kNoFlags| as the required flag.
```

<a id="sym-1992770"></a>

## base::StatisticsRecorder::FindAndRunHistogramCallbacks

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 196 · prototype

```
void base::StatisticsRecorder::FindAndRunHistogramCallbacks(base::PassKey<HistogramBase>,const char * histogram_name,uint64_t name_hash,HistogramBase::Sample sample)
```

Комментарий исходника

```
Retrieves and runs the list of callbacks for the histogram referred to by
|histogram_name|, if any.

This method is thread safe.
```

<a id="sym-1992771"></a>

## base::StatisticsRecorder::GetHistogramCount

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 204 · prototype

```
size_t base::StatisticsRecorder::GetHistogramCount()
```

Комментарий исходника

```
Returns the number of known histograms.

This method is thread safe.
```

<a id="sym-1992772"></a>

## base::StatisticsRecorder::InitLogOnShutdown

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 212 · prototype

```
void base::StatisticsRecorder::InitLogOnShutdown()
```

Комментарий исходника

```
Initializes logging histograms with --v=1. Safe to call multiple times.
Is called from ctor but for browser it seems that it is more useful to
start logging after statistics recorder, so we need to init log-on-shutdown
later.

This method is thread safe.
```

<a id="sym-1992773"></a>

## base::StatisticsRecorder::ForgetHistogramForTesting

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 219 · prototype

```
void base::StatisticsRecorder::ForgetHistogramForTesting(base::StringPiece name)
```

Комментарий исходника

```
Removes a histogram from the internal set of known ones. This can be
necessary during testing persistent histograms where the underlying
memory is being released.

This method is thread safe.
```

<a id="sym-1992774"></a>

## base::StatisticsRecorder::CreateTemporaryForTesting

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 230 · prototype

```
std::unique_ptr<StatisticsRecorder> base::StatisticsRecorder::CreateTemporaryForTesting()
```

Комментарий исходника

```
Creates a temporary StatisticsRecorder object for testing purposes. All new
histograms will be registered in it until it is destructed or pushed aside
for the lifetime of yet another StatisticsRecorder object. The destruction
of the returned object will re-activate the previous one.
StatisticsRecorder objects must be deleted in the opposite order to which
they're created.

This method is thread safe.
```

<a id="sym-1992775"></a>

## base::StatisticsRecorder::SetRecordChecker

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 237 · prototype

```
void base::StatisticsRecorder::SetRecordChecker(std::unique_ptr<RecordHistogramChecker> record_checker)
```

Комментарий исходника

```
Sets the record checker for determining if a histogram should be recorded.
Record checker doesn't affect any already recorded histograms, so this
method must be called very early, before any threads have started.
Record checker methods can be called on any thread, so they shouldn't
mutate any state.
```

<a id="sym-1992776"></a>

## base::StatisticsRecorder::ShouldRecordHistogram

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 246 · prototype

```
bool base::StatisticsRecorder::ShouldRecordHistogram(uint32_t histogram_hash)
```

Комментарий исходника

```
Checks if the given histogram should be recorded based on the
ShouldRecord() method of the record checker. If the record checker is not
set, returns true.
|histogram_hash| corresponds to the result of HashMetricNameAs32Bits().

This method is thread safe.
```

<a id="sym-1992777"></a>

## base::StatisticsRecorder::Sort

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 249 · prototype

```
Histograms base::StatisticsRecorder::Sort(Histograms histograms)
```

Комментарий исходника

```
Sorts histograms by name.
```

<a id="sym-1992778"></a>

## base::StatisticsRecorder::WithName

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 253 · prototype

```
Histograms base::StatisticsRecorder::WithName(Histograms histograms,const std::string & query)
```

Комментарий исходника

```
Filters histograms by name. Only histograms which have |query| as a
substring in their name are kept. An empty query keeps all histograms.
```

<a id="sym-1992779"></a>

## base::StatisticsRecorder::NonPersistent

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 256 · prototype

```
Histograms base::StatisticsRecorder::NonPersistent(Histograms histograms)
```

Комментарий исходника

```
Filters histograms by persistency. Only non-persistent histograms are kept.
```

<a id="sym-1992780"></a>

## base::StatisticsRecorder::SetGlobalSampleCallback

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 264 · prototype

```
void base::StatisticsRecorder::SetGlobalSampleCallback(const GlobalSampleCallback & global_sample_callback)
```

Комментарий исходника

```
Installs a global callback which will be called for every added
histogram sample. The given callback is a raw function pointer in order
to be accessed lock-free and can be called on any thread.
```

<a id="sym-1992781"></a>

## base::StatisticsRecorder::global_sample_callback

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 269 · function

```
GlobalSampleCallback base::StatisticsRecorder::global_sample_callback()
```

Возвращает результат global_sample_callback_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–271

```
270 Возвращает global_sample_callback_.load(std::memory_order_relaxed)
```

<a id="sym-1992782"></a>

## base::StatisticsRecorder::have_active_callbacks

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 276 · function

```
bool base::StatisticsRecorder::have_active_callbacks()
```

Возвращает результат have_active_callbacks_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–278

```
277 Возвращает have_active_callbacks_.load(std::memory_order_relaxed)
```

<a id="sym-1992783"></a>

## base::StatisticsRecorder::AddHistogramSampleObserver

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 286 · prototype

```
void base::StatisticsRecorder::AddHistogramSampleObserver(const std::string & histogram_name,ScopedHistogramSampleObserver * observer)
```

Комментарий исходника

```
Adds an observer to be notified when a new sample is recorded on the
histogram referred to by |histogram_name|. Can be called before or after
the histogram is created.

This method is thread safe.
```

<a id="sym-1992784"></a>

## base::StatisticsRecorder::RemoveHistogramSampleObserver

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 294 · prototype

```
void base::StatisticsRecorder::RemoveHistogramSampleObserver(const std::string & histogram_name,ScopedHistogramSampleObserver * observer)
```

Комментарий исходника

```
Clears the given |observer| set on the histogram referred to by
|histogram_name|.

This method is thread safe.
```

<a id="sym-1992785"></a>

## base::StatisticsRecorder::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 312 · prototype

```
base::StatisticsRecorder::FRIEND_TEST_ALL_PREFIXES(StatisticsRecorderTest,IterationTest)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1992786"></a>

## base::StatisticsRecorder::EnsureGlobalRecorderWhileLocked

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 316 · prototype

```
void base::StatisticsRecorder::EnsureGlobalRecorderWhileLocked()
```

Комментарий исходника

```
Initializes the global recorder if it doesn't already exist. Safe to call
multiple times.
```

<a id="sym-1992787"></a>

## base::StatisticsRecorder::GetHistogramProviders

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 322 · prototype

```
HistogramProviders base::StatisticsRecorder::GetHistogramProviders()
```

Комментарий исходника

```
Gets histogram providers.

This method is thread safe.
```

<a id="sym-1992788"></a>

## base::StatisticsRecorder::ImportGlobalPersistentHistograms

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 327 · prototype

```
void base::StatisticsRecorder::ImportGlobalPersistentHistograms()
```

Комментарий исходника

```
Imports histograms from global persistent memory.

Precondition: The global lock must not be held during this call.
```

<a id="sym-1992789"></a>

## base::StatisticsRecorder::InitLogOnShutdownWhileLocked

Source/ThirdParty/WebRTC/5414/Include/base/metrics/statistics_recorder.h, строка 340 · prototype

```
void base::StatisticsRecorder::InitLogOnShutdownWhileLocked()
```

Комментарий исходника

```
Initialize implementation but without lock. Caller should guard
StatisticsRecorder by itself if needed (it isn't in unit tests).
```

<a id="sym-1992790"></a>

## base::RecordAction

Source/ThirdParty/WebRTC/5414/Include/base/metrics/user_metrics.h, строка 49 · prototype

```
BASE_EXPORT void base::RecordAction(const UserMetricsAction & action)
```

Комментарий исходника

```
Record that the user performed an action.
This function must be called after the task runner has been set with
SetRecordActionTaskRunner().

"Action" here means a user-generated event:
good: "Reload", "CloseTab", and "IMEInvoked"
not good: "SSLDialogShown", "PageLoaded", "DiskFull"
We use this to gather anonymized information about how users are
interacting with the browser.
WARNING: In calls to this function, UserMetricsAction should be followed by a
string literal parameter and not a variable e.g.
RecordAction(UserMetricsAction("my action name"));
This ensures that our processing scripts can associate this action's hash
with its metric name. Therefore, it will be possible to retrieve the metric
name from the hash later on.

Once a new recorded action is added, run
tools/metrics/actions/extract_actions.py
to add the metric to actions.xml, then update the <owner>s and <description>
sections. Make sure to include the actions.xml file when you upload your code
for review!

For more complicated situations (like when there are many different
possible actions), see RecordComputedAction().
```

<a id="sym-1992791"></a>

## base::RecordComputedAction

Source/ThirdParty/WebRTC/5414/Include/base/metrics/user_metrics.h, строка 58 · prototype

```
BASE_EXPORT void base::RecordComputedAction(const std::string & action)
```

Комментарий исходника

```
This function has identical input and behavior to RecordAction(), but is
not automatically found by the action-processing scripts.  It can be used
when it's a pain to enumerate all possible actions, but if you use this
you need to also update the rules for extracting known actions in
tools/metrics/actions/extract_actions.py.
This function must be called after the task runner has been set with
SetRecordActionTaskRunner().
```

<a id="sym-1992792"></a>

## base::RecordComputedActionAt

Source/ThirdParty/WebRTC/5414/Include/base/metrics/user_metrics.h, строка 62 · prototype

```
BASE_EXPORT void base::RecordComputedActionAt(const std::string & action,TimeTicks action_time)
```

Комментарий исходника

```
Similar to RecordComputedAction, but also takes the time at which the action
was observed.
```

<a id="sym-1992793"></a>

## base::RecordComputedActionSince

Source/ThirdParty/WebRTC/5414/Include/base/metrics/user_metrics.h, строка 67 · prototype

```
BASE_EXPORT void base::RecordComputedActionSince(const std::string & action,TimeDelta time_since)
```

Комментарий исходника

```
Similar to RecordComputedActionAt, but takes the amount of time elasped since
the action was observed.
```

<a id="sym-1992794"></a>

## base::AddActionCallback

Source/ThirdParty/WebRTC/5414/Include/base/metrics/user_metrics.h, строка 76 · prototype

```
BASE_EXPORT void base::AddActionCallback(const ActionCallback & callback)
```

Комментарий исходника

```
Add/remove action callbacks (see above).
These functions must be called after the task runner has been set with
SetRecordActionTaskRunner().
```

<a id="sym-1992795"></a>

## base::RemoveActionCallback

Source/ThirdParty/WebRTC/5414/Include/base/metrics/user_metrics.h, строка 77 · prototype

```
BASE_EXPORT void base::RemoveActionCallback(const ActionCallback & callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992796"></a>

## base::SetRecordActionTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/metrics/user_metrics.h, строка 80 · prototype

```
BASE_EXPORT void base::SetRecordActionTaskRunner(scoped_refptr<SingleThreadTaskRunner> task_runner)
```

Комментарий исходника

```
Set the task runner on which to record actions.
```

<a id="sym-1992797"></a>

## base::GetRecordActionTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/metrics/user_metrics.h, строка 85 · prototype

```
BASE_EXPORT scoped_refptr<SingleThreadTaskRunner> base::GetRecordActionTaskRunner()
```

Комментарий исходника

```
Returns the task runner used to record actions. Returns null when not set.
This function is thread safe.
```

<a id="sym-1992798"></a>

## base::UserMetricsAction::UserMetricsAction

Source/ThirdParty/WebRTC/5414/Include/base/metrics/user_metrics_action.h, строка 22 · function

```
base::UserMetricsAction::UserMetricsAction(const char * str)
```

AST · строки 22–22

```
22 Инициализирует — : str_(str)
22 Пустое тело функции.
```

<a id="sym-1992799"></a>

## base::NativeLibraryLoadError::NativeLibraryLoadError

Source/ThirdParty/WebRTC/5414/Include/base/native_library.h, строка 53 · function

```
base::NativeLibraryLoadError::NativeLibraryLoadError()
```

AST · строки 53–53

```
53 Инициализирует — : code(0)
53 Пустое тело функции.
```

<a id="sym-1992800"></a>

## base::NativeLibraryLoadError::ToString

Source/ThirdParty/WebRTC/5414/Include/base/native_library.h, строка 57 · prototype

```
std::string base::NativeLibraryLoadError::ToString() const
```

Комментарий исходника

```
Returns a string representation of the load error.
```

<a id="sym-1992801"></a>

## base::NativeLibraryOptions::NativeLibraryOptions

Source/ThirdParty/WebRTC/5414/Include/base/native_library.h, строка 67 · prototype

```
base::NativeLibraryOptions::NativeLibraryOptions()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1992802"></a>

## base::NativeLibraryOptions::NativeLibraryOptions

Source/ThirdParty/WebRTC/5414/Include/base/native_library.h, строка 68 · prototype

```
base::NativeLibraryOptions::NativeLibraryOptions(const NativeLibraryOptions & options)
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1992803"></a>

## base::LoadNativeLibrary

Source/ThirdParty/WebRTC/5414/Include/base/native_library.h, строка 81 · prototype

```
BASE_EXPORT NativeLibrary base::LoadNativeLibrary(const FilePath & library_path,NativeLibraryLoadError * error)
```

Комментарий исходника

```
Loads a native library from disk.  Release it with UnloadNativeLibrary when
you're done.  Returns NULL on failure.
If |error| is not NULL, it may be filled in on load error.
```

<a id="sym-1992804"></a>

## base::LoadSystemLibrary

Source/ThirdParty/WebRTC/5414/Include/base/native_library.h, строка 90 · prototype

```
BASE_EXPORT NativeLibrary base::LoadSystemLibrary(FilePath::StringPieceType name,NativeLibraryLoadError * error=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992805"></a>

## base::PinSystemLibrary

Source/ThirdParty/WebRTC/5414/Include/base/native_library.h, строка 99 · prototype

```
BASE_EXPORT NativeLibrary base::PinSystemLibrary(FilePath::StringPieceType name,NativeLibraryLoadError * error=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992806"></a>

## base::LoadNativeLibraryWithOptions

Source/ThirdParty/WebRTC/5414/Include/base/native_library.h, строка 106 · prototype

```
BASE_EXPORT NativeLibrary base::LoadNativeLibraryWithOptions(const FilePath & library_path,const NativeLibraryOptions & options,NativeLibraryLoadError * error)
```

Комментарий исходника

```
Loads a native library from disk.  Release it with UnloadNativeLibrary when
you're done.  Returns NULL on failure.
If |error| is not NULL, it may be filled in on load error.
```

<a id="sym-1992807"></a>

## base::UnloadNativeLibrary

Source/ThirdParty/WebRTC/5414/Include/base/native_library.h, строка 112 · prototype

```
BASE_EXPORT void base::UnloadNativeLibrary(NativeLibrary library)
```

Комментарий исходника

```
Unloads a native library.
```

<a id="sym-1992808"></a>

## base::GetFunctionPointerFromNativeLibrary

Source/ThirdParty/WebRTC/5414/Include/base/native_library.h, строка 115 · prototype

```
BASE_EXPORT void * base::GetFunctionPointerFromNativeLibrary(NativeLibrary library,StringPiece name)
```

Комментарий исходника

```
Gets a function pointer from a native library.
```

<a id="sym-1992809"></a>

## base::GetNativeLibraryName

Source/ThirdParty/WebRTC/5414/Include/base/native_library.h, строка 125 · prototype

```
BASE_EXPORT std::string base::GetNativeLibraryName(StringPiece name)
```

Комментарий исходника

```
Returns the full platform-specific name for a native library. |name| must be
ASCII. This is also the default name for the output of a gn |shared_library|
target. See tools/gn/docs/reference.md#shared_library.
For example for "mylib", it returns:
- "mylib.dll" on Windows
- "libmylib.so" on Linux
- "libmylib.dylib" on Mac
```

<a id="sym-1992810"></a>

## base::GetLoadableModuleName

Source/ThirdParty/WebRTC/5414/Include/base/native_library.h, строка 131 · prototype

```
BASE_EXPORT std::string base::GetLoadableModuleName(StringPiece name)
```

Комментарий исходника

```
Returns the full platform-specific name for a gn |loadable_module| target.
See tools/gn/docs/reference.md#loadable_module
The returned name is the same as GetNativeLibraryName() on all platforms
except for Mac where for "mylib" it returns "mylib.so".
```

<a id="sym-1992811"></a>

## base::nix::GetFileMimeType

Source/ThirdParty/WebRTC/5414/Include/base/nix/mime_util_xdg.h, строка 31 · prototype

```
BASE_EXPORT std::string base::nix::GetFileMimeType(const FilePath & filepath)
```

Комментарий исходника

```
Gets the mime type for a file at |filepath|.

The mime type is calculated based only on the file name of |filepath|.  In
particular |filepath| will not be touched on disk and |filepath| doesn't even
have to exist.  This means that the function does not work for directories
(i.e. |filepath| is assumed to be a path to a file).

Note that this function might need to read from disk the mime-types data
provided by the OS.  Therefore this function should not be called from
threads that disallow blocking.

If the mime type is unknown, this will return application/octet-stream.
```

<a id="sym-1992812"></a>

## base::nix::GetXDGDirectory

Source/ThirdParty/WebRTC/5414/Include/base/nix/xdg_util.h, строка 69 · prototype

```
BASE_EXPORT FilePath base::nix::GetXDGDirectory(Environment * env,const char * env_name,const char * fallback_dir)
```

Комментарий исходника

```
Utility function for getting XDG directories.
|env_name| is the name of an environment variable that we want to use to get
a directory path. |fallback_dir| is the directory relative to $HOME that we
use if |env_name| cannot be found or is empty. |fallback_dir| may be NULL.
Examples of |env_name| are XDG_CONFIG_HOME and XDG_DATA_HOME.
```

<a id="sym-1992813"></a>

## base::nix::GetXDGUserDirectory

Source/ThirdParty/WebRTC/5414/Include/base/nix/xdg_util.h, строка 75 · prototype

```
BASE_EXPORT FilePath base::nix::GetXDGUserDirectory(const char * dir_name,const char * fallback_dir)
```

Комментарий исходника

```
Wrapper around xdg_user_dir_lookup() from src/base/third_party/xdg-user-dirs
This looks up "well known" user directories like the desktop and music
folder. Examples of |dir_name| are DESKTOP and MUSIC.
```

<a id="sym-1992814"></a>

## base::nix::GetDesktopEnvironment

Source/ThirdParty/WebRTC/5414/Include/base/nix/xdg_util.h, строка 82 · prototype

```
BASE_EXPORT DesktopEnvironment base::nix::GetDesktopEnvironment(Environment * env)
```

Комментарий исходника

```
Return an entry from the DesktopEnvironment enum with a best guess
of which desktop environment we're using.  We use this to know when
to attempt to use preferences from the desktop environment --
proxy settings, password manager, etc.
```

<a id="sym-1992815"></a>

## base::nix::GetDesktopEnvironmentName

Source/ThirdParty/WebRTC/5414/Include/base/nix/xdg_util.h, строка 86 · prototype

```
BASE_EXPORT const char * base::nix::GetDesktopEnvironmentName(DesktopEnvironment env)
```

Комментарий исходника

```
Return a string representation of the given desktop environment.
May return NULL in the case of DESKTOP_ENVIRONMENT_OTHER.
```

<a id="sym-1992816"></a>

## base::nix::GetDesktopEnvironmentName

Source/ThirdParty/WebRTC/5414/Include/base/nix/xdg_util.h, строка 88 · prototype

```
BASE_EXPORT const char * base::nix::GetDesktopEnvironmentName(Environment * env)
```

Комментарий исходника

```
Convenience wrapper that calls GetDesktopEnvironment() first.
```

<a id="sym-1992817"></a>

## base::nix::GetSessionType

Source/ThirdParty/WebRTC/5414/Include/base/nix/xdg_util.h, строка 92 · prototype

```
BASE_EXPORT SessionType base::nix::GetSessionType(Environment & env)
```

Комментарий исходника

```
Return an entry from the SessionType enum with a best guess
of which session type we're using.
```

<a id="sym-1992818"></a>

## base::NoDestructor::NoDestructor

Source/ThirdParty/WebRTC/5414/Include/base/no_destructor.h, строка 87 · function

```
base::NoDestructor::NoDestructor(Args &&...args)
```

AST · строки 87–89

```
88 Операция — new (storage_) T(std::forward<Args>(args)...)
```

<a id="sym-1992819"></a>

## base::NoDestructor::NoDestructor

Source/ThirdParty/WebRTC/5414/Include/base/no_destructor.h, строка 93 · function

```
base::NoDestructor::NoDestructor(const T & x)
```

AST · строки 93–93

```
93 Операция — new (storage_) T(x)
```

<a id="sym-1992820"></a>

## base::NoDestructor::NoDestructor

Source/ThirdParty/WebRTC/5414/Include/base/no_destructor.h, строка 94 · function

```
base::NoDestructor::NoDestructor(T && x)
```

AST · строки 94–94

```
94 Операция — new (storage_) T(std::move(x))
```

<a id="sym-1992821"></a>

## base::NoDestructor::NoDestructor

Source/ThirdParty/WebRTC/5414/Include/base/no_destructor.h, строка 96 · prototype

```
base::NoDestructor::NoDestructor(const NoDestructor &)
```

Явное объявление · строки 96–96

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1992822"></a>

## base::NoDestructor::operator =

Source/ThirdParty/WebRTC/5414/Include/base/no_destructor.h, строка 97 · prototype

```
NoDestructor & base::NoDestructor::operator =(const NoDestructor &)
```

Явное объявление · строки 97–97

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1992823"></a>

## base::NoDestructor::~NoDestructor

Source/ThirdParty/WebRTC/5414/Include/base/no_destructor.h, строка 99 · prototype

```
base::NoDestructor::~NoDestructor()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1992824"></a>

## base::NoDestructor::operator *

Source/ThirdParty/WebRTC/5414/Include/base/no_destructor.h, строка 101 · function

```
const T & base::NoDestructor::operator *() const
```

Границы Ctags · строки 101–101

```
101 Возвращает *get()
```

<a id="sym-1992825"></a>

## base::NoDestructor::operator *

Source/ThirdParty/WebRTC/5414/Include/base/no_destructor.h, строка 102 · function

```
T & base::NoDestructor::operator *()
```

Границы Ctags · строки 102–102

```
102 Возвращает *get()
```

<a id="sym-1992826"></a>

## base::NoDestructor::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/no_destructor.h, строка 104 · function

```
const T * base::NoDestructor::operator ->() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает get()
```

<a id="sym-1992827"></a>

## base::NoDestructor::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/no_destructor.h, строка 105 · function

```
T * base::NoDestructor::operator ->()
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает get()
```

<a id="sym-1992828"></a>

## base::NoDestructor::get

Source/ThirdParty/WebRTC/5414/Include/base/no_destructor.h, строка 107 · function

```
const T * base::NoDestructor::get() const
```

AST · строки 107–107

```
107 Возвращает reinterpret_cast<const T*>(storage_)
```

<a id="sym-1992829"></a>

## base::NoDestructor::get

Source/ThirdParty/WebRTC/5414/Include/base/no_destructor.h, строка 108 · function

```
T * base::NoDestructor::get()
```

AST · строки 108–108

```
108 Возвращает reinterpret_cast<T*>(storage_)
```

<a id="sym-1992830"></a>

## base::internal::CheckedNumeric::CheckedNumeric

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 29 · prototype

```
base::internal::CheckedNumeric::CheckedNumeric()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1992831"></a>

## base::internal::CheckedNumeric::CheckedNumeric

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 33 · function

```
base::internal::CheckedNumeric::CheckedNumeric(const CheckedNumeric<Src> & rhs)
```

AST · строки 33–34

```
34 Инициализирует — : state_(rhs.state_.value(), rhs.IsValid())
34 Пустое тело функции.
```

<a id="sym-1992832"></a>

## base::internal::CheckedNumeric::CheckedNumeric

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 40 · function

```
base::internal::CheckedNumeric::CheckedNumeric(T value)
```

AST · строки 40–40

```
40 Инициализирует — : state_(value)
40 Пустое тело функции.
```

<a id="sym-1992833"></a>

## base::internal::CheckedNumeric::CheckedNumeric

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 46 · function

```
base::internal::CheckedNumeric::CheckedNumeric(Src value)
```

AST · строки 46–48

```
46 Инициализирует — : state_(value)
47 Операция — static_assert(UnderlyingType<Src>::is_numeric, "Argument must be numeric.");
```

<a id="sym-1992834"></a>

## base::internal::CheckedNumeric::CheckedNumeric

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 54 · function

```
base::internal::CheckedNumeric::CheckedNumeric(StrictNumeric<Src> value)
```

AST · строки 54–55

```
55 Инициализирует — : state_(static_cast<Src>(value))
55 Пустое тело функции.
```

<a id="sym-1992835"></a>

## base::internal::CheckedNumeric::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 61 · function

```
bool base::internal::CheckedNumeric::IsValid() const
```

AST · строки 61–64

```
62 Возвращает state_.is_valid() && IsValueInRangeForNumericType<Dst>(state_.value())
```

<a id="sym-1992836"></a>

## base::internal::CheckedNumeric::AssignIfValid

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 76 · function

```
bool base::internal::CheckedNumeric::AssignIfValid(Dst * result) const
```

AST · строки 76–80

```
77 Возвращает BASE_NUMERICS_LIKELY(IsValid<Dst>()) ? ((*result = static_cast<Dst>(state_.value())), true) : false
```

<a id="sym-1992837"></a>

## base::internal::CheckedNumeric::ValueOrDie

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 91 · function

```
StrictNumeric<Dst> base::internal::CheckedNumeric::ValueOrDie() const
```

AST · строки 91–95

```
92 Возвращает BASE_NUMERICS_LIKELY(IsValid<Dst>()) ? static_cast<Dst>(state_.value()) : CheckHandler::template HandleFailure<Dst>()
```

<a id="sym-1992838"></a>

## base::internal::CheckedNumeric::ValueOrDefault

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 104 · function

```
StrictNumeric<Dst> base::internal::CheckedNumeric::ValueOrDefault(const Src default_value) const
```

AST · строки 104–108

```
105 Возвращает BASE_NUMERICS_LIKELY(IsValid<Dst>()) ? static_cast<Dst>(state_.value()) : checked_cast<Dst>(default_value)
```

<a id="sym-1992839"></a>

## base::internal::CheckedNumeric::Cast

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 114 · function

```
CheckedNumeric<typename UnderlyingType<Dst>::type> base::internal::CheckedNumeric::Cast() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 114–116

```
115 Возвращает *this
```

<a id="sym-1992840"></a>

## base::internal::CheckedNumeric::operator +=

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 126 · prototype

```
CheckedNumeric & base::internal::CheckedNumeric::operator +=(const Src rhs)
```

Комментарий исходника

```
Prototypes for the supported arithmetic operator overloads.
```

<a id="sym-1992841"></a>

## base::internal::CheckedNumeric::operator -=

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 128 · prototype

```
CheckedNumeric & base::internal::CheckedNumeric::operator -=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992842"></a>

## base::internal::CheckedNumeric::operator *=

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 130 · prototype

```
CheckedNumeric & base::internal::CheckedNumeric::operator *=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992843"></a>

## base::internal::CheckedNumeric::operator /=

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 132 · prototype

```
CheckedNumeric & base::internal::CheckedNumeric::operator /=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992844"></a>

## base::internal::CheckedNumeric::operator %=

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 134 · prototype

```
CheckedNumeric & base::internal::CheckedNumeric::operator %=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992845"></a>

## base::internal::CheckedNumeric::operator <<=

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 136 · prototype

```
CheckedNumeric & base::internal::CheckedNumeric::operator <<=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992846"></a>

## base::internal::CheckedNumeric::operator >>=

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 138 · prototype

```
CheckedNumeric & base::internal::CheckedNumeric::operator >>=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992847"></a>

## base::internal::CheckedNumeric::operator &=

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 140 · prototype

```
CheckedNumeric & base::internal::CheckedNumeric::operator &=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992848"></a>

## base::internal::CheckedNumeric::operator |=

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 142 · prototype

```
CheckedNumeric & base::internal::CheckedNumeric::operator |=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992849"></a>

## base::internal::CheckedNumeric::operator ^=

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 144 · prototype

```
CheckedNumeric & base::internal::CheckedNumeric::operator ^=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992850"></a>

## base::internal::CheckedNumeric::operator -

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 146 · function

```
CheckedNumeric base::internal::CheckedNumeric::operator -() const
```

AST · строки 146–158

```
148 Если (!IsConstantEvaluated() && std::is_signed<T>::value && std::is_floating_point<T>::value)
150   Возвращает FastRuntimeNegate()
153 Объявляет — const bool is_valid = IsValid() && (!std::is_signed<T>::value || std::is_floating_point<T>::value || NegateWrapper(state_.value()) != std::numeric_limits<T>::lowest());
157 Возвращает CheckedNumeric<T>(NegateWrapper(state_.value()), is_valid)
```

<a id="sym-1992851"></a>

## base::internal::CheckedNumeric::operator ~

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 160 · function

```
CheckedNumeric base::internal::CheckedNumeric::operator ~() const
```

AST · строки 160–163

```
161 Возвращает CheckedNumeric<decltype(InvertWrapper(T()))>( InvertWrapper(state_.value()), IsValid())
```

<a id="sym-1992852"></a>

## base::internal::CheckedNumeric::Abs

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 165 · function

```
CheckedNumeric base::internal::CheckedNumeric::Abs() const
```

AST · строки 165–167

```
166 Возвращает !IsValueNegative(state_.value()) ? *this : -*this
```

<a id="sym-1992853"></a>

## base::internal::CheckedNumeric::Max

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 170 · function

```
CheckedNumeric<typename MathWrapper<CheckedMaxOp,T,U>::type> base::internal::CheckedNumeric::Max(const U rhs) const
```

Возвращает результат CheckMax с аргументами *this, rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает CheckMax(*this, rhs)
```

<a id="sym-1992854"></a>

## base::internal::CheckedNumeric::Min

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 176 · function

```
CheckedNumeric<typename MathWrapper<CheckedMinOp,T,U>::type> base::internal::CheckedNumeric::Min(const U rhs) const
```

Возвращает результат CheckMin с аргументами *this, rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает CheckMin(*this, rhs)
```

<a id="sym-1992855"></a>

## base::internal::CheckedNumeric::UnsignedAbs

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 185 · function

```
CheckedNumeric<typename UnsignedOrFloatForSize<T>::type> base::internal::CheckedNumeric::UnsignedAbs() const
```

AST · строки 185–188

```
186 Возвращает CheckedNumeric<typename UnsignedOrFloatForSize<T>::type>( SafeUnsignedAbs(state_.value()), state_.is_valid())
```

<a id="sym-1992856"></a>

## base::internal::CheckedNumeric::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 190 · function

```
CheckedNumeric & base::internal::CheckedNumeric::operator ++()
```

Границы Ctags · строки 190–193

```
191 Обновляет *this операцией += с 1
192 Возвращает *this
```

<a id="sym-1992857"></a>

## base::internal::CheckedNumeric::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 195 · function

```
CheckedNumeric base::internal::CheckedNumeric::operator ++(int)
```

AST · строки 195–199

```
196 Объявляет — CheckedNumeric value = *this;
197 Обновляет *this операцией += с 1
198 Возвращает value
```

<a id="sym-1992858"></a>

## base::internal::CheckedNumeric::operator --

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 201 · function

```
CheckedNumeric & base::internal::CheckedNumeric::operator --()
```

Границы Ctags · строки 201–204

```
202 Обновляет *this операцией -= с 1
203 Возвращает *this
```

<a id="sym-1992859"></a>

## base::internal::CheckedNumeric::operator --

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 206 · function

```
CheckedNumeric base::internal::CheckedNumeric::operator --(int)
```

AST · строки 206–211

```
208 Объявляет — const CheckedNumeric value = *this;
209 Обновляет *this операцией -= с 1
210 Возвращает value
```

<a id="sym-1992860"></a>

## base::internal::CheckedNumeric::MathOp

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 218 · function

```
CheckedNumeric base::internal::CheckedNumeric::MathOp(const L lhs,const R rhs)
```

AST · строки 218–225

```
219 Операция — using Math = typename MathWrapper<M, L, R>::math;
220 Объявляет — T result = 0;
221 Объявляет — const bool is_valid = Wrapper<L>::is_valid(lhs) && Wrapper<R>::is_valid(rhs) && Math::Do(Wrapper<L>::value(lhs), Wrapper<R>::value(rhs), &result);
224 Возвращает CheckedNumeric<T>(result, is_valid)
```

<a id="sym-1992861"></a>

## base::internal::CheckedNumeric::MathOp

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 229 · function

```
CheckedNumeric & base::internal::CheckedNumeric::MathOp(const R rhs)
```

Границы Ctags · строки 229–237

```
230 Операция — using Math = typename MathWrapper<M, T, R>::math;
231 Объявляет — T result = 0;
232 Объявляет — const bool is_valid = state_.is_valid() && Wrapper<R>::is_valid(rhs) && Math::Do(state_.value(), Wrapper<R>::value(rhs), &result);
235 Записывает в *this значение CheckedNumeric<T>(result, is_valid)
236 Возвращает *this
```

<a id="sym-1992862"></a>

## base::internal::CheckedNumeric::FastRuntimeNegate

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 242 · function

```
CheckedNumeric base::internal::CheckedNumeric::FastRuntimeNegate() const
```

AST · строки 242–246

```
243 Объявляет — T result;
244 Объявляет — const bool success = CheckedSubOp<T, T>::Do(T(0), state_.value(), &result);
245 Возвращает CheckedNumeric<T>(result, IsValid() && success)
```

<a id="sym-1992863"></a>

## base::internal::CheckedNumeric::CheckedNumeric

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 249 · function

```
base::internal::CheckedNumeric::CheckedNumeric(Src value,bool is_valid)
```

AST · строки 249–250

```
250 Инициализирует — : state_(value, is_valid)
250 Пустое тело функции.
```

<a id="sym-1992864"></a>

## base::internal::CheckedNumeric::Wrapper::is_valid

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 256 · function

```
bool base::internal::CheckedNumeric::Wrapper::is_valid(Src)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 256–256

```
256 Возвращает true
```

<a id="sym-1992865"></a>

## base::internal::CheckedNumeric::Wrapper::value

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 257 · function

```
Src base::internal::CheckedNumeric::Wrapper::value(Src value)
```

AST · строки 257–257

```
257 Возвращает value
```

<a id="sym-1992866"></a>

## base::internal::CheckedNumeric::Wrapper::is_valid

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 262 · function

```
bool base::internal::CheckedNumeric::Wrapper::is_valid(const CheckedNumeric<Src> v)
```

Возвращает результат v.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–264

```
263 Возвращает v.IsValid()
```

<a id="sym-1992867"></a>

## base::internal::CheckedNumeric::Wrapper::value

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 265 · function

```
Src base::internal::CheckedNumeric::Wrapper::value(const CheckedNumeric<Src> v)
```

Возвращает результат v.state_.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–267

```
266 Возвращает v.state_.value()
```

<a id="sym-1992868"></a>

## base::internal::CheckedNumeric::Wrapper::is_valid

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 272 · function

```
bool base::internal::CheckedNumeric::Wrapper::is_valid(const StrictNumeric<Src>)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 272–272

```
272 Возвращает true
```

<a id="sym-1992869"></a>

## base::internal::CheckedNumeric::Wrapper::value

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 273 · function

```
Src base::internal::CheckedNumeric::Wrapper::value(const StrictNumeric<Src> v)
```

AST · строки 273–275

```
274 Возвращает static_cast<Src>(v)
```

<a id="sym-1992870"></a>

## base::internal::IsValidForType

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 281 · function

```
bool base::internal::IsValidForType(const CheckedNumeric<Src> value)
```

AST · строки 281–283

```
282 Возвращает value.template IsValid<Dst>()
```

<a id="sym-1992871"></a>

## base::internal::ValueOrDieForType

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 286 · function

```
StrictNumeric<Dst> base::internal::ValueOrDieForType(const CheckedNumeric<Src> value)
```

AST · строки 286–289

```
288 Возвращает value.template ValueOrDie<Dst>()
```

<a id="sym-1992872"></a>

## base::internal::ValueOrDefaultForType

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 292 · function

```
StrictNumeric<Dst> base::internal::ValueOrDefaultForType(const CheckedNumeric<Src> value,const Default default_value)
```

AST · строки 292–296

```
295 Возвращает value.template ValueOrDefault<Dst>(default_value)
```

<a id="sym-1992873"></a>

## base::internal::MakeCheckedNum

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 301 · function

```
CheckedNumeric<typename UnderlyingType<T>::type> base::internal::MakeCheckedNum(const T value)
```

AST · строки 301–304

```
303 Возвращает value
```

<a id="sym-1992874"></a>

## base::internal::CheckMathOp

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 310 · function

```
CheckedNumeric<typename MathWrapper<M,L,R>::type> base::internal::CheckMathOp(const L lhs,const R rhs)
```

AST · строки 310–316

```
313 Операция — using Math = typename MathWrapper<M, L, R>::math;
314 Возвращает CheckedNumeric<typename Math::result_type>::template MathOp<M>(lhs, rhs)
```

<a id="sym-1992875"></a>

## base::internal::CheckMathOp

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 323 · function

```
auto base::internal::CheckMathOp(const L lhs,const R rhs,const Args...args)
```

AST · строки 323–325

```
324 Возвращает CheckMathOp<M>(CheckMathOp<M>(lhs, rhs), args...)
```

<a id="sym-1992876"></a>

## base::internal::operator -

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math.h, строка 352 · function

```
L * base::internal::operator -(L * lhs,const StrictNumeric<R> rhs)
```

AST · строки 352–357

```
353 Объявляет — const uintptr_t result = CheckSub(reinterpret_cast<uintptr_t>(lhs), CheckMul(sizeof(L), static_cast<R>(rhs))) .template ValueOrDie<uintptr_t>();
356 Возвращает reinterpret_cast<L*>(result)
```

<a id="sym-1992877"></a>

## base::internal::CheckedAddImpl

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math_impl.h, строка 24 · function

```
bool base::internal::CheckedAddImpl(T x,T y,T * result)
```

AST · строки 24–41

```
25 Операция — static_assert(std::is_integral<T>::value, "Type must be integral");
28 Операция — using UnsignedDst = typename std::make_unsigned<T>::type;
29 Операция — using SignedDst = typename std::make_signed<T>::type;
30 Объявляет — const UnsignedDst ux = static_cast<UnsignedDst>(x);
31 Объявляет — const UnsignedDst uy = static_cast<UnsignedDst>(y);
32 Объявляет — const UnsignedDst uresult = static_cast<UnsignedDst>(ux + uy);
35 Если (std::is_signed<T>::value ? static_cast<SignedDst>((uresult ^ ux) & (uresult ^ uy)) < 0 : uresult < uy)
38   Возвращает false
39 Записывает в *result значение static_cast<T>(uresult)
40 Возвращает true
```

<a id="sym-1992878"></a>

## base::internal::CheckedAddOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math_impl.h, строка 53 · function

```
bool base::internal::CheckedAddOp::Do(T x,U y,V * result)
```

AST · строки 53–83

```
54 Если (CheckedAddFastOp<T, U>::is_supported)
55   Возвращает CheckedAddFastOp<T, U>::Do(x, y, result)
58 Операция — using FastPromotion = typename FastIntegerArithmeticPromotion<T, U>::type;
59 Операция — using Promotion = typename std::conditional<(IntegerBitsPlusSign<FastPromotion>::value > IntegerBitsPlusSign<intptr_t>::value), typename BigEnoughPromotion<T, U>::type, FastPromotion>::type;
66 Если (BASE_NUMERICS_UNLIKELY(!IsValueInRangeForNumericType<Promotion>(x) || !IsValueInRangeForNumericType<Promotion>(y)))
68   Возвращает false
71 Объявляет — Promotion presult = {};
72 Объявляет — bool is_valid = true;
73 Если (IsIntegerArithmeticSafe<Promotion, T, U>::value)
74   Записывает в presult значение static_cast<Promotion>(x) + static_cast<Promotion>(y)
75 Иначе
76   Записывает в is_valid значение CheckedAddImpl(static_cast<Promotion>(x), static_cast<Promotion>(y), &presult)
79 Если (!is_valid || !IsValueInRangeForNumericType<V>(presult))
80   Возвращает false
81 Записывает в *result значение static_cast<V>(presult)
82 Возвращает true
```

<a id="sym-1992879"></a>

## base::internal::CheckedSubImpl

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math_impl.h, строка 87 · function

```
bool base::internal::CheckedSubImpl(T x,T y,T * result)
```

AST · строки 87–104

```
88 Операция — static_assert(std::is_integral<T>::value, "Type must be integral");
91 Операция — using UnsignedDst = typename std::make_unsigned<T>::type;
92 Операция — using SignedDst = typename std::make_signed<T>::type;
93 Объявляет — const UnsignedDst ux = static_cast<UnsignedDst>(x);
94 Объявляет — const UnsignedDst uy = static_cast<UnsignedDst>(y);
95 Объявляет — const UnsignedDst uresult = static_cast<UnsignedDst>(ux - uy);
98 Если (std::is_signed<T>::value ? static_cast<SignedDst>((uresult ^ ux) & (ux ^ uy)) < 0 : x < y)
101   Возвращает false
102 Записывает в *result значение static_cast<T>(uresult)
103 Возвращает true
```

<a id="sym-1992880"></a>

## base::internal::CheckedSubOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math_impl.h, строка 116 · function

```
bool base::internal::CheckedSubOp::Do(T x,U y,V * result)
```

AST · строки 116–146

```
117 Если (CheckedSubFastOp<T, U>::is_supported)
118   Возвращает CheckedSubFastOp<T, U>::Do(x, y, result)
121 Операция — using FastPromotion = typename FastIntegerArithmeticPromotion<T, U>::type;
122 Операция — using Promotion = typename std::conditional<(IntegerBitsPlusSign<FastPromotion>::value > IntegerBitsPlusSign<intptr_t>::value), typename BigEnoughPromotion<T, U>::type, FastPromotion>::type;
129 Если (BASE_NUMERICS_UNLIKELY(!IsValueInRangeForNumericType<Promotion>(x) || !IsValueInRangeForNumericType<Promotion>(y)))
131   Возвращает false
134 Объявляет — Promotion presult = {};
135 Объявляет — bool is_valid = true;
136 Если (IsIntegerArithmeticSafe<Promotion, T, U>::value)
137   Записывает в presult значение static_cast<Promotion>(x) - static_cast<Promotion>(y)
138 Иначе
139   Записывает в is_valid значение CheckedSubImpl(static_cast<Promotion>(x), static_cast<Promotion>(y), &presult)
142 Если (!is_valid || !IsValueInRangeForNumericType<V>(presult))
143   Возвращает false
144 Записывает в *result значение static_cast<V>(presult)
145 Возвращает true
```

<a id="sym-1992881"></a>

## base::internal::CheckedMulImpl

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math_impl.h, строка 150 · function

```
bool base::internal::CheckedMulImpl(T x,T y,T * result)
```

AST · строки 150–169

```
151 Операция — static_assert(std::is_integral<T>::value, "Type must be integral");
154 Операция — using UnsignedDst = typename std::make_unsigned<T>::type;
155 Операция — using SignedDst = typename std::make_signed<T>::type;
156 Объявляет — const UnsignedDst ux = SafeUnsignedAbs(x);
157 Объявляет — const UnsignedDst uy = SafeUnsignedAbs(y);
158 Объявляет — const UnsignedDst uresult = static_cast<UnsignedDst>(ux * uy);
159 Объявляет — const bool is_negative = std::is_signed<T>::value && static_cast<SignedDst>(x ^ y) < 0;
164 Если (uy > UnsignedDst(!std::is_signed<T>::value || is_negative) && ux > (std::numeric_limits<T>::max() + UnsignedDst(is_negative)) / uy)
166   Возвращает false
167 Записывает в *result значение static_cast<T>(is_negative ? 0 - uresult : uresult)
168 Возвращает true
```

<a id="sym-1992882"></a>

## base::internal::CheckedMulOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math_impl.h, строка 181 · function

```
bool base::internal::CheckedMulOp::Do(T x,U y,V * result)
```

AST · строки 181–211

```
182 Если (CheckedMulFastOp<T, U>::is_supported)
183   Возвращает CheckedMulFastOp<T, U>::Do(x, y, result)
185 Операция — using Promotion = typename FastIntegerArithmeticPromotion<T, U>::type;
187 Если (BASE_NUMERICS_UNLIKELY((!IsValueInRangeForNumericType<Promotion>(x) || !IsValueInRangeForNumericType<Promotion>(y)) && x && y))
190   Возвращает false
193 Объявляет — Promotion presult = {};
194 Объявляет — bool is_valid = true;
195 Если (CheckedMulFastOp<Promotion, Promotion>::is_supported)
199   Записывает в is_valid значение CheckedMulFastOp<Promotion, Promotion>::Do( static_cast<Promotion>(x), static_cast<Promotion>(y), &presult)
201 Иначе
201   Если (IsIntegerArithmeticSafe<Promotion, T, U>::value)
202     Записывает в presult значение static_cast<Promotion>(x) * static_cast<Promotion>(y)
203   Иначе
204     Записывает в is_valid значение CheckedMulImpl(static_cast<Promotion>(x), static_cast<Promotion>(y), &presult)
207 Если (!is_valid || !IsValueInRangeForNumericType<V>(presult))
208   Возвращает false
209 Записывает в *result значение static_cast<V>(presult)
210 Возвращает true
```

<a id="sym-1992883"></a>

## base::internal::CheckedDivOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math_impl.h, строка 226 · function

```
bool base::internal::CheckedDivOp::Do(T x,U y,V * result)
```

AST · строки 226–254

```
227 Если (BASE_NUMERICS_UNLIKELY(!y))
228   Возвращает false
232 Операция — using Promotion = typename BigEnoughPromotion<T, U>::type;
233 Если (BASE_NUMERICS_UNLIKELY( (std::is_signed<T>::value && std::is_signed<U>::value && IsTypeInRangeForNumericType<T, Promotion>::value && static_cast<Promotion>(x) == std::numeric_limits<Promotion>::lowest() && y == static_cast<U>(-1))))
239   Возвращает false
243 Если (BASE_NUMERICS_UNLIKELY((!IsValueInRangeForNumericType<Promotion>(x) || !IsValueInRangeForNumericType<Promotion>(y)) && x))
246   Возвращает false
249 Объявляет — const Promotion presult = Promotion(x) / Promotion(y);
250 Если (!IsValueInRangeForNumericType<V>(presult))
251   Возвращает false
252 Записывает в *result значение static_cast<V>(presult)
253 Возвращает true
```

<a id="sym-1992884"></a>

## base::internal::CheckedModOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math_impl.h, строка 267 · function

```
bool base::internal::CheckedModOp::Do(T x,U y,V * result)
```

AST · строки 267–288

```
268 Если (BASE_NUMERICS_UNLIKELY(!y))
269   Возвращает false
271 Операция — using Promotion = typename BigEnoughPromotion<T, U>::type;
272 Если (BASE_NUMERICS_UNLIKELY( (std::is_signed<T>::value && std::is_signed<U>::value && IsTypeInRangeForNumericType<T, Promotion>::value && static_cast<Promotion>(x) == std::numeric_limits<Promotion>::lowest() && y == static_cast<U>(-1))))
278   Записывает в *result значение 0
279   Возвращает true
282 Объявляет — const Promotion presult = static_cast<Promotion>(x) % static_cast<Promotion>(y);
284 Если (!IsValueInRangeForNumericType<V>(presult))
285   Возвращает false
286 Записывает в *result значение static_cast<Promotion>(presult)
287 Возвращает true
```

<a id="sym-1992885"></a>

## base::internal::CheckedLshOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math_impl.h, строка 304 · function

```
bool base::internal::CheckedLshOp::Do(T x,U shift,V * result)
```

AST · строки 304–321

```
306 Если (BASE_NUMERICS_LIKELY(!IsValueNegative(x) && as_unsigned(shift) < as_unsigned(std::numeric_limits<T>::digits)))
310   Записывает в *result значение static_cast<V>(as_unsigned(x) << shift)
312   Возвращает *result >> shift == x
316 Если (!std::is_signed<T>::value || x || as_unsigned(shift) != as_unsigned(std::numeric_limits<T>::digits))
318   Возвращает false
319 Записывает в *result значение 0
320 Возвращает true
```

<a id="sym-1992886"></a>

## base::internal::CheckedRshOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math_impl.h, строка 337 · function

```
bool base::internal::CheckedRshOp::Do(T x,U shift,V * result)
```

AST · строки 337–349

```
339 Если (BASE_NUMERICS_UNLIKELY(as_unsigned(shift) >= IntegerBitsPlusSign<T>::value))
341   Возвращает false
344 Объявляет — const T tmp = x >> shift;
345 Если (!IsValueInRangeForNumericType<V>(tmp))
346   Возвращает false
347 Записывает в *result значение static_cast<V>(tmp)
348 Возвращает true
```

<a id="sym-1992887"></a>

## base::internal::CheckedAndOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math_impl.h, строка 364 · function

```
bool base::internal::CheckedAndOp::Do(T x,U y,V * result)
```

AST · строки 364–371

```
365 Объявляет — const result_type tmp = static_cast<result_type>(x) & static_cast<result_type>(y);
367 Если (!IsValueInRangeForNumericType<V>(tmp))
368   Возвращает false
369 Записывает в *result значение static_cast<V>(tmp)
370 Возвращает true
```

<a id="sym-1992888"></a>

## base::internal::CheckedOrOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math_impl.h, строка 386 · function

```
bool base::internal::CheckedOrOp::Do(T x,U y,V * result)
```

AST · строки 386–393

```
387 Объявляет — const result_type tmp = static_cast<result_type>(x) | static_cast<result_type>(y);
389 Если (!IsValueInRangeForNumericType<V>(tmp))
390   Возвращает false
391 Записывает в *result значение static_cast<V>(tmp)
392 Возвращает true
```

<a id="sym-1992889"></a>

## base::internal::CheckedXorOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math_impl.h, строка 408 · function

```
bool base::internal::CheckedXorOp::Do(T x,U y,V * result)
```

AST · строки 408–415

```
409 Объявляет — const result_type tmp = static_cast<result_type>(x) ^ static_cast<result_type>(y);
411 Если (!IsValueInRangeForNumericType<V>(tmp))
412   Возвращает false
413 Записывает в *result значение static_cast<V>(tmp)
414 Возвращает true
```

<a id="sym-1992890"></a>

## base::internal::CheckedMaxOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math_impl.h, строка 431 · function

```
bool base::internal::CheckedMaxOp::Do(T x,U y,V * result)
```

AST · строки 431–439

```
432 Объявляет — const result_type tmp = IsGreater<T, U>::Test(x, y) ? static_cast<result_type>(x) : static_cast<result_type>(y);
435 Если (!IsValueInRangeForNumericType<V>(tmp))
436   Возвращает false
437 Записывает в *result значение static_cast<V>(tmp)
438 Возвращает true
```

<a id="sym-1992891"></a>

## base::internal::CheckedMinOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math_impl.h, строка 455 · function

```
bool base::internal::CheckedMinOp::Do(T x,U y,V * result)
```

AST · строки 455–463

```
456 Объявляет — const result_type tmp = IsLess<T, U>::Test(x, y) ? static_cast<result_type>(x) : static_cast<result_type>(y);
459 Если (!IsValueInRangeForNumericType<V>(tmp))
460   Возвращает false
461 Записывает в *result значение static_cast<V>(tmp)
462 Возвращает true
```

<a id="sym-1992892"></a>

## base::internal::CheckedNumericState::CheckedNumericState

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math_impl.h, строка 520 · function

```
base::internal::CheckedNumericState::CheckedNumericState(Src value=0,bool is_valid=true)
```

AST · строки 520–524

```
521 Инициализирует — : is_valid_(is_valid && IsValueInRangeForNumericType<T>(value)), value_(WellDefinedConversionOrZero(value, is_valid_))
523 Операция — static_assert(std::is_arithmetic<Src>::value, "Argument must be numeric.");
```

<a id="sym-1992893"></a>

## base::internal::CheckedNumericState::CheckedNumericState

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math_impl.h, строка 527 · function

```
base::internal::CheckedNumericState::CheckedNumericState(const CheckedNumericState<Src> & rhs)
```

AST · строки 527–528

```
528 Инициализирует — : CheckedNumericState(rhs.value(), rhs.is_valid())
528 Пустое тело функции.
```

<a id="sym-1992894"></a>

## base::internal::CheckedNumericState::is_valid

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math_impl.h, строка 530 · function

```
bool base::internal::CheckedNumericState::is_valid() const
```

AST · строки 530–530

```
530 Возвращает is_valid_
```

<a id="sym-1992895"></a>

## base::internal::CheckedNumericState::value

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math_impl.h, строка 532 · function

```
T base::internal::CheckedNumericState::value() const
```

AST · строки 532–532

```
532 Возвращает value_
```

<a id="sym-1992896"></a>

## base::internal::CheckedNumericState::WellDefinedConversionOrZero

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math_impl.h, строка 537 · function

```
T base::internal::CheckedNumericState::WellDefinedConversionOrZero(Src value,bool is_valid)
```

AST · строки 537–542

```
538 Операция — using SrcType = typename internal::UnderlyingType<Src>::type;
539 Возвращает (std::is_integral<SrcType>::value || is_valid) ? static_cast<T>(value) : 0
```

<a id="sym-1992897"></a>

## base::internal::CheckedNumericState::CheckedNumericState

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math_impl.h, строка 556 · function

```
base::internal::CheckedNumericState::CheckedNumericState(Src value=0.0,bool is_valid=true)
```

AST · строки 556–559

```
557 Инициализирует — : value_(WellDefinedConversionOrNaN( value, is_valid && IsValueInRangeForNumericType<T>(value)))
559 Пустое тело функции.
```

<a id="sym-1992898"></a>

## base::internal::CheckedNumericState::CheckedNumericState

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math_impl.h, строка 562 · function

```
base::internal::CheckedNumericState::CheckedNumericState(const CheckedNumericState<Src> & rhs)
```

AST · строки 562–563

```
563 Инициализирует — : CheckedNumericState(rhs.value(), rhs.is_valid())
563 Пустое тело функции.
```

<a id="sym-1992899"></a>

## base::internal::CheckedNumericState::is_valid

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math_impl.h, строка 565 · function

```
bool base::internal::CheckedNumericState::is_valid() const
```

AST · строки 565–571

```
567 Возвращает IsConstantEvaluated() ? value_ <= std::numeric_limits<T>::max() && value_ >= std::numeric_limits<T>::lowest() : std::isfinite(value_)
```

<a id="sym-1992900"></a>

## base::internal::CheckedNumericState::value

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math_impl.h, строка 573 · function

```
T base::internal::CheckedNumericState::value() const
```

AST · строки 573–573

```
573 Возвращает value_
```

<a id="sym-1992901"></a>

## base::internal::CheckedNumericState::WellDefinedConversionOrNaN

Source/ThirdParty/WebRTC/5414/Include/base/numerics/checked_math_impl.h, строка 578 · function

```
T base::internal::CheckedNumericState::WellDefinedConversionOrNaN(Src value,bool is_valid)
```

AST · строки 578–585

```
579 Операция — using SrcType = typename internal::UnderlyingType<Src>::type;
580 Возвращает (StaticDstRangeRelationToSrcRange<T, SrcType>::value == NUMERIC_RANGE_CONTAINED || is_valid) ? static_cast<T>(value) : std::numeric_limits<T>::quiet_NaN()
```

<a id="sym-1992902"></a>

## base::internal::ClampedNumeric::ClampedNumeric

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 26 · function

```
base::internal::ClampedNumeric::ClampedNumeric()
```

AST · строки 26–26

```
26 Инициализирует — : value_(0)
26 Пустое тело функции.
```

<a id="sym-1992903"></a>

## base::internal::ClampedNumeric::ClampedNumeric

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 30 · function

```
base::internal::ClampedNumeric::ClampedNumeric(const ClampedNumeric<Src> & rhs)
```

AST · строки 30–31

```
31 Инициализирует — : value_(saturated_cast<T>(rhs.value_))
31 Пустое тело функции.
```

<a id="sym-1992904"></a>

## base::internal::ClampedNumeric::ClampedNumeric

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 40 · function

```
base::internal::ClampedNumeric::ClampedNumeric(T value)
```

AST · строки 40–40

```
40 Инициализирует — : value_(value)
40 Пустое тело функции.
```

<a id="sym-1992905"></a>

## base::internal::ClampedNumeric::ClampedNumeric

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 46 · function

```
base::internal::ClampedNumeric::ClampedNumeric(Src value)
```

AST · строки 46–48

```
46 Инициализирует — : value_(saturated_cast<T>(value))
47 Операция — static_assert(UnderlyingType<Src>::is_numeric, "Argument must be numeric.");
```

<a id="sym-1992906"></a>

## base::internal::ClampedNumeric::ClampedNumeric

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 54 · function

```
base::internal::ClampedNumeric::ClampedNumeric(StrictNumeric<Src> value)
```

AST · строки 54–55

```
55 Инициализирует — : value_(saturated_cast<T>(static_cast<Src>(value)))
55 Пустое тело функции.
```

<a id="sym-1992907"></a>

## base::internal::ClampedNumeric::Cast

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 60 · function

```
ClampedNumeric<typename UnderlyingType<Dst>::type> base::internal::ClampedNumeric::Cast() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 60–62

```
61 Возвращает *this
```

<a id="sym-1992908"></a>

## base::internal::ClampedNumeric::operator +=

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 66 · prototype

```
ClampedNumeric & base::internal::ClampedNumeric::operator +=(const Src rhs)
```

Комментарий исходника

```
Prototypes for the supported arithmetic operator overloads.
```

<a id="sym-1992909"></a>

## base::internal::ClampedNumeric::operator -=

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 68 · prototype

```
ClampedNumeric & base::internal::ClampedNumeric::operator -=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992910"></a>

## base::internal::ClampedNumeric::operator *=

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 70 · prototype

```
ClampedNumeric & base::internal::ClampedNumeric::operator *=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992911"></a>

## base::internal::ClampedNumeric::operator /=

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 72 · prototype

```
ClampedNumeric & base::internal::ClampedNumeric::operator /=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992912"></a>

## base::internal::ClampedNumeric::operator %=

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 74 · prototype

```
ClampedNumeric & base::internal::ClampedNumeric::operator %=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992913"></a>

## base::internal::ClampedNumeric::operator <<=

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 76 · prototype

```
ClampedNumeric & base::internal::ClampedNumeric::operator <<=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992914"></a>

## base::internal::ClampedNumeric::operator >>=

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 78 · prototype

```
ClampedNumeric & base::internal::ClampedNumeric::operator >>=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992915"></a>

## base::internal::ClampedNumeric::operator &=

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 80 · prototype

```
ClampedNumeric & base::internal::ClampedNumeric::operator &=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992916"></a>

## base::internal::ClampedNumeric::operator |=

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 82 · prototype

```
ClampedNumeric & base::internal::ClampedNumeric::operator |=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992917"></a>

## base::internal::ClampedNumeric::operator ^=

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 84 · prototype

```
ClampedNumeric & base::internal::ClampedNumeric::operator ^=(const Src rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1992918"></a>

## base::internal::ClampedNumeric::operator -

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 86 · function

```
ClampedNumeric base::internal::ClampedNumeric::operator -() const
```

AST · строки 86–90

```
89 Возвращает ClampedNumeric<T>(SaturatedNegWrapper(value_))
```

<a id="sym-1992919"></a>

## base::internal::ClampedNumeric::operator ~

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 92 · function

```
ClampedNumeric base::internal::ClampedNumeric::operator ~() const
```

AST · строки 92–94

```
93 Возвращает ClampedNumeric<decltype(InvertWrapper(T()))>(InvertWrapper(value_))
```

<a id="sym-1992920"></a>

## base::internal::ClampedNumeric::Abs

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 96 · function

```
ClampedNumeric base::internal::ClampedNumeric::Abs() const
```

AST · строки 96–100

```
99 Возвращает ClampedNumeric<T>(SaturatedAbsWrapper(value_))
```

<a id="sym-1992921"></a>

## base::internal::ClampedNumeric::Max

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 103 · function

```
ClampedNumeric<typename MathWrapper<ClampedMaxOp,T,U>::type> base::internal::ClampedNumeric::Max(const U rhs) const
```

AST · строки 103–108

```
105 Операция — using result_type = typename MathWrapper<ClampedMaxOp, T, U>::type;
106 Возвращает ClampedNumeric<result_type>( ClampedMaxOp<T, U>::Do(value_, Wrapper<U>::value(rhs)))
```

<a id="sym-1992922"></a>

## base::internal::ClampedNumeric::Min

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 111 · function

```
ClampedNumeric<typename MathWrapper<ClampedMinOp,T,U>::type> base::internal::ClampedNumeric::Min(const U rhs) const
```

AST · строки 111–116

```
113 Операция — using result_type = typename MathWrapper<ClampedMinOp, T, U>::type;
114 Возвращает ClampedNumeric<result_type>( ClampedMinOp<T, U>::Do(value_, Wrapper<U>::value(rhs)))
```

<a id="sym-1992923"></a>

## base::internal::ClampedNumeric::UnsignedAbs

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 122 · function

```
ClampedNumeric<typename UnsignedOrFloatForSize<T>::type> base::internal::ClampedNumeric::UnsignedAbs() const
```

AST · строки 122–125

```
123 Возвращает ClampedNumeric<typename UnsignedOrFloatForSize<T>::type>( SafeUnsignedAbs(value_))
```

<a id="sym-1992924"></a>

## base::internal::ClampedNumeric::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 127 · function

```
ClampedNumeric & base::internal::ClampedNumeric::operator ++()
```

Границы Ctags · строки 127–130

```
128 Обновляет *this операцией += с 1
129 Возвращает *this
```

<a id="sym-1992925"></a>

## base::internal::ClampedNumeric::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 132 · function

```
ClampedNumeric base::internal::ClampedNumeric::operator ++(int)
```

AST · строки 132–136

```
133 Объявляет — ClampedNumeric value = *this;
134 Обновляет *this операцией += с 1
135 Возвращает value
```

<a id="sym-1992926"></a>

## base::internal::ClampedNumeric::operator --

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 138 · function

```
ClampedNumeric & base::internal::ClampedNumeric::operator --()
```

Границы Ctags · строки 138–141

```
139 Обновляет *this операцией -= с 1
140 Возвращает *this
```

<a id="sym-1992927"></a>

## base::internal::ClampedNumeric::operator --

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 143 · function

```
ClampedNumeric base::internal::ClampedNumeric::operator --(int)
```

AST · строки 143–147

```
144 Объявляет — ClampedNumeric value = *this;
145 Обновляет *this операцией -= с 1
146 Возвращает value
```

<a id="sym-1992928"></a>

## base::internal::ClampedNumeric::MathOp

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 154 · function

```
ClampedNumeric base::internal::ClampedNumeric::MathOp(const L lhs,const R rhs)
```

AST · строки 154–158

```
155 Операция — using Math = typename MathWrapper<M, L, R>::math;
156 Возвращает ClampedNumeric<T>( Math::template Do<T>(Wrapper<L>::value(lhs), Wrapper<R>::value(rhs)))
```

<a id="sym-1992929"></a>

## base::internal::ClampedNumeric::MathOp

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 162 · function

```
ClampedNumeric & base::internal::ClampedNumeric::MathOp(const R rhs)
```

Границы Ctags · строки 162–167

```
163 Операция — using Math = typename MathWrapper<M, T, R>::math;
164 Записывает в *this значение ClampedNumeric<T>(Math::template Do<T>(value_, Wrapper<R>::value(rhs)))
166 Возвращает *this
```

<a id="sym-1992930"></a>

## base::internal::ClampedNumeric::operator Dst

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 170 · function

```
base::internal::ClampedNumeric::operator Dst() const
```

Границы Ctags · строки 170–173

```
171 Возвращает saturated_cast<typename ArithmeticOrUnderlyingEnum<Dst>::type>( value_)
```

<a id="sym-1992931"></a>

## base::internal::ClampedNumeric::RawValue

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 178 · function

```
T base::internal::ClampedNumeric::RawValue() const
```

AST · строки 178–178

```
178 Возвращает value_
```

<a id="sym-1992932"></a>

## base::internal::ClampedNumeric::Wrapper::value

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 187 · function

```
UnderlyingType<Src>::type base::internal::ClampedNumeric::Wrapper::value(Src value)
```

AST · строки 187–189

```
188 Возвращает value
```

<a id="sym-1992933"></a>

## base::internal::MakeClampedNum

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 196 · function

```
ClampedNumeric<typename UnderlyingType<T>::type> base::internal::MakeClampedNum(const T value)
```

AST · строки 196–199

```
198 Возвращает value
```

<a id="sym-1992934"></a>

## base::internal::ClampMathOp

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 205 · function

```
ClampedNumeric<typename MathWrapper<M,L,R>::type> base::internal::ClampMathOp(const L lhs,const R rhs)
```

AST · строки 205–211

```
208 Операция — using Math = typename MathWrapper<M, L, R>::math;
209 Возвращает ClampedNumeric<typename Math::result_type>::template MathOp<M>(lhs, rhs)
```

<a id="sym-1992935"></a>

## base::internal::ClampMathOp

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math.h, строка 218 · function

```
auto base::internal::ClampMathOp(const L lhs,const R rhs,const Args...args)
```

AST · строки 218–220

```
219 Возвращает ClampMathOp<M>(ClampMathOp<M>(lhs, rhs), args...)
```

<a id="sym-1992936"></a>

## base::internal::SaturatedNegWrapper

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math_impl.h, строка 27 · function

```
T base::internal::SaturatedNegWrapper(T value)
```

AST · строки 27–33

```
28 Возвращает IsConstantEvaluated() || !ClampedNegFastOp<T>::is_supported ? (NegateWrapper(value) != std::numeric_limits<T>::lowest() ? NegateWrapper(value) : std::numeric_limits<T>::max()) : ClampedNegFastOp<T>::Do(value)
```

<a id="sym-1992937"></a>

## base::internal::SaturatedNegWrapper

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math_impl.h, строка 38 · function

```
T base::internal::SaturatedNegWrapper(T value)
```

Возвращает результат T с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–40

```
39 Возвращает T(0)
```

<a id="sym-1992938"></a>

## base::internal::SaturatedNegWrapper

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math_impl.h, строка 45 · function

```
T base::internal::SaturatedNegWrapper(T value)
```

AST · строки 45–47

```
46 Возвращает -value
```

<a id="sym-1992939"></a>

## base::internal::SaturatedAbsWrapper

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math_impl.h, строка 51 · function

```
T base::internal::SaturatedAbsWrapper(T value)
```

AST · строки 51–63

```
60 Возвращает static_cast<T>( SafeUnsignedAbs(value) - IsValueNegative<T>(static_cast<T>(SafeUnsignedAbs(value))))
```

<a id="sym-1992940"></a>

## base::internal::SaturatedAbsWrapper

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math_impl.h, строка 68 · function

```
T base::internal::SaturatedAbsWrapper(T value)
```

AST · строки 68–70

```
69 Возвращает value < 0 ? -value : value
```

<a id="sym-1992941"></a>

## base::internal::ClampedAddOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math_impl.h, строка 82 · function

```
V base::internal::ClampedAddOp::Do(T x,U y)
```

AST · строки 82–95

```
83 Если (!IsConstantEvaluated() && ClampedAddFastOp<T, U>::is_supported)
84   Возвращает ClampedAddFastOp<T, U>::template Do<V>(x, y)
86 Операция — static_assert(std::is_same<V, result_type>::value || IsTypeInRangeForNumericType<U, V>::value, "The saturation result cannot be determined from the " "provided types.");
90 Объявляет — const V saturated = CommonMaxOrMin<V>(IsValueNegative(y));
91 Объявляет — V result = {};
92 Возвращает BASE_NUMERICS_LIKELY((CheckedAddOp<T, U>::Do(x, y, &result))) ? result : saturated
```

<a id="sym-1992942"></a>

## base::internal::ClampedSubOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math_impl.h, строка 108 · function

```
V base::internal::ClampedSubOp::Do(T x,U y)
```

AST · строки 108–121

```
109 Если (!IsConstantEvaluated() && ClampedSubFastOp<T, U>::is_supported)
110   Возвращает ClampedSubFastOp<T, U>::template Do<V>(x, y)
112 Операция — static_assert(std::is_same<V, result_type>::value || IsTypeInRangeForNumericType<U, V>::value, "The saturation result cannot be determined from the " "provided types.");
116 Объявляет — const V saturated = CommonMaxOrMin<V>(!IsValueNegative(y));
117 Объявляет — V result = {};
118 Возвращает BASE_NUMERICS_LIKELY((CheckedSubOp<T, U>::Do(x, y, &result))) ? result : saturated
```

<a id="sym-1992943"></a>

## base::internal::ClampedMulOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math_impl.h, строка 134 · function

```
V base::internal::ClampedMulOp::Do(T x,U y)
```

AST · строки 134–144

```
135 Если (!IsConstantEvaluated() && ClampedMulFastOp<T, U>::is_supported)
136   Возвращает ClampedMulFastOp<T, U>::template Do<V>(x, y)
138 Объявляет — V result = {};
139 Объявляет — const V saturated = CommonMaxOrMin<V>(IsValueNegative(x) ^ IsValueNegative(y));
141 Возвращает BASE_NUMERICS_LIKELY((CheckedMulOp<T, U>::Do(x, y, &result))) ? result : saturated
```

<a id="sym-1992944"></a>

## base::internal::ClampedDivOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math_impl.h, строка 157 · function

```
V base::internal::ClampedDivOp::Do(T x,U y)
```

AST · строки 157–164

```
158 Объявляет — V result = {};
159 Если (BASE_NUMERICS_LIKELY((CheckedDivOp<T, U>::Do(x, y, &result))))
160   Возвращает result
162 Возвращает x ? CommonMaxOrMin<V>(IsValueNegative(x) ^ IsValueNegative(y)) : SaturationDefaultLimits<V>::NaN()
```

<a id="sym-1992945"></a>

## base::internal::ClampedModOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math_impl.h, строка 177 · function

```
V base::internal::ClampedModOp::Do(T x,U y)
```

AST · строки 177–182

```
178 Объявляет — V result = {};
179 Возвращает BASE_NUMERICS_LIKELY((CheckedModOp<T, U>::Do(x, y, &result))) ? result : x
```

<a id="sym-1992946"></a>

## base::internal::ClampedLshOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math_impl.h, строка 197 · function

```
V base::internal::ClampedLshOp::Do(T x,U shift)
```

AST · строки 197–207

```
198 Операция — static_assert(!std::is_signed<U>::value, "Shift value must be unsigned.");
199 Если (BASE_NUMERICS_LIKELY(shift < std::numeric_limits<T>::digits))
201   Объявляет — V result = static_cast<V>(as_unsigned(x) << shift);
203   Если (BASE_NUMERICS_LIKELY(result >> shift == x))
204     Возвращает result
206 Возвращает x ? CommonMaxOrMin<V>(IsValueNegative(x)) : 0
```

<a id="sym-1992947"></a>

## base::internal::ClampedRshOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math_impl.h, строка 221 · function

```
V base::internal::ClampedRshOp::Do(T x,U shift)
```

AST · строки 221–228

```
222 Операция — static_assert(!std::is_signed<U>::value, "Shift value must be unsigned.");
224 Объявляет — const V saturated = as_unsigned(V(0)) - IsValueNegative(x);
225 Возвращает BASE_NUMERICS_LIKELY(shift < IntegerBitsPlusSign<T>::value) ? saturated_cast<V>(x >> shift) : saturated
```

<a id="sym-1992948"></a>

## base::internal::ClampedAndOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math_impl.h, строка 242 · function

```
V base::internal::ClampedAndOp::Do(T x,U y)
```

AST · строки 242–244

```
243 Возвращает static_cast<result_type>(x) & static_cast<result_type>(y)
```

<a id="sym-1992949"></a>

## base::internal::ClampedOrOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math_impl.h, строка 259 · function

```
V base::internal::ClampedOrOp::Do(T x,U y)
```

AST · строки 259–261

```
260 Возвращает static_cast<result_type>(x) | static_cast<result_type>(y)
```

<a id="sym-1992950"></a>

## base::internal::ClampedXorOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math_impl.h, строка 276 · function

```
V base::internal::ClampedXorOp::Do(T x,U y)
```

AST · строки 276–278

```
277 Возвращает static_cast<result_type>(x) ^ static_cast<result_type>(y)
```

<a id="sym-1992951"></a>

## base::internal::ClampedMaxOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math_impl.h, строка 292 · function

```
V base::internal::ClampedMaxOp::Do(T x,U y)
```

AST · строки 292–295

```
293 Возвращает IsGreater<T, U>::Test(x, y) ? saturated_cast<V>(x) : saturated_cast<V>(y)
```

<a id="sym-1992952"></a>

## base::internal::ClampedMinOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/clamped_math_impl.h, строка 309 · function

```
V base::internal::ClampedMinOp::Do(T x,U y)
```

AST · строки 309–312

```
310 Возвращает IsLess<T, U>::Test(x, y) ? saturated_cast<V>(x) : saturated_cast<V>(y)
```

<a id="sym-1992953"></a>

## base::internal::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/numerics/ostream_operators.h, строка 20 · function

```
std::ostream & base::internal::operator <<(std::ostream & os,const StrictNumeric<T> & value)
```

Границы Ctags · строки 20–23

```
21 Операция — os << static_cast<T>(value)
22 Возвращает os
```

<a id="sym-1992954"></a>

## base::internal::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/numerics/ostream_operators.h, строка 27 · function

```
std::ostream & base::internal::operator <<(std::ostream & os,const ClampedNumeric<T> & value)
```

Границы Ctags · строки 27–30

```
28 Операция — os << static_cast<T>(value)
29 Возвращает os
```

<a id="sym-1992955"></a>

## base::IsApproximatelyEqual

Source/ThirdParty/WebRTC/5414/Include/base/numerics/ranges.h, строка 14 · function

```
bool base::IsApproximatelyEqual(T lhs,T rhs,T tolerance)
```

AST · строки 14–17

```
15 Операция — static_assert(std::is_arithmetic<T>::value, "Argument must be arithmetic");
16 Возвращает std::abs(rhs - lhs) <= tolerance
```

<a id="sym-1992956"></a>

## base::internal::SaturateFastAsmOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions.h, строка 34 · function

```
Dst base::internal::SaturateFastAsmOp::Do(Src)
```

AST · строки 34–37

```
36 Возвращает CheckOnFailure::template HandleFailure<Dst>()
```

<a id="sym-1992957"></a>

## base::internal::IsValueInRangeFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions.h, строка 47 · function

```
bool base::internal::IsValueInRangeFastOp::Do(Src value)
```

AST · строки 47–50

```
49 Возвращает CheckOnFailure::template HandleFailure<bool>()
```

<a id="sym-1992958"></a>

## base::internal::IsValueInRangeFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions.h, строка 64 · function

```
bool base::internal::IsValueInRangeFastOp::Do(Src value)
```

AST · строки 64–68

```
67 Возвращает value == static_cast<Dst>(value)
```

<a id="sym-1992959"></a>

## base::internal::IsValueInRangeFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions.h, строка 82 · function

```
bool base::internal::IsValueInRangeFastOp::Do(Src value)
```

AST · строки 82–86

```
85 Возвращает as_unsigned(value) <= as_unsigned(CommonMax<Src, Dst>())
```

<a id="sym-1992960"></a>

## base::internal::IsValueInRangeForNumericType

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions.h, строка 92 · function

```
bool base::internal::IsValueInRangeForNumericType(Src value)
```

AST · строки 92–100

```
93 Операция — using SrcType = typename internal::UnderlyingType<Src>::type;
94 Возвращает internal::IsValueInRangeFastOp<Dst, SrcType>::is_supported ? internal::IsValueInRangeFastOp<Dst, SrcType>::Do( static_cast<SrcType>(value)) : internal::DstRangeRelationToSrcRange<Dst>( static_cast<SrcType>(value)) .IsValid()
```

<a id="sym-1992961"></a>

## base::internal::checked_cast

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions.h, строка 108 · function

```
Dst base::internal::checked_cast(Src value)
```

AST · строки 108–115

```
111 Операция — using SrcType = typename internal::UnderlyingType<Src>::type;
112 Возвращает BASE_NUMERICS_LIKELY((IsValueInRangeForNumericType<Dst>(value))) ? static_cast<Dst>(static_cast<SrcType>(value)) : CheckHandler::template HandleFailure<Dst>()
```

<a id="sym-1992962"></a>

## base::internal::SaturationDefaultLimits::NaN

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions.h, строка 122 · function

```
T base::internal::SaturationDefaultLimits::NaN()
```

AST · строки 122–128

```
123 Если (std::numeric_limits<T>::has_quiet_NaN)
124   Возвращает std::numeric_limits<T>::quiet_NaN()
125 Иначе
126   Возвращает T()
```

<a id="sym-1992963"></a>

## base::internal::SaturationDefaultLimits::Overflow

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions.h, строка 130 · function

```
T base::internal::SaturationDefaultLimits::Overflow()
```

AST · строки 130–136

```
131 Если (std::numeric_limits<T>::has_infinity)
132   Возвращает std::numeric_limits<T>::infinity()
133 Иначе
134   Возвращает std::numeric_limits<T>::max()
```

<a id="sym-1992964"></a>

## base::internal::SaturationDefaultLimits::Underflow

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions.h, строка 138 · function

```
T base::internal::SaturationDefaultLimits::Underflow()
```

AST · строки 138–144

```
139 Если (std::numeric_limits<T>::has_infinity)
140   Возвращает std::numeric_limits<T>::infinity() * -1
141 Иначе
142   Возвращает std::numeric_limits<T>::lowest()
```

<a id="sym-1992965"></a>

## base::internal::saturated_cast_impl

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions.h, строка 148 · function

```
Dst base::internal::saturated_cast_impl(Src value,RangeCheck constraint)
```

AST · строки 148–158

```
151 Возвращает !constraint.IsOverflowFlagSet() ? (!constraint.IsUnderflowFlagSet() ? static_cast<Dst>(value) : S<Dst>::Underflow()) // Skip this check for integral Src, which cannot be NaN. : (std::is_integral<Src>::value || !constraint.IsUnderflowFlagSet() ? S<Dst>::Overflow() : S<Dst>::NaN())
```

<a id="sym-1992966"></a>

## base::internal::SaturateFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions.h, строка 166 · function

```
Dst base::internal::SaturateFastOp::Do(Src value)
```

AST · строки 166–169

```
168 Возвращает CheckOnFailure::template HandleFailure<Dst>()
```

<a id="sym-1992967"></a>

## base::internal::SaturateFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions.h, строка 180 · function

```
Dst base::internal::SaturateFastOp::Do(Src value)
```

AST · строки 180–182

```
181 Возвращает SaturateFastAsmOp<Dst, Src>::Do(value)
```

<a id="sym-1992968"></a>

## base::internal::SaturateFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions.h, строка 193 · function

```
Dst base::internal::SaturateFastOp::Do(Src value)
```

AST · строки 193–203

```
197 Объявляет — const Dst saturated = CommonMaxOrMin<Dst, Src>( IsMaxInRangeForNumericType<Dst, Src>() || (!IsMinInRangeForNumericType<Dst, Src>() && IsValueNegative(value)));
200 Возвращает BASE_NUMERICS_LIKELY(IsValueInRangeForNumericType<Dst>(value)) ? static_cast<Dst>(value) : saturated
```

<a id="sym-1992969"></a>

## base::internal::saturated_cast

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions.h, строка 213 · function

```
Dst base::internal::saturated_cast(Src value)
```

AST · строки 213–223

```
214 Операция — using SrcType = typename UnderlyingType<Src>::type;
215 Возвращает !IsConstantEvaluated() && SaturateFastOp<Dst, SrcType>::is_supported && std::is_same<SaturationHandler<Dst>, SaturationDefaultLimits<Dst>>::value ? SaturateFastOp<Dst, SrcType>::Do(static_cast<SrcType>(value)) : saturated_cast_impl<Dst, SaturationHandler, SrcType>( static_cast<SrcType>(value), DstRangeRelationToSrcRange<Dst, SaturationHandler, SrcType>( static_cast<SrcType>(value)))
```

<a id="sym-1992970"></a>

## base::internal::strict_cast

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions.h, строка 229 · function

```
Dst base::internal::strict_cast(Src value)
```

AST · строки 229–246

```
230 Операция — using SrcType = typename UnderlyingType<Src>::type;
231 Операция — static_assert(UnderlyingType<Src>::is_numeric, "Argument must be numeric.");
232 Операция — static_assert(std::is_arithmetic<Dst>::value, "Result must be numeric.");
240 Операция — static_assert(StaticDstRangeRelationToSrcRange<Dst, SrcType>::value == NUMERIC_RANGE_CONTAINED, "The source type is out of range for the destination type. " "Please see strict_cast<> comments for more information.");
245 Возвращает static_cast<Dst>(static_cast<SrcType>(value))
```

<a id="sym-1992971"></a>

## base::internal::StrictNumeric::StrictNumeric

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions.h, строка 280 · function

```
base::internal::StrictNumeric::StrictNumeric()
```

AST · строки 280–280

```
280 Инициализирует — : value_(0)
280 Пустое тело функции.
```

<a id="sym-1992972"></a>

## base::internal::StrictNumeric::StrictNumeric

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions.h, строка 284 · function

```
base::internal::StrictNumeric::StrictNumeric(const StrictNumeric<Src> & rhs)
```

AST · строки 284–285

```
285 Инициализирует — : value_(strict_cast<T>(rhs.value_))
285 Пустое тело функции.
```

<a id="sym-1992973"></a>

## base::internal::StrictNumeric::StrictNumeric

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions.h, строка 291 · function

```
base::internal::StrictNumeric::StrictNumeric(T value)
```

AST · строки 291–291

```
291 Инициализирует — : value_(value)
291 Пустое тело функции.
```

<a id="sym-1992974"></a>

## base::internal::StrictNumeric::StrictNumeric

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions.h, строка 297 · function

```
base::internal::StrictNumeric::StrictNumeric(Src value)
```

AST · строки 297–297

```
297 Инициализирует — : value_(strict_cast<T>(value))
297 Пустое тело функции.
```

<a id="sym-1992975"></a>

## base::internal::StrictNumeric::operator Dst

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions.h, строка 314 · function

```
base::internal::StrictNumeric::operator Dst() const
```

Границы Ctags · строки 314–316

```
315 Возвращает static_cast<typename ArithmeticOrUnderlyingEnum<Dst>::type>(value_)
```

<a id="sym-1992976"></a>

## base::internal::MakeStrictNum

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions.h, строка 325 · function

```
StrictNumeric<typename UnderlyingType<T>::type> base::internal::MakeStrictNum(const T value)
```

AST · строки 325–328

```
327 Возвращает value
```

<a id="sym-1992977"></a>

## base::internal::SaturateFastAsmOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_arm_impl.h, строка 27 · function

```
Dst base::internal::SaturateFastAsmOp::Do(Src value)
```

AST · строки 27–45

```
28 Объявляет — int32_t src = value;
29 Объявляет — typename std::conditional<std::is_signed<Dst>::value, int32_t, uint32_t>::type result;
31 Если (std::is_signed<Dst>::value)
32   Операция — asm("ssat %[dst], %[shift], %[src]" : [dst] "=r"(result) : [src] "r"(src), [shift] "n"(IntegerBitsPlusSign<Dst>::value <= 32 ? IntegerBitsPlusSign<Dst>::value : 32))
37 Иначе
38   Операция — asm("usat %[dst], %[shift], %[src]" : [dst] "=r"(result) : [src] "r"(src), [shift] "n"(IntegerBitsPlusSign<Dst>::value < 32 ? IntegerBitsPlusSign<Dst>::value : 31))
44 Возвращает static_cast<Dst>(result)
```

<a id="sym-1992978"></a>

## base::internal::IsValueNegative

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 52 · function

```
bool base::internal::IsValueNegative(T value)
```

AST · строки 52–55

```
53 Операция — static_assert(std::is_arithmetic<T>::value, "Argument must be numeric.");
54 Возвращает value < 0
```

<a id="sym-1992979"></a>

## base::internal::IsValueNegative

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 59 · function

```
bool base::internal::IsValueNegative(T)
```

AST · строки 59–62

```
60 Операция — static_assert(std::is_arithmetic<T>::value, "Argument must be numeric.");
61 Возвращает false
```

<a id="sym-1992980"></a>

## base::internal::ConditionalNegate

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 68 · function

```
std::make_signed<T>::type base::internal::ConditionalNegate(T x,bool is_negative)
```

AST · строки 68–77

```
71 Операция — static_assert(std::is_integral<T>::value, "Type must be integral");
72 Операция — using SignedT = typename std::make_signed<T>::type;
73 Операция — using UnsignedT = typename std::make_unsigned<T>::type;
74 Возвращает static_cast<SignedT>((static_cast<UnsignedT>(x) ^ static_cast<UnsignedT>(-SignedT(is_negative))) + is_negative)
```

<a id="sym-1992981"></a>

## base::internal::SafeUnsignedAbs

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 81 · function

```
std::make_unsigned<T>::type base::internal::SafeUnsignedAbs(T value)
```

AST · строки 81–87

```
82 Операция — static_assert(std::is_integral<T>::value, "Type must be integral");
83 Операция — using UnsignedT = typename std::make_unsigned<T>::type;
84 Возвращает IsValueNegative(value) ? static_cast<UnsignedT>(0u - static_cast<UnsignedT>(value)) : static_cast<UnsignedT>(value)
```

<a id="sym-1992982"></a>

## base::internal::CheckOnFailure::HandleFailure

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 107 · function

```
T base::internal::CheckOnFailure::HandleFailure()
```

AST · строки 107–116

```
108 Ветка препроцессора — #if defined(_MSC_VER)
109   Вызывает __debugbreak()
110   Ветка препроцессора — #elif defined(__GNUC__) || defined(__clang__)
111     Вызывает __builtin_trap()
112     Ветка препроцессора — #else
113       Операция — ((void)(*(volatile char*)0 = 0))
115 Возвращает T()
```

<a id="sym-1992983"></a>

## base::internal::RangeCheck::RangeCheck

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 183 · function

```
base::internal::RangeCheck::RangeCheck(bool is_in_lower_bound,bool is_in_upper_bound)
```

AST · строки 183–184

```
184 Инициализирует — : is_underflow_(!is_in_lower_bound), is_overflow_(!is_in_upper_bound)
184 Пустое тело функции.
```

<a id="sym-1992984"></a>

## base::internal::RangeCheck::RangeCheck

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 185 · function

```
base::internal::RangeCheck::RangeCheck()
```

AST · строки 185–185

```
185 Инициализирует — : is_underflow_(false), is_overflow_(false)
185 Пустое тело функции.
```

<a id="sym-1992985"></a>

## base::internal::RangeCheck::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 186 · function

```
bool base::internal::RangeCheck::IsValid() const
```

AST · строки 186–186

```
186 Возвращает !is_overflow_ && !is_underflow_
```

<a id="sym-1992986"></a>

## base::internal::RangeCheck::IsInvalid

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 187 · function

```
bool base::internal::RangeCheck::IsInvalid() const
```

AST · строки 187–187

```
187 Возвращает is_overflow_ && is_underflow_
```

<a id="sym-1992987"></a>

## base::internal::RangeCheck::IsOverflow

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 188 · function

```
bool base::internal::RangeCheck::IsOverflow() const
```

AST · строки 188–188

```
188 Возвращает is_overflow_ && !is_underflow_
```

<a id="sym-1992988"></a>

## base::internal::RangeCheck::IsUnderflow

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 189 · function

```
bool base::internal::RangeCheck::IsUnderflow() const
```

AST · строки 189–189

```
189 Возвращает !is_overflow_ && is_underflow_
```

<a id="sym-1992989"></a>

## base::internal::RangeCheck::IsOverflowFlagSet

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 190 · function

```
bool base::internal::RangeCheck::IsOverflowFlagSet() const
```

AST · строки 190–190

```
190 Возвращает is_overflow_
```

<a id="sym-1992990"></a>

## base::internal::RangeCheck::IsUnderflowFlagSet

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 191 · function

```
bool base::internal::RangeCheck::IsUnderflowFlagSet() const
```

AST · строки 191–191

```
191 Возвращает is_underflow_
```

<a id="sym-1992991"></a>

## base::internal::RangeCheck::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 192 · function

```
bool base::internal::RangeCheck::operator ==(const RangeCheck rhs) const
```

AST · строки 192–195

```
193 Возвращает is_underflow_ == rhs.is_underflow_ && is_overflow_ == rhs.is_overflow_
```

<a id="sym-1992992"></a>

## base::internal::RangeCheck::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 196 · function

```
bool base::internal::RangeCheck::operator !=(const RangeCheck rhs) const
```

AST · строки 196–198

```
197 Возвращает !(*this == rhs)
```

<a id="sym-1992993"></a>

## base::internal::NarrowingRange::Adjust

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 245 · function

```
T base::internal::NarrowingRange::Adjust(T value)
```

AST · строки 245–252

```
246 Операция — static_assert(std::is_same<T, Dst>::value, "");
247 Операция — static_assert(kShift < DstLimits::digits, "");
248 Операция — using UnsignedDst = typename std::make_unsigned_t<T>;
249 Возвращает static_cast<T>(ConditionalNegate( SafeUnsignedAbs(value) & ~((UnsignedDst{1} << kShift) - UnsignedDst{1}), IsValueNegative(value)))
```

<a id="sym-1992994"></a>

## base::internal::NarrowingRange::Adjust

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 257 · function

```
T base::internal::NarrowingRange::Adjust(T value)
```

AST · строки 257–261

```
258 Операция — static_assert(std::is_same<T, Dst>::value, "");
259 Операция — static_assert(kShift == 0, "");
260 Возвращает value
```

<a id="sym-1992995"></a>

## base::internal::NarrowingRange::max

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 263 · function

```
Dst base::internal::NarrowingRange::max()
```

AST · строки 263–263

```
263 Возвращает Adjust(Bounds<Dst>::max())
```

<a id="sym-1992996"></a>

## base::internal::NarrowingRange::lowest

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 264 · function

```
Dst base::internal::NarrowingRange::lowest()
```

AST · строки 264–264

```
264 Возвращает Adjust(Bounds<Dst>::lowest())
```

<a id="sym-1992997"></a>

## base::internal::DstRangeRelationToSrcRangeImpl::Check

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 298 · function

```
RangeCheck base::internal::DstRangeRelationToSrcRangeImpl::Check(Src value)
```

AST · строки 298–306

```
299 Операция — using SrcLimits = std::numeric_limits<Src>;
300 Операция — using DstLimits = NarrowingRange<Dst, Src, Bounds>;
301 Возвращает RangeCheck( static_cast<Dst>(SrcLimits::lowest()) >= DstLimits::lowest() || static_cast<Dst>(value) >= DstLimits::lowest(), static_cast<Dst>(SrcLimits::max()) <= DstLimits::max() || static_cast<Dst>(value) <= DstLimits::max())
```

<a id="sym-1992998"></a>

## base::internal::DstRangeRelationToSrcRangeImpl::Check

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 318 · function

```
RangeCheck base::internal::DstRangeRelationToSrcRangeImpl::Check(Src value)
```

AST · строки 318–321

```
319 Операция — using DstLimits = NarrowingRange<Dst, Src, Bounds>;
320 Возвращает RangeCheck(value >= DstLimits::lowest(), value <= DstLimits::max())
```

<a id="sym-1992999"></a>

## base::internal::DstRangeRelationToSrcRangeImpl::Check

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 333 · function

```
RangeCheck base::internal::DstRangeRelationToSrcRangeImpl::Check(Src value)
```

AST · строки 333–338

```
334 Операция — using DstLimits = NarrowingRange<Dst, Src, Bounds>;
335 Возвращает RangeCheck( DstLimits::lowest() == Dst(0) || value >= DstLimits::lowest(), value <= DstLimits::max())
```

<a id="sym-1993000"></a>

## base::internal::DstRangeRelationToSrcRangeImpl::Check

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 349 · function

```
RangeCheck base::internal::DstRangeRelationToSrcRangeImpl::Check(Src value)
```

AST · строки 349–357

```
350 Операция — using DstLimits = NarrowingRange<Dst, Src, Bounds>;
351 Операция — using Promotion = decltype(Src() + Dst());
352 Возвращает RangeCheck(DstLimits::lowest() <= Dst(0) || static_cast<Promotion>(value) >= static_cast<Promotion>(DstLimits::lowest()), static_cast<Promotion>(value) <= static_cast<Promotion>(DstLimits::max()))
```

