# Записи 1998001–1999000

[По модулям](README.md) · [Предыдущий том](symbols-1998.md) · [Следующий том](symbols-2000.md)

<a id="sym-1998001"></a>

## base::EvictFileFromSystemCache

Source/ThirdParty/WebRTC/5414/Include/base/test/test_file_util.h, строка 49 · prototype

```
bool base::EvictFileFromSystemCache(const FilePath & file)
```

Комментарий исходника

```
Clear a specific file from the system cache. After this call, trying
to access this file will result in a cold load from the hard drive.
```

<a id="sym-1998002"></a>

## base::DenyFilePermission

Source/ThirdParty/WebRTC/5414/Include/base/test/test_file_util.h, строка 57 · prototype

```
bool base::DenyFilePermission(const FilePath & path,DWORD permission)
```

Комментарий исходника

```
Deny |permission| on the file |path| for the current user. |permission| is an
ACCESS_MASK structure which is defined in
https://msdn.microsoft.com/en-us/library/windows/desktop/aa374892.aspx
Refer to https://msdn.microsoft.com/en-us/library/aa822867.aspx for a list of
possible values.
```

<a id="sym-1998003"></a>

## base::MakeFileUnreadable

Source/ThirdParty/WebRTC/5414/Include/base/test/test_file_util.h, строка 62 · prototype

```
bool base::MakeFileUnreadable(const FilePath & path)
```

Комментарий исходника

```
For testing, make the file unreadable or unwritable.
In POSIX, this does not apply to the root user.
```

<a id="sym-1998004"></a>

## base::MakeFileUnwritable

Source/ThirdParty/WebRTC/5414/Include/base/test/test_file_util.h, строка 63 · prototype

```
bool base::MakeFileUnwritable(const FilePath & path)
```

Комментарий исходника

```
For testing, make the file unreadable or unwritable.
In POSIX, this does not apply to the root user.
```

<a id="sym-1998005"></a>

## base::FilePermissionRestorer::FilePermissionRestorer

Source/ThirdParty/WebRTC/5414/Include/base/test/test_file_util.h, строка 68 · prototype

```
base::FilePermissionRestorer::FilePermissionRestorer(const FilePath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998006"></a>

## base::FilePermissionRestorer::FilePermissionRestorer

Source/ThirdParty/WebRTC/5414/Include/base/test/test_file_util.h, строка 70 · prototype

```
base::FilePermissionRestorer::FilePermissionRestorer(const FilePermissionRestorer &)
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998007"></a>

## base::FilePermissionRestorer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/test_file_util.h, строка 71 · prototype

```
FilePermissionRestorer & base::FilePermissionRestorer::operator =(const FilePermissionRestorer &)
```

Явное объявление · строки 71–71

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998008"></a>

## base::FilePermissionRestorer::~FilePermissionRestorer

Source/ThirdParty/WebRTC/5414/Include/base/test/test_file_util.h, строка 73 · prototype

```
base::FilePermissionRestorer::~FilePermissionRestorer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998009"></a>

## base::InsertImageIntoMediaStore

Source/ThirdParty/WebRTC/5414/Include/base/test/test_file_util.h, строка 85 · prototype

```
FilePath base::InsertImageIntoMediaStore(const FilePath & path)
```

Комментарий исходника

```
Insert an image file into the MediaStore, and retrieve the content URI for
testing purpose.
```

<a id="sym-1998010"></a>

## base::test::TestFuture::TestFuture

Source/ThirdParty/WebRTC/5414/Include/base/test/test_future.h, строка 94 · prototype

```
base::test::TestFuture::TestFuture()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1998011"></a>

## base::test::TestFuture::TestFuture

Source/ThirdParty/WebRTC/5414/Include/base/test/test_future.h, строка 95 · prototype

```
base::test::TestFuture::TestFuture(const TestFuture &)
```

Явное объявление · строки 95–95

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998012"></a>

## base::test::TestFuture::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/test_future.h, строка 96 · prototype

```
TestFuture & base::test::TestFuture::operator =(const TestFuture &)
```

Явное объявление · строки 96–96

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998013"></a>

## base::test::TestFuture::~TestFuture

Source/ThirdParty/WebRTC/5414/Include/base/test/test_future.h, строка 97 · prototype

```
base::test::TestFuture::~TestFuture()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1998014"></a>

## base::test::TestFuture::Wait

Source/ThirdParty/WebRTC/5414/Include/base/test/test_future.h, строка 109 · function

```
bool base::test::TestFuture::Wait()
```

AST · строки 109–118

```
110 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(sequence_checker_)
112 Если (values_)
113   Возвращает true
115 Вызывает run_loop_.Run()
117 Возвращает IsReady()
```

<a id="sym-1998015"></a>

## base::test::TestFuture::IsReady

Source/ThirdParty/WebRTC/5414/Include/base/test/test_future.h, строка 121 · function

```
bool base::test::TestFuture::IsReady() const
```

AST · строки 121–124

```
122 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(sequence_checker_)
123 Возвращает values_.has_value()
```

<a id="sym-1998016"></a>

## base::test::TestFuture::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/test_future.h, строка 137 · function

```
const auto & base::test::TestFuture::Get()
```

Границы Ctags · строки 137–139

```
138 Возвращает std::get<I>(GetTuple())
```

<a id="sym-1998017"></a>

## base::test::TestFuture::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/test_future.h, строка 152 · function

```
const auto & base::test::TestFuture::Get()
```

Границы Ctags · строки 152–154

```
153 Возвращает std::get<Type>(GetTuple())
```

<a id="sym-1998018"></a>

## base::test::TestFuture::GetCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/test_future.h, строка 172 · function

```
base::OnceCallback<void (CallbackArgumentsTypes...)> base::test::TestFuture::GetCallback()
```

AST · строки 172–181

```
173 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(sequence_checker_)
174 Возвращает base::BindOnce( [](WeakPtr<TestFuture<Types...>> future, CallbackArgumentsTypes... values) { if (future) future->SetValue(std::forward<CallbackArgumentsTypes>(values)...); }, weak_ptr_factory_.GetWeakPtr())
```

<a id="sym-1998019"></a>

## base::test::TestFuture::GetCallback::__anonc72112ee0102

Source/ThirdParty/WebRTC/5414/Include/base/test/test_future.h, строка 176 · function

```
base::test::TestFuture::GetCallback::__anonc72112ee0102(WeakPtr<TestFuture<Types...>> future, CallbackArgumentsTypes... values)
```

Лямбда AST · строки 176–179

```
175 Захват лямбды — []
177 Если (future)
178   Вызывает future->SetValue(std::forward<CallbackArgumentsTypes>(values)...)
```

<a id="sym-1998020"></a>

## base::test::TestFuture::GetCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/test_future.h, строка 183 · function

```
base::OnceCallback<void (Types...)> base::test::TestFuture::GetCallback()
```

AST · строки 183–185

```
184 Возвращает GetCallback<Types...>()
```

<a id="sym-1998021"></a>

## base::test::TestFuture::SetValue

Source/ThirdParty/WebRTC/5414/Include/base/test/test_future.h, строка 190 · function

```
void base::test::TestFuture::SetValue(Types...values)
```

AST · строки 190–200

```
191 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(sequence_checker_)
193 Операция — DCHECK(!values_.has_value()) << "The value of a TestFuture can only be set once. If you need to " "handle an ordered stream of result values, use " "|base::test::RepeatingTestFuture|."
198 Записывает в values_ значение std::make_tuple(std::forward<Types>(values)...)
199 Вызывает run_loop_.Quit()
```

<a id="sym-1998022"></a>

## base::test::TestFuture::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/test_future.h, строка 210 · function

```
const FirstType & base::test::TestFuture::Get()
```

Границы Ctags · строки 210–212

```
211 Возвращает std::get<0>(GetTuple())
```

<a id="sym-1998023"></a>

## base::test::TestFuture::Take

Source/ThirdParty/WebRTC/5414/Include/base/test/test_future.h, строка 218 · function

```
FirstType base::test::TestFuture::Take()
```

AST · строки 218–220

```
219 Возвращает std::get<0>(TakeTuple())
```

<a id="sym-1998024"></a>

## base::test::TestFuture::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/test_future.h, строка 230 · function

```
const TupleType & base::test::TestFuture::Get()
```

Возвращает результат GetTuple без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 230–232

```
231 Возвращает GetTuple()
```

<a id="sym-1998025"></a>

## base::test::TestFuture::Take

Source/ThirdParty/WebRTC/5414/Include/base/test/test_future.h, строка 238 · function

```
TupleType base::test::TestFuture::Take()
```

Возвращает результат TakeTuple без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–240

```
239 Возвращает TakeTuple()
```

<a id="sym-1998026"></a>

## base::test::TestFuture::GetTuple

Source/ThirdParty/WebRTC/5414/Include/base/test/test_future.h, строка 243 · function

```
const TupleType & base::test::TestFuture::GetTuple()
```

Границы Ctags · строки 243–248

```
244 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(sequence_checker_)
245 Объявляет — bool success = Wait();
246 Операция — DCHECK(success) << "Waiting for value timed out."
247 Возвращает values_.value()
```

<a id="sym-1998027"></a>

## base::test::TestFuture::TakeTuple

Source/ThirdParty/WebRTC/5414/Include/base/test/test_future.h, строка 250 · function

```
TupleType base::test::TestFuture::TakeTuple()
```

AST · строки 250–255

```
251 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(sequence_checker_)
252 Объявляет — bool success = Wait();
253 Операция — DCHECK(success) << "Waiting for value timed out."
254 Возвращает std::move(values_.value())
```

<a id="sym-1998028"></a>

## base::test::TestFuture::SEQUENCE_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/test/test_future.h, строка 257 · prototype

```
base::test::TestFuture::SEQUENCE_CHECKER(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1776)

<a id="sym-1998029"></a>

## base::test::TestFuture::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/test/test_future.h, строка 259 · prototype

```
base::RunLoop run_loop_ base::test::TestFuture::GUARDED_BY_CONTEXT(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-610)

<a id="sym-1998030"></a>

## base::test::TestFuture::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/test/test_future.h, строка 261 · prototype

```
absl::optional<TupleType> values_ base::test::TestFuture::GUARDED_BY_CONTEXT(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-610)

<a id="sym-1998031"></a>

## base::TestIOThread::TestIOThread

Source/ThirdParty/WebRTC/5414/Include/base/test/test_io_thread.h, строка 29 · prototype

```
base::TestIOThread::TestIOThread(Mode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998032"></a>

## base::TestIOThread::TestIOThread

Source/ThirdParty/WebRTC/5414/Include/base/test/test_io_thread.h, строка 31 · prototype

```
base::TestIOThread::TestIOThread(const TestIOThread &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998033"></a>

## base::TestIOThread::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/test_io_thread.h, строка 32 · prototype

```
TestIOThread & base::TestIOThread::operator =(const TestIOThread &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998034"></a>

## base::TestIOThread::~TestIOThread

Source/ThirdParty/WebRTC/5414/Include/base/test/test_io_thread.h, строка 35 · prototype

```
base::TestIOThread::~TestIOThread()
```

Комментарий исходника

```
Stops the I/O thread if necessary.
```

<a id="sym-1998035"></a>

## base::TestIOThread::Start

Source/ThirdParty/WebRTC/5414/Include/base/test/test_io_thread.h, строка 39 · prototype

```
void base::TestIOThread::Start()
```

Комментарий исходника

```
After Stop(), Start() may be called again to start a new I/O thread.
Stop() may be called even when the I/O thread is not started.
```

<a id="sym-1998036"></a>

## base::TestIOThread::Stop

Source/ThirdParty/WebRTC/5414/Include/base/test/test_io_thread.h, строка 40 · prototype

```
void base::TestIOThread::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998037"></a>

## base::TestIOThread::PostTask

Source/ThirdParty/WebRTC/5414/Include/base/test/test_io_thread.h, строка 43 · prototype

```
void base::TestIOThread::PostTask(const Location & from_here,base::OnceClosure task)
```

Комментарий исходника

```
Post |task| to the IO thread.
```

<a id="sym-1998038"></a>

## base::TestIOThread::task_runner

Source/ThirdParty/WebRTC/5414/Include/base/test/test_io_thread.h, строка 45 · function

```
scoped_refptr<SingleThreadTaskRunner> base::TestIOThread::task_runner()
```

Возвращает результат io_thread_.task_runner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–47

```
46 Возвращает io_thread_.task_runner()
```

<a id="sym-1998039"></a>

## base::test_listener_ios::RegisterTestEndListener

Source/ThirdParty/WebRTC/5414/Include/base/test/test_listener_ios.h, строка 12 · prototype

```
void base::test_listener_ios::RegisterTestEndListener()
```

Комментарий исходника

```
Register an IOSRunLoopListener.
```

<a id="sym-1998040"></a>

## base::TestMessageLoop::TestMessageLoop

Source/ThirdParty/WebRTC/5414/Include/base/test/test_message_loop.h, строка 25 · prototype

```
base::TestMessageLoop::TestMessageLoop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998041"></a>

## base::TestMessageLoop::TestMessageLoop

Source/ThirdParty/WebRTC/5414/Include/base/test/test_message_loop.h, строка 26 · prototype

```
base::TestMessageLoop::TestMessageLoop(MessagePumpType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998042"></a>

## base::TestMessageLoop::~TestMessageLoop

Source/ThirdParty/WebRTC/5414/Include/base/test/test_message_loop.h, строка 27 · prototype

```
base::TestMessageLoop::~TestMessageLoop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998043"></a>

## base::TestMessageLoop::task_runner

Source/ThirdParty/WebRTC/5414/Include/base/test/test_message_loop.h, строка 29 · function

```
scoped_refptr<SingleThreadTaskRunner> base::TestMessageLoop::task_runner()
```

Возвращает результат task_environment_.GetMainThreadTaskRunner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–31

```
30 Возвращает task_environment_.GetMainThreadTaskRunner()
```

<a id="sym-1998044"></a>

## base::TestMockTimeTaskRunner::ScopedContext::ScopedContext

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 119 · prototype

```
base::TestMockTimeTaskRunner::ScopedContext::ScopedContext(scoped_refptr<TestMockTimeTaskRunner> scope)
```

Комментарий исходника

```
Note: |scope| is ran until idle as part of this constructor to ensure
that anything which runs in the underlying scope runs after any already
pending tasks (the contrary would break the SequencedTaskRunner
contract).
```

<a id="sym-1998045"></a>

## base::TestMockTimeTaskRunner::ScopedContext::ScopedContext

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 121 · prototype

```
base::TestMockTimeTaskRunner::ScopedContext::ScopedContext(const ScopedContext &)
```

Явное объявление · строки 121–121

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998046"></a>

## base::TestMockTimeTaskRunner::ScopedContext::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 122 · prototype

```
ScopedContext & base::TestMockTimeTaskRunner::ScopedContext::operator =(const ScopedContext &)
```

Явное объявление · строки 122–122

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998047"></a>

## base::TestMockTimeTaskRunner::ScopedContext::~ScopedContext

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 124 · prototype

```
base::TestMockTimeTaskRunner::ScopedContext::~ScopedContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998048"></a>

## base::TestMockTimeTaskRunner::TestMockTimeTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 144 · prototype

```
base::TestMockTimeTaskRunner::TestMockTimeTaskRunner(Type type=Type::kStandalone)
```

Комментарий исходника

```
Constructs an instance whose virtual time will start at the Unix epoch, and
whose time ticks will start at zero.
```

<a id="sym-1998049"></a>

## base::TestMockTimeTaskRunner::TestMockTimeTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 147 · prototype

```
base::TestMockTimeTaskRunner::TestMockTimeTaskRunner(Time start_time,TimeTicks start_ticks,Type type=Type::kStandalone)
```

Комментарий исходника

```
Constructs an instance starting at the given virtual time and time ticks.
```

<a id="sym-1998050"></a>

## base::TestMockTimeTaskRunner::TestMockTimeTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 151 · prototype

```
base::TestMockTimeTaskRunner::TestMockTimeTaskRunner(const TestMockTimeTaskRunner &)
```

Явное объявление · строки 151–151

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998051"></a>

## base::TestMockTimeTaskRunner::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 152 · prototype

```
TestMockTimeTaskRunner & base::TestMockTimeTaskRunner::operator =(const TestMockTimeTaskRunner &)
```

Явное объявление · строки 152–152

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998052"></a>

## base::TestMockTimeTaskRunner::FastForwardBy

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 157 · prototype

```
void base::TestMockTimeTaskRunner::FastForwardBy(TimeDelta delta)
```

Комментарий исходника

```
Fast-forwards virtual time by |delta|, causing all tasks with a remaining
delay less than or equal to |delta| to be executed. |delta| must be
non-negative.
```

<a id="sym-1998053"></a>

## base::TestMockTimeTaskRunner::AdvanceMockTickClock

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 160 · prototype

```
void base::TestMockTimeTaskRunner::AdvanceMockTickClock(TimeDelta delta)
```

Комментарий исходника

```
Fast-forwards virtual time by |delta| but not causing any task execution.
```

<a id="sym-1998054"></a>

## base::TestMockTimeTaskRunner::AdvanceWallClock

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 166 · prototype

```
void base::TestMockTimeTaskRunner::AdvanceWallClock(TimeDelta delta)
```

Комментарий исходника

```
Fast-forward virtual time, but not tick time. May be useful for testing
timers when simulating suspend/resume or time adjustments. As it doesn't
advance tick time, no tasks are automatically processed
(ProcessAllTasksNoLaterThan is not called).
```

<a id="sym-1998055"></a>

## base::TestMockTimeTaskRunner::FastForwardUntilNoTasksRemain

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 169 · prototype

```
void base::TestMockTimeTaskRunner::FastForwardUntilNoTasksRemain()
```

Комментарий исходника

```
Fast-forwards virtual time just until all tasks are executed.
```

<a id="sym-1998056"></a>

## base::TestMockTimeTaskRunner::RunUntilIdle

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 174 · prototype

```
void base::TestMockTimeTaskRunner::RunUntilIdle()
```

Комментарий исходника

```
Executes all tasks that have no remaining delay. Tasks with a remaining
delay greater than zero will remain enqueued, and no virtual time will
elapse.
```

<a id="sym-1998057"></a>

## base::TestMockTimeTaskRunner::ProcessNextNTasks

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 181 · prototype

```
void base::TestMockTimeTaskRunner::ProcessNextNTasks(int n)
```

Комментарий исходника

```
Processes the next |n| pending tasks in the order that they would normally
be processed advancing the virtual time as needed. Cancelled tasks are not
run but they still count towards |n|. If |n| is negative, this is
equivalent to FastForwardUntilNoTasksRemain(). If we run out of pending
tasks before reaching |n|, we early out.
```

<a id="sym-1998058"></a>

## base::TestMockTimeTaskRunner::ClearPendingTasks

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 184 · prototype

```
void base::TestMockTimeTaskRunner::ClearPendingTasks()
```

Комментарий исходника

```
Clears the queue of pending tasks without running them.
```

<a id="sym-1998059"></a>

## base::TestMockTimeTaskRunner::Now

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 187 · prototype

```
Time base::TestMockTimeTaskRunner::Now() const
```

Комментарий исходника

```
Returns the current virtual time (initially starting at the Unix epoch).
```

<a id="sym-1998060"></a>

## base::TestMockTimeTaskRunner::NowTicks

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 190 · prototype

```
TimeTicks base::TestMockTimeTaskRunner::NowTicks() const
```

Комментарий исходника

```
Returns the current virtual tick time (initially starting at 0).
```

<a id="sym-1998061"></a>

## base::TestMockTimeTaskRunner::GetMockClock

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 194 · prototype

```
Clock * base::TestMockTimeTaskRunner::GetMockClock() const
```

Комментарий исходника

```
Returns a Clock that uses the virtual time of |this| as its time source.
The returned Clock will hold a reference to |this|.
```

<a id="sym-1998062"></a>

## base::TestMockTimeTaskRunner::GetMockTickClock

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 198 · prototype

```
const TickClock * base::TestMockTimeTaskRunner::GetMockTickClock() const
```

Комментарий исходника

```
Returns a TickClock that uses the virtual time ticks of |this| as its tick
source. The returned TickClock will hold a reference to |this|.
```

<a id="sym-1998063"></a>

## base::TestMockTimeTaskRunner::TakePendingTasks

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 201 · prototype

```
base::circular_deque<TestPendingTask> base::TestMockTimeTaskRunner::TakePendingTasks()
```

Комментарий исходника

```
Cancelled pending tasks get pruned automatically.
```

<a id="sym-1998064"></a>

## base::TestMockTimeTaskRunner::HasPendingTask

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 202 · prototype

```
bool base::TestMockTimeTaskRunner::HasPendingTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998065"></a>

## base::TestMockTimeTaskRunner::GetPendingTaskCount

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 203 · prototype

```
size_t base::TestMockTimeTaskRunner::GetPendingTaskCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998066"></a>

## base::TestMockTimeTaskRunner::NextPendingTaskDelay

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 204 · prototype

```
TimeDelta base::TestMockTimeTaskRunner::NextPendingTaskDelay()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998067"></a>

## base::TestMockTimeTaskRunner::DetachFromThread

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 208 · prototype

```
void base::TestMockTimeTaskRunner::DetachFromThread()
```

Комментарий исходника

```
Allow invoking methods from different threads.
It is the caller's responsibility to ensure there are no data races.
```

<a id="sym-1998068"></a>

## base::TestMockTimeTaskRunner::RunsTasksInCurrentSequence

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 211 · prototype

```
bool base::TestMockTimeTaskRunner::RunsTasksInCurrentSequence() const
```

Комментарий исходника

```
SingleThreadTaskRunner:
```

<a id="sym-1998069"></a>

## base::TestMockTimeTaskRunner::PostDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 212 · prototype

```
bool base::TestMockTimeTaskRunner::PostDelayedTask(const Location & from_here,OnceClosure task,TimeDelta delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998070"></a>

## base::TestMockTimeTaskRunner::PostDelayedTaskAt

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 215 · prototype

```
bool base::TestMockTimeTaskRunner::PostDelayedTaskAt(subtle::PostDelayedTaskPassKey,const Location & from_here,OnceClosure task,TimeTicks delayed_run_time,subtle::DelayPolicy deadline_policy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998071"></a>

## base::TestMockTimeTaskRunner::PostNonNestableDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 220 · prototype

```
bool base::TestMockTimeTaskRunner::PostNonNestableDelayedTask(const Location & from_here,OnceClosure task,TimeDelta delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998072"></a>

## base::TestMockTimeTaskRunner::OnBeforeSelectingTask

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 229 · prototype

```
void base::TestMockTimeTaskRunner::OnBeforeSelectingTask()
```

Комментарий исходника

```
Called before the next task to run is selected, so that subclasses have a
last chance to make sure all tasks are posted.
```

<a id="sym-1998073"></a>

## base::TestMockTimeTaskRunner::OnAfterTimePassed

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 233 · prototype

```
void base::TestMockTimeTaskRunner::OnAfterTimePassed()
```

Комментарий исходника

```
Called after the current mock time has been incremented so that subclasses
can react to the passing of time.
```

<a id="sym-1998074"></a>

## base::TestMockTimeTaskRunner::OnAfterTaskRun

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 237 · prototype

```
void base::TestMockTimeTaskRunner::OnAfterTaskRun()
```

Комментарий исходника

```
Called after each task is run so that subclasses may perform additional
activities, e.g., pump additional task runners.
```

<a id="sym-1998075"></a>

## base::TestMockTimeTaskRunner::MockClock::MockClock

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 246 · function

```
base::TestMockTimeTaskRunner::MockClock::MockClock(TestMockTimeTaskRunner * task_runner)
```

AST · строки 246–247

```
247 Инициализирует — : task_runner_(task_runner)
247 Пустое тело функции.
```

<a id="sym-1998076"></a>

## base::TestMockTimeTaskRunner::MockClock::MockClock

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 249 · prototype

```
base::TestMockTimeTaskRunner::MockClock::MockClock(const MockClock &)
```

Явное объявление · строки 249–249

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998077"></a>

## base::TestMockTimeTaskRunner::MockClock::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 250 · prototype

```
MockClock & base::TestMockTimeTaskRunner::MockClock::operator =(const MockClock &)
```

Явное объявление · строки 250–250

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998078"></a>

## base::TestMockTimeTaskRunner::MockClock::NowTicks

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 253 · prototype

```
TimeTicks base::TestMockTimeTaskRunner::MockClock::NowTicks() const
```

Комментарий исходника

```
TickClock:
```

<a id="sym-1998079"></a>

## base::TestMockTimeTaskRunner::MockClock::Now

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 256 · prototype

```
Time base::TestMockTimeTaskRunner::MockClock::Now() const
```

Комментарий исходника

```
Clock:
```

<a id="sym-1998080"></a>

## base::TestMockTimeTaskRunner::TemporalOrder::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 267 · prototype

```
bool base::TestMockTimeTaskRunner::TemporalOrder::operator ()(const TestOrderedPendingTask & first_task,const TestOrderedPendingTask & second_task) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998081"></a>

## base::TestMockTimeTaskRunner::ProcessTasksNoLaterThan

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 282 · prototype

```
void base::TestMockTimeTaskRunner::ProcessTasksNoLaterThan(TimeDelta max_delta,int limit=-1)
```

Комментарий исходника

```
Core of the implementation for all flavors of fast-forward methods. Given a
non-negative |max_delta|, processes up to |limit| tasks with a remaining
delay less than or equal to |max_delta|, and moves virtual time forward as
needed for each processed task. Cancelled tasks count towards |limit|. If
|limit| is negative, no limit on the number of processed tasks is imposed.
Pass in TimeDelta::Max() as |max_delta| and a negative |limit| to run all
tasks.
```

<a id="sym-1998082"></a>

## base::TestMockTimeTaskRunner::ForwardClocksUntilTickTime

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 287 · prototype

```
void base::TestMockTimeTaskRunner::ForwardClocksUntilTickTime(TimeTicks later_ticks)
```

Комментарий исходника

```
Forwards |now_ticks_| until it equals |later_ticks|, and forwards |now_| by
the same amount. Calls OnAfterTimePassed() if |later_ticks| > |now_ticks_|.
Does nothing if |later_ticks| <= |now_ticks_|.
```

<a id="sym-1998083"></a>

## base::TestMockTimeTaskRunner::DequeueNextTask

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 292 · prototype

```
bool base::TestMockTimeTaskRunner::DequeueNextTask(const TimeTicks & reference,const TimeDelta & max_delta,TestPendingTask * next_task)
```

Комментарий исходника

```
Returns the |next_task| to run if there is any with a running time that is
at most |reference| + |max_delta|. This additional complexity is required
so that |max_delta| == TimeDelta::Max() can be supported.
```

<a id="sym-1998084"></a>

## base::TestMockTimeTaskRunner::Run

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 297 · prototype

```
void base::TestMockTimeTaskRunner::Run(bool application_tasks_allowed,TimeDelta timeout)
```

Комментарий исходника

```
RunLoop::Delegate:
```

<a id="sym-1998085"></a>

## base::TestMockTimeTaskRunner::Quit

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 298 · prototype

```
void base::TestMockTimeTaskRunner::Quit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998086"></a>

## base::TestMockTimeTaskRunner::EnsureWorkScheduled

Source/ThirdParty/WebRTC/5414/Include/base/test/test_mock_time_task_runner.h, строка 299 · prototype

```
void base::TestMockTimeTaskRunner::EnsureWorkScheduled()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998087"></a>

## base::TestPendingTask::TestPendingTask

Source/ThirdParty/WebRTC/5414/Include/base/test/test_pending_task.h, строка 23 · prototype

```
base::TestPendingTask::TestPendingTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998088"></a>

## base::TestPendingTask::TestPendingTask

Source/ThirdParty/WebRTC/5414/Include/base/test/test_pending_task.h, строка 24 · prototype

```
base::TestPendingTask::TestPendingTask(const Location & location,OnceClosure task,TimeTicks post_time,TimeDelta delay,TestNestability nestability)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998089"></a>

## base::TestPendingTask::TestPendingTask

Source/ThirdParty/WebRTC/5414/Include/base/test/test_pending_task.h, строка 30 · prototype

```
base::TestPendingTask::TestPendingTask(const TestPendingTask &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998090"></a>

## base::TestPendingTask::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/test_pending_task.h, строка 31 · prototype

```
TestPendingTask & base::TestPendingTask::operator =(const TestPendingTask &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998091"></a>

## base::TestPendingTask::TestPendingTask

Source/ThirdParty/WebRTC/5414/Include/base/test/test_pending_task.h, строка 33 · prototype

```
base::TestPendingTask::TestPendingTask(TestPendingTask && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998092"></a>

## base::TestPendingTask::~TestPendingTask

Source/ThirdParty/WebRTC/5414/Include/base/test/test_pending_task.h, строка 35 · prototype

```
base::TestPendingTask::~TestPendingTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998093"></a>

## base::TestPendingTask::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/test_pending_task.h, строка 37 · prototype

```
TestPendingTask & base::TestPendingTask::operator =(TestPendingTask && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998094"></a>

## base::TestPendingTask::GetTimeToRun

Source/ThirdParty/WebRTC/5414/Include/base/test/test_pending_task.h, строка 40 · prototype

```
TimeTicks base::TestPendingTask::GetTimeToRun() const
```

Комментарий исходника

```
Returns post_time + delay.
```

<a id="sym-1998095"></a>

## base::TestPendingTask::ShouldRunBefore

Source/ThirdParty/WebRTC/5414/Include/base/test/test_pending_task.h, строка 58 · prototype

```
bool base::TestPendingTask::ShouldRunBefore(const TestPendingTask & other) const
```

Комментарий исходника

```
Returns true if this task is nestable and |other| isn't, or if
this task's time to run is strictly earlier than |other|'s time
to run.

Note that two tasks may both have the same nestability and delay.
In that case, the caller must use some other criterion (probably
the position in some queue) to break the tie.  Conveniently, the
following STL functions already do so:

- std::min_element
- std::stable_sort

but the following STL functions don't:

- std::max_element
- std::sort.
```

<a id="sym-1998096"></a>

## base::TestPendingTask::AsValueInto

Source/ThirdParty/WebRTC/5414/Include/base/test/test_pending_task.h, строка 68 · prototype

```
void base::TestPendingTask::AsValueInto(base::trace_event::TracedValue * state) const
```

Комментарий исходника

```
Functions for using test pending task with tracing, useful in unit
testing.
```

<a id="sym-1998097"></a>

## base::TestPendingTask::AsValue

Source/ThirdParty/WebRTC/5414/Include/base/test/test_pending_task.h, строка 69 · prototype

```
std::unique_ptr<base::trace_event::ConvertableToTraceFormat> base::TestPendingTask::AsValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998098"></a>

## base::TestPendingTask::ToString

Source/ThirdParty/WebRTC/5414/Include/base/test/test_pending_task.h, строка 70 · prototype

```
std::string base::TestPendingTask::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998099"></a>

## base::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/test/test_pending_task.h, строка 75 · prototype

```
std::ostream & base::operator <<(std::ostream & os,const TestPendingTask & task)
```

Комментарий исходника

```
gtest helpers which allow pretty printing of the tasks, very useful in unit
testing.
```

<a id="sym-1998100"></a>

## base::PrintTo

Source/ThirdParty/WebRTC/5414/Include/base/test/test_pending_task.h, строка 76 · prototype

```
void base::PrintTo(const TestPendingTask & task,std::ostream * os)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998101"></a>

## registry_util::RegistryOverrideManager::RegistryOverrideManager

Source/ThirdParty/WebRTC/5414/Include/base/test/test_reg_util_win.h, строка 34 · prototype

```
registry_util::RegistryOverrideManager::RegistryOverrideManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998102"></a>

## registry_util::RegistryOverrideManager::RegistryOverrideManager

Source/ThirdParty/WebRTC/5414/Include/base/test/test_reg_util_win.h, строка 36 · prototype

```
registry_util::RegistryOverrideManager::RegistryOverrideManager(const RegistryOverrideManager &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998103"></a>

## registry_util::RegistryOverrideManager::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/test_reg_util_win.h, строка 37 · prototype

```
RegistryOverrideManager & registry_util::RegistryOverrideManager::operator =(const RegistryOverrideManager &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998104"></a>

## registry_util::RegistryOverrideManager::~RegistryOverrideManager

Source/ThirdParty/WebRTC/5414/Include/base/test/test_reg_util_win.h, строка 39 · prototype

```
registry_util::RegistryOverrideManager::~RegistryOverrideManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998105"></a>

## registry_util::RegistryOverrideManager::OverrideRegistry

Source/ThirdParty/WebRTC/5414/Include/base/test/test_reg_util_win.h, строка 47 · prototype

```
void registry_util::RegistryOverrideManager::OverrideRegistry(HKEY override)
```

Комментарий исходника

```
Override the given registry hive using a randomly generated temporary key.
Multiple overrides to the same hive are not supported and lead to undefined
behavior.
Optional return of the registry override path.
Calls to these functions must be wrapped in ASSERT_NO_FATAL_FAILURE to
ensure that tests do not proceeed in case of failure to override.
```

<a id="sym-1998106"></a>

## registry_util::RegistryOverrideManager::OverrideRegistry

Source/ThirdParty/WebRTC/5414/Include/base/test/test_reg_util_win.h, строка 48 · prototype

```
void registry_util::RegistryOverrideManager::OverrideRegistry(HKEY override,std::wstring * override_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998107"></a>

## registry_util::RegistryOverrideManager::ScopedRegistryKeyOverride::ScopedRegistryKeyOverride

Source/ThirdParty/WebRTC/5414/Include/base/test/test_reg_util_win.h, строка 56 · prototype

```
registry_util::RegistryOverrideManager::ScopedRegistryKeyOverride::ScopedRegistryKeyOverride(HKEY override,const std::wstring & key_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998108"></a>

## registry_util::RegistryOverrideManager::ScopedRegistryKeyOverride::ScopedRegistryKeyOverride

Source/ThirdParty/WebRTC/5414/Include/base/test/test_reg_util_win.h, строка 58 · prototype

```
registry_util::RegistryOverrideManager::ScopedRegistryKeyOverride::ScopedRegistryKeyOverride(const ScopedRegistryKeyOverride &)
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998109"></a>

## registry_util::RegistryOverrideManager::ScopedRegistryKeyOverride::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/test_reg_util_win.h, строка 59 · prototype

```
ScopedRegistryKeyOverride & registry_util::RegistryOverrideManager::ScopedRegistryKeyOverride::operator =(const ScopedRegistryKeyOverride &)
```

Явное объявление · строки 59–59

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998110"></a>

## registry_util::RegistryOverrideManager::ScopedRegistryKeyOverride::~ScopedRegistryKeyOverride

Source/ThirdParty/WebRTC/5414/Include/base/test/test_reg_util_win.h, строка 62 · prototype

```
registry_util::RegistryOverrideManager::ScopedRegistryKeyOverride::~ScopedRegistryKeyOverride()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998111"></a>

## registry_util::RegistryOverrideManager::RegistryOverrideManager

Source/ThirdParty/WebRTC/5414/Include/base/test/test_reg_util_win.h, строка 70 · prototype

```
registry_util::RegistryOverrideManager::RegistryOverrideManager(const base::Time & timestamp,const std::wstring & test_key_root)
```

Комментарий исходника

```
Used for testing only.
```

<a id="sym-1998112"></a>

## registry_util::GenerateTempKeyPath

Source/ThirdParty/WebRTC/5414/Include/base/test/test_reg_util_win.h, строка 82 · prototype

```
std::wstring registry_util::GenerateTempKeyPath()
```

Комментарий исходника

```
Generates a temporary key path that will be eventually deleted
automatically if the process crashes.
```

<a id="sym-1998113"></a>

## base::CheckReadOnlyPlatformSharedMemoryRegionForTesting

Source/ThirdParty/WebRTC/5414/Include/base/test/test_shared_memory_util.h, строка 18 · prototype

```
bool base::CheckReadOnlyPlatformSharedMemoryRegionForTesting(subtle::PlatformSharedMemoryRegion region)
```

Комментарий исходника

```
Check that the shared memory |region| cannot be used to perform a writable
mapping with low-level system APIs like mmap(). Return true in case of
success (i.e. writable mappings are _not_ allowed), or false otherwise.
```

<a id="sym-1998114"></a>

## base::MapAtForTesting

Source/ThirdParty/WebRTC/5414/Include/base/test/test_shared_memory_util.h, строка 27 · prototype

```
WritableSharedMemoryMapping base::MapAtForTesting(subtle::PlatformSharedMemoryRegion * region,uint64_t offset,size_t size)
```

Комментарий исходника

```
Creates a scoped mapping from a PlatformSharedMemoryRegion. It's useful for
PlatformSharedMemoryRegion testing to not leak mapped memory.
WritableSharedMemoryMapping is used for wrapping because it has max
capabilities but the actual permission depends on the |region|'s mode.
This must not be used in production where PlatformSharedMemoryRegion should
be wrapped with {Writable,Unsafe,ReadOnly}SharedMemoryRegion.
```

<a id="sym-1998115"></a>

## base::MapForTesting

Source/ThirdParty/WebRTC/5414/Include/base/test/test_shared_memory_util.h, строка 32 · prototype

```
WritableSharedMemoryMapping base::MapForTesting(subtle::PlatformSharedMemoryRegion * region)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998116"></a>

## base::CreateMappedRegion

Source/ThirdParty/WebRTC/5414/Include/base/test/test_shared_memory_util.h, строка 37 · function

```
std::pair<SharedMemoryRegionType,WritableSharedMemoryMapping> base::CreateMappedRegion(size_t size)
```

AST · строки 37–41

```
38 Объявляет — SharedMemoryRegionType region = SharedMemoryRegionType::Create(size);
39 Объявляет — WritableSharedMemoryMapping mapping = region.Map();
40 Возвращает {std::move(region), std::move(mapping)}
```

<a id="sym-1998117"></a>

## base::CreateMappedRegion

Source/ThirdParty/WebRTC/5414/Include/base/test/test_shared_memory_util.h, строка 48 · prototype

```
std::pair<ReadOnlySharedMemoryRegion,WritableSharedMemoryMapping> base::CreateMappedRegion(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998118"></a>

## base::win::ValidatePathsAreEqual

Source/ThirdParty/WebRTC/5414/Include/base/test/test_shortcut_win.h, строка 18 · prototype

```
void base::win::ValidatePathsAreEqual(const base::FilePath & expected_path,const base::FilePath & actual_path)
```

Комментарий исходника

```
Validates |actual_path|'s LongPathName case-insensitively matches
|expected_path|'s LongPathName.
```

<a id="sym-1998119"></a>

## base::win::ValidateShortcut

Source/ThirdParty/WebRTC/5414/Include/base/test/test_shortcut_win.h, строка 24 · prototype

```
void base::win::ValidateShortcut(const FilePath & shortcut_path,const ShortcutProperties & properties)
```

Комментарий исходника

```
Validates that a shortcut exists at |shortcut_path| with the expected
|properties|.
Logs gtest failures on failed verifications.
```

<a id="sym-1998120"></a>

## base::TestSimpleTaskRunner::TestSimpleTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/test/test_simple_task_runner.h, строка 49 · prototype

```
base::TestSimpleTaskRunner::TestSimpleTaskRunner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998121"></a>

## base::TestSimpleTaskRunner::TestSimpleTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/test/test_simple_task_runner.h, строка 51 · prototype

```
base::TestSimpleTaskRunner::TestSimpleTaskRunner(const TestSimpleTaskRunner &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998122"></a>

## base::TestSimpleTaskRunner::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/test_simple_task_runner.h, строка 52 · prototype

```
TestSimpleTaskRunner & base::TestSimpleTaskRunner::operator =(const TestSimpleTaskRunner &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998123"></a>

## base::TestSimpleTaskRunner::PostDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/test/test_simple_task_runner.h, строка 55 · prototype

```
bool base::TestSimpleTaskRunner::PostDelayedTask(const Location & from_here,OnceClosure task,TimeDelta delay)
```

Комментарий исходника

```
SingleThreadTaskRunner implementation.
```

<a id="sym-1998124"></a>

## base::TestSimpleTaskRunner::PostNonNestableDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/test/test_simple_task_runner.h, строка 58 · prototype

```
bool base::TestSimpleTaskRunner::PostNonNestableDelayedTask(const Location & from_here,OnceClosure task,TimeDelta delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998125"></a>

## base::TestSimpleTaskRunner::RunsTasksInCurrentSequence

Source/ThirdParty/WebRTC/5414/Include/base/test/test_simple_task_runner.h, строка 62 · prototype

```
bool base::TestSimpleTaskRunner::RunsTasksInCurrentSequence() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998126"></a>

## base::TestSimpleTaskRunner::TakePendingTasks

Source/ThirdParty/WebRTC/5414/Include/base/test/test_simple_task_runner.h, строка 64 · prototype

```
base::circular_deque<TestPendingTask> base::TestSimpleTaskRunner::TakePendingTasks()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998127"></a>

## base::TestSimpleTaskRunner::NumPendingTasks

Source/ThirdParty/WebRTC/5414/Include/base/test/test_simple_task_runner.h, строка 65 · prototype

```
size_t base::TestSimpleTaskRunner::NumPendingTasks() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998128"></a>

## base::TestSimpleTaskRunner::HasPendingTask

Source/ThirdParty/WebRTC/5414/Include/base/test/test_simple_task_runner.h, строка 66 · prototype

```
bool base::TestSimpleTaskRunner::HasPendingTask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998129"></a>

## base::TestSimpleTaskRunner::NextPendingTaskDelay

Source/ThirdParty/WebRTC/5414/Include/base/test/test_simple_task_runner.h, строка 67 · prototype

```
base::TimeDelta base::TestSimpleTaskRunner::NextPendingTaskDelay() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998130"></a>

## base::TestSimpleTaskRunner::FinalPendingTaskDelay

Source/ThirdParty/WebRTC/5414/Include/base/test/test_simple_task_runner.h, строка 68 · prototype

```
base::TimeDelta base::TestSimpleTaskRunner::FinalPendingTaskDelay() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998131"></a>

## base::TestSimpleTaskRunner::ClearPendingTasks

Source/ThirdParty/WebRTC/5414/Include/base/test/test_simple_task_runner.h, строка 71 · prototype

```
void base::TestSimpleTaskRunner::ClearPendingTasks()
```

Комментарий исходника

```
Clears the queue of pending tasks without running them.
```

<a id="sym-1998132"></a>

## base::TestSimpleTaskRunner::RunPendingTasks

Source/ThirdParty/WebRTC/5414/Include/base/test/test_simple_task_runner.h, строка 76 · prototype

```
void base::TestSimpleTaskRunner::RunPendingTasks()
```

Комментарий исходника

```
Runs each current pending task in order and clears the queue. Tasks posted
by the tasks that run within this call do not run within this call. Can
only be called on the thread that created this TestSimpleTaskRunner.
```

<a id="sym-1998133"></a>

## base::TestSimpleTaskRunner::RunUntilIdle

Source/ThirdParty/WebRTC/5414/Include/base/test/test_simple_task_runner.h, строка 80 · prototype

```
void base::TestSimpleTaskRunner::RunUntilIdle()
```

Комментарий исходника

```
Runs pending tasks until the queue is empty. Can only be called on the
thread that created this TestSimpleTaskRunner.
```

<a id="sym-1998134"></a>

## base::RunUnitTestsUsingBaseTestSuite

Source/ThirdParty/WebRTC/5414/Include/base/test/test_suite.h, строка 38 · prototype

```
int base::RunUnitTestsUsingBaseTestSuite(int argc,char ** argv)
```

Комментарий исходника

```
Instantiates TestSuite, runs it and returns exit code.
```

<a id="sym-1998135"></a>

## base::TestSuite::TestSuite

Source/ThirdParty/WebRTC/5414/Include/base/test/test_suite.h, строка 45 · prototype

```
base::TestSuite::TestSuite(int argc,char ** argv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998136"></a>

## base::TestSuite::TestSuite

Source/ThirdParty/WebRTC/5414/Include/base/test/test_suite.h, строка 47 · prototype

```
base::TestSuite::TestSuite(int argc,wchar_t ** argv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998137"></a>

## base::TestSuite::TestSuite

Source/ThirdParty/WebRTC/5414/Include/base/test/test_suite.h, строка 50 · prototype

```
base::TestSuite::TestSuite(const TestSuite &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998138"></a>

## base::TestSuite::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/test_suite.h, строка 51 · prototype

```
TestSuite & base::TestSuite::operator =(const TestSuite &)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998139"></a>

## base::TestSuite::~TestSuite

Source/ThirdParty/WebRTC/5414/Include/base/test/test_suite.h, строка 53 · prototype

```
base::TestSuite::~TestSuite()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998140"></a>

## base::TestSuite::Run

Source/ThirdParty/WebRTC/5414/Include/base/test/test_suite.h, строка 55 · prototype

```
int base::TestSuite::Run()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998141"></a>

## base::TestSuite::DisableCheckForThreadAndProcessPriority

Source/ThirdParty/WebRTC/5414/Include/base/test/test_suite.h, строка 59 · prototype

```
void base::TestSuite::DisableCheckForThreadAndProcessPriority()
```

Комментарий исходника

```
Disables checks for thread and process priority at the beginning and end of
each test. Most tests should not use this.
```

<a id="sym-1998142"></a>

## base::TestSuite::DisableCheckForLeakedGlobals

Source/ThirdParty/WebRTC/5414/Include/base/test/test_suite.h, строка 62 · prototype

```
void base::TestSuite::DisableCheckForLeakedGlobals()
```

Комментарий исходника

```
Disables checks for certain global objects being leaked across tests.
```

<a id="sym-1998143"></a>

## base::TestSuite::UnitTestAssertHandler

Source/ThirdParty/WebRTC/5414/Include/base/test/test_suite.h, строка 68 · prototype

```
void base::TestSuite::UnitTestAssertHandler(const char * file,int line,const base::StringPiece summary,const base::StringPiece stack_trace)
```

Комментарий исходника

```
By default fatal log messages (e.g. from DCHECKs) result in error dialogs
which gum up buildbots. Use a minimalistic assert handler which just
terminates the process.
```

<a id="sym-1998144"></a>

## base::TestSuite::SuppressErrorDialogs

Source/ThirdParty/WebRTC/5414/Include/base/test/test_suite.h, строка 74 · prototype

```
void base::TestSuite::SuppressErrorDialogs()
```

Комментарий исходника

```
Disable crash dialogs so that it doesn't gum up the buildbot
```

<a id="sym-1998145"></a>

## base::TestSuite::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/test/test_suite.h, строка 79 · prototype

```
void base::TestSuite::Initialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998146"></a>

## base::TestSuite::Shutdown

Source/ThirdParty/WebRTC/5414/Include/base/test/test_suite.h, строка 80 · prototype

```
void base::TestSuite::Shutdown()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998147"></a>

## base::TestSuite::AddTestLauncherResultPrinter

Source/ThirdParty/WebRTC/5414/Include/base/test/test_suite.h, строка 87 · prototype

```
void base::TestSuite::AddTestLauncherResultPrinter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998148"></a>

## base::TestSuite::InitializeFromCommandLine

Source/ThirdParty/WebRTC/5414/Include/base/test/test_suite.h, строка 89 · prototype

```
void base::TestSuite::InitializeFromCommandLine(int argc,char ** argv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998149"></a>

## base::TestSuite::InitializeFromCommandLine

Source/ThirdParty/WebRTC/5414/Include/base/test/test_suite.h, строка 91 · prototype

```
void base::TestSuite::InitializeFromCommandLine(int argc,wchar_t ** argv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998150"></a>

## base::TestSuite::PreInitialize

Source/ThirdParty/WebRTC/5414/Include/base/test/test_suite.h, строка 95 · prototype

```
void base::TestSuite::PreInitialize()
```

Комментарий исходника

```
Basic initialization for the test suite happens here.
```

<a id="sym-1998151"></a>

## base::InitAndroidTestPaths

Source/ThirdParty/WebRTC/5414/Include/base/test/test_support_android.h, строка 15 · prototype

```
BASE_EXPORT void base::InitAndroidTestPaths(const FilePath & test_data_dir)
```

Комментарий исходника

```
Init path providers for tests on Android.
```

<a id="sym-1998152"></a>

## base::InitAndroidTestMessageLoop

Source/ThirdParty/WebRTC/5414/Include/base/test/test_support_android.h, строка 18 · prototype

```
BASE_EXPORT void base::InitAndroidTestMessageLoop()
```

Комментарий исходника

```
Init the message loop for tests on Android.
```

<a id="sym-1998153"></a>

## base::InitIOSTestMessageLoop

Source/ThirdParty/WebRTC/5414/Include/base/test/test_support_ios.h, строка 13 · prototype

```
void base::InitIOSTestMessageLoop()
```

Комментарий исходника

```
Inits the message loop for tests on iOS.
```

<a id="sym-1998154"></a>

## base::InitIOSRunHook

Source/ThirdParty/WebRTC/5414/Include/base/test/test_support_ios.h, строка 16 · prototype

```
void base::InitIOSRunHook(TestSuite * suite,int argc,char * argv[])
```

Комментарий исходника

```
Inits the run hook for tests on iOS.
```

<a id="sym-1998155"></a>

## base::RunTestsFromIOSApp

Source/ThirdParty/WebRTC/5414/Include/base/test/test_support_ios.h, строка 20 · prototype

```
void base::RunTestsFromIOSApp()
```

Комментарий исходника

```
Launches an iOS app that runs the tests in the suite passed to
InitIOSRunHook.
```

<a id="sym-1998156"></a>

## base::ShouldRunIOSUnittestsWithXCTest

Source/ThirdParty/WebRTC/5414/Include/base/test/test_support_ios.h, строка 23 · prototype

```
bool base::ShouldRunIOSUnittestsWithXCTest()
```

Комментарий исходника

```
Returns true if unittests should be run by the XCTest runnner.
```

<a id="sym-1998157"></a>

## TestTimeouts::TestTimeouts

Source/ThirdParty/WebRTC/5414/Include/base/test/test_timeouts.h, строка 15 · prototype

```
TestTimeouts::TestTimeouts()
```

Явное объявление · строки 15–15

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998158"></a>

## TestTimeouts::TestTimeouts

Source/ThirdParty/WebRTC/5414/Include/base/test/test_timeouts.h, строка 16 · prototype

```
TestTimeouts::TestTimeouts(const TestTimeouts &)
```

Явное объявление · строки 16–16

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998159"></a>

## TestTimeouts::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/test_timeouts.h, строка 17 · prototype

```
TestTimeouts & TestTimeouts::operator =(const TestTimeouts &)
```

Явное объявление · строки 17–17

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998160"></a>

## TestTimeouts::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/test/test_timeouts.h, строка 21 · prototype

```
void TestTimeouts::Initialize()
```

Комментарий исходника

```
Initializes the timeouts. Non thread-safe. Should be called exactly once
by the test suite.
```

<a id="sym-1998161"></a>

## TestTimeouts::tiny_timeout

Source/ThirdParty/WebRTC/5414/Include/base/test/test_timeouts.h, строка 26 · function

```
base::TimeDelta TestTimeouts::tiny_timeout()
```

AST · строки 26–29

```
27 Вызывает DCHECK(initialized_)
28 Возвращает tiny_timeout_
```

<a id="sym-1998162"></a>

## TestTimeouts::action_timeout

Source/ThirdParty/WebRTC/5414/Include/base/test/test_timeouts.h, строка 33 · function

```
base::TimeDelta TestTimeouts::action_timeout()
```

AST · строки 33–36

```
34 Вызывает DCHECK(initialized_)
35 Возвращает action_timeout_
```

<a id="sym-1998163"></a>

## TestTimeouts::action_max_timeout

Source/ThirdParty/WebRTC/5414/Include/base/test/test_timeouts.h, строка 43 · function

```
base::TimeDelta TestTimeouts::action_max_timeout()
```

AST · строки 43–46

```
44 Вызывает DCHECK(initialized_)
45 Возвращает action_max_timeout_
```

<a id="sym-1998164"></a>

## TestTimeouts::test_launcher_timeout

Source/ThirdParty/WebRTC/5414/Include/base/test/test_timeouts.h, строка 50 · function

```
base::TimeDelta TestTimeouts::test_launcher_timeout()
```

AST · строки 50–53

```
51 Вызывает DCHECK(initialized_)
52 Возвращает test_launcher_timeout_
```

<a id="sym-1998165"></a>

## base::TestWaitableEvent::TestWaitableEvent

Source/ThirdParty/WebRTC/5414/Include/base/test/test_waitable_event.h, строка 26 · prototype

```
base::TestWaitableEvent::TestWaitableEvent(ResetPolicy reset_policy=ResetPolicy::MANUAL,InitialState initial_state=InitialState::NOT_SIGNALED)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998166"></a>

## base::TestWaitableEvent::TestWaitableEvent

Source/ThirdParty/WebRTC/5414/Include/base/test/test_waitable_event.h, строка 30 · prototype

```
base::TestWaitableEvent::TestWaitableEvent(win::ScopedHandle event_handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998167"></a>

## base::ThreadTestHelper::ThreadTestHelper

Source/ThirdParty/WebRTC/5414/Include/base/test/thread_test_helper.h, строка 21 · prototype

```
base::ThreadTestHelper::ThreadTestHelper(scoped_refptr<SequencedTaskRunner> target_sequence)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998168"></a>

## base::ThreadTestHelper::ThreadTestHelper

Source/ThirdParty/WebRTC/5414/Include/base/test/thread_test_helper.h, строка 23 · prototype

```
base::ThreadTestHelper::ThreadTestHelper(const ThreadTestHelper &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998169"></a>

## base::ThreadTestHelper::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/thread_test_helper.h, строка 24 · prototype

```
ThreadTestHelper & base::ThreadTestHelper::operator =(const ThreadTestHelper &)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998170"></a>

## base::ThreadTestHelper::Run

Source/ThirdParty/WebRTC/5414/Include/base/test/thread_test_helper.h, строка 27 · prototype

```
bool base::ThreadTestHelper::Run()
```

Комментарий исходника

```
True if RunTest() was successfully executed on the target sequence.
```

<a id="sym-1998171"></a>

## base::ThreadTestHelper::RunTest

Source/ThirdParty/WebRTC/5414/Include/base/test/thread_test_helper.h, строка 29 · prototype

```
void base::ThreadTestHelper::RunTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998172"></a>

## base::ThreadTestHelper::~ThreadTestHelper

Source/ThirdParty/WebRTC/5414/Include/base/test/thread_test_helper.h, строка 34 · prototype

```
base::ThreadTestHelper::~ThreadTestHelper()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998173"></a>

## base::ThreadTestHelper::set_test_result

Source/ThirdParty/WebRTC/5414/Include/base/test/thread_test_helper.h, строка 37 · function

```
void base::ThreadTestHelper::set_test_result(bool test_result)
```

Выполняет присваивание test_result_ из test_result. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в test_result_ значение test_result
```

<a id="sym-1998174"></a>

## base::ThreadTestHelper::RunOnSequence

Source/ThirdParty/WebRTC/5414/Include/base/test/thread_test_helper.h, строка 40 · prototype

```
void base::ThreadTestHelper::RunOnSequence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998175"></a>

## trace_analyzer::TraceEvent::ProcessThreadID::ProcessThreadID

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 118 · function

```
trace_analyzer::TraceEvent::ProcessThreadID::ProcessThreadID()
```

AST · строки 118–118

```
118 Инициализирует — : process_id(0), thread_id(0)
118 Пустое тело функции.
```

<a id="sym-1998176"></a>

## trace_analyzer::TraceEvent::ProcessThreadID::ProcessThreadID

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 119 · function

```
trace_analyzer::TraceEvent::ProcessThreadID::ProcessThreadID(int process_id,int thread_id)
```

AST · строки 119–120

```
120 Инициализирует — : process_id(process_id), thread_id(thread_id)
120 Пустое тело функции.
```

<a id="sym-1998177"></a>

## trace_analyzer::TraceEvent::ProcessThreadID::operator <

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 121 · function

```
bool trace_analyzer::TraceEvent::ProcessThreadID::operator <(const ProcessThreadID & rhs) const
```

AST · строки 121–125

```
122 Если (process_id != rhs.process_id)
123   Возвращает process_id < rhs.process_id
124 Возвращает thread_id < rhs.thread_id
```

<a id="sym-1998178"></a>

## trace_analyzer::TraceEvent::TraceEvent

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 130 · prototype

```
trace_analyzer::TraceEvent::TraceEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998179"></a>

## trace_analyzer::TraceEvent::TraceEvent

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 131 · prototype

```
trace_analyzer::TraceEvent::TraceEvent(TraceEvent && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998180"></a>

## trace_analyzer::TraceEvent::~TraceEvent

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 132 · prototype

```
trace_analyzer::TraceEvent::~TraceEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998181"></a>

## trace_analyzer::TraceEvent::SetFromJSON

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 134 · prototype

```
bool trace_analyzer::TraceEvent::SetFromJSON(const base::Value * event_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998182"></a>

## trace_analyzer::TraceEvent::operator <

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 136 · function

```
bool trace_analyzer::TraceEvent::operator <(const TraceEvent & rhs) const
```

Результат определяет оператор < для левого операнда timestamp и правого операнда rhs.timestamp.

AST · строки 136–138

```
137 Возвращает timestamp < rhs.timestamp
```

<a id="sym-1998183"></a>

## trace_analyzer::TraceEvent::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 140 · prototype

```
TraceEvent & trace_analyzer::TraceEvent::operator =(TraceEvent && rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998184"></a>

## trace_analyzer::TraceEvent::has_other_event

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 142 · function

```
bool trace_analyzer::TraceEvent::has_other_event() const
```

AST · строки 142–142

```
142 Возвращает other_event
```

<a id="sym-1998185"></a>

## trace_analyzer::TraceEvent::GetAbsTimeToOtherEvent

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 147 · prototype

```
double trace_analyzer::TraceEvent::GetAbsTimeToOtherEvent() const
```

Комментарий исходника

```
Returns absolute duration in microseconds between this event and other
event. Must have already verified that other_event exists by
Query(EVENT_HAS_OTHER) or by calling has_other_event().
```

<a id="sym-1998186"></a>

## trace_analyzer::TraceEvent::GetArgAsString

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 150 · prototype

```
bool trace_analyzer::TraceEvent::GetArgAsString(const std::string & arg_name,std::string * arg) const
```

Комментарий исходника

```
Return the argument value if it exists and it is a string.
```

<a id="sym-1998187"></a>

## trace_analyzer::TraceEvent::GetArgAsNumber

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 152 · prototype

```
bool trace_analyzer::TraceEvent::GetArgAsNumber(const std::string & arg_name,double * arg) const
```

Комментарий исходника

```
Return the argument value if it exists and it is a number.
```

<a id="sym-1998188"></a>

## trace_analyzer::TraceEvent::GetArgAsDict

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 154 · prototype

```
bool trace_analyzer::TraceEvent::GetArgAsDict(const std::string & arg_name,base::Value::Dict * arg) const
```

Комментарий исходника

```
Return the argument value if it exists and is a dictionary.
```

<a id="sym-1998189"></a>

## trace_analyzer::TraceEvent::HasStringArg

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 157 · prototype

```
bool trace_analyzer::TraceEvent::HasStringArg(const std::string & arg_name) const
```

Комментарий исходника

```
Check if argument exists and is string.
```

<a id="sym-1998190"></a>

## trace_analyzer::TraceEvent::HasNumberArg

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 159 · prototype

```
bool trace_analyzer::TraceEvent::HasNumberArg(const std::string & arg_name) const
```

Комментарий исходника

```
Check if argument exists and is number (double, int or bool).
```

<a id="sym-1998191"></a>

## trace_analyzer::TraceEvent::HasDictArg

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 161 · prototype

```
bool trace_analyzer::TraceEvent::HasDictArg(const std::string & arg_name) const
```

Комментарий исходника

```
Check if argument exists and is a dictionary.
```

<a id="sym-1998192"></a>

## trace_analyzer::TraceEvent::GetKnownArgAsString

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 166 · prototype

```
std::string trace_analyzer::TraceEvent::GetKnownArgAsString(const std::string & arg_name) const
```

Комментарий исходника

```
Get known existing arguments as specific types.
Useful when you have already queried the argument with
Query(HAS_NUMBER_ARG) or Query(HAS_STRING_ARG).
```

<a id="sym-1998193"></a>

## trace_analyzer::TraceEvent::GetKnownArgAsDouble

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 167 · prototype

```
double trace_analyzer::TraceEvent::GetKnownArgAsDouble(const std::string & arg_name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998194"></a>

## trace_analyzer::TraceEvent::GetKnownArgAsInt

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 168 · prototype

```
int trace_analyzer::TraceEvent::GetKnownArgAsInt(const std::string & arg_name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998195"></a>

## trace_analyzer::TraceEvent::GetKnownArgAsBool

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 169 · prototype

```
bool trace_analyzer::TraceEvent::GetKnownArgAsBool(const std::string & arg_name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998196"></a>

## trace_analyzer::TraceEvent::GetKnownArgAsDict

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 170 · prototype

```
base::Value::Dict trace_analyzer::TraceEvent::GetKnownArgAsDict(const std::string & arg_name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998197"></a>

## trace_analyzer::Query::Query

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 210 · prototype

```
trace_analyzer::Query::Query(const Query & query)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 238](symbols-1999.md#sym-1998206) · [строка 240](symbols-1999.md#sym-1998207) · [строка 243](symbols-1999.md#sym-1998208) · [строка 247](symbols-1999.md#sym-1998209)

<a id="sym-1998198"></a>

## trace_analyzer::Query::~Query

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 212 · prototype

```
trace_analyzer::Query::~Query()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998199"></a>

## trace_analyzer::Query::String

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 218 · prototype

```
Query trace_analyzer::Query::String(const std::string & str)
```

Комментарий исходника

```
Compare with the given string.
```

<a id="sym-1998200"></a>

## trace_analyzer::Query::Double

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 221 · prototype

```
Query trace_analyzer::Query::Double(double num)
```

Комментарий исходника

```
Compare with the given number.
```

<a id="sym-1998201"></a>

## trace_analyzer::Query::Int

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 222 · prototype

```
Query trace_analyzer::Query::Int(int32_t num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998202"></a>

## trace_analyzer::Query::Uint

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 223 · prototype

```
Query trace_analyzer::Query::Uint(uint32_t num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998203"></a>

## trace_analyzer::Query::Bool

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 226 · prototype

```
Query trace_analyzer::Query::Bool(bool boolean)
```

Комментарий исходника

```
Compare with the given bool.
```

<a id="sym-1998204"></a>

## trace_analyzer::Query::Phase

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 229 · prototype

```
Query trace_analyzer::Query::Phase(char phase)
```

Комментарий исходника

```
Compare with the given phase.
```

<a id="sym-1998205"></a>

## trace_analyzer::Query::Pattern

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 233 · prototype

```
Query trace_analyzer::Query::Pattern(const std::string & pattern)
```

Комментарий исходника

```
Compare with the given string pattern. Only works with == and != operators.
Example: Query(EVENT_NAME) == Query::Pattern("MyEvent*")
```

<a id="sym-1998206"></a>

## trace_analyzer::Query::EventPid

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 238 · function

```
Query trace_analyzer::Query::EventPid()
```

Возвращает результат Query с аргументами EVENT_PID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает Query(EVENT_PID)
```

<a id="sym-1998207"></a>

## trace_analyzer::Query::EventTid

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 240 · function

```
Query trace_analyzer::Query::EventTid()
```

Возвращает результат Query с аргументами EVENT_TID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–240

```
240 Возвращает Query(EVENT_TID)
```

<a id="sym-1998208"></a>

## trace_analyzer::Query::EventTime

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 243 · function

```
Query trace_analyzer::Query::EventTime()
```

Возвращает результат Query с аргументами EVENT_TIME. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–243

```
243 Возвращает Query(EVENT_TIME)
```

<a id="sym-1998209"></a>

## trace_analyzer::Query::EventDuration

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 247 · function

```
Query trace_analyzer::Query::EventDuration()
```

Возвращает результат Query с аргументами EVENT_DURATION. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–247

```
247 Возвращает Query(EVENT_DURATION)
```

<a id="sym-1998210"></a>

## trace_analyzer::Query::EventCompleteDuration

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 250 · function

```
Query trace_analyzer::Query::EventCompleteDuration()
```

Возвращает результат Query с аргументами EVENT_COMPLETE_DURATION. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–252

```
251 Возвращает Query(EVENT_COMPLETE_DURATION)
```

<a id="sym-1998211"></a>

## trace_analyzer::Query::EventPhase

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 254 · function

```
Query trace_analyzer::Query::EventPhase()
```

Возвращает результат Query с аргументами EVENT_PHASE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–254

```
254 Возвращает Query(EVENT_PHASE)
```

<a id="sym-1998212"></a>

## trace_analyzer::Query::EventCategory

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 256 · function

```
Query trace_analyzer::Query::EventCategory()
```

Возвращает результат Query с аргументами EVENT_CATEGORY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–256

```
256 Возвращает Query(EVENT_CATEGORY)
```

<a id="sym-1998213"></a>

## trace_analyzer::Query::EventName

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 258 · function

```
Query trace_analyzer::Query::EventName()
```

Возвращает результат Query с аргументами EVENT_NAME. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–258

```
258 Возвращает Query(EVENT_NAME)
```

<a id="sym-1998214"></a>

## trace_analyzer::Query::EventId

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 260 · function

```
Query trace_analyzer::Query::EventId()
```

Возвращает результат Query с аргументами EVENT_ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–260

```
260 Возвращает Query(EVENT_ID)
```

<a id="sym-1998215"></a>

## trace_analyzer::Query::EventPidIs

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 262 · function

```
Query trace_analyzer::Query::EventPidIs(int process_id)
```

AST · строки 262–264

```
263 Возвращает Query(EVENT_PID) == Query::Int(process_id)
```

<a id="sym-1998216"></a>

## trace_analyzer::Query::EventTidIs

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 266 · function

```
Query trace_analyzer::Query::EventTidIs(int thread_id)
```

AST · строки 266–268

```
267 Возвращает Query(EVENT_TID) == Query::Int(thread_id)
```

<a id="sym-1998217"></a>

## trace_analyzer::Query::EventThreadIs

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 270 · function

```
Query trace_analyzer::Query::EventThreadIs(const TraceEvent::ProcessThreadID & thread)
```

AST · строки 270–272

```
271 Возвращает EventPidIs(thread.process_id) && EventTidIs(thread.thread_id)
```

<a id="sym-1998218"></a>

## trace_analyzer::Query::EventTimeIs

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 274 · function

```
Query trace_analyzer::Query::EventTimeIs(double timestamp)
```

AST · строки 274–276

```
275 Возвращает Query(EVENT_TIME) == Query::Double(timestamp)
```

<a id="sym-1998219"></a>

## trace_analyzer::Query::EventDurationIs

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 278 · function

```
Query trace_analyzer::Query::EventDurationIs(double duration)
```

AST · строки 278–280

```
279 Возвращает Query(EVENT_DURATION) == Query::Double(duration)
```

<a id="sym-1998220"></a>

## trace_analyzer::Query::EventPhaseIs

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 282 · function

```
Query trace_analyzer::Query::EventPhaseIs(char phase)
```

AST · строки 282–284

```
283 Возвращает Query(EVENT_PHASE) == Query::Phase(phase)
```

<a id="sym-1998221"></a>

## trace_analyzer::Query::EventCategoryIs

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 286 · function

```
Query trace_analyzer::Query::EventCategoryIs(const std::string & category)
```

AST · строки 286–288

```
287 Возвращает Query(EVENT_CATEGORY) == Query::String(category)
```

<a id="sym-1998222"></a>

## trace_analyzer::Query::EventNameIs

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 290 · function

```
Query trace_analyzer::Query::EventNameIs(const std::string & name)
```

AST · строки 290–292

```
291 Возвращает Query(EVENT_NAME) == Query::String(name)
```

<a id="sym-1998223"></a>

## trace_analyzer::Query::EventIdIs

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 294 · function

```
Query trace_analyzer::Query::EventIdIs(const std::string & id)
```

AST · строки 294–296

```
295 Возвращает Query(EVENT_ID) == Query::String(id)
```

<a id="sym-1998224"></a>

## trace_analyzer::Query::EventHasStringArg

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 299 · function

```
Query trace_analyzer::Query::EventHasStringArg(const std::string & arg_name)
```

Возвращает результат Query с аргументами EVENT_HAS_STRING_ARG, arg_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–301

```
300 Возвращает Query(EVENT_HAS_STRING_ARG, arg_name)
```

<a id="sym-1998225"></a>

## trace_analyzer::Query::EventHasNumberArg

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 305 · function

```
Query trace_analyzer::Query::EventHasNumberArg(const std::string & arg_name)
```

Возвращает результат Query с аргументами EVENT_HAS_NUMBER_ARG, arg_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–307

```
306 Возвращает Query(EVENT_HAS_NUMBER_ARG, arg_name)
```

<a id="sym-1998226"></a>

## trace_analyzer::Query::EventArg

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 310 · function

```
Query trace_analyzer::Query::EventArg(const std::string & arg_name)
```

Возвращает результат Query с аргументами EVENT_ARG, arg_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–312

```
311 Возвращает Query(EVENT_ARG, arg_name)
```

<a id="sym-1998227"></a>

## trace_analyzer::Query::EventHasOther

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 315 · function

```
Query trace_analyzer::Query::EventHasOther()
```

Возвращает результат Query с аргументами EVENT_HAS_OTHER. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–315

```
315 Возвращает Query(EVENT_HAS_OTHER)
```

<a id="sym-1998228"></a>

## trace_analyzer::Query::OtherPid

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 319 · function

```
Query trace_analyzer::Query::OtherPid()
```

Возвращает результат Query с аргументами OTHER_PID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–319

```
319 Возвращает Query(OTHER_PID)
```

<a id="sym-1998229"></a>

## trace_analyzer::Query::OtherTid

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 321 · function

```
Query trace_analyzer::Query::OtherTid()
```

Возвращает результат Query с аргументами OTHER_TID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–321

```
321 Возвращает Query(OTHER_TID)
```

<a id="sym-1998230"></a>

## trace_analyzer::Query::OtherTime

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 323 · function

```
Query trace_analyzer::Query::OtherTime()
```

Возвращает результат Query с аргументами OTHER_TIME. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–323

```
323 Возвращает Query(OTHER_TIME)
```

<a id="sym-1998231"></a>

## trace_analyzer::Query::OtherPhase

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 325 · function

```
Query trace_analyzer::Query::OtherPhase()
```

Возвращает результат Query с аргументами OTHER_PHASE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–325

```
325 Возвращает Query(OTHER_PHASE)
```

<a id="sym-1998232"></a>

## trace_analyzer::Query::OtherCategory

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 327 · function

```
Query trace_analyzer::Query::OtherCategory()
```

Возвращает результат Query с аргументами OTHER_CATEGORY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–327

```
327 Возвращает Query(OTHER_CATEGORY)
```

<a id="sym-1998233"></a>

## trace_analyzer::Query::OtherName

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 329 · function

```
Query trace_analyzer::Query::OtherName()
```

Возвращает результат Query с аргументами OTHER_NAME. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–329

```
329 Возвращает Query(OTHER_NAME)
```

<a id="sym-1998234"></a>

## trace_analyzer::Query::OtherId

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 331 · function

```
Query trace_analyzer::Query::OtherId()
```

Возвращает результат Query с аргументами OTHER_ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–331

```
331 Возвращает Query(OTHER_ID)
```

<a id="sym-1998235"></a>

## trace_analyzer::Query::OtherPidIs

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 333 · function

```
Query trace_analyzer::Query::OtherPidIs(int process_id)
```

AST · строки 333–335

```
334 Возвращает Query(OTHER_PID) == Query::Int(process_id)
```

<a id="sym-1998236"></a>

## trace_analyzer::Query::OtherTidIs

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 337 · function

```
Query trace_analyzer::Query::OtherTidIs(int thread_id)
```

AST · строки 337–339

```
338 Возвращает Query(OTHER_TID) == Query::Int(thread_id)
```

<a id="sym-1998237"></a>

## trace_analyzer::Query::OtherThreadIs

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 341 · function

```
Query trace_analyzer::Query::OtherThreadIs(const TraceEvent::ProcessThreadID & thread)
```

AST · строки 341–343

```
342 Возвращает OtherPidIs(thread.process_id) && OtherTidIs(thread.thread_id)
```

<a id="sym-1998238"></a>

## trace_analyzer::Query::OtherTimeIs

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 345 · function

```
Query trace_analyzer::Query::OtherTimeIs(double timestamp)
```

AST · строки 345–347

```
346 Возвращает Query(OTHER_TIME) == Query::Double(timestamp)
```

<a id="sym-1998239"></a>

## trace_analyzer::Query::OtherPhaseIs

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 349 · function

```
Query trace_analyzer::Query::OtherPhaseIs(char phase)
```

AST · строки 349–351

```
350 Возвращает Query(OTHER_PHASE) == Query::Phase(phase)
```

<a id="sym-1998240"></a>

## trace_analyzer::Query::OtherCategoryIs

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 353 · function

```
Query trace_analyzer::Query::OtherCategoryIs(const std::string & category)
```

AST · строки 353–355

```
354 Возвращает Query(OTHER_CATEGORY) == Query::String(category)
```

<a id="sym-1998241"></a>

## trace_analyzer::Query::OtherNameIs

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 357 · function

```
Query trace_analyzer::Query::OtherNameIs(const std::string & name)
```

AST · строки 357–359

```
358 Возвращает Query(OTHER_NAME) == Query::String(name)
```

<a id="sym-1998242"></a>

## trace_analyzer::Query::OtherIdIs

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 361 · function

```
Query trace_analyzer::Query::OtherIdIs(const std::string & id)
```

AST · строки 361–363

```
362 Возвращает Query(OTHER_ID) == Query::String(id)
```

<a id="sym-1998243"></a>

## trace_analyzer::Query::OtherHasStringArg

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 366 · function

```
Query trace_analyzer::Query::OtherHasStringArg(const std::string & arg_name)
```

Возвращает результат Query с аргументами OTHER_HAS_STRING_ARG, arg_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–368

```
367 Возвращает Query(OTHER_HAS_STRING_ARG, arg_name)
```

<a id="sym-1998244"></a>

## trace_analyzer::Query::OtherHasNumberArg

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 372 · function

```
Query trace_analyzer::Query::OtherHasNumberArg(const std::string & arg_name)
```

Возвращает результат Query с аргументами OTHER_HAS_NUMBER_ARG, arg_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–374

```
373 Возвращает Query(OTHER_HAS_NUMBER_ARG, arg_name)
```

<a id="sym-1998245"></a>

## trace_analyzer::Query::OtherArg

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 377 · function

```
Query trace_analyzer::Query::OtherArg(const std::string & arg_name)
```

Возвращает результат Query с аргументами OTHER_ARG, arg_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–379

```
378 Возвращает Query(OTHER_ARG, arg_name)
```

<a id="sym-1998246"></a>

## trace_analyzer::Query::PrevPid

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 383 · function

```
Query trace_analyzer::Query::PrevPid()
```

Возвращает результат Query с аргументами PREV_PID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–383

```
383 Возвращает Query(PREV_PID)
```

<a id="sym-1998247"></a>

## trace_analyzer::Query::PrevTid

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 385 · function

```
Query trace_analyzer::Query::PrevTid()
```

Возвращает результат Query с аргументами PREV_TID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–385

```
385 Возвращает Query(PREV_TID)
```

<a id="sym-1998248"></a>

## trace_analyzer::Query::PrevTime

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 387 · function

```
Query trace_analyzer::Query::PrevTime()
```

Возвращает результат Query с аргументами PREV_TIME. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–387

```
387 Возвращает Query(PREV_TIME)
```

<a id="sym-1998249"></a>

## trace_analyzer::Query::PrevPhase

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 389 · function

```
Query trace_analyzer::Query::PrevPhase()
```

Возвращает результат Query с аргументами PREV_PHASE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–389

```
389 Возвращает Query(PREV_PHASE)
```

<a id="sym-1998250"></a>

## trace_analyzer::Query::PrevCategory

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 391 · function

```
Query trace_analyzer::Query::PrevCategory()
```

Возвращает результат Query с аргументами PREV_CATEGORY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–391

```
391 Возвращает Query(PREV_CATEGORY)
```

<a id="sym-1998251"></a>

## trace_analyzer::Query::PrevName

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 393 · function

```
Query trace_analyzer::Query::PrevName()
```

Возвращает результат Query с аргументами PREV_NAME. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–393

```
393 Возвращает Query(PREV_NAME)
```

<a id="sym-1998252"></a>

## trace_analyzer::Query::PrevId

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 395 · function

```
Query trace_analyzer::Query::PrevId()
```

Возвращает результат Query с аргументами PREV_ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–395

```
395 Возвращает Query(PREV_ID)
```

<a id="sym-1998253"></a>

## trace_analyzer::Query::PrevPidIs

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 397 · function

```
Query trace_analyzer::Query::PrevPidIs(int process_id)
```

AST · строки 397–399

```
398 Возвращает Query(PREV_PID) == Query::Int(process_id)
```

<a id="sym-1998254"></a>

## trace_analyzer::Query::PrevTidIs

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 401 · function

```
Query trace_analyzer::Query::PrevTidIs(int thread_id)
```

AST · строки 401–403

```
402 Возвращает Query(PREV_TID) == Query::Int(thread_id)
```

<a id="sym-1998255"></a>

## trace_analyzer::Query::PrevThreadIs

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 405 · function

```
Query trace_analyzer::Query::PrevThreadIs(const TraceEvent::ProcessThreadID & thread)
```

AST · строки 405–407

```
406 Возвращает PrevPidIs(thread.process_id) && PrevTidIs(thread.thread_id)
```

<a id="sym-1998256"></a>

## trace_analyzer::Query::PrevTimeIs

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 409 · function

```
Query trace_analyzer::Query::PrevTimeIs(double timestamp)
```

AST · строки 409–411

```
410 Возвращает Query(PREV_TIME) == Query::Double(timestamp)
```

<a id="sym-1998257"></a>

## trace_analyzer::Query::PrevPhaseIs

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 413 · function

```
Query trace_analyzer::Query::PrevPhaseIs(char phase)
```

AST · строки 413–415

```
414 Возвращает Query(PREV_PHASE) == Query::Phase(phase)
```

<a id="sym-1998258"></a>

## trace_analyzer::Query::PrevCategoryIs

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 417 · function

```
Query trace_analyzer::Query::PrevCategoryIs(const std::string & category)
```

AST · строки 417–419

```
418 Возвращает Query(PREV_CATEGORY) == Query::String(category)
```

<a id="sym-1998259"></a>

## trace_analyzer::Query::PrevNameIs

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 421 · function

```
Query trace_analyzer::Query::PrevNameIs(const std::string & name)
```

AST · строки 421–423

```
422 Возвращает Query(PREV_NAME) == Query::String(name)
```

<a id="sym-1998260"></a>

## trace_analyzer::Query::PrevIdIs

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 425 · function

```
Query trace_analyzer::Query::PrevIdIs(const std::string & id)
```

AST · строки 425–427

```
426 Возвращает Query(PREV_ID) == Query::String(id)
```

<a id="sym-1998261"></a>

## trace_analyzer::Query::PrevHasStringArg

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 430 · function

```
Query trace_analyzer::Query::PrevHasStringArg(const std::string & arg_name)
```

Возвращает результат Query с аргументами PREV_HAS_STRING_ARG, arg_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–432

```
431 Возвращает Query(PREV_HAS_STRING_ARG, arg_name)
```

<a id="sym-1998262"></a>

## trace_analyzer::Query::PrevHasNumberArg

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 436 · function

```
Query trace_analyzer::Query::PrevHasNumberArg(const std::string & arg_name)
```

Возвращает результат Query с аргументами PREV_HAS_NUMBER_ARG, arg_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–438

```
437 Возвращает Query(PREV_HAS_NUMBER_ARG, arg_name)
```

<a id="sym-1998263"></a>

## trace_analyzer::Query::PrevArg

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 441 · function

```
Query trace_analyzer::Query::PrevArg(const std::string & arg_name)
```

Возвращает результат Query с аргументами PREV_ARG, arg_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 441–443

```
442 Возвращает Query(PREV_ARG, arg_name)
```

<a id="sym-1998264"></a>

## trace_analyzer::Query::MatchBeginWithEnd

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 449 · function

```
Query trace_analyzer::Query::MatchBeginWithEnd()
```

AST · строки 449–452

```
450 Возвращает (Query(EVENT_PHASE) == Query::Phase(TRACE_EVENT_PHASE_BEGIN)) && Query(EVENT_HAS_OTHER)
```

<a id="sym-1998265"></a>

## trace_analyzer::Query::MatchComplete

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 455 · function

```
Query trace_analyzer::Query::MatchComplete()
```

AST · строки 455–457

```
456 Возвращает (Query(EVENT_PHASE) == Query::Phase(TRACE_EVENT_PHASE_COMPLETE))
```

<a id="sym-1998266"></a>

## trace_analyzer::Query::MatchAsyncBeginWithNext

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 460 · function

```
Query trace_analyzer::Query::MatchAsyncBeginWithNext()
```

AST · строки 460–464

```
461 Возвращает (Query(EVENT_PHASE) == Query::Phase(TRACE_EVENT_PHASE_ASYNC_BEGIN)) && Query(EVENT_HAS_OTHER)
```

<a id="sym-1998267"></a>

## trace_analyzer::Query::MatchBeginName

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 467 · function

```
Query trace_analyzer::Query::MatchBeginName(const std::string & name)
```

AST · строки 467–469

```
468 Возвращает (Query(EVENT_NAME) == Query(name)) && MatchBeginWithEnd()
```

<a id="sym-1998268"></a>

## trace_analyzer::Query::MatchCompleteName

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 472 · function

```
Query trace_analyzer::Query::MatchCompleteName(const std::string & name)
```

AST · строки 472–474

```
473 Возвращает (Query(EVENT_NAME) == Query(name)) && MatchComplete()
```

<a id="sym-1998269"></a>

## trace_analyzer::Query::MatchThread

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 477 · function

```
Query trace_analyzer::Query::MatchThread(const TraceEvent::ProcessThreadID & thread)
```

AST · строки 477–480

```
478 Возвращает (Query(EVENT_PID) == Query::Int(thread.process_id)) && (Query(EVENT_TID) == Query::Int(thread.thread_id))
```

<a id="sym-1998270"></a>

## trace_analyzer::Query::MatchCrossThread

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 483 · function

```
Query trace_analyzer::Query::MatchCrossThread()
```

AST · строки 483–486

```
484 Возвращает (Query(EVENT_PID) != Query(OTHER_PID)) || (Query(EVENT_TID) != Query(OTHER_TID))
```

<a id="sym-1998271"></a>

## trace_analyzer::Query::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 492 · prototype

```
Query trace_analyzer::Query::operator ==(const Query & rhs) const
```

Комментарий исходника

```
Boolean operators:
```

<a id="sym-1998272"></a>

## trace_analyzer::Query::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 493 · prototype

```
Query trace_analyzer::Query::operator !=(const Query & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998273"></a>

## trace_analyzer::Query::operator <

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 494 · prototype

```
Query trace_analyzer::Query::operator <(const Query & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998274"></a>

## trace_analyzer::Query::operator <=

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 495 · prototype

```
Query trace_analyzer::Query::operator <=(const Query & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998275"></a>

## trace_analyzer::Query::operator >

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 496 · prototype

```
Query trace_analyzer::Query::operator >(const Query & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998276"></a>

## trace_analyzer::Query::operator >=

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 497 · prototype

```
Query trace_analyzer::Query::operator >=(const Query & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998277"></a>

## trace_analyzer::Query::operator &&

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 498 · prototype

```
Query trace_analyzer::Query::operator &&(const Query & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998278"></a>

## trace_analyzer::Query::operator ||

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 499 · prototype

```
Query trace_analyzer::Query::operator ||(const Query & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998279"></a>

## trace_analyzer::Query::operator !

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 500 · prototype

```
Query trace_analyzer::Query::operator !() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998280"></a>

## trace_analyzer::Query::operator +

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 504 · prototype

```
Query trace_analyzer::Query::operator +(const Query & rhs) const
```

Комментарий исходника

```
Arithmetic operators:
Following operators are applied to double arguments:
```

<a id="sym-1998281"></a>

## trace_analyzer::Query::operator -

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 505 · prototype

```
Query trace_analyzer::Query::operator -(const Query & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998282"></a>

## trace_analyzer::Query::operator *

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 506 · prototype

```
Query trace_analyzer::Query::operator *(const Query & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998283"></a>

## trace_analyzer::Query::operator /

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 507 · prototype

```
Query trace_analyzer::Query::operator /(const Query & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998284"></a>

## trace_analyzer::Query::operator -

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 508 · prototype

```
Query trace_analyzer::Query::operator -() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998285"></a>

## trace_analyzer::Query::operator %

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 510 · prototype

```
Query trace_analyzer::Query::operator %(const Query & rhs) const
```

Комментарий исходника

```
Mod operates on int64_t args (doubles are casted to int64_t beforehand):
```

<a id="sym-1998286"></a>

## trace_analyzer::Query::Evaluate

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 514 · prototype

```
bool trace_analyzer::Query::Evaluate(const TraceEvent & event) const
```

Комментарий исходника

```
Return true if the given event matches this query tree.
This is a recursive method that walks the query tree.
```

<a id="sym-1998287"></a>

## trace_analyzer::Query::Query

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 592 · prototype

```
trace_analyzer::Query::Query(TraceEventMember member)
```

Употребления имени в той же области · [строка 238](symbols-1999.md#sym-1998206) · [строка 240](symbols-1999.md#sym-1998207) · [строка 243](symbols-1999.md#sym-1998208) · [строка 247](symbols-1999.md#sym-1998209)

Комментарий исходника

```
Compare with the given member.
```

<a id="sym-1998288"></a>

## trace_analyzer::Query::Query

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 595 · prototype

```
trace_analyzer::Query::Query(TraceEventMember member,const std::string & arg_name)
```

Употребления имени в той же области · [строка 238](symbols-1999.md#sym-1998206) · [строка 240](symbols-1999.md#sym-1998207) · [строка 243](symbols-1999.md#sym-1998208) · [строка 247](symbols-1999.md#sym-1998209)

Комментарий исходника

```
Compare with the given member argument value.
```

<a id="sym-1998289"></a>

## trace_analyzer::Query::Query

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 598 · prototype

```
trace_analyzer::Query::Query(const std::string & str)
```

Употребления имени в той же области · [строка 238](symbols-1999.md#sym-1998206) · [строка 240](symbols-1999.md#sym-1998207) · [строка 243](symbols-1999.md#sym-1998208) · [строка 247](symbols-1999.md#sym-1998209)

Комментарий исходника

```
Compare with the given string.
```

<a id="sym-1998290"></a>

## trace_analyzer::Query::Query

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 601 · prototype

```
trace_analyzer::Query::Query(double num)
```

Употребления имени в той же области · [строка 238](symbols-1999.md#sym-1998206) · [строка 240](symbols-1999.md#sym-1998207) · [строка 243](symbols-1999.md#sym-1998208) · [строка 247](symbols-1999.md#sym-1998209)

Комментарий исходника

```
Compare with the given number.
```

<a id="sym-1998291"></a>

## trace_analyzer::Query::Query

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 604 · prototype

```
trace_analyzer::Query::Query(const Query & left,const Query & right,Operator binary_op)
```

Употребления имени в той же области · [строка 238](symbols-1999.md#sym-1998206) · [строка 240](symbols-1999.md#sym-1998207) · [строка 243](symbols-1999.md#sym-1998208) · [строка 247](symbols-1999.md#sym-1998209)

Комментарий исходника

```
Construct a boolean Query that returns (left <binary_op> right).
```

<a id="sym-1998292"></a>

## trace_analyzer::Query::Query

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 607 · prototype

```
trace_analyzer::Query::Query(const Query & left,Operator unary_op)
```

Употребления имени в той же области · [строка 238](symbols-1999.md#sym-1998206) · [строка 240](symbols-1999.md#sym-1998207) · [строка 243](symbols-1999.md#sym-1998208) · [строка 247](symbols-1999.md#sym-1998209)

Комментарий исходника

```
Construct a boolean Query that returns (<binary_op> left).
```

<a id="sym-1998293"></a>

## trace_analyzer::Query::CompareAsDouble

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 612 · prototype

```
bool trace_analyzer::Query::CompareAsDouble(const TraceEvent & event,bool * result) const
```

Комментарий исходника

```
Try to compare left_ against right_ based on operator_.
If either left or right does not convert to double, false is returned.
Otherwise, true is returned and |result| is set to the comparison result.
```

<a id="sym-1998294"></a>

## trace_analyzer::Query::CompareAsString

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 617 · prototype

```
bool trace_analyzer::Query::CompareAsString(const TraceEvent & event,bool * result) const
```

Комментарий исходника

```
Try to compare left_ against right_ based on operator_.
If either left or right does not convert to string, false is returned.
Otherwise, true is returned and |result| is set to the comparison result.
```

<a id="sym-1998295"></a>

## trace_analyzer::Query::GetAsDouble

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 621 · prototype

```
bool trace_analyzer::Query::GetAsDouble(const TraceEvent & event,double * num) const
```

Комментарий исходника

```
Attempt to convert this Query to a double. On success, true is returned
and the double value is stored in |num|.
```

<a id="sym-1998296"></a>

## trace_analyzer::Query::GetAsString

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 625 · prototype

```
bool trace_analyzer::Query::GetAsString(const TraceEvent & event,std::string * str) const
```

Комментарий исходника

```
Attempt to convert this Query to a string. On success, true is returned
and the string value is stored in |str|.
```

<a id="sym-1998297"></a>

## trace_analyzer::Query::EvaluateArithmeticOperator

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 628 · prototype

```
bool trace_analyzer::Query::EvaluateArithmeticOperator(const TraceEvent & event,double * num) const
```

Комментарий исходника

```
Evaluate this Query as an arithmetic operator on left_ and right_.
```

<a id="sym-1998298"></a>

## trace_analyzer::Query::GetMemberValueAsDouble

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 632 · prototype

```
bool trace_analyzer::Query::GetMemberValueAsDouble(const TraceEvent & event,double * num) const
```

Комментарий исходника

```
For QUERY_EVENT_MEMBER Query: attempt to get the double value of the Query.
```

<a id="sym-1998299"></a>

## trace_analyzer::Query::GetMemberValueAsString

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 635 · prototype

```
bool trace_analyzer::Query::GetMemberValueAsString(const TraceEvent & event,std::string * num) const
```

Комментарий исходника

```
For QUERY_EVENT_MEMBER Query: attempt to get the string value of the Query.
```

<a id="sym-1998300"></a>

## trace_analyzer::Query::is_value

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 638 · function

```
bool trace_analyzer::Query::is_value() const
```

Результат определяет оператор != для левого операнда type_ и правого операнда QUERY_BOOLEAN_OPERATOR.

AST · строки 638–638

```
638 Возвращает type_ != QUERY_BOOLEAN_OPERATOR
```

<a id="sym-1998301"></a>

## trace_analyzer::Query::is_unary_operator

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 640 · function

```
bool trace_analyzer::Query::is_unary_operator() const
```

AST · строки 640–642

```
641 Возвращает operator_ == OP_NOT || operator_ == OP_NEGATE
```

<a id="sym-1998302"></a>

## trace_analyzer::Query::is_comparison_operator

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 644 · function

```
bool trace_analyzer::Query::is_comparison_operator() const
```

AST · строки 644–646

```
645 Возвращает operator_ != OP_INVALID && operator_ < OP_AND
```

<a id="sym-1998303"></a>

## trace_analyzer::Query::SelectTargetEvent

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 648 · prototype

```
const TraceEvent * trace_analyzer::Query::SelectTargetEvent(const TraceEvent * ev,TraceEventMember member)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998304"></a>

## trace_analyzer::Query::left

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 651 · prototype

```
const Query & trace_analyzer::Query::left() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998305"></a>

## trace_analyzer::Query::right

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 652 · prototype

```
const Query & trace_analyzer::Query::right() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998306"></a>

## trace_analyzer::QueryNode::QueryNode

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 669 · prototype

```
trace_analyzer::QueryNode::QueryNode(const Query & query)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998307"></a>

## trace_analyzer::QueryNode::query

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 670 · function

```
const Query & trace_analyzer::QueryNode::query() const
```

Границы Ctags · строки 670–670

```
670 Возвращает query_
```

<a id="sym-1998308"></a>

## trace_analyzer::QueryNode::~QueryNode

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 674 · prototype

```
trace_analyzer::QueryNode::~QueryNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998309"></a>

## trace_analyzer::TraceAnalyzer::TraceAnalyzer

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 682 · prototype

```
trace_analyzer::TraceAnalyzer::TraceAnalyzer(const TraceAnalyzer &)
```

Явное объявление · строки 682–682

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998310"></a>

## trace_analyzer::TraceAnalyzer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 683 · prototype

```
TraceAnalyzer & trace_analyzer::TraceAnalyzer::operator =(const TraceAnalyzer &)
```

Явное объявление · строки 683–683

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998311"></a>

## trace_analyzer::TraceAnalyzer::~TraceAnalyzer

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 685 · prototype

```
trace_analyzer::TraceAnalyzer::~TraceAnalyzer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998312"></a>

## trace_analyzer::TraceAnalyzer::Create

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 689 · prototype

```
std::unique_ptr<TraceAnalyzer> trace_analyzer::TraceAnalyzer::Create(const std::string & json_events)
```

Комментарий исходника

```
Use trace events from JSON string generated by tracing API.
Returns non-NULL if the JSON is successfully parsed.
```

<a id="sym-1998313"></a>

## trace_analyzer::TraceAnalyzer::SetIgnoreMetadataEvents

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 692 · function

```
void trace_analyzer::TraceAnalyzer::SetIgnoreMetadataEvents(bool ignore)
```

Выполняет присваивание ignore_metadata_events_ из ignore. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 692–694

```
693 Записывает в ignore_metadata_events_ значение ignore
```

<a id="sym-1998314"></a>

## trace_analyzer::TraceAnalyzer::AssociateBeginEndEvents

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 702 · prototype

```
void trace_analyzer::TraceAnalyzer::AssociateBeginEndEvents()
```

Комментарий исходника

```
Associate BEGIN and END events with each other. This allows Query(OTHER_*)
to access the associated event and enables Query(EVENT_DURATION).
An end event will match the most recent begin event with the same name,
category, process ID and thread ID. This matches what is shown in
about:tracing. After association, the BEGIN event will point to the
matching END event, but the END event will not point to the BEGIN event.
```

<a id="sym-1998315"></a>

## trace_analyzer::TraceAnalyzer::AssociateAsyncBeginEndEvents

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 711 · prototype

```
void trace_analyzer::TraceAnalyzer::AssociateAsyncBeginEndEvents(bool match_pid=true)
```

Комментарий исходника

```
Associate ASYNC_BEGIN, ASYNC_STEP and ASYNC_END events with each other.
An ASYNC_END event will match the most recent ASYNC_BEGIN or ASYNC_STEP
event with the same name, category, and ID. This creates a singly linked
list of ASYNC_BEGIN->ASYNC_STEP...->ASYNC_END.
|match_pid| - If true, will only match async events which are running
under the same process ID, otherwise will allow linking
async events from different processes.
```

<a id="sym-1998316"></a>

## trace_analyzer::TraceAnalyzer::AssociateEvents

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 737 · prototype

```
void trace_analyzer::TraceAnalyzer::AssociateEvents(const Query & first,const Query & second,const Query & match)
```

Комментарий исходника

```
AssociateEvents can be used to customize event associations by setting the
other_event member of TraceEvent. This should be used to associate two
INSTANT events.

The assumptions are:
- |first| events occur before |second| events.
- the closest matching |second| event is the correct match.

|first|  - Eligible |first| events match this query.
|second| - Eligible |second| events match this query.
|match|  - This query is run on the |first| event. The OTHER_* EventMember
queries will point to an eligible |second| event. The query
should evaluate to true if the |first|/|second| pair is a match.

When a match is found, the pair will be associated by having the first
event's other_event member point to the other. AssociateEvents does not
clear previous associations, so it is possible to associate multiple pairs
of events by calling AssociateEvents more than once with different queries.

NOTE: AssociateEvents will overwrite existing other_event associations if
the queries pass for events that already had a previous association.

After calling any Find* method, it is not allowed to call AssociateEvents
again.
```

<a id="sym-1998317"></a>

## trace_analyzer::TraceAnalyzer::MergeAssociatedEventArgs

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 743 · prototype

```
void trace_analyzer::TraceAnalyzer::MergeAssociatedEventArgs()
```

Комментарий исходника

```
For each event, copy its arguments to the other_event argument map. If
argument name already exists, it will not be overwritten.
```

<a id="sym-1998318"></a>

## trace_analyzer::TraceAnalyzer::FindEvents

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 746 · prototype

```
size_t trace_analyzer::TraceAnalyzer::FindEvents(const Query & query,TraceEventVector * output)
```

Комментарий исходника

```
Find all events that match query and replace output vector.
```

<a id="sym-1998319"></a>

## trace_analyzer::TraceAnalyzer::FindFirstOf

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 749 · prototype

```
const TraceEvent * trace_analyzer::TraceAnalyzer::FindFirstOf(const Query & query)
```

Комментарий исходника

```
Find first event that matches query or NULL if not found.
```

<a id="sym-1998320"></a>

## trace_analyzer::TraceAnalyzer::FindLastOf

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 752 · prototype

```
const TraceEvent * trace_analyzer::TraceAnalyzer::FindLastOf(const Query & query)
```

Комментарий исходника

```
Find last event that matches query or NULL if not found.
```

<a id="sym-1998321"></a>

## trace_analyzer::TraceAnalyzer::GetThreadName

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 754 · prototype

```
const std::string & trace_analyzer::TraceAnalyzer::GetThreadName(const TraceEvent::ProcessThreadID & thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998322"></a>

## trace_analyzer::TraceAnalyzer::TraceAnalyzer

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 757 · prototype

```
trace_analyzer::TraceAnalyzer::TraceAnalyzer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998323"></a>

## trace_analyzer::TraceAnalyzer::SetEvents

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 759 · prototype

```
bool trace_analyzer::TraceAnalyzer::SetEvents(const std::string & json_events)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998324"></a>

## trace_analyzer::TraceAnalyzer::ParseMetadata

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 762 · prototype

```
void trace_analyzer::TraceAnalyzer::ParseMetadata()
```

Комментарий исходника

```
Read metadata (thread names, etc) from events.
```

<a id="sym-1998325"></a>

## trace_analyzer::Start

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 774 · prototype

```
void trace_analyzer::Start(const std::string & category_filter_string)
```

Комментарий исходника

```
Utility functions for collecting process-local traces and creating a
|TraceAnalyzer| from the result. Please see comments in trace_config.h to
understand how the |category_filter_string| works. Use "*" to enable all
default categories.
```

<a id="sym-1998326"></a>

## trace_analyzer::Stop

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 775 · prototype

```
std::unique_ptr<TraceAnalyzer> trace_analyzer::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998327"></a>

## trace_analyzer::RateStatsOptions::RateStatsOptions

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 787 · function

```
trace_analyzer::RateStatsOptions::RateStatsOptions()
```

AST · строки 787–787

```
787 Инициализирует — : trim_min(0u), trim_max(0u)
787 Пустое тело функции.
```

<a id="sym-1998328"></a>

## trace_analyzer::GetRateStats

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 798 · prototype

```
bool trace_analyzer::GetRateStats(const TraceEventVector & events,RateStats * stats,const RateStatsOptions * options)
```

Комментарий исходника

```
Calculate min/max/mean and standard deviation from the times between
adjacent events.
```

<a id="sym-1998329"></a>

## trace_analyzer::FindFirstOf

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 804 · prototype

```
bool trace_analyzer::FindFirstOf(const TraceEventVector & events,const Query & query,size_t position,size_t * return_index)
```

Комментарий исходника

```
Starting from |position|, find the first event that matches |query|.
Returns true if found, false otherwise.
```

<a id="sym-1998330"></a>

## trace_analyzer::FindLastOf

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 811 · prototype

```
bool trace_analyzer::FindLastOf(const TraceEventVector & events,const Query & query,size_t position,size_t * return_index)
```

Комментарий исходника

```
Starting from |position|, find the last event that matches |query|.
Returns true if found, false otherwise.
```

<a id="sym-1998331"></a>

## trace_analyzer::FindClosest

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 821 · prototype

```
bool trace_analyzer::FindClosest(const TraceEventVector & events,const Query & query,size_t position,size_t * return_closest,size_t * return_second_closest)
```

Комментарий исходника

```
Find the closest events to |position| in time that match |query|.
return_second_closest may be NULL. Closeness is determined by comparing
with the event timestamp.
Returns true if found, false otherwise. If both return parameters are
requested, both must be found for a successful result.
```

<a id="sym-1998332"></a>

## trace_analyzer::CountMatches

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 828 · prototype

```
size_t trace_analyzer::CountMatches(const TraceEventVector & events,const Query & query,size_t begin_position,size_t end_position)
```

Комментарий исходника

```
Count matches, inclusive of |begin_position|, exclusive of |end_position|.
```

<a id="sym-1998333"></a>

## trace_analyzer::CountMatches

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_event_analyzer.h, строка 834 · function

```
size_t trace_analyzer::CountMatches(const TraceEventVector & events,const Query & query)
```

AST · строки 834–836

```
835 Возвращает CountMatches(events, query, 0u, events.size())
```

<a id="sym-1998334"></a>

## base::test::TracingEnvironment::TracingEnvironment

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_test_utils.h, строка 28 · prototype

```
base::test::TracingEnvironment::TracingEnvironment()
```

Комментарий исходника

```
Construct a tracing environment using the default Perfetto tracing
platform.
```

<a id="sym-1998335"></a>

## base::test::TracingEnvironment::TracingEnvironment

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_test_utils.h, строка 32 · prototype

```
base::test::TracingEnvironment::TracingEnvironment(TaskEnvironment &,scoped_refptr<SequencedTaskRunner>=ThreadPool::CreateSequencedTaskRunner ({}),base::tracing::PerfettoPlatform * =nullptr)
```

Комментарий исходника

```
Constructs a tracing environment with the given task runner and Perfetto
tracing platform.
```

<a id="sym-1998336"></a>

## base::test::TracingEnvironment::~TracingEnvironment

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_test_utils.h, строка 36 · prototype

```
base::test::TracingEnvironment::~TracingEnvironment()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998337"></a>

## base::test::TracingEnvironment::GetDefaultTraceConfig

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_test_utils.h, строка 39 · prototype

```
perfetto::protos::gen::TraceConfig base::test::TracingEnvironment::GetDefaultTraceConfig()
```

Комментарий исходника

```
Builds a default Perfetto trace config with track events enabled.
```

<a id="sym-1998338"></a>

## base::test::TraceToFile::TraceToFile

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_to_file.h, строка 15 · prototype

```
base::test::TraceToFile::TraceToFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998339"></a>

## base::test::TraceToFile::~TraceToFile

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_to_file.h, строка 16 · prototype

```
base::test::TraceToFile::~TraceToFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998340"></a>

## base::test::TraceToFile::BeginTracingFromCommandLineOptions

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_to_file.h, строка 18 · prototype

```
void base::test::TraceToFile::BeginTracingFromCommandLineOptions()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998341"></a>

## base::test::TraceToFile::BeginTracing

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_to_file.h, строка 19 · prototype

```
void base::test::TraceToFile::BeginTracing(const base::FilePath & path,const std::string & categories)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998342"></a>

## base::test::TraceToFile::EndTracingIfNeeded

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_to_file.h, строка 20 · prototype

```
void base::test::TraceToFile::EndTracingIfNeeded()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998343"></a>

## base::test::TraceToFile::WriteFileHeader

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_to_file.h, строка 23 · prototype

```
void base::test::TraceToFile::WriteFileHeader()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998344"></a>

## base::test::TraceToFile::AppendFileFooter

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_to_file.h, строка 24 · prototype

```
void base::test::TraceToFile::AppendFileFooter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998345"></a>

## base::test::TraceToFile::TraceOutputCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/trace_to_file.h, строка 26 · prototype

```
void base::test::TraceToFile::TraceOutputCallback(const std::string & data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998346"></a>

## base::ExpectDictBooleanValue

Source/ThirdParty/WebRTC/5414/Include/base/test/values_test_util.h, строка 21 · prototype

```
void base::ExpectDictBooleanValue(bool expected_value,const Value::Dict & dict,StringPiece path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998347"></a>

## base::ExpectDictIntegerValue

Source/ThirdParty/WebRTC/5414/Include/base/test/values_test_util.h, строка 25 · prototype

```
void base::ExpectDictIntegerValue(int expected_value,const Value::Dict & dict,StringPiece path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998348"></a>

## base::ExpectDictStringValue

Source/ThirdParty/WebRTC/5414/Include/base/test/values_test_util.h, строка 29 · prototype

```
void base::ExpectDictStringValue(StringPiece expected_value,const Value::Dict & dict,StringPiece path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998349"></a>

## base::ExpectDictValue

Source/ThirdParty/WebRTC/5414/Include/base/test/values_test_util.h, строка 33 · prototype

```
void base::ExpectDictValue(const Value::Dict & expected_value,const Value::Dict & dict,StringPiece path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998350"></a>

## base::ExpectDictValue

Source/ThirdParty/WebRTC/5414/Include/base/test/values_test_util.h, строка 37 · prototype

```
void base::ExpectDictValue(const Value & expected_value,const Value::Dict & dict,StringPiece path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998351"></a>

## base::ExpectStringValue

Source/ThirdParty/WebRTC/5414/Include/base/test/values_test_util.h, строка 41 · prototype

```
void base::ExpectStringValue(const std::string & expected_str,const Value & actual)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998352"></a>

## base::test::DictionaryHasValue

Source/ThirdParty/WebRTC/5414/Include/base/test/values_test_util.h, строка 47 · prototype

```
testing::Matcher<const base::Value &> base::test::DictionaryHasValue(const std::string & key,const base::Value & expected_value)
```

Комментарий исходника

```
A custom GMock matcher which matches if a base::Value is a dictionary which
has a key |key| that is equal to |value|.
```

<a id="sym-1998353"></a>

## base::test::DictionaryHasValues

Source/ThirdParty/WebRTC/5414/Include/base/test/values_test_util.h, строка 53 · prototype

```
testing::Matcher<const base::Value &> base::test::DictionaryHasValues(const base::Value & template_value)
```

Комментарий исходника

```
A custom GMock matcher which matches if a base::Value is a dictionary which
contains all key/value pairs from |template_value|.
```

<a id="sym-1998354"></a>

## base::test::IsJsonMatcher::IsJsonMatcher

Source/ThirdParty/WebRTC/5414/Include/base/test/values_test_util.h, строка 60 · prototype

```
base::test::IsJsonMatcher::IsJsonMatcher(base::StringPiece json)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998355"></a>

## base::test::IsJsonMatcher::IsJsonMatcher

Source/ThirdParty/WebRTC/5414/Include/base/test/values_test_util.h, строка 61 · prototype

```
base::test::IsJsonMatcher::IsJsonMatcher(const base::Value & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998356"></a>

## base::test::IsJsonMatcher::IsJsonMatcher

Source/ThirdParty/WebRTC/5414/Include/base/test/values_test_util.h, строка 62 · prototype

```
base::test::IsJsonMatcher::IsJsonMatcher(const IsJsonMatcher & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998357"></a>

## base::test::IsJsonMatcher::~IsJsonMatcher

Source/ThirdParty/WebRTC/5414/Include/base/test/values_test_util.h, строка 63 · prototype

```
base::test::IsJsonMatcher::~IsJsonMatcher()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998358"></a>

## base::test::IsJsonMatcher::MatchAndExplain

Source/ThirdParty/WebRTC/5414/Include/base/test/values_test_util.h, строка 65 · prototype

```
bool base::test::IsJsonMatcher::MatchAndExplain(base::StringPiece json,testing::MatchResultListener * listener) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998359"></a>

## base::test::IsJsonMatcher::MatchAndExplain

Source/ThirdParty/WebRTC/5414/Include/base/test/values_test_util.h, строка 67 · prototype

```
bool base::test::IsJsonMatcher::MatchAndExplain(const base::Value & value,testing::MatchResultListener * listener) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998360"></a>

## base::test::IsJsonMatcher::MatchAndExplain

Source/ThirdParty/WebRTC/5414/Include/base/test/values_test_util.h, строка 69 · prototype

```
bool base::test::IsJsonMatcher::MatchAndExplain(const base::Value::Dict & dict,testing::MatchResultListener * listener) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998361"></a>

## base::test::IsJsonMatcher::MatchAndExplain

Source/ThirdParty/WebRTC/5414/Include/base/test/values_test_util.h, строка 71 · prototype

```
bool base::test::IsJsonMatcher::MatchAndExplain(const base::Value::List & list,testing::MatchResultListener * listener) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998362"></a>

## base::test::IsJsonMatcher::DescribeTo

Source/ThirdParty/WebRTC/5414/Include/base/test/values_test_util.h, строка 73 · prototype

```
void base::test::IsJsonMatcher::DescribeTo(std::ostream * os) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998363"></a>

## base::test::IsJsonMatcher::DescribeNegationTo

Source/ThirdParty/WebRTC/5414/Include/base/test/values_test_util.h, строка 74 · prototype

```
void base::test::IsJsonMatcher::DescribeNegationTo(std::ostream * os) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998364"></a>

## base::test::IsJsonMatcher::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/values_test_util.h, строка 77 · prototype

```
IsJsonMatcher & base::test::IsJsonMatcher::operator =(const IsJsonMatcher & other)
```

Явное объявление · строки 77–77

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998365"></a>

## base::test::IsJson

Source/ThirdParty/WebRTC/5414/Include/base/test/values_test_util.h, строка 91 · function

```
testing::PolymorphicMatcher<IsJsonMatcher> base::test::IsJson(const T & value)
```

AST · строки 91–93

```
92 Возвращает testing::MakePolymorphicMatcher(IsJsonMatcher(value))
```

<a id="sym-1998366"></a>

## base::test::ParseJson

Source/ThirdParty/WebRTC/5414/Include/base/test/values_test_util.h, строка 98 · prototype

```
Value base::test::ParseJson(StringPiece json)
```

Комментарий исходника

```
Parses `json` as JSON, allowing trailing commas, and returns the resulting
value.  If `json` fails to parse, causes an EXPECT failure and returns the
Null Value.
```

<a id="sym-1998367"></a>

## base::test::ParseJsonDict

Source/ThirdParty/WebRTC/5414/Include/base/test/values_test_util.h, строка 103 · prototype

```
Value::Dict base::test::ParseJsonDict(StringPiece json)
```

Комментарий исходника

```
Just like ParseJson(), except returns Dicts/Lists. If `json` fails to parse
or is not of the expected type, causes an EXPECT failure and returns an empty
container.
```

<a id="sym-1998368"></a>

## base::test::ParseJsonList

Source/ThirdParty/WebRTC/5414/Include/base/test/values_test_util.h, строка 104 · prototype

```
Value::List base::test::ParseJsonList(StringPiece json)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998369"></a>

## base::test::WithFeatureOverride::WithFeatureOverride

Source/ThirdParty/WebRTC/5414/Include/base/test/with_feature_override.h, строка 40 · prototype

```
base::test::WithFeatureOverride::WithFeatureOverride(const base::Feature & feature)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998370"></a>

## base::test::WithFeatureOverride::~WithFeatureOverride

Source/ThirdParty/WebRTC/5414/Include/base/test/with_feature_override.h, строка 41 · prototype

```
base::test::WithFeatureOverride::~WithFeatureOverride()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998371"></a>

## base::test::WithFeatureOverride::WithFeatureOverride

Source/ThirdParty/WebRTC/5414/Include/base/test/with_feature_override.h, строка 43 · prototype

```
base::test::WithFeatureOverride::WithFeatureOverride(const WithFeatureOverride &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998372"></a>

## base::test::WithFeatureOverride::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/with_feature_override.h, строка 44 · prototype

```
WithFeatureOverride & base::test::WithFeatureOverride::operator =(const WithFeatureOverride &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998373"></a>

## base::test::WithFeatureOverride::IsParamFeatureEnabled

Source/ThirdParty/WebRTC/5414/Include/base/test/with_feature_override.h, строка 48 · prototype

```
bool base::test::WithFeatureOverride::IsParamFeatureEnabled()
```

Комментарий исходника

```
Use to know if the configured feature provided in the constructor is
enabled or not.
```

<a id="sym-1998374"></a>

## base::internal::cityhash_v111::Uint128Low64

Source/ThirdParty/WebRTC/5414/Include/base/third_party/cityhash/city.h, строка 81 · function

```
uint64 base::internal::cityhash_v111::Uint128Low64(const uint128 & x)
```

AST · строки 81–83

```
82 Возвращает x.first
```

<a id="sym-1998375"></a>

## base::internal::cityhash_v111::Uint128High64

Source/ThirdParty/WebRTC/5414/Include/base/third_party/cityhash/city.h, строка 84 · function

```
uint64 base::internal::cityhash_v111::Uint128High64(const uint128 & x)
```

AST · строки 84–86

```
85 Возвращает x.second
```

<a id="sym-1998376"></a>

## base::internal::cityhash_v111::CityHash64

Source/ThirdParty/WebRTC/5414/Include/base/third_party/cityhash/city.h, строка 89 · prototype

```
uint64 base::internal::cityhash_v111::CityHash64(const char * buf,size_t len)
```

Комментарий исходника

```
Hash function for a byte array.
```

<a id="sym-1998377"></a>

## base::internal::cityhash_v111::CityHash64WithSeed

Source/ThirdParty/WebRTC/5414/Include/base/third_party/cityhash/city.h, строка 93 · prototype

```
uint64 base::internal::cityhash_v111::CityHash64WithSeed(const char * buf,size_t len,uint64 seed)
```

Комментарий исходника

```
Hash function for a byte array.  For convenience, a 64-bit seed is also
hashed into the result.
```

<a id="sym-1998378"></a>

## base::internal::cityhash_v111::CityHash64WithSeeds

Source/ThirdParty/WebRTC/5414/Include/base/third_party/cityhash/city.h, строка 97 · prototype

```
uint64 base::internal::cityhash_v111::CityHash64WithSeeds(const char * buf,size_t len,uint64 seed0,uint64 seed1)
```

Комментарий исходника

```
Hash function for a byte array.  For convenience, two seeds are also
hashed into the result.
```

<a id="sym-1998379"></a>

## base::internal::cityhash_v111::CityHash128

Source/ThirdParty/WebRTC/5414/Include/base/third_party/cityhash/city.h, строка 103 · prototype

```
uint128 base::internal::cityhash_v111::CityHash128(const char * s,size_t len)
```

Комментарий исходника

```
Hash function for a byte array.
```

<a id="sym-1998380"></a>

## base::internal::cityhash_v111::CityHash128WithSeed

Source/ThirdParty/WebRTC/5414/Include/base/third_party/cityhash/city.h, строка 107 · prototype

```
uint128 base::internal::cityhash_v111::CityHash128WithSeed(const char * s,size_t len,uint128 seed)
```

Комментарий исходника

```
Hash function for a byte array.  For convenience, a 128-bit seed is also
hashed into the result.
```

<a id="sym-1998381"></a>

## base::internal::cityhash_v111::CityHash32

Source/ThirdParty/WebRTC/5414/Include/base/third_party/cityhash/city.h, строка 110 · prototype

```
uint32 base::internal::cityhash_v111::CityHash32(const char * buf,size_t len)
```

Комментарий исходника

```
Hash function for a byte array.  Most useful in 32-bit binaries.
```

<a id="sym-1998382"></a>

## base::internal::cityhash_v111::Hash128to64

Source/ThirdParty/WebRTC/5414/Include/base/third_party/cityhash/city.h, строка 114 · function

```
uint64 base::internal::cityhash_v111::Hash128to64(const uint128 & x)
```

AST · строки 114–123

```
116 Объявляет — const uint64 kMul = 0x9ddfea08eb382d69ULL;
117 Объявляет — uint64 a = (Uint128Low64(x) ^ Uint128High64(x)) * kMul;
118 Обновляет a операцией ^= с (a >> 47)
119 Объявляет — uint64 b = (Uint128High64(x) ^ a) * kMul;
120 Обновляет b операцией ^= с (b >> 47)
121 Обновляет b операцией *= с kMul
122 Возвращает b
```

<a id="sym-1998383"></a>

## base::internal::cityhash_v103::Uint128Low64

Source/ThirdParty/WebRTC/5414/Include/base/third_party/cityhash_v103/src/city_v103.h, строка 59 · function

```
uint64 base::internal::cityhash_v103::Uint128Low64(const uint128 & x)
```

AST · строки 59–61

```
60 Возвращает x.first
```

<a id="sym-1998384"></a>

## base::internal::cityhash_v103::Uint128High64

Source/ThirdParty/WebRTC/5414/Include/base/third_party/cityhash_v103/src/city_v103.h, строка 62 · function

```
uint64 base::internal::cityhash_v103::Uint128High64(const uint128 & x)
```

AST · строки 62–64

```
63 Возвращает x.second
```

<a id="sym-1998385"></a>

## base::internal::cityhash_v103::CityHash64

Source/ThirdParty/WebRTC/5414/Include/base/third_party/cityhash_v103/src/city_v103.h, строка 67 · prototype

```
uint64 base::internal::cityhash_v103::CityHash64(const char * buf,size_t len)
```

Комментарий исходника

```
Hash function for a byte array.
```

<a id="sym-1998386"></a>

## base::internal::cityhash_v103::CityHash64WithSeed

Source/ThirdParty/WebRTC/5414/Include/base/third_party/cityhash_v103/src/city_v103.h, строка 71 · prototype

```
uint64 base::internal::cityhash_v103::CityHash64WithSeed(const char * buf,size_t len,uint64 seed)
```

Комментарий исходника

```
Hash function for a byte array.  For convenience, a 64-bit seed is also
hashed into the result.
```

<a id="sym-1998387"></a>

## base::internal::cityhash_v103::CityHash64WithSeeds

Source/ThirdParty/WebRTC/5414/Include/base/third_party/cityhash_v103/src/city_v103.h, строка 75 · prototype

```
uint64 base::internal::cityhash_v103::CityHash64WithSeeds(const char * buf,size_t len,uint64 seed0,uint64 seed1)
```

Комментарий исходника

```
Hash function for a byte array.  For convenience, two seeds are also
hashed into the result.
```

<a id="sym-1998388"></a>

## base::internal::cityhash_v103::CityHash128

Source/ThirdParty/WebRTC/5414/Include/base/third_party/cityhash_v103/src/city_v103.h, строка 81 · prototype

```
uint128 base::internal::cityhash_v103::CityHash128(const char * s,size_t len)
```

Комментарий исходника

```
Hash function for a byte array.
```

<a id="sym-1998389"></a>

## base::internal::cityhash_v103::CityHash128WithSeed

Source/ThirdParty/WebRTC/5414/Include/base/third_party/cityhash_v103/src/city_v103.h, строка 85 · prototype

```
uint128 base::internal::cityhash_v103::CityHash128WithSeed(const char * s,size_t len,uint128 seed)
```

Комментарий исходника

```
Hash function for a byte array.  For convenience, a 128-bit seed is also
hashed into the result.
```

<a id="sym-1998390"></a>

## base::internal::cityhash_v103::Hash128to64

Source/ThirdParty/WebRTC/5414/Include/base/third_party/cityhash_v103/src/city_v103.h, строка 89 · function

```
uint64 base::internal::cityhash_v103::Hash128to64(const uint128 & x)
```

AST · строки 89–98

```
91 Объявляет — const uint64 kMul = 0x9ddfea08eb382d69ULL;
92 Объявляет — uint64 a = (Uint128Low64(x) ^ Uint128High64(x)) * kMul;
93 Обновляет a операцией ^= с (a >> 47)
94 Объявляет — uint64 b = (Uint128High64(x) ^ a) * kMul;
95 Обновляет b операцией ^= с (b >> 47)
96 Обновляет b операцией *= с kMul
97 Возвращает b
```

<a id="sym-1998391"></a>

## double_conversion::BignumDtoa

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum-dtoa.h, строка 79 · prototype

```
void double_conversion::BignumDtoa(double v,BignumDtoaMode mode,int requested_digits,Vector<char> buffer,int * length,int * point)
```

Комментарий исходника

```
Converts the given double 'v' to ascii.
The result should be interpreted as buffer * 10^(point-length).
The buffer will be null-terminated.

The input v must be > 0 and different from NaN, and Infinity.

The output depends on the given mode:
- SHORTEST: produce the least amount of digits for which the internal
identity requirement is still satisfied. If the digits are printed
(together with the correct exponent) then reading this number will give
'v' again. The buffer will choose the representation that is closest to
'v'. If there are two at the same distance, than the number is round up.
In this mode the 'requested_digits' parameter is ignored.
- FIXED: produces digits necessary to print a given number with
'requested_digits' digits after the decimal point. The produced digits
might be too short in which case the caller has to fill the gaps with '0's.
Example: toFixed(0.001, 5) is allowed to return buffer="1", point=-2.
Halfway cases are rounded up. The call toFixed(0.15, 2) thus returns
buffer="2", point=0.
Note: the length of the returned buffer has no meaning wrt the significance
of its digits. That is, just because it contains '0's does not mean that
any other digit would not satisfy the internal identity requirement.
- PRECISION: produces 'requested_digits' where the first digit is not '0'.
Even though the length of produced digits usually equals
'requested_digits', the function is allowed to return fewer digits, in
which case the caller has to fill the missing digits with '0's.
Halfway cases are again rounded up.
'BignumDtoa' expects the given buffer to be big enough to hold all digits
and a terminating null-character.
```

<a id="sym-1998392"></a>

## double_conversion::Bignum::Bignum

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 42 · function

```
double_conversion::Bignum::Bignum()
```

AST · строки 42–42

```
42 Инициализирует — : used_bigits_(0), exponent_(0)
42 Пустое тело функции.
```

<a id="sym-1998393"></a>

## double_conversion::Bignum::AssignUInt16

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 44 · prototype

```
void double_conversion::Bignum::AssignUInt16(const uint16_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998394"></a>

## double_conversion::Bignum::AssignUInt64

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 45 · prototype

```
void double_conversion::Bignum::AssignUInt64(uint64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998395"></a>

## double_conversion::Bignum::AssignBignum

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 46 · prototype

```
void double_conversion::Bignum::AssignBignum(const Bignum & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998396"></a>

## double_conversion::Bignum::AssignDecimalString

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 48 · prototype

```
void double_conversion::Bignum::AssignDecimalString(const Vector<const char> value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998397"></a>

## double_conversion::Bignum::AssignHexString

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 49 · prototype

```
void double_conversion::Bignum::AssignHexString(const Vector<const char> value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998398"></a>

## double_conversion::Bignum::AssignPowerUInt16

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 51 · prototype

```
void double_conversion::Bignum::AssignPowerUInt16(uint16_t base,const int exponent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998399"></a>

## double_conversion::Bignum::AddUInt64

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 53 · prototype

```
void double_conversion::Bignum::AddUInt64(const uint64_t operand)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998400"></a>

## double_conversion::Bignum::AddBignum

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 54 · prototype

```
void double_conversion::Bignum::AddBignum(const Bignum & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998401"></a>

## double_conversion::Bignum::SubtractBignum

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 56 · prototype

```
void double_conversion::Bignum::SubtractBignum(const Bignum & other)
```

Комментарий исходника

```
Precondition: this >= other.
```

<a id="sym-1998402"></a>

## double_conversion::Bignum::Square

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 58 · prototype

```
void double_conversion::Bignum::Square()
```

[Одноимённые определения макроса](macros.md#macro-1853)

<a id="sym-1998403"></a>

## double_conversion::Bignum::ShiftLeft

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 59 · prototype

```
void double_conversion::Bignum::ShiftLeft(const int shift_amount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998404"></a>

## double_conversion::Bignum::MultiplyByUInt32

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 60 · prototype

```
void double_conversion::Bignum::MultiplyByUInt32(const uint32_t factor)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 63](symbols-1999.md#sym-1998407)

<a id="sym-1998405"></a>

## double_conversion::Bignum::MultiplyByUInt64

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 61 · prototype

```
void double_conversion::Bignum::MultiplyByUInt64(const uint64_t factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998406"></a>

## double_conversion::Bignum::MultiplyByPowerOfTen

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 62 · prototype

```
void double_conversion::Bignum::MultiplyByPowerOfTen(const int exponent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998407"></a>

## double_conversion::Bignum::Times10

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 63 · function

```
void double_conversion::Bignum::Times10()
```

Возвращает результат MultiplyByUInt32 с аргументами 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает MultiplyByUInt32(10)
```

<a id="sym-1998408"></a>

## double_conversion::Bignum::DivideModuloIntBignum

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 68 · prototype

```
uint16_t double_conversion::Bignum::DivideModuloIntBignum(const Bignum & other)
```

Комментарий исходника

```
Pseudocode:
int result = this / other;
this = this % other;
In the worst case this function is in O(this/other).
```

<a id="sym-1998409"></a>

## double_conversion::Bignum::ToHexString

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 70 · prototype

```
bool double_conversion::Bignum::ToHexString(char * buffer,const int buffer_size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998410"></a>

## double_conversion::Bignum::Compare

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 76 · prototype

```
int double_conversion::Bignum::Compare(const Bignum & a,const Bignum & b)
```

Комментарий исходника

```
Returns
-1 if a < b,
0 if a == b, and
+1 if a > b.
```

<a id="sym-1998411"></a>

## double_conversion::Bignum::Equal

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 77 · function

```
bool double_conversion::Bignum::Equal(const Bignum & a,const Bignum & b)
```

AST · строки 77–79

```
78 Возвращает Compare(a, b) == 0
```

<a id="sym-1998412"></a>

## double_conversion::Bignum::LessEqual

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 80 · function

```
bool double_conversion::Bignum::LessEqual(const Bignum & a,const Bignum & b)
```

AST · строки 80–82

```
81 Возвращает Compare(a, b) <= 0
```

<a id="sym-1998413"></a>

## double_conversion::Bignum::Less

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 83 · function

```
bool double_conversion::Bignum::Less(const Bignum & a,const Bignum & b)
```

AST · строки 83–85

```
84 Возвращает Compare(a, b) < 0
```

<a id="sym-1998414"></a>

## double_conversion::Bignum::PlusCompare

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 87 · prototype

```
int double_conversion::Bignum::PlusCompare(const Bignum & a,const Bignum & b,const Bignum & c)
```

Комментарий исходника

```
Returns Compare(a + b, c);
```

<a id="sym-1998415"></a>

## double_conversion::Bignum::PlusEqual

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 89 · function

```
bool double_conversion::Bignum::PlusEqual(const Bignum & a,const Bignum & b,const Bignum & c)
```

AST · строки 89–91

```
90 Возвращает PlusCompare(a, b, c) == 0
```

<a id="sym-1998416"></a>

## double_conversion::Bignum::PlusLessEqual

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 93 · function

```
bool double_conversion::Bignum::PlusLessEqual(const Bignum & a,const Bignum & b,const Bignum & c)
```

AST · строки 93–95

```
94 Возвращает PlusCompare(a, b, c) <= 0
```

<a id="sym-1998417"></a>

## double_conversion::Bignum::PlusLess

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 97 · function

```
bool double_conversion::Bignum::PlusLess(const Bignum & a,const Bignum & b,const Bignum & c)
```

AST · строки 97–99

```
98 Возвращает PlusCompare(a, b, c) < 0
```

<a id="sym-1998418"></a>

## double_conversion::Bignum::EnsureCapacity

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 114 · function

```
void double_conversion::Bignum::EnsureCapacity(const int size)
```

AST · строки 114–118

```
115 Если (size > kBigitCapacity)
116   Вызывает DOUBLE_CONVERSION_UNREACHABLE()
```

<a id="sym-1998419"></a>

## double_conversion::Bignum::Align

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 119 · prototype

```
void double_conversion::Bignum::Align(const Bignum & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998420"></a>

## double_conversion::Bignum::Clamp

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 120 · prototype

```
void double_conversion::Bignum::Clamp()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998421"></a>

## double_conversion::Bignum::IsClamped

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 121 · function

```
bool double_conversion::Bignum::IsClamped() const
```

AST · строки 121–123

```
122 Возвращает used_bigits_ == 0 || RawBigit(used_bigits_ - 1) != 0
```

<a id="sym-1998422"></a>

## double_conversion::Bignum::Zero

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 124 · function

```
void double_conversion::Bignum::Zero()
```

AST · строки 124–127

```
125 Записывает в used_bigits_ значение 0
126 Записывает в exponent_ значение 0
```

<a id="sym-1998423"></a>

## double_conversion::Bignum::BigitsShiftLeft

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 131 · prototype

```
void double_conversion::Bignum::BigitsShiftLeft(const int shift_amount)
```

Комментарий исходника

```
Requires this to have enough capacity (no tests done).
Updates used_bigits_ if necessary.
shift_amount must be < kBigitSize.
```

<a id="sym-1998424"></a>

## double_conversion::Bignum::BigitLength

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 133 · function

```
int double_conversion::Bignum::BigitLength() const
```

AST · строки 133–133

```
133 Возвращает used_bigits_ + exponent_
```

<a id="sym-1998425"></a>

## double_conversion::Bignum::RawBigit

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 134 · prototype

```
Chunk & double_conversion::Bignum::RawBigit(const int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998426"></a>

## double_conversion::Bignum::RawBigit

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 135 · prototype

```
const Chunk & double_conversion::Bignum::RawBigit(const int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998427"></a>

## double_conversion::Bignum::BigitOrZero

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 136 · prototype

```
Chunk double_conversion::Bignum::BigitOrZero(const int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998428"></a>

## double_conversion::Bignum::SubtractTimes

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 137 · prototype

```
void double_conversion::Bignum::SubtractTimes(const Bignum & other,const int factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998429"></a>

## double_conversion::Bignum::DOUBLE_CONVERSION_DISALLOW_COPY_AND_ASSIGN

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/bignum.h, строка 147 · prototype

```
double_conversion::Bignum::DOUBLE_CONVERSION_DISALLOW_COPY_AND_ASSIGN(Bignum)
```

[Одноимённые определения макроса](macros.md#macro-467)

<a id="sym-1998430"></a>

## double_conversion::PowersOfTenCache::GetCachedPowerForBinaryExponentRange

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/cached-powers.h, строка 46 · prototype

```
void double_conversion::PowersOfTenCache::GetCachedPowerForBinaryExponentRange(int min_exponent,int max_exponent,DiyFp * power,int * decimal_exponent)
```

Комментарий исходника

```
Returns a cached power-of-ten with a binary exponent in the range
[min_exponent; max_exponent] (boundaries included).
```

<a id="sym-1998431"></a>

## double_conversion::PowersOfTenCache::GetCachedPowerForDecimalExponent

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/cached-powers.h, строка 56 · prototype

```
void double_conversion::PowersOfTenCache::GetCachedPowerForDecimalExponent(int requested_exponent,DiyFp * power,int * found_exponent)
```

Комментарий исходника

```
Returns a cached power of ten x ~= 10^k such that
k <= decimal_exponent < k + kCachedPowersDecimalDistance.
The given decimal_exponent must satisfy
kMinDecimalExponent <= requested_exponent, and
requested_exponent < kMaxDecimalExponent + kDecimalExponentDistance.
```

<a id="sym-1998432"></a>

## double_conversion::DiyFp::DiyFp

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/diy-fp.h, строка 45 · function

```
double_conversion::DiyFp::DiyFp()
```

AST · строки 45–45

```
45 Инициализирует — : f_(0), e_(0)
45 Пустое тело функции.
```

<a id="sym-1998433"></a>

## double_conversion::DiyFp::DiyFp

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/diy-fp.h, строка 46 · function

```
double_conversion::DiyFp::DiyFp(const uint64_t significand,const int32_t exponent)
```

AST · строки 46–46

```
46 Инициализирует — : f_(significand), e_(exponent)
46 Пустое тело функции.
```

<a id="sym-1998434"></a>

## double_conversion::DiyFp::Subtract

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/diy-fp.h, строка 52 · function

```
void double_conversion::DiyFp::Subtract(const DiyFp & other)
```

AST · строки 52–56

```
53 Вызывает DOUBLE_CONVERSION_ASSERT(e_ == other.e_)
54 Вызывает DOUBLE_CONVERSION_ASSERT(f_ >= other.f_)
55 Обновляет f_ операцией -= с other.f_
```

<a id="sym-1998435"></a>

## double_conversion::DiyFp::Minus

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/diy-fp.h, строка 61 · function

```
DiyFp double_conversion::DiyFp::Minus(const DiyFp & a,const DiyFp & b)
```

AST · строки 61–65

```
62 Объявляет — DiyFp result = a;
63 Вызывает result.Subtract(b)
64 Возвращает result
```

<a id="sym-1998436"></a>

## double_conversion::DiyFp::Multiply

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/diy-fp.h, строка 68 · function

```
void double_conversion::DiyFp::Multiply(const DiyFp & other)
```

AST · строки 68–87

```
73 Объявляет — const uint64_t kM32 = 0xFFFFFFFFU;
74 Объявляет — const uint64_t a = f_ >> 32;
75 Объявляет — const uint64_t b = f_ & kM32;
76 Объявляет — const uint64_t c = other.f_ >> 32;
77 Объявляет — const uint64_t d = other.f_ & kM32;
78 Объявляет — const uint64_t ac = a * c;
79 Объявляет — const uint64_t bc = b * c;
80 Объявляет — const uint64_t ad = a * d;
81 Объявляет — const uint64_t bd = b * d;
84 Объявляет — const uint64_t tmp = (bd >> 32) + (ad & kM32) + (bc & kM32) + (1U << 31);
85 Обновляет e_ операцией += с other.e_ + 64
86 Записывает в f_ значение ac + (ad >> 32) + (bc >> 32) + (tmp >> 32)
```

<a id="sym-1998437"></a>

## double_conversion::DiyFp::Times

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/diy-fp.h, строка 90 · function

```
DiyFp double_conversion::DiyFp::Times(const DiyFp & a,const DiyFp & b)
```

AST · строки 90–94

```
91 Объявляет — DiyFp result = a;
92 Вызывает result.Multiply(b)
93 Возвращает result
```

<a id="sym-1998438"></a>

## double_conversion::DiyFp::Normalize

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/diy-fp.h, строка 96 · function

```
void double_conversion::DiyFp::Normalize()
```

AST · строки 96–114

```
97 Вызывает DOUBLE_CONVERSION_ASSERT(f_ != 0)
98 Объявляет — uint64_t significand = f_;
99 Объявляет — int32_t exponent = e_;
103 Объявляет — const uint64_t k10MSBits = DOUBLE_CONVERSION_UINT64_2PART_C(0xFFC00000, 00000000);
104 Цикл с условием — while ((significand & k10MSBits) == 0)
105   Обновляет significand операцией <<= с 10
106   Обновляет exponent операцией -= с 10
108 Цикл с условием — while ((significand & kUint64MSB) == 0)
109   Обновляет significand операцией <<= с 1
110   Операция — exponent--
112 Записывает в f_ значение significand
113 Записывает в e_ значение exponent
```

<a id="sym-1998439"></a>

## double_conversion::DiyFp::Normalize

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/diy-fp.h, строка 116 · function

```
DiyFp double_conversion::DiyFp::Normalize(const DiyFp & a)
```

AST · строки 116–120

```
117 Объявляет — DiyFp result = a;
118 Вызывает result.Normalize()
119 Возвращает result
```

<a id="sym-1998440"></a>

## double_conversion::DiyFp::f

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/diy-fp.h, строка 122 · function

```
uint64_t double_conversion::DiyFp::f() const
```

AST · строки 122–122

```
122 Возвращает f_
```

<a id="sym-1998441"></a>

## double_conversion::DiyFp::e

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/diy-fp.h, строка 123 · function

```
int32_t double_conversion::DiyFp::e() const
```

AST · строки 123–123

```
123 Возвращает e_
```

<a id="sym-1998442"></a>

## double_conversion::DiyFp::set_f

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/diy-fp.h, строка 125 · function

```
void double_conversion::DiyFp::set_f(uint64_t new_value)
```

Выполняет присваивание f_ из new_value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–125

```
125 Записывает в f_ значение new_value
```

<a id="sym-1998443"></a>

## double_conversion::DiyFp::set_e

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/diy-fp.h, строка 126 · function

```
void double_conversion::DiyFp::set_e(int32_t new_value)
```

Выполняет присваивание e_ из new_value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–126

```
126 Записывает в e_ значение new_value
```

<a id="sym-1998444"></a>

## double_conversion::DoubleToStringConverter::DoubleToStringConverter

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/double-to-string.h, строка 140 · function

```
double_conversion::DoubleToStringConverter::DoubleToStringConverter(int flags,const char * infinity_symbol,const char * nan_symbol,char exponent_character,int decimal_in_shortest_low,int decimal_in_shortest_high,int max_leading_padding_zeroes_in_precision_mode,int max_trailing_padding_zeroes_in_precision_mode,int min_exponent_width=0)
```

AST · строки 140–164

```
149 Инициализирует — : flags_(flags), infinity_symbol_(infinity_symbol), nan_symbol_(nan_symbol), exponent_character_(exponent_character), decimal_in_shortest_low_(decimal_in_shortest_low), decimal_in_shortest_high_(decimal_in_shortest_high), max_leading_padding_zeroes_in_precision_mode_( max_leading_padding_zeroes_in_precision_mode), max_trailing_padding_zeroes_in_precision_mode_( max_trailing_padding_zeroes_in_precision_mode), min_exponent_width_(min_exponent_width)
162 Вызывает DOUBLE_CONVERSION_ASSERT(((flags & EMIT_TRAILING_DECIMAL_POINT) != 0) || !((flags & EMIT_TRAILING_ZERO_AFTER_POINT) != 0))
```

<a id="sym-1998445"></a>

## double_conversion::DoubleToStringConverter::EcmaScriptConverter

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/double-to-string.h, строка 175 · prototype

```
const DoubleToStringConverter & double_conversion::DoubleToStringConverter::EcmaScriptConverter()
```

Комментарий исходника

```
Returns a converter following the EcmaScript specification.

Flags: UNIQUE_ZERO and EMIT_POSITIVE_EXPONENT_SIGN.
Special values: "Infinity" and "NaN".
Lower case 'e' for exponential values.
decimal_in_shortest_low: -6
decimal_in_shortest_high: 21
max_leading_padding_zeroes_in_precision_mode: 6
max_trailing_padding_zeroes_in_precision_mode: 0
```

<a id="sym-1998446"></a>

## double_conversion::DoubleToStringConverter::ToShortest

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/double-to-string.h, строка 215 · function

```
bool double_conversion::DoubleToStringConverter::ToShortest(double value,StringBuilder * result_builder) const
```

Возвращает результат ToShortestIeeeNumber с аргументами value, result_builder, SHORTEST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–217

```
216 Возвращает ToShortestIeeeNumber(value, result_builder, SHORTEST)
```

<a id="sym-1998447"></a>

## double_conversion::DoubleToStringConverter::ToShortestSingle

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/double-to-string.h, строка 220 · function

```
bool double_conversion::DoubleToStringConverter::ToShortestSingle(float value,StringBuilder * result_builder) const
```

Возвращает результат ToShortestIeeeNumber с аргументами value, result_builder, SHORTEST_SINGLE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–222

```
221 Возвращает ToShortestIeeeNumber(value, result_builder, SHORTEST_SINGLE)
```

<a id="sym-1998448"></a>

## double_conversion::DoubleToStringConverter::ToFixed

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/double-to-string.h, строка 260 · prototype

```
bool double_conversion::DoubleToStringConverter::ToFixed(double value,int requested_digits,StringBuilder * result_builder) const
```

Комментарий исходника

```
Computes a decimal representation with a fixed number of digits after the
decimal point. The last emitted digit is rounded.

Examples:
ToFixed(3.12, 1) -> "3.1"
ToFixed(3.1415, 3) -> "3.142"
ToFixed(1234.56789, 4) -> "1234.5679"
ToFixed(1.23, 5) -> "1.23000"
ToFixed(0.1, 4) -> "0.1000"
ToFixed(1e30, 2) -> "1000000000000000019884624838656.00"
ToFixed(0.1, 30) -> "0.100000000000000005551115123126"
ToFixed(0.1, 17) -> "0.10000000000000001"

If requested_digits equals 0, then the tail of the result depends on
the EMIT_TRAILING_DECIMAL_POINT and EMIT_TRAILING_ZERO_AFTER_POINT.
Examples, for requested_digits == 0,
let EMIT_TRAILING_DECIMAL_POINT and EMIT_TRAILING_ZERO_AFTER_POINT be
- false and false: then 123.45 -> 123
0.678 -> 1
- true and false: then 123.45 -> 123.
0.678 -> 1.
- true and true: then 123.45 -> 123.0
0.678 -> 1.0

Returns true if the conversion succeeds. The conversion always succeeds
except for the following cases:
- the input value is special and no infinity_symbol or nan_symbol has
been provided to the constructor,
- 'value' > 10^kMaxFixedDigitsBeforePoint, or
- 'requested_digits' > kMaxFixedDigitsAfterPoint.
The last two conditions imply that the result for non-special values never
contains more than
1 + kMaxFixedDigitsBeforePoint + 1 + kMaxFixedDigitsAfterPoint characters
(one additional character for the sign, and one for the decimal point).
In addition, the buffer must be able to hold the trailing '\0' character.
```

<a id="sym-1998449"></a>

## double_conversion::DoubleToStringConverter::ToExponential

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/double-to-string.h, строка 294 · prototype

```
bool double_conversion::DoubleToStringConverter::ToExponential(double value,int requested_digits,StringBuilder * result_builder) const
```

Комментарий исходника

```
Computes a representation in exponential format with requested_digits
after the decimal point. The last emitted digit is rounded.
If requested_digits equals -1, then the shortest exponential representation
is computed.

Examples with EMIT_POSITIVE_EXPONENT_SIGN deactivated, and
exponent_character set to 'e'.
ToExponential(3.12, 1) -> "3.1e0"
ToExponential(5.0, 3) -> "5.000e0"
ToExponential(0.001, 2) -> "1.00e-3"
ToExponential(3.1415, -1) -> "3.1415e0"
ToExponential(3.1415, 4) -> "3.1415e0"
ToExponential(3.1415, 3) -> "3.142e0"
ToExponential(123456789000000, 3) -> "1.235e14"
ToExponential(1000000000000000019884624838656.0, -1) -> "1e30"
ToExponential(1000000000000000019884624838656.0, 32) ->
"1.00000000000000001988462483865600e30"
ToExponential(1234, 0) -> "1e3"

Returns true if the conversion succeeds. The conversion always succeeds
except for the following cases:
- the input value is special and no infinity_symbol or nan_symbol has
been provided to the constructor,
- 'requested_digits' > kMaxExponentialDigits.

The last condition implies that the result never contains more than
kMaxExponentialDigits + 8 characters (the sign, the digit before the
decimal point, the decimal point, the exponent character, the
exponent's sign, and at most 3 exponent digits).
In addition, the buffer must be able to hold the trailing '\0' character.
```

<a id="sym-1998450"></a>

## double_conversion::DoubleToStringConverter::ToPrecision

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/double-to-string.h, строка 335 · prototype

```
bool double_conversion::DoubleToStringConverter::ToPrecision(double value,int precision,StringBuilder * result_builder) const
```

Комментарий исходника

```
Computes 'precision' leading digits of the given 'value' and returns them
either in exponential or decimal format, depending on
max_{leading|trailing}_padding_zeroes_in_precision_mode (given to the
constructor).
The last computed digit is rounded.

Example with max_leading_padding_zeroes_in_precision_mode = 6.
ToPrecision(0.0000012345, 2) -> "0.0000012"
ToPrecision(0.00000012345, 2) -> "1.2e-7"
Similarily the converter may add up to
max_trailing_padding_zeroes_in_precision_mode in precision mode to avoid
returning an exponential representation. A zero added by the
EMIT_TRAILING_ZERO_AFTER_POINT flag is counted for this limit.
Examples for max_trailing_padding_zeroes_in_precision_mode = 1:
ToPrecision(230.0, 2) -> "230"
ToPrecision(230.0, 2) -> "230."  with EMIT_TRAILING_DECIMAL_POINT.
ToPrecision(230.0, 2) -> "2.3e2" with EMIT_TRAILING_ZERO_AFTER_POINT.
Examples for max_trailing_padding_zeroes_in_precision_mode = 3, and no
EMIT_TRAILING_ZERO_AFTER_POINT:
ToPrecision(123450.0, 6) -> "123450"
ToPrecision(123450.0, 5) -> "123450"
ToPrecision(123450.0, 4) -> "123500"
ToPrecision(123450.0, 3) -> "123000"
ToPrecision(123450.0, 2) -> "1.2e5"

Returns true if the conversion succeeds. The conversion always succeeds
except for the following cases:
- the input value is special and no infinity_symbol or nan_symbol has
been provided to the constructor,
- precision < kMinPericisionDigits
- precision > kMaxPrecisionDigits

The last condition implies that the result never contains more than
kMaxPrecisionDigits + 7 characters (the sign, the decimal point, the
exponent character, the exponent's sign, and at most 3 exponent digits).
In addition, the buffer must be able to hold the trailing '\0' character.
```

<a id="sym-1998451"></a>

## double_conversion::DoubleToStringConverter::DoubleToAscii

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/double-to-string.h, строка 397 · prototype

```
void double_conversion::DoubleToStringConverter::DoubleToAscii(double v,DtoaMode mode,int requested_digits,char * buffer,int buffer_length,bool * sign,int * length,int * point)
```

Комментарий исходника

```
Converts the given double 'v' to digit characters. 'v' must not be NaN,
+Infinity, or -Infinity. In SHORTEST_SINGLE-mode this restriction also
applies to 'v' after it has been casted to a single-precision float. That
is, in this mode static_cast<float>(v) must not be NaN, +Infinity or
-Infinity.

The result should be interpreted as buffer * 10^(point-length).

The digits are written to the buffer in the platform's charset, which is
often UTF-8 (with ASCII-range digits) but may be another charset, such
as EBCDIC.

The output depends on the given mode:
- SHORTEST: produce the least amount of digits for which the internal
identity requirement is still satisfied. If the digits are printed
(together with the correct exponent) then reading this number will give
'v' again. The buffer will choose the representation that is closest to
'v'. If there are two at the same distance, than the one farther away
from 0 is chosen (halfway cases - ending with 5 - are rounded up).
In this mode the 'requested_digits' parameter is ignored.
- SHORTEST_SINGLE: same as SHORTEST but with single-precision.
- FIXED: produces digits necessary to print a given number with
'requested_digits' digits after the decimal point. The produced digits
might be too short in which case the caller has to fill the remainder
with '0's.
Example: toFixed(0.001, 5) is allowed to return buffer="1", point=-2.
Halfway cases are rounded towards +/-Infinity (away from 0). The call
toFixed(0.15, 2) thus returns buffer="2", point=0.
The returned buffer may contain digits that would be truncated from the
shortest representation of the input.
- PRECISION: produces 'requested_digits' where the first digit is not '0'.
Even though the length of produced digits usually equals
'requested_digits', the function is allowed to return fewer digits, in
which case the caller has to fill the missing digits with '0's.
Halfway cases are again rounded away from 0.
DoubleToAscii expects the given buffer to be big enough to hold all
digits and a terminating null-character. In SHORTEST-mode it expects a
buffer of at least kBase10MaximalLength + 1. In all other modes the
requested_digits parameter and the padding-zeroes limit the size of the
output. Don't forget the decimal point, the exponent character and the
terminating null-character when computing the maximal output size.
The given length is only used in debug mode to ensure the buffer is big
enough.
```

<a id="sym-1998452"></a>

## double_conversion::DoubleToStringConverter::ToShortestIeeeNumber

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/double-to-string.h, строка 408 · prototype

```
bool double_conversion::DoubleToStringConverter::ToShortestIeeeNumber(double value,StringBuilder * result_builder,DtoaMode mode) const
```

Комментарий исходника

```
Implementation for ToShortest and ToShortestSingle.
```

<a id="sym-1998453"></a>

## double_conversion::DoubleToStringConverter::HandleSpecialValues

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/double-to-string.h, строка 416 · prototype

```
bool double_conversion::DoubleToStringConverter::HandleSpecialValues(double value,StringBuilder * result_builder) const
```

Комментарий исходника

```
If the value is a special value (NaN or Infinity) constructs the
corresponding string using the configured infinity/nan-symbol.
If either of them is NULL or the value is not special then the
function returns false.
```

<a id="sym-1998454"></a>

## double_conversion::DoubleToStringConverter::CreateExponentialRepresentation

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/double-to-string.h, строка 419 · prototype

```
void double_conversion::DoubleToStringConverter::CreateExponentialRepresentation(const char * decimal_digits,int length,int exponent,StringBuilder * result_builder) const
```

Комментарий исходника

```
Constructs an exponential representation (i.e. 1.234e56).
The given exponent assumes a decimal point after the first decimal digit.
```

<a id="sym-1998455"></a>

## double_conversion::DoubleToStringConverter::CreateDecimalRepresentation

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/double-to-string.h, строка 424 · prototype

```
void double_conversion::DoubleToStringConverter::CreateDecimalRepresentation(const char * decimal_digits,int length,int decimal_point,int digits_after_point,StringBuilder * result_builder) const
```

Комментарий исходника

```
Creates a decimal representation (i.e 1234.5678).
```

<a id="sym-1998456"></a>

## double_conversion::DoubleToStringConverter::DOUBLE_CONVERSION_DISALLOW_IMPLICIT_CONSTRUCTORS

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/double-to-string.h, строка 440 · prototype

```
double_conversion::DoubleToStringConverter::DOUBLE_CONVERSION_DISALLOW_IMPLICIT_CONSTRUCTORS(DoubleToStringConverter)
```

[Одноимённые определения макроса](macros.md#macro-468)

<a id="sym-1998457"></a>

## double_conversion::FastDtoa

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/fast-dtoa.h, строка 79 · prototype

```
bool double_conversion::FastDtoa(double d,FastDtoaMode mode,int requested_digits,Vector<char> buffer,int * length,int * decimal_point)
```

Комментарий исходника

```
Provides a decimal representation of v.
The result should be interpreted as buffer * 10^(point - length).

Precondition:
* v must be a strictly positive finite double.

Returns true if it succeeds, otherwise the result can not be trusted.
There will be *length digits inside the buffer followed by a null terminator.
If the function returns true and mode equals
- FAST_DTOA_SHORTEST, then
the parameter requested_digits is ignored.
The result satisfies
v == (double) (buffer * 10^(point - length)).
The digits in the buffer are the shortest representation possible. E.g.
if 0.099999999999 and 0.1 represent the same double then "1" is returned
with point = 0.
The last digit will be closest to the actual v. That is, even if several
digits might correctly yield 'v' when read again, the buffer will contain
the one closest to v.
- FAST_DTOA_PRECISION, then
the buffer contains requested_digits digits.
the difference v - (buffer * 10^(point-length)) is closest to zero for
all possible representations of requested_digits digits.
If there are two values that are equally close, then FastDtoa returns
false.
For both modes the buffer must be large enough to hold the result.
```

<a id="sym-1998458"></a>

## double_conversion::FastFixedDtoa

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/fixed-dtoa.h, строка 51 · prototype

```
bool double_conversion::FastFixedDtoa(double v,int fractional_count,Vector<char> buffer,int * length,int * decimal_point)
```

Комментарий исходника

```
Produces digits necessary to print a given number with
'fractional_count' digits after the decimal point.
The buffer must be big enough to hold the result plus one terminating null
character.

The produced digits might be too short in which case the caller has to fill
the gaps with '0's.
Example: FastFixedDtoa(0.001, 5, ...) is allowed to return buffer = "1", and
decimal_point = -2.
Halfway cases are rounded towards +/-Infinity (away from 0). The call
FastFixedDtoa(0.15, 2, ...) thus returns buffer = "2", decimal_point = 0.
The returned buffer may contain digits that would be truncated from the
shortest representation of the input.

This method only works for some parameters. If it can't handle the input it
returns false. The output is null-terminated when the function succeeds.
```

<a id="sym-1998459"></a>

## double_conversion::double_to_uint64

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 36 · function

```
uint64_t double_conversion::double_to_uint64(double d)
```

AST · строки 36–36

```
36 Возвращает BitCast<uint64_t>(d)
```

<a id="sym-1998460"></a>

## double_conversion::uint64_to_double

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 37 · function

```
double double_conversion::uint64_to_double(uint64_t d64)
```

AST · строки 37–37

```
37 Возвращает BitCast<double>(d64)
```

<a id="sym-1998461"></a>

## double_conversion::float_to_uint32

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 38 · function

```
uint32_t double_conversion::float_to_uint32(float f)
```

AST · строки 38–38

```
38 Возвращает BitCast<uint32_t>(f)
```

<a id="sym-1998462"></a>

## double_conversion::uint32_to_float

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 39 · function

```
float double_conversion::uint32_to_float(uint32_t d32)
```

AST · строки 39–39

```
39 Возвращает BitCast<float>(d32)
```

<a id="sym-1998463"></a>

## double_conversion::Double::Double

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 54 · function

```
double_conversion::Double::Double()
```

AST · строки 54–54

```
54 Инициализирует — : d64_(0)
54 Пустое тело функции.
```

<a id="sym-1998464"></a>

## double_conversion::Double::Double

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 55 · function

```
double_conversion::Double::Double(double d)
```

AST · строки 55–55

```
55 Инициализирует — : d64_(double_to_uint64(d))
55 Пустое тело функции.
```

<a id="sym-1998465"></a>

## double_conversion::Double::Double

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 56 · function

```
double_conversion::Double::Double(uint64_t d64)
```

AST · строки 56–56

```
56 Инициализирует — : d64_(d64)
56 Пустое тело функции.
```

<a id="sym-1998466"></a>

## double_conversion::Double::Double

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 57 · function

```
double_conversion::Double::Double(DiyFp diy_fp)
```

AST · строки 57–58

```
58 Инициализирует — : d64_(DiyFpToUint64(diy_fp))
58 Пустое тело функции.
```

<a id="sym-1998467"></a>

## double_conversion::Double::AsDiyFp

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 62 · function

```
DiyFp double_conversion::Double::AsDiyFp() const
```

AST · строки 62–66

```
63 Вызывает DOUBLE_CONVERSION_ASSERT(Sign() > 0)
64 Вызывает DOUBLE_CONVERSION_ASSERT(!IsSpecial())
65 Возвращает DiyFp(Significand(), Exponent())
```

<a id="sym-1998468"></a>

## double_conversion::Double::AsNormalizedDiyFp

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 69 · function

```
DiyFp double_conversion::Double::AsNormalizedDiyFp() const
```

AST · строки 69–83

```
70 Вызывает DOUBLE_CONVERSION_ASSERT(value() > 0.0)
71 Объявляет — uint64_t f = Significand();
72 Объявляет — int e = Exponent();
75 Цикл с условием — while ((f & kHiddenBit) == 0)
76   Обновляет f операцией <<= с 1
77   Операция — e--
80 Обновляет f операцией <<= с DiyFp::kSignificandSize - kSignificandSize
81 Обновляет e операцией -= с DiyFp::kSignificandSize - kSignificandSize
82 Возвращает DiyFp(f, e)
```

<a id="sym-1998469"></a>

## double_conversion::Double::AsUint64

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 86 · function

```
uint64_t double_conversion::Double::AsUint64() const
```

AST · строки 86–88

```
87 Возвращает d64_
```

<a id="sym-1998470"></a>

## double_conversion::Double::NextDouble

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 91 · function

```
double double_conversion::Double::NextDouble() const
```

AST · строки 91–102

```
92 Если (d64_ == kInfinity)
92   Возвращает Double(kInfinity).value()
93 Если (Sign() < 0 && Significand() == 0)
95   Возвращает 0.0
97 Если (Sign() < 0)
98   Возвращает Double(d64_ - 1).value()
99 Иначе
100   Возвращает Double(d64_ + 1).value()
```

<a id="sym-1998471"></a>

## double_conversion::Double::PreviousDouble

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 104 · function

```
double double_conversion::Double::PreviousDouble() const
```

AST · строки 104–112

```
105 Если (d64_ == (kInfinity | kSignMask))
105   Возвращает -Infinity()
106 Если (Sign() < 0)
107   Возвращает Double(d64_ + 1).value()
108 Иначе
109   Если (Significand() == 0)
109     Возвращает -0.0
110   Возвращает Double(d64_ - 1).value()
```

<a id="sym-1998472"></a>

## double_conversion::Double::Exponent

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 114 · function

```
int double_conversion::Double::Exponent() const
```

AST · строки 114–121

```
115 Если (IsDenormal())
115   Возвращает kDenormalExponent
117 Объявляет — uint64_t d64 = AsUint64();
118 Объявляет — int biased_e = static_cast<int>((d64 & kExponentMask) >> kPhysicalSignificandSize);
120 Возвращает biased_e - kExponentBias
```

<a id="sym-1998473"></a>

## double_conversion::Double::Significand

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 123 · function

```
uint64_t double_conversion::Double::Significand() const
```

AST · строки 123–131

```
124 Объявляет — uint64_t d64 = AsUint64();
125 Объявляет — uint64_t significand = d64 & kSignificandMask;
126 Если (!IsDenormal())
127   Возвращает significand + kHiddenBit
128 Иначе
129   Возвращает significand
```

<a id="sym-1998474"></a>

## double_conversion::Double::IsDenormal

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 134 · function

```
bool double_conversion::Double::IsDenormal() const
```

AST · строки 134–137

```
135 Объявляет — uint64_t d64 = AsUint64();
136 Возвращает (d64 & kExponentMask) == 0
```

<a id="sym-1998475"></a>

## double_conversion::Double::IsSpecial

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 141 · function

```
bool double_conversion::Double::IsSpecial() const
```

AST · строки 141–144

```
142 Объявляет — uint64_t d64 = AsUint64();
143 Возвращает (d64 & kExponentMask) == kExponentMask
```

<a id="sym-1998476"></a>

## double_conversion::Double::IsNan

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 146 · function

```
bool double_conversion::Double::IsNan() const
```

AST · строки 146–150

```
147 Объявляет — uint64_t d64 = AsUint64();
148 Возвращает ((d64 & kExponentMask) == kExponentMask) && ((d64 & kSignificandMask) != 0)
```

<a id="sym-1998477"></a>

## double_conversion::Double::IsQuietNan

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 152 · function

```
bool double_conversion::Double::IsQuietNan() const
```

AST · строки 152–154

```
153 Возвращает IsNan() && ((AsUint64() & kQuietNanBit) != 0)
```

<a id="sym-1998478"></a>

## double_conversion::Double::IsSignalingNan

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 156 · function

```
bool double_conversion::Double::IsSignalingNan() const
```

AST · строки 156–158

```
157 Возвращает IsNan() && ((AsUint64() & kQuietNanBit) == 0)
```

<a id="sym-1998479"></a>

## double_conversion::Double::IsInfinite

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 161 · function

```
bool double_conversion::Double::IsInfinite() const
```

AST · строки 161–165

```
162 Объявляет — uint64_t d64 = AsUint64();
163 Возвращает ((d64 & kExponentMask) == kExponentMask) && ((d64 & kSignificandMask) == 0)
```

<a id="sym-1998480"></a>

## double_conversion::Double::Sign

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 167 · function

```
int double_conversion::Double::Sign() const
```

AST · строки 167–170

```
168 Объявляет — uint64_t d64 = AsUint64();
169 Возвращает (d64 & kSignMask) == 0? 1: -1
```

<a id="sym-1998481"></a>

## double_conversion::Double::UpperBoundary

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 174 · function

```
DiyFp double_conversion::Double::UpperBoundary() const
```

AST · строки 174–177

```
175 Вызывает DOUBLE_CONVERSION_ASSERT(Sign() > 0)
176 Возвращает DiyFp(Significand() * 2 + 1, Exponent() - 1)
```

<a id="sym-1998482"></a>

## double_conversion::Double::NormalizedBoundaries

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 183 · function

```
void double_conversion::Double::NormalizedBoundaries(DiyFp * out_m_minus,DiyFp * out_m_plus) const
```

AST · строки 183–197

```
184 Вызывает DOUBLE_CONVERSION_ASSERT(value() > 0.0)
185 Объявляет — DiyFp v = this->AsDiyFp();
186 Объявляет — DiyFp m_plus = DiyFp::Normalize(DiyFp((v.f() << 1) + 1, v.e() - 1));
187 Объявляет — DiyFp m_minus;
188 Если (LowerBoundaryIsCloser())
189   Записывает в m_minus значение DiyFp((v.f() << 2) - 1, v.e() - 2)
190 Иначе
191   Записывает в m_minus значение DiyFp((v.f() << 1) - 1, v.e() - 1)
193 Вызывает m_minus.set_f(m_minus.f() << (m_minus.e() - m_plus.e()))
194 Вызывает m_minus.set_e(m_plus.e())
195 Записывает в *out_m_plus значение m_plus
196 Записывает в *out_m_minus значение m_minus
```

<a id="sym-1998483"></a>

## double_conversion::Double::LowerBoundaryIsCloser

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 199 · function

```
bool double_conversion::Double::LowerBoundaryIsCloser() const
```

AST · строки 199–210

```
208 Объявляет — bool physical_significand_is_zero = ((AsUint64() & kSignificandMask) == 0);
209 Возвращает physical_significand_is_zero && (Exponent() != kDenormalExponent)
```

<a id="sym-1998484"></a>

## double_conversion::Double::value

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 212 · function

```
double double_conversion::Double::value() const
```

Возвращает результат uint64_to_double с аргументами d64_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–212

```
212 Возвращает uint64_to_double(d64_)
```

<a id="sym-1998485"></a>

## double_conversion::Double::SignificandSizeForOrderOfMagnitude

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 220 · function

```
int double_conversion::Double::SignificandSizeForOrderOfMagnitude(int order)
```

AST · строки 220–226

```
221 Если (order >= (kDenormalExponent + kSignificandSize))
222   Возвращает kSignificandSize
224 Если (order <= kDenormalExponent)
224   Возвращает 0
225 Возвращает order - kDenormalExponent
```

<a id="sym-1998486"></a>

## double_conversion::Double::Infinity

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 228 · function

```
double double_conversion::Double::Infinity()
```

AST · строки 228–230

```
229 Возвращает Double(kInfinity).value()
```

<a id="sym-1998487"></a>

## double_conversion::Double::NaN

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 232 · function

```
double double_conversion::Double::NaN()
```

AST · строки 232–234

```
233 Возвращает Double(kNaN).value()
```

<a id="sym-1998488"></a>

## double_conversion::Double::DiyFpToUint64

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 243 · function

```
uint64_t double_conversion::Double::DiyFpToUint64(DiyFp diy_fp)
```

AST · строки 243–268

```
244 Объявляет — uint64_t significand = diy_fp.f();
245 Объявляет — int exponent = diy_fp.e();
246 Цикл с условием — while (significand > kHiddenBit + kSignificandMask)
247   Обновляет significand операцией >>= с 1
248   Операция — exponent++
250 Если (exponent >= kMaxExponent)
251   Возвращает kInfinity
253 Если (exponent < kDenormalExponent)
254   Возвращает 0
256 Цикл с условием — while (exponent > kDenormalExponent && (significand & kHiddenBit) == 0)
257   Обновляет significand операцией <<= с 1
258   Операция — exponent--
260 Объявляет — uint64_t biased_exponent;
261 Если (exponent == kDenormalExponent && (significand & kHiddenBit) == 0)
262   Записывает в biased_exponent значение 0
263 Иначе
264   Записывает в biased_exponent значение static_cast<uint64_t>(exponent + kExponentBias)
266 Возвращает (significand & kSignificandMask) | (biased_exponent << kPhysicalSignificandSize)
```

<a id="sym-1998489"></a>

## double_conversion::Double::DOUBLE_CONVERSION_DISALLOW_COPY_AND_ASSIGN

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 270 · prototype

```
double_conversion::Double::DOUBLE_CONVERSION_DISALLOW_COPY_AND_ASSIGN(Double)
```

[Одноимённые определения макроса](macros.md#macro-467)

<a id="sym-1998490"></a>

## double_conversion::Single::Single

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 283 · function

```
double_conversion::Single::Single()
```

AST · строки 283–283

```
283 Инициализирует — : d32_(0)
283 Пустое тело функции.
```

<a id="sym-1998491"></a>

## double_conversion::Single::Single

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 284 · function

```
double_conversion::Single::Single(float f)
```

AST · строки 284–284

```
284 Инициализирует — : d32_(float_to_uint32(f))
284 Пустое тело функции.
```

<a id="sym-1998492"></a>

## double_conversion::Single::Single

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 285 · function

```
double_conversion::Single::Single(uint32_t d32)
```

AST · строки 285–285

```
285 Инициализирует — : d32_(d32)
285 Пустое тело функции.
```

<a id="sym-1998493"></a>

## double_conversion::Single::AsDiyFp

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 289 · function

```
DiyFp double_conversion::Single::AsDiyFp() const
```

AST · строки 289–293

```
290 Вызывает DOUBLE_CONVERSION_ASSERT(Sign() > 0)
291 Вызывает DOUBLE_CONVERSION_ASSERT(!IsSpecial())
292 Возвращает DiyFp(Significand(), Exponent())
```

<a id="sym-1998494"></a>

## double_conversion::Single::AsUint32

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 296 · function

```
uint32_t double_conversion::Single::AsUint32() const
```

AST · строки 296–298

```
297 Возвращает d32_
```

<a id="sym-1998495"></a>

## double_conversion::Single::Exponent

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 300 · function

```
int double_conversion::Single::Exponent() const
```

AST · строки 300–307

```
301 Если (IsDenormal())
301   Возвращает kDenormalExponent
303 Объявляет — uint32_t d32 = AsUint32();
304 Объявляет — int biased_e = static_cast<int>((d32 & kExponentMask) >> kPhysicalSignificandSize);
306 Возвращает biased_e - kExponentBias
```

<a id="sym-1998496"></a>

## double_conversion::Single::Significand

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 309 · function

```
uint32_t double_conversion::Single::Significand() const
```

AST · строки 309–317

```
310 Объявляет — uint32_t d32 = AsUint32();
311 Объявляет — uint32_t significand = d32 & kSignificandMask;
312 Если (!IsDenormal())
313   Возвращает significand + kHiddenBit
314 Иначе
315   Возвращает significand
```

<a id="sym-1998497"></a>

## double_conversion::Single::IsDenormal

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 320 · function

```
bool double_conversion::Single::IsDenormal() const
```

AST · строки 320–323

```
321 Объявляет — uint32_t d32 = AsUint32();
322 Возвращает (d32 & kExponentMask) == 0
```

<a id="sym-1998498"></a>

## double_conversion::Single::IsSpecial

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 327 · function

```
bool double_conversion::Single::IsSpecial() const
```

AST · строки 327–330

```
328 Объявляет — uint32_t d32 = AsUint32();
329 Возвращает (d32 & kExponentMask) == kExponentMask
```

<a id="sym-1998499"></a>

## double_conversion::Single::IsNan

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 332 · function

```
bool double_conversion::Single::IsNan() const
```

AST · строки 332–336

```
333 Объявляет — uint32_t d32 = AsUint32();
334 Возвращает ((d32 & kExponentMask) == kExponentMask) && ((d32 & kSignificandMask) != 0)
```

<a id="sym-1998500"></a>

## double_conversion::Single::IsQuietNan

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 338 · function

```
bool double_conversion::Single::IsQuietNan() const
```

AST · строки 338–340

```
339 Возвращает IsNan() && ((AsUint32() & kQuietNanBit) != 0)
```

<a id="sym-1998501"></a>

## double_conversion::Single::IsSignalingNan

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 342 · function

```
bool double_conversion::Single::IsSignalingNan() const
```

AST · строки 342–344

```
343 Возвращает IsNan() && ((AsUint32() & kQuietNanBit) == 0)
```

<a id="sym-1998502"></a>

## double_conversion::Single::IsInfinite

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 347 · function

```
bool double_conversion::Single::IsInfinite() const
```

AST · строки 347–351

```
348 Объявляет — uint32_t d32 = AsUint32();
349 Возвращает ((d32 & kExponentMask) == kExponentMask) && ((d32 & kSignificandMask) == 0)
```

<a id="sym-1998503"></a>

## double_conversion::Single::Sign

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 353 · function

```
int double_conversion::Single::Sign() const
```

AST · строки 353–356

```
354 Объявляет — uint32_t d32 = AsUint32();
355 Возвращает (d32 & kSignMask) == 0? 1: -1
```

<a id="sym-1998504"></a>

## double_conversion::Single::NormalizedBoundaries

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 362 · function

```
void double_conversion::Single::NormalizedBoundaries(DiyFp * out_m_minus,DiyFp * out_m_plus) const
```

AST · строки 362–376

```
363 Вызывает DOUBLE_CONVERSION_ASSERT(value() > 0.0)
364 Объявляет — DiyFp v = this->AsDiyFp();
365 Объявляет — DiyFp m_plus = DiyFp::Normalize(DiyFp((v.f() << 1) + 1, v.e() - 1));
366 Объявляет — DiyFp m_minus;
367 Если (LowerBoundaryIsCloser())
368   Записывает в m_minus значение DiyFp((v.f() << 2) - 1, v.e() - 2)
369 Иначе
370   Записывает в m_minus значение DiyFp((v.f() << 1) - 1, v.e() - 1)
372 Вызывает m_minus.set_f(m_minus.f() << (m_minus.e() - m_plus.e()))
373 Вызывает m_minus.set_e(m_plus.e())
374 Записывает в *out_m_plus значение m_plus
375 Записывает в *out_m_minus значение m_minus
```

<a id="sym-1998505"></a>

## double_conversion::Single::UpperBoundary

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 380 · function

```
DiyFp double_conversion::Single::UpperBoundary() const
```

AST · строки 380–383

```
381 Вызывает DOUBLE_CONVERSION_ASSERT(Sign() > 0)
382 Возвращает DiyFp(Significand() * 2 + 1, Exponent() - 1)
```

<a id="sym-1998506"></a>

## double_conversion::Single::LowerBoundaryIsCloser

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 385 · function

```
bool double_conversion::Single::LowerBoundaryIsCloser() const
```

AST · строки 385–396

```
394 Объявляет — bool physical_significand_is_zero = ((AsUint32() & kSignificandMask) == 0);
395 Возвращает physical_significand_is_zero && (Exponent() != kDenormalExponent)
```

<a id="sym-1998507"></a>

## double_conversion::Single::value

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 398 · function

```
float double_conversion::Single::value() const
```

Возвращает результат uint32_to_float с аргументами d32_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–398

```
398 Возвращает uint32_to_float(d32_)
```

<a id="sym-1998508"></a>

## double_conversion::Single::Infinity

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 400 · function

```
float double_conversion::Single::Infinity()
```

AST · строки 400–402

```
401 Возвращает Single(kInfinity).value()
```

<a id="sym-1998509"></a>

## double_conversion::Single::NaN

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 404 · function

```
float double_conversion::Single::NaN()
```

AST · строки 404–406

```
405 Возвращает Single(kNaN).value()
```

<a id="sym-1998510"></a>

## double_conversion::Single::DOUBLE_CONVERSION_DISALLOW_COPY_AND_ASSIGN

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/ieee.h, строка 417 · prototype

```
double_conversion::Single::DOUBLE_CONVERSION_DISALLOW_COPY_AND_ASSIGN(Single)
```

[Одноимённые определения макроса](macros.md#macro-467)

<a id="sym-1998511"></a>

## double_conversion::StringToDoubleConverter::StringToDoubleConverter

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/string-to-double.h, строка 167 · function

```
double_conversion::StringToDoubleConverter::StringToDoubleConverter(int flags,double empty_string_value,double junk_string_value,const char * infinity_symbol,const char * nan_symbol,uc16 separator=kNoSeparator)
```

AST · строки 167–179

```
173 Инициализирует — : flags_(flags), empty_string_value_(empty_string_value), junk_string_value_(junk_string_value), infinity_symbol_(infinity_symbol), nan_symbol_(nan_symbol), separator_(separator)
178 Пустое тело функции.
```

<a id="sym-1998512"></a>

## double_conversion::StringToDoubleConverter::StringToDouble

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/string-to-double.h, строка 186 · prototype

```
double double_conversion::StringToDoubleConverter::StringToDouble(const char * buffer,int length,int * processed_characters_count) const
```

Комментарий исходника

```
Performs the conversion.
The output parameter 'processed_characters_count' is set to the number
of characters that have been processed to read the number.
Spaces than are processed with ALLOW_{LEADING|TRAILING}_SPACES are included
in the 'processed_characters_count'. Trailing junk is never included.
```

<a id="sym-1998513"></a>

## double_conversion::StringToDoubleConverter::StringToDouble

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/string-to-double.h, строка 191 · prototype

```
double double_conversion::StringToDoubleConverter::StringToDouble(const uc16 * buffer,int length,int * processed_characters_count) const
```

Комментарий исходника

```
Same as StringToDouble above but for 16 bit characters.
```

<a id="sym-1998514"></a>

## double_conversion::StringToDoubleConverter::StringToFloat

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/string-to-double.h, строка 198 · prototype

```
float double_conversion::StringToDoubleConverter::StringToFloat(const char * buffer,int length,int * processed_characters_count) const
```

Комментарий исходника

```
Same as StringToDouble but reads a float.
Note that this is not equivalent to static_cast<float>(StringToDouble(...))
due to potential double-rounding.
```

<a id="sym-1998515"></a>

## double_conversion::StringToDoubleConverter::StringToFloat

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/string-to-double.h, строка 203 · prototype

```
float double_conversion::StringToDoubleConverter::StringToFloat(const uc16 * buffer,int length,int * processed_characters_count) const
```

Комментарий исходника

```
Same as StringToFloat above but for 16 bit characters.
```

<a id="sym-1998516"></a>

## double_conversion::StringToDoubleConverter::StringTo

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/string-to-double.h, строка 209 · prototype

```
T double_conversion::StringToDoubleConverter::StringTo(const char * buffer,int length,int * processed_characters_count) const
```

Комментарий исходника

```
Same as StringToDouble for T = double, and StringToFloat for T = float.
```

<a id="sym-1998517"></a>

## double_conversion::StringToDoubleConverter::StringTo

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/string-to-double.h, строка 215 · prototype

```
T double_conversion::StringToDoubleConverter::StringTo(const uc16 * buffer,int length,int * processed_characters_count) const
```

Комментарий исходника

```
Same as StringTo above but for 16 bit characters.
```

<a id="sym-1998518"></a>

## double_conversion::StringToDoubleConverter::StringToIeee

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/string-to-double.h, строка 228 · prototype

```
double double_conversion::StringToDoubleConverter::StringToIeee(Iterator start_pointer,int length,bool read_as_double,int * processed_characters_count) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998519"></a>

## double_conversion::StringToDoubleConverter::DOUBLE_CONVERSION_DISALLOW_IMPLICIT_CONSTRUCTORS

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/string-to-double.h, строка 233 · prototype

```
double_conversion::StringToDoubleConverter::DOUBLE_CONVERSION_DISALLOW_IMPLICIT_CONSTRUCTORS(StringToDoubleConverter)
```

[Одноимённые определения макроса](macros.md#macro-468)

<a id="sym-1998520"></a>

## double_conversion::Strtod

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/strtod.h, строка 37 · prototype

```
double double_conversion::Strtod(Vector<const char> buffer,int exponent)
```

Комментарий исходника

```
The buffer must only contain digits in the range [0-9]. It must not
contain a dot or a sign. It must not start with '0', and must not be empty.
```

<a id="sym-1998521"></a>

## double_conversion::Strtof

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/strtod.h, строка 41 · prototype

```
float double_conversion::Strtof(Vector<const char> buffer,int exponent)
```

Комментарий исходника

```
The buffer must only contain digits in the range [0-9]. It must not
contain a dot or a sign. It must not start with '0', and must not be empty.
```

<a id="sym-1998522"></a>

## double_conversion::StrtodTrimmed

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/strtod.h, строка 46 · prototype

```
double double_conversion::StrtodTrimmed(Vector<const char> trimmed,int exponent)
```

Комментарий исходника

```
Same as Strtod, but assumes that 'trimmed' is already trimmed, as if run
through TrimAndCut. That is, 'trimmed' must have no leading or trailing
zeros, must not be a lone zero, and must not have 'too many' digits.
```

<a id="sym-1998523"></a>

## double_conversion::StrtofTrimmed

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/strtod.h, строка 51 · prototype

```
float double_conversion::StrtofTrimmed(Vector<const char> trimmed,int exponent)
```

Комментарий исходника

```
Same as Strtof, but assumes that 'trimmed' is already trimmed, as if run
through TrimAndCut. That is, 'trimmed' must have no leading or trailing
zeros, must not be a lone zero, and must not have 'too many' digits.
```

<a id="sym-1998524"></a>

## double_conversion::TrimTrailingZeros

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/strtod.h, строка 53 · function

```
Vector<const char> double_conversion::TrimTrailingZeros(Vector<const char> buffer)
```

AST · строки 53–60

```
54 Цикл — for (int i = buffer.length() - 1; i >= 0; --i)
55   Если (buffer[i] != '0')
56     Возвращает buffer.SubVector(0, i + 1)
59 Возвращает Vector<const char>(buffer.start(), 0)
```

<a id="sym-1998525"></a>

## abort_noreturn

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 51 · prototype

```
void DOUBLE_CONVERSION_NO_RETURN abort_noreturn()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998526"></a>

## abort_noreturn

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 52 · function

```
void abort_noreturn()
```

Передаёт управление abort без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–52

```
52 Вызывает abort()
```

<a id="sym-1998527"></a>

## double_conversion::StrLength

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 196 · function

```
int double_conversion::StrLength(const char * string)
```

AST · строки 196–200

```
197 Объявляет — size_t length = strlen(string);
198 Вызывает DOUBLE_CONVERSION_ASSERT(length == static_cast<size_t>(static_cast<int>(length)))
199 Возвращает static_cast<int>(length)
```

<a id="sym-1998528"></a>

## double_conversion::Vector::Vector

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 206 · function

```
double_conversion::Vector::Vector()
```

AST · строки 206–206

```
206 Инициализирует — : start_(NULL), length_(0)
206 Пустое тело функции.
```

<a id="sym-1998529"></a>

## double_conversion::Vector::Vector

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 207 · function

```
double_conversion::Vector::Vector(T * data,int len)
```

AST · строки 207–209

```
207 Инициализирует — : start_(data), length_(len)
208 Вызывает DOUBLE_CONVERSION_ASSERT(len == 0 || (len > 0 && data != NULL))
```

<a id="sym-1998530"></a>

## double_conversion::Vector::SubVector

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 213 · function

```
Vector<T> double_conversion::Vector::SubVector(int from,int to)
```

AST · строки 213–218

```
214 Вызывает DOUBLE_CONVERSION_ASSERT(to <= length_)
215 Вызывает DOUBLE_CONVERSION_ASSERT(from < to)
216 Вызывает DOUBLE_CONVERSION_ASSERT(0 <= from)
217 Возвращает Vector<T>(start() + from, to - from)
```

<a id="sym-1998531"></a>

## double_conversion::Vector::length

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 221 · function

```
int double_conversion::Vector::length() const
```

AST · строки 221–221

```
221 Возвращает length_
```

<a id="sym-1998532"></a>

## double_conversion::Vector::is_empty

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 224 · function

```
bool double_conversion::Vector::is_empty() const
```

Результат определяет оператор == для левого операнда length_ и правого операнда 0.

AST · строки 224–224

```
224 Возвращает length_ == 0
```

<a id="sym-1998533"></a>

## double_conversion::Vector::start

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 227 · function

```
T * double_conversion::Vector::start() const
```

AST · строки 227–227

```
227 Возвращает start_
```

<a id="sym-1998534"></a>

## double_conversion::Vector::operator []

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 230 · function

```
T & double_conversion::Vector::operator [](int index) const
```

Границы Ctags · строки 230–233

```
231 Вызывает DOUBLE_CONVERSION_ASSERT(0 <= index && index < length_)
232 Возвращает start_[index]
```

<a id="sym-1998535"></a>

## double_conversion::Vector::first

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 235 · function

```
T & double_conversion::Vector::first()
```

Возвращает результат индексирования start_ значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа start_.

Границы Ctags · строки 235–235

```
235 Возвращает start_[0]
```

<a id="sym-1998536"></a>

## double_conversion::Vector::last

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 237 · function

```
T & double_conversion::Vector::last()
```

Границы Ctags · строки 237–237

```
237 Возвращает start_[length_ - 1]
```

<a id="sym-1998537"></a>

## double_conversion::Vector::pop_back

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 239 · function

```
void double_conversion::Vector::pop_back()
```

AST · строки 239–242

```
240 Вызывает DOUBLE_CONVERSION_ASSERT(!is_empty())
241 Операция — --length_
```

<a id="sym-1998538"></a>

## double_conversion::StringBuilder::StringBuilder

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 255 · function

```
double_conversion::StringBuilder::StringBuilder(char * buffer,int buffer_size)
```

AST · строки 255–256

```
256 Инициализирует — : buffer_(buffer, buffer_size), position_(0)
256 Пустое тело функции.
```

<a id="sym-1998539"></a>

## double_conversion::StringBuilder::~StringBuilder

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 258 · function

```
double_conversion::StringBuilder::~StringBuilder()
```

AST · строки 258–258

```
258 Если (!is_finalized())
258   Вызывает Finalize()
```

<a id="sym-1998540"></a>

## double_conversion::StringBuilder::size

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 260 · function

```
int double_conversion::StringBuilder::size() const
```

Возвращает результат buffer_.length без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–260

```
260 Возвращает buffer_.length()
```

<a id="sym-1998541"></a>

## double_conversion::StringBuilder::position

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 263 · function

```
int double_conversion::StringBuilder::position() const
```

AST · строки 263–266

```
264 Вызывает DOUBLE_CONVERSION_ASSERT(!is_finalized())
265 Возвращает position_
```

<a id="sym-1998542"></a>

## double_conversion::StringBuilder::Reset

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 269 · function

```
void double_conversion::StringBuilder::Reset()
```

Выполняет присваивание position_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 269–269

```
269 Записывает в position_ значение 0
```

<a id="sym-1998543"></a>

## double_conversion::StringBuilder::AddCharacter

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 274 · function

```
void double_conversion::StringBuilder::AddCharacter(char c)
```

AST · строки 274–278

```
275 Вызывает DOUBLE_CONVERSION_ASSERT(c != '\0')
276 Вызывает DOUBLE_CONVERSION_ASSERT(!is_finalized() && position_ < buffer_.length())
277 Записывает в buffer_[position_++] значение c
```

<a id="sym-1998544"></a>

## double_conversion::StringBuilder::AddString

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 282 · function

```
void double_conversion::StringBuilder::AddString(const char * s)
```

AST · строки 282–284

```
283 Вызывает AddSubstring(s, StrLength(s))
```

<a id="sym-1998545"></a>

## double_conversion::StringBuilder::AddSubstring

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 288 · function

```
void double_conversion::StringBuilder::AddSubstring(const char * s,int n)
```

AST · строки 288–293

```
289 Вызывает DOUBLE_CONVERSION_ASSERT(!is_finalized() && position_ + n < buffer_.length())
290 Вызывает DOUBLE_CONVERSION_ASSERT(static_cast<size_t>(n) <= strlen(s))
291 Вызывает memmove(&buffer_[position_], s, static_cast<size_t>(n))
292 Обновляет position_ операцией += с n
```

<a id="sym-1998546"></a>

## double_conversion::StringBuilder::AddPadding

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 298 · function

```
void double_conversion::StringBuilder::AddPadding(char c,int count)
```

AST · строки 298–302

```
299 Цикл — for (int i = 0; i < count; i++)
300   Вызывает AddCharacter(c)
```

<a id="sym-1998547"></a>

## double_conversion::StringBuilder::Finalize

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 305 · function

```
char * double_conversion::StringBuilder::Finalize()
```

AST · строки 305–314

```
306 Вызывает DOUBLE_CONVERSION_ASSERT(!is_finalized() && position_ < buffer_.length())
307 Записывает в buffer_[position_] значение '\0'
310 Вызывает DOUBLE_CONVERSION_ASSERT(strlen(buffer_.start()) == static_cast<size_t>(position_))
311 Записывает в position_ значение -1
312 Вызывает DOUBLE_CONVERSION_ASSERT(is_finalized())
313 Возвращает buffer_.start()
```

<a id="sym-1998548"></a>

## double_conversion::StringBuilder::is_finalized

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 320 · function

```
bool double_conversion::StringBuilder::is_finalized() const
```

Результат определяет оператор < для левого операнда position_ и правого операнда 0.

AST · строки 320–320

```
320 Возвращает position_ < 0
```

<a id="sym-1998549"></a>

## double_conversion::StringBuilder::DOUBLE_CONVERSION_DISALLOW_IMPLICIT_CONSTRUCTORS

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 322 · prototype

```
double_conversion::StringBuilder::DOUBLE_CONVERSION_DISALLOW_IMPLICIT_CONSTRUCTORS(StringBuilder)
```

[Одноимённые определения макроса](macros.md#macro-468)

<a id="sym-1998550"></a>

## double_conversion::BitCast

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 350 · function

```
Dest double_conversion::BitCast(const Source & source)
```

AST с фрагментами · строки 350–364

```
353 Ветка препроцессора — #if __cplusplus >= 201103L
354   Операция — static_assert(sizeof(Dest) == sizeof(Source), "source and destination size mismatch");
356   Ветка препроцессора — #else
357     Объявляет — DOUBLE_CONVERSION_UNUSED typedef char VerifySizesAreEqual[sizeof(Dest) == sizeof(Source) ? 1 : -1];
361 Объявляет — Dest dest;
362 Вызывает memmove(&dest, &source, sizeof(dest))
363 Возвращает dest
```

<a id="sym-1998551"></a>

## double_conversion::BitCast

Source/ThirdParty/WebRTC/5414/Include/base/third_party/double_conversion/double-conversion/utils.h, строка 367 · function

```
Dest double_conversion::BitCast(Source * source)
```

AST · строки 367–369

```
368 Возвращает BitCast<Dest>(reinterpret_cast<uintptr_t>(source))
```

<a id="sym-1998552"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 434 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateRWLockCreate)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998553"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 437 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateRWLockDestroy)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998554"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 440 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateRWLockAcquired)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998555"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 443 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateRWLockReleased)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998556"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 446 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateBarrierInit)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998557"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 449 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateBarrierWaitBefore)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998558"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 452 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateBarrierWaitAfter)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998559"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 455 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateBarrierDestroy)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998560"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 458 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateCondVarWait)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998561"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 461 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateCondVarSignal)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998562"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 464 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateCondVarSignalAll)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998563"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 467 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateHappensBefore)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998564"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 470 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateHappensAfter)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998565"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 473 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotatePublishMemoryRange)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998566"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 476 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateUnpublishMemoryRange)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998567"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 479 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotatePCQCreate)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998568"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 482 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotatePCQDestroy)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998569"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 485 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotatePCQPut)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998570"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 488 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotatePCQGet)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998571"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 491 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateNewMemory)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998572"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 494 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateExpectRace)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998573"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 497 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateFlushExpectedRaces)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998574"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 499 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateBenignRace)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998575"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 502 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateBenignRaceSized)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998576"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 505 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateMutexIsUsedAsCondVar)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998577"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 508 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateMutexIsNotPHB)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998578"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 511 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateTraceMemory)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998579"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 514 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateThreadName)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998580"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 517 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateIgnoreReadsBegin)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998581"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 519 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateIgnoreReadsEnd)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998582"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 521 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateIgnoreWritesBegin)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998583"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 523 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateIgnoreWritesEnd)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998584"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 525 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateIgnoreSyncBegin)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998585"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 527 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateIgnoreSyncEnd)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998586"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 529 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateEnableRaceDetection)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998587"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 531 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateNoOp)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998588"></a>

## DYNAMIC_ANNOTATIONS_NAME

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 534 · prototype

```
void DYNAMIC_ANNOTATIONS_NAME(AnnotateFlushState)
```

[Одноимённые определения макроса](macros.md#macro-474)

<a id="sym-1998589"></a>

## RunningOnValgrind

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 553 · prototype

```
int RunningOnValgrind(void)
```

Комментарий исходника

```
Return non-zero value if running under valgrind.

If "valgrind.h" is included into dynamic_annotations.c,
the regular valgrind mechanism will be used.
See http://valgrind.org/docs/manual/manual-core-adv.html about
RUNNING_ON_VALGRIND and other valgrind "client requests".
The file "valgrind.h" may be obtained by doing
svn co svn://svn.valgrind.org/valgrind/trunk/include

If for some reason you can't use "valgrind.h" or want to fake valgrind,
there are two ways to make this function return non-zero:
- Use environment variable: export RUNNING_ON_VALGRIND=1
- Make your tool intercept the function RunningOnValgrind() and
change its return value.
```

<a id="sym-1998590"></a>

## ANNOTATE_UNPROTECTED_READ

Source/ThirdParty/WebRTC/5414/Include/base/third_party/dynamic_annotations/dynamic_annotations.h, строка 571 · function

```
T ANNOTATE_UNPROTECTED_READ(const volatile T & x)
```

AST · строки 571–576

```
572 Вызывает ANNOTATE_IGNORE_READS_BEGIN()
573 Объявляет — T res = x;
574 Вызывает ANNOTATE_IGNORE_READS_END()
575 Возвращает res
```

<a id="sym-1998591"></a>

## PR_ImplodeTime

Source/ThirdParty/WebRTC/5414/Include/base/third_party/nspr/prtime.h, строка 197 · prototype

```
PRTime PR_ImplodeTime(const PRExplodedTime * exploded)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998592"></a>

## PR_NormalizeTime

Source/ThirdParty/WebRTC/5414/Include/base/third_party/nspr/prtime.h, строка 211 · prototype

```
void PR_NormalizeTime(PRExplodedTime * exploded,PRTimeParamFn params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998593"></a>

## PR_GMTParameters

Source/ThirdParty/WebRTC/5414/Include/base/third_party/nspr/prtime.h, строка 219 · prototype

```
PRTimeParameters PR_GMTParameters(const PRExplodedTime * gmt)
```

Комментарий исходника

```
Time parameters that represent Greenwich Mean Time
```

<a id="sym-1998594"></a>

## PR_ParseTimeString

Source/ThirdParty/WebRTC/5414/Include/base/third_party/nspr/prtime.h, строка 258 · prototype

```
BASE_EXPORT PRStatus PR_ParseTimeString(const char * string,PRBool default_to_gmt,PRTime * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998595"></a>

## Demangle

Source/ThirdParty/WebRTC/5414/Include/base/third_party/symbolize/demangle.h, строка 81 · prototype

```
_START_GOOGLE_NAMESPACE_ bool GLOG_EXPORT Demangle(const char * mangled,char * out,size_t out_size)
```

Комментарий исходника

```
Demangle "mangled".  On success, return true and write the
demangled symbol name to "out".  Otherwise, return false.
"out" is modified even if demangling is unsuccessful.
```

<a id="sym-1998596"></a>

## ReadFromOffset

Source/ThirdParty/WebRTC/5414/Include/base/third_party/symbolize/symbolize.h, строка 103 · prototype

```
_START_GOOGLE_NAMESPACE_ ssize_t ReadFromOffset(const int fd,void * buf,const size_t count,const size_t offset)
```

Комментарий исходника

```
Read up to "count" bytes from "offset" in the file pointed by file
descriptor "fd" into the buffer starting at "buf" while handling short reads
and EINTR.  On success, return the number of bytes read.  Otherwise, return
-1.
```

<a id="sym-1998597"></a>

## GetSectionHeaderByName

Source/ThirdParty/WebRTC/5414/Include/base/third_party/symbolize/symbolize.h, строка 110 · prototype

```
bool GetSectionHeaderByName(int fd,const char * name,size_t name_len,ElfW (Shdr)* out)
```

Комментарий исходника

```
Gets the section header for the given name, if it exists. Returns true on
success. Otherwise, returns false.
```

<a id="sym-1998598"></a>

## OpenObjectFileContainingPcAndGetStartAddress

Source/ThirdParty/WebRTC/5414/Include/base/third_party/symbolize/symbolize.h, строка 121 · prototype

```
ATTRIBUTE_NOINLINE int OpenObjectFileContainingPcAndGetStartAddress(uint64_t pc,uint64_t & start_address,uint64_t & base_address,char * out_file_name,size_t out_file_name_size)
```

Комментарий исходника

```
Searches for the object file (from /proc/self/maps) that contains
the specified pc.  If found, sets |start_address| to the start address
of where this object file is mapped in memory, sets the module base
address into |base_address|, copies the object file name into
|out_file_name|, and attempts to open the object file.  If the object
file is opened successfully, returns the file descriptor.  Otherwise,
returns -1.  |out_file_name_size| is the size of the file name buffer
(including the null-terminator).
```

<a id="sym-1998599"></a>

## FileDescriptor::FileDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/third_party/symbolize/symbolize.h, строка 138 · function

```
FileDescriptor::FileDescriptor(int fd)
```

AST · строки 138–138

```
138 Инициализирует — : fd_(fd)
138 Пустое тело функции.
```

<a id="sym-1998600"></a>

## FileDescriptor::~FileDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/third_party/symbolize/symbolize.h, строка 139 · prototype

```
FileDescriptor::~FileDescriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998601"></a>

## FileDescriptor::get

Source/ThirdParty/WebRTC/5414/Include/base/third_party/symbolize/symbolize.h, строка 140 · function

```
int FileDescriptor::get()
```

AST · строки 140–140

```
140 Возвращает fd_
```

<a id="sym-1998602"></a>

## FileDescriptor::FileDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/third_party/symbolize/symbolize.h, строка 143 · prototype

```
FileDescriptor::FileDescriptor(const FileDescriptor &)
```

Вхождение вызова · строки 143–143

```
143 В теле другой функции вызывается FileDescriptor(const FileDescriptor&). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1998603"></a>

## FileDescriptor::operator =

Source/ThirdParty/WebRTC/5414/Include/base/third_party/symbolize/symbolize.h, строка 144 · prototype

```
void FileDescriptor::operator =(const FileDescriptor &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998604"></a>

## InstallSymbolizeCallback

Source/ThirdParty/WebRTC/5414/Include/base/third_party/symbolize/symbolize.h, строка 164 · prototype

```
GLOG_EXPORT void InstallSymbolizeCallback(SymbolizeCallback callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998605"></a>

## InstallSymbolizeOpenObjectFileCallback

Source/ThirdParty/WebRTC/5414/Include/base/third_party/symbolize/symbolize.h, строка 181 · prototype

```
void InstallSymbolizeOpenObjectFileCallback(SymbolizeOpenObjectFileCallback callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998606"></a>

## Symbolize

Source/ThirdParty/WebRTC/5414/Include/base/third_party/symbolize/symbolize.h, строка 194 · prototype

```
_END_GOOGLE_NAMESPACE_ _START_GOOGLE_NAMESPACE_ GLOG_EXPORT bool Symbolize(void * pc,char * out,size_t out_size)
```

Комментарий исходника

```
Symbolizes a program counter.  On success, returns true and write the
symbol name to "out".  The symbol name is demangled if possible
(supports symbols generated by GCC 3.x or newer).  Otherwise,
returns false.
```

<a id="sym-1998607"></a>

## vg_VALGRIND_DO_CLIENT_REQUEST_EXPR

Source/ThirdParty/WebRTC/5414/Include/base/third_party/valgrind/valgrind.h, строка 4364 · function

```
unsigned vg_VALGRIND_DO_CLIENT_REQUEST_EXPR(uintptr_t _zzq_default,unsigned _zzq_request,uintptr_t _zzq_arg1,uintptr_t _zzq_arg2,uintptr_t _zzq_arg3,uintptr_t _zzq_arg4,uintptr_t _zzq_arg5)
```

AST · строки 4364–4373

```
4369 Объявляет — unsigned _zzq_rlval;
4370 Вызывает VALGRIND_DO_CLIENT_REQUEST(_zzq_rlval, _zzq_default, _zzq_request, _zzq_arg1, _zzq_arg2, _zzq_arg3, _zzq_arg4, _zzq_arg5)
4372 Возвращает _zzq_rlval
```

<a id="sym-1998608"></a>

## VALGRIND_PRINTF

Source/ThirdParty/WebRTC/5414/Include/base/third_party/valgrind/valgrind.h, строка 4428 · prototype

```
int VALGRIND_PRINTF(const char * format,...)
```

[Разбор связанной реализации](symbols-1999.md#sym-1998609)

Комментарий исходника

```
Modern GCC will optimize the static routine out if unused,
and unused attribute will shut down warnings about it.
```

<a id="sym-1998609"></a>

## VALGRIND_PRINTF

Source/ThirdParty/WebRTC/5414/Include/base/third_party/valgrind/valgrind.h, строка 4435 · function

```
int VALGRIND_PRINTF(const char * format,...)
```

AST · строки 4435–4455

```
4437 Объявляет — unsigned long _qzz_res;
4438 Объявляет — va_list vargs;
4439 Вызывает va_start(vargs, format)
4440 Ветка препроцессора — #if defined(_MSC_VER)
4441   Вызывает VALGRIND_DO_CLIENT_REQUEST(_qzz_res, 0, VG_USERREQ__PRINTF_VALIST_BY_REF, (uintptr_t)format, (uintptr_t)&vargs, 0, 0, 0)
4446   Ветка препроцессора — #else
4447     Вызывает VALGRIND_DO_CLIENT_REQUEST(_qzz_res, 0, VG_USERREQ__PRINTF_VALIST_BY_REF, (unsigned long)format, (unsigned long)&vargs, 0, 0, 0)
4453 Вызывает va_end(vargs)
4454 Возвращает (int)_qzz_res
```

<a id="sym-1998610"></a>

## VALGRIND_PRINTF_BACKTRACE

Source/ThirdParty/WebRTC/5414/Include/base/third_party/valgrind/valgrind.h, строка 4458 · prototype

```
int VALGRIND_PRINTF_BACKTRACE(const char * format,...)
```

[Разбор связанной реализации](symbols-1999.md#sym-1998611)

<a id="sym-1998611"></a>

## VALGRIND_PRINTF_BACKTRACE

Source/ThirdParty/WebRTC/5414/Include/base/third_party/valgrind/valgrind.h, строка 4465 · function

```
int VALGRIND_PRINTF_BACKTRACE(const char * format,...)
```

AST · строки 4465–4485

```
4467 Объявляет — unsigned long _qzz_res;
4468 Объявляет — va_list vargs;
4469 Вызывает va_start(vargs, format)
4470 Ветка препроцессора — #if defined(_MSC_VER)
4471   Вызывает VALGRIND_DO_CLIENT_REQUEST(_qzz_res, 0, VG_USERREQ__PRINTF_BACKTRACE_VALIST_BY_REF, (uintptr_t)format, (uintptr_t)&vargs, 0, 0, 0)
4476   Ветка препроцессора — #else
4477     Вызывает VALGRIND_DO_CLIENT_REQUEST(_qzz_res, 0, VG_USERREQ__PRINTF_BACKTRACE_VALIST_BY_REF, (unsigned long)format, (unsigned long)&vargs, 0, 0, 0)
4483 Вызывает va_end(vargs)
4484 Возвращает (int)_qzz_res
```

<a id="sym-1998612"></a>

## xdg_mime_get_mime_type_for_data

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmime.h, строка 88 · prototype

```
const char * xdg_mime_get_mime_type_for_data(const void * data,size_t len,int * result_prio)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998613"></a>

## xdg_mime_get_mime_type_for_file

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmime.h, строка 91 · prototype

```
const char * xdg_mime_get_mime_type_for_file(const char * file_name,struct stat * statbuf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998614"></a>

## xdg_mime_get_mime_type_from_file_name

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmime.h, строка 93 · prototype

```
const char * xdg_mime_get_mime_type_from_file_name(const char * file_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998615"></a>

## xdg_mime_get_mime_types_from_file_name

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmime.h, строка 94 · prototype

```
int xdg_mime_get_mime_types_from_file_name(const char * file_name,const char * mime_types[],int n_mime_types)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998616"></a>

## xdg_mime_is_valid_mime_type

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmime.h, строка 97 · prototype

```
int xdg_mime_is_valid_mime_type(const char * mime_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998617"></a>

## xdg_mime_mime_type_equal

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmime.h, строка 98 · prototype

```
int xdg_mime_mime_type_equal(const char * mime_a,const char * mime_b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998618"></a>

## xdg_mime_media_type_equal

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmime.h, строка 100 · prototype

```
int xdg_mime_media_type_equal(const char * mime_a,const char * mime_b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998619"></a>

## xdg_mime_mime_type_subclass

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmime.h, строка 102 · prototype

```
int xdg_mime_mime_type_subclass(const char * mime_a,const char * mime_b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998620"></a>

## xdg_mime_get_mime_parents

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmime.h, строка 109 · prototype

```
const char ** xdg_mime_get_mime_parents(const char * mime)
```

Комментарий исходника

```
xdg_mime_get_mime_parents() is deprecated since it does
not work correctly with caches. Use xdg_mime_list_parents() 
instead, but notice that that function expects you to free
the array it returns.
```

<a id="sym-1998621"></a>

## xdg_mime_list_mime_parents

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmime.h, строка 110 · prototype

```
char ** xdg_mime_list_mime_parents(const char * mime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998622"></a>

## xdg_mime_unalias_mime_type

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmime.h, строка 111 · prototype

```
const char * xdg_mime_unalias_mime_type(const char * mime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998623"></a>

## xdg_mime_get_icon

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmime.h, строка 112 · prototype

```
const char * xdg_mime_get_icon(const char * mime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998624"></a>

## xdg_mime_get_generic_icon

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmime.h, строка 113 · prototype

```
const char * xdg_mime_get_generic_icon(const char * mime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998625"></a>

## xdg_mime_get_max_buffer_extents

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmime.h, строка 114 · prototype

```
int xdg_mime_get_max_buffer_extents(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998626"></a>

## xdg_mime_shutdown

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmime.h, строка 115 · prototype

```
void xdg_mime_shutdown(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998627"></a>

## xdg_mime_dump

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmime.h, строка 116 · prototype

```
void xdg_mime_dump(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998628"></a>

## xdg_mime_register_reload_callback

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmime.h, строка 117 · prototype

```
int xdg_mime_register_reload_callback(XdgMimeCallback callback,void * data,XdgMimeDestroy destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998629"></a>

## xdg_mime_remove_callback

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmime.h, строка 120 · prototype

```
void xdg_mime_remove_callback(int callback_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998630"></a>

## _xdg_mime_mime_type_equal

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmime.h, строка 123 · prototype

```
int _xdg_mime_mime_type_equal(const char * mime_a,const char * mime_b)
```

Комментарий исходника

```
Private versions of functions that don't call xdg_mime_init ()
```

<a id="sym-1998631"></a>

## _xdg_mime_mime_type_subclass

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmime.h, строка 125 · prototype

```
int _xdg_mime_mime_type_subclass(const char * mime,const char * base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998632"></a>

## _xdg_mime_unalias_mime_type

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmime.h, строка 127 · prototype

```
const char * _xdg_mime_unalias_mime_type(const char * mime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998633"></a>

## _xdg_mime_alias_read_from_file

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimealias.h, строка 43 · prototype

```
void _xdg_mime_alias_read_from_file(XdgAliasList * list,const char * file_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998634"></a>

## _xdg_mime_alias_list_new

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimealias.h, строка 45 · prototype

```
XdgAliasList * _xdg_mime_alias_list_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998635"></a>

## _xdg_mime_alias_list_free

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimealias.h, строка 46 · prototype

```
void _xdg_mime_alias_list_free(XdgAliasList * list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998636"></a>

## _xdg_mime_alias_list_lookup

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimealias.h, строка 47 · prototype

```
const char * _xdg_mime_alias_list_lookup(XdgAliasList * list,const char * alias)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998637"></a>

## _xdg_mime_alias_list_dump

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimealias.h, строка 49 · prototype

```
void _xdg_mime_alias_list_dump(XdgAliasList * list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998638"></a>

## _xdg_mime_cache_new_from_file

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimecache.h, строка 53 · prototype

```
XdgMimeCache * _xdg_mime_cache_new_from_file(const char * file_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998639"></a>

## _xdg_mime_cache_ref

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimecache.h, строка 54 · prototype

```
XdgMimeCache * _xdg_mime_cache_ref(XdgMimeCache * cache)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998640"></a>

## _xdg_mime_cache_unref

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimecache.h, строка 55 · prototype

```
void _xdg_mime_cache_unref(XdgMimeCache * cache)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998641"></a>

## _xdg_mime_cache_get_mime_type_for_data

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimecache.h, строка 58 · prototype

```
const char * _xdg_mime_cache_get_mime_type_for_data(const void * data,size_t len,int * result_prio)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998642"></a>

## _xdg_mime_cache_get_mime_type_for_file

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimecache.h, строка 61 · prototype

```
const char * _xdg_mime_cache_get_mime_type_for_file(const char * file_name,struct stat * statbuf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998643"></a>

## _xdg_mime_cache_get_mime_types_from_file_name

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimecache.h, строка 63 · prototype

```
int _xdg_mime_cache_get_mime_types_from_file_name(const char * file_name,const char * mime_types[],int n_mime_types)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998644"></a>

## _xdg_mime_cache_get_mime_type_from_file_name

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimecache.h, строка 66 · prototype

```
const char * _xdg_mime_cache_get_mime_type_from_file_name(const char * file_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998645"></a>

## _xdg_mime_cache_is_valid_mime_type

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimecache.h, строка 67 · prototype

```
int _xdg_mime_cache_is_valid_mime_type(const char * mime_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998646"></a>

## _xdg_mime_cache_mime_type_equal

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimecache.h, строка 68 · prototype

```
int _xdg_mime_cache_mime_type_equal(const char * mime_a,const char * mime_b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998647"></a>

## _xdg_mime_cache_media_type_equal

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimecache.h, строка 70 · prototype

```
int _xdg_mime_cache_media_type_equal(const char * mime_a,const char * mime_b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998648"></a>

## _xdg_mime_cache_mime_type_subclass

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimecache.h, строка 72 · prototype

```
int _xdg_mime_cache_mime_type_subclass(const char * mime_a,const char * mime_b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998649"></a>

## _xdg_mime_cache_list_mime_parents

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimecache.h, строка 74 · prototype

```
char ** _xdg_mime_cache_list_mime_parents(const char * mime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998650"></a>

## _xdg_mime_cache_unalias_mime_type

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimecache.h, строка 75 · prototype

```
const char * _xdg_mime_cache_unalias_mime_type(const char * mime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998651"></a>

## _xdg_mime_cache_get_max_buffer_extents

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimecache.h, строка 76 · prototype

```
int _xdg_mime_cache_get_max_buffer_extents(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998652"></a>

## _xdg_mime_cache_get_icon

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimecache.h, строка 77 · prototype

```
const char * _xdg_mime_cache_get_icon(const char * mime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998653"></a>

## _xdg_mime_cache_get_generic_icon

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimecache.h, строка 78 · prototype

```
const char * _xdg_mime_cache_get_generic_icon(const char * mime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998654"></a>

## _xdg_mime_cache_glob_dump

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimecache.h, строка 79 · prototype

```
void _xdg_mime_cache_glob_dump(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998655"></a>

## _xdg_mime_glob_read_from_file

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimeglob.h, строка 53 · prototype

```
void _xdg_mime_glob_read_from_file(XdgGlobHash * glob_hash,const char * file_name,int version_two)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998656"></a>

## _xdg_glob_hash_new

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimeglob.h, строка 56 · prototype

```
XdgGlobHash * _xdg_glob_hash_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998657"></a>

## _xdg_glob_hash_free

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimeglob.h, строка 57 · prototype

```
void _xdg_glob_hash_free(XdgGlobHash * glob_hash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998658"></a>

## _xdg_glob_hash_lookup_file_name

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimeglob.h, строка 58 · prototype

```
int _xdg_glob_hash_lookup_file_name(XdgGlobHash * glob_hash,const char * text,const char * mime_types[],int n_mime_types)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998659"></a>

## _xdg_glob_hash_append_glob

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimeglob.h, строка 62 · prototype

```
void _xdg_glob_hash_append_glob(XdgGlobHash * glob_hash,const char * glob,const char * mime_type,int weight,int case_sensitive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998660"></a>

## _xdg_glob_determine_type

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimeglob.h, строка 67 · prototype

```
XdgGlobType _xdg_glob_determine_type(const char * glob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998661"></a>

## _xdg_glob_hash_dump

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimeglob.h, строка 68 · prototype

```
void _xdg_glob_hash_dump(XdgGlobHash * glob_hash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998662"></a>

## _xdg_mime_icon_read_from_file

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimeicon.h, строка 42 · prototype

```
void _xdg_mime_icon_read_from_file(XdgIconList * list,const char * file_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998663"></a>

## _xdg_mime_icon_list_new

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimeicon.h, строка 44 · prototype

```
XdgIconList * _xdg_mime_icon_list_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998664"></a>

## _xdg_mime_icon_list_free

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimeicon.h, строка 45 · prototype

```
void _xdg_mime_icon_list_free(XdgIconList * list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998665"></a>

## _xdg_mime_icon_list_lookup

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimeicon.h, строка 46 · prototype

```
const char * _xdg_mime_icon_list_lookup(XdgIconList * list,const char * mime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998666"></a>

## _xdg_mime_icon_list_dump

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimeicon.h, строка 48 · prototype

```
void _xdg_mime_icon_list_dump(XdgIconList * list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998667"></a>

## _xdg_utf8_to_ucs4

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimeint.h, строка 70 · prototype

```
xdg_unichar_t _xdg_utf8_to_ucs4(const char * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998668"></a>

## _xdg_ucs4_to_lower

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimeint.h, строка 71 · prototype

```
xdg_unichar_t _xdg_ucs4_to_lower(xdg_unichar_t source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998669"></a>

## _xdg_utf8_validate

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimeint.h, строка 72 · prototype

```
int _xdg_utf8_validate(const char * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998670"></a>

## _xdg_convert_to_ucs4

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimeint.h, строка 73 · prototype

```
xdg_unichar_t * _xdg_convert_to_ucs4(const char * source,int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998671"></a>

## _xdg_reverse_ucs4

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimeint.h, строка 74 · prototype

```
void _xdg_reverse_ucs4(xdg_unichar_t * source,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998672"></a>

## _xdg_get_base_name

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimeint.h, строка 75 · prototype

```
const char * _xdg_get_base_name(const char * file_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998673"></a>

## _xdg_binary_or_text_fallback

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimeint.h, строка 76 · prototype

```
const char * _xdg_binary_or_text_fallback(const void * data,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998674"></a>

## _xdg_mime_magic_new

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimemagic.h, строка 45 · prototype

```
XdgMimeMagic * _xdg_mime_magic_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998675"></a>

## _xdg_mime_magic_read_from_file

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimemagic.h, строка 46 · prototype

```
void _xdg_mime_magic_read_from_file(XdgMimeMagic * mime_magic,const char * file_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998676"></a>

## _xdg_mime_magic_free

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimemagic.h, строка 48 · prototype

```
void _xdg_mime_magic_free(XdgMimeMagic * mime_magic)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998677"></a>

## _xdg_mime_magic_get_buffer_extents

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimemagic.h, строка 49 · prototype

```
int _xdg_mime_magic_get_buffer_extents(XdgMimeMagic * mime_magic)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998678"></a>

## _xdg_mime_magic_lookup_data

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimemagic.h, строка 50 · prototype

```
const char * _xdg_mime_magic_lookup_data(XdgMimeMagic * mime_magic,const void * data,size_t len,int * result_prio,const char * mime_types[],int n_mime_types)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998679"></a>

## _xdg_mime_parent_read_from_file

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimeparent.h, строка 43 · prototype

```
void _xdg_mime_parent_read_from_file(XdgParentList * list,const char * file_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998680"></a>

## _xdg_mime_parent_list_new

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimeparent.h, строка 45 · prototype

```
XdgParentList * _xdg_mime_parent_list_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998681"></a>

## _xdg_mime_parent_list_free

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimeparent.h, строка 46 · prototype

```
void _xdg_mime_parent_list_free(XdgParentList * list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998682"></a>

## _xdg_mime_parent_list_lookup

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimeparent.h, строка 47 · prototype

```
const char ** _xdg_mime_parent_list_lookup(XdgParentList * list,const char * mime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998683"></a>

## _xdg_mime_parent_list_dump

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_mime/xdgmimeparent.h, строка 49 · prototype

```
void _xdg_mime_parent_list_dump(XdgParentList * list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998684"></a>

## xdg_user_dir_lookup

Source/ThirdParty/WebRTC/5414/Include/base/third_party/xdg_user_dirs/xdg_user_dir_lookup.h, строка 31 · prototype

```
char * xdg_user_dir_lookup(const char * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998685"></a>

## thread_safety_analysis::ts_unchecked_read

Source/ThirdParty/WebRTC/5414/Include/base/thread_annotations.h, строка 235 · function

```
const T & thread_safety_analysis::ts_unchecked_read(const T & v)
```

Границы Ctags · строки 235–237

```
236 Возвращает v
```

<a id="sym-1998686"></a>

## thread_safety_analysis::ts_unchecked_read

Source/ThirdParty/WebRTC/5414/Include/base/thread_annotations.h, строка 240 · function

```
T & thread_safety_analysis::ts_unchecked_read(T & v)
```

Границы Ctags · строки 240–242

```
241 Возвращает v
```

<a id="sym-1998687"></a>

## base::WatchHangsInScope::WatchHangsInScope

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 76 · prototype

```
base::WatchHangsInScope::WatchHangsInScope(TimeDelta timeout=kDefaultHangWatchTime)
```

Комментарий исходника

```
Constructing/destructing thread must be the same thread.
```

<a id="sym-1998688"></a>

## base::WatchHangsInScope::~WatchHangsInScope

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 77 · prototype

```
base::WatchHangsInScope::~WatchHangsInScope()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998689"></a>

## base::WatchHangsInScope::WatchHangsInScope

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 79 · prototype

```
base::WatchHangsInScope::WatchHangsInScope(const WatchHangsInScope &)
```

Явное объявление · строки 79–79

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998690"></a>

## base::WatchHangsInScope::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 80 · prototype

```
WatchHangsInScope & base::WatchHangsInScope::operator =(const WatchHangsInScope &)
```

Явное объявление · строки 80–80

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998691"></a>

## base::WatchHangsInScope::THREAD_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 87 · prototype

```
base::WatchHangsInScope::THREAD_CHECKER(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1873)

Комментарий исходника

```
This object should always be constructed and destructed on the same thread.
```

<a id="sym-1998692"></a>

## base::HangWatcher::HangWatcher

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 138 · prototype

```
base::HangWatcher::HangWatcher()
```

Комментарий исходника

```
Notes on lifetime:
1) The first invocation of the constructor will set the global instance
accessible through GetInstance().
2) In production HangWatcher is always purposefuly leaked.
3) If not leaked HangWatcher is always constructed and destructed from
the same thread.
4) There can never be more than one instance of HangWatcher at a time.
The class is not base::Singleton derived because it needs to destroyed
in tests.
```

<a id="sym-1998693"></a>

## base::HangWatcher::HangWatcher

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 143 · prototype

```
base::HangWatcher::HangWatcher(const HangWatcher &)
```

Явное объявление · строки 143–143

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998694"></a>

## base::HangWatcher::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 144 · prototype

```
HangWatcher & base::HangWatcher::operator =(const HangWatcher &)
```

Явное объявление · строки 144–144

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998695"></a>

## base::HangWatcher::CreateHangWatcherInstance

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 146 · prototype

```
void base::HangWatcher::CreateHangWatcherInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998696"></a>

## base::HangWatcher::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 149 · prototype

```
HangWatcher * base::HangWatcher::GetInstance()
```

Комментарий исходника

```
Returns a non-owning pointer to the global HangWatcher instance.
```

<a id="sym-1998697"></a>

## base::HangWatcher::InitializeOnMainThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 153 · prototype

```
void base::HangWatcher::InitializeOnMainThread(ProcessType process_type)
```

Комментарий исходника

```
Initializes HangWatcher. Must be called once on the main thread during
startup while single-threaded.
```

<a id="sym-1998698"></a>

## base::HangWatcher::UnitializeOnMainThreadForTesting

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 158 · prototype

```
void base::HangWatcher::UnitializeOnMainThreadForTesting()
```

Комментарий исходника

```
Returns the values that were set through InitializeOnMainThread() to their
default value. Used for testing since in prod initialization should happen
only once.
```

<a id="sym-1998699"></a>

## base::HangWatcher::IsEnabled

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 162 · prototype

```
bool base::HangWatcher::IsEnabled()
```

Комментарий исходника

```
Thread safe functions to verify if hang watching is activated. If called
before InitializeOnMainThread returns the default value which is false.
```

<a id="sym-1998700"></a>

## base::HangWatcher::IsThreadPoolHangWatchingEnabled

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 163 · prototype

```
bool base::HangWatcher::IsThreadPoolHangWatchingEnabled()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998701"></a>

## base::HangWatcher::IsIOThreadHangWatchingEnabled

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 164 · prototype

```
bool base::HangWatcher::IsIOThreadHangWatchingEnabled()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998702"></a>

## base::HangWatcher::IsCrashReportingEnabled

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 167 · prototype

```
bool base::HangWatcher::IsCrashReportingEnabled()
```

Комментарий исходника

```
Returns true if crash dump reporting is configured for any thread type.
```

<a id="sym-1998703"></a>

## base::HangWatcher::InvalidateActiveExpectations

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 193 · prototype

```
void base::HangWatcher::InvalidateActiveExpectations()
```

Комментарий исходника

```
Use to avoid capturing hangs for operations known to take unbounded time
like waiting for user input. WatchHangsInScope objects created after this
call will take effect. To resume watching for hangs create a new
WatchHangsInScope after the unbounded operation finishes.

Example usage:
{
WatchHangsInScope scope_1;
{
WatchHangsInScope scope_2;
InvalidateActiveExpectations();
WaitForUserInput();
}

WatchHangsInScope scope_4;
}

WatchHangsInScope scope_5;

In this example hang watching is disabled for WatchHangsInScopes 1 and 2
since they were both active at the time of the invalidation.
WatchHangsInScopes 4 and 5 are unaffected since they were created after the
end of the WatchHangsInScope that was current at the time of invalidation.
```

<a id="sym-1998704"></a>

## base::HangWatcher::RegisterThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 200 · prototype

```
ScopedClosureRunner base::HangWatcher::RegisterThread(ThreadType thread_type)
```

Комментарий исходника

```
Sets up the calling thread to be monitored for threads. Returns a
ScopedClosureRunner that unregisters the thread. This closure has to be
called from the registered thread before it's joined. Returns a null
closure in the case where there is no HangWatcher instance to register the
thread with.
```

<a id="sym-1998705"></a>

## base::HangWatcher::SetAfterMonitorClosureForTesting

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 207 · prototype

```
void base::HangWatcher::SetAfterMonitorClosureForTesting(base::RepeatingClosure closure)
```

Комментарий исходника

```
Choose a closure to be run at the end of each call to Monitor(). Use only
for testing. Reentering the HangWatcher in the closure must be done with
care. It should only be done through certain testing functions because
deadlocks are possible.
```

<a id="sym-1998706"></a>

## base::HangWatcher::SetOnHangClosureForTesting

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 214 · prototype

```
void base::HangWatcher::SetOnHangClosureForTesting(base::RepeatingClosure closure)
```

Комментарий исходника

```
Choose a closure to be run instead of recording the hang. Used to test
that certain conditions hold true at the time of recording. Use only
for testing. Reentering the HangWatcher in the closure must be done with
care. It should only be done through certain testing functions because
deadlocks are possible.
```

<a id="sym-1998707"></a>

## base::HangWatcher::SetMonitoringPeriodForTesting

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 218 · prototype

```
void base::HangWatcher::SetMonitoringPeriodForTesting(base::TimeDelta period)
```

Комментарий исходника

```
Set a monitoring period other than the default. Use only for
testing.
```

<a id="sym-1998708"></a>

## base::HangWatcher::SetAfterWaitCallbackForTesting

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 222 · prototype

```
void base::HangWatcher::SetAfterWaitCallbackForTesting(RepeatingCallback<void (TimeTicks)> callback)
```

Комментарий исходника

```
Choose a callback to invoke right after waiting to monitor in Wait(). Use
only for testing.
```

<a id="sym-1998709"></a>

## base::HangWatcher::SignalMonitorEventForTesting

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 228 · prototype

```
void base::HangWatcher::SignalMonitorEventForTesting()
```

Комментарий исходника

```
Force the monitoring loop to resume and evaluate whether to continue.
This can trigger a call to Monitor() or not depending on why the
HangWatcher thread is sleeping. Use only for testing.
```

<a id="sym-1998710"></a>

## base::HangWatcher::StopMonitoringForTesting

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 233 · prototype

```
void base::HangWatcher::StopMonitoringForTesting()
```

Комментарий исходника

```
Call to make sure no more monitoring takes place. The
function is thread-safe and can be called at anytime but won't stop
monitoring that is currently taking place. Use only for testing.
```

<a id="sym-1998711"></a>

## base::HangWatcher::SetTickClockForTesting

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 237 · prototype

```
void base::HangWatcher::SetTickClockForTesting(const base::TickClock * tick_clock)
```

Комментарий исходника

```
Replace the clock used when calculating time spent
sleeping. Use only for testing.
```

<a id="sym-1998712"></a>

## base::HangWatcher::BlockIfCaptureInProgress

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 242 · prototype

```
void base::HangWatcher::BlockIfCaptureInProgress()
```

Комментарий исходника

```
Use to block until the hang is recorded. Allows the caller to halt
execution so it does not overshoot the hang watch target and result in a
non-actionable stack trace in the crash recorded.
```

<a id="sym-1998713"></a>

## base::HangWatcher::Start

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 245 · prototype

```
void base::HangWatcher::Start()
```

Комментарий исходника

```
Begin executing the monitoring loop on the HangWatcher thread.
```

<a id="sym-1998714"></a>

## base::HangWatcher::GetTimeSinceLastSystemPowerResumeCrashKeyValue

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 249 · prototype

```
std::string base::HangWatcher::GetTimeSinceLastSystemPowerResumeCrashKeyValue() const
```

Комментарий исходника

```
Returns the value of the crash key with the time since last system power
resume.
```

<a id="sym-1998715"></a>

## base::HangWatcher::RegisterThreadInternal

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 253 · prototype

```
ScopedClosureRunner base::HangWatcher::RegisterThreadInternal(ThreadType thread_type)
```

Комментарий исходника

```
See comment of ::RegisterThread() for details.
```

<a id="sym-1998716"></a>

## base::HangWatcher::THREAD_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 257 · prototype

```
base::HangWatcher::THREAD_CHECKER(hang_watcher_thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1873)

Комментарий исходника

```
Use to assert that functions are called on the monitoring thread.
```

<a id="sym-1998717"></a>

## base::HangWatcher::THREAD_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 260 · prototype

```
base::HangWatcher::THREAD_CHECKER(constructing_thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1873)

Комментарий исходника

```
Use to assert that functions are called on the constructing thread.
```

<a id="sym-1998718"></a>

## base::HangWatcher::OnMemoryPressure

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 263 · prototype

```
void base::HangWatcher::OnMemoryPressure(base::MemoryPressureListener::MemoryPressureLevel memory_pressure_level)
```

Комментарий исходника

```
Invoked on memory pressure signal.
```

<a id="sym-1998719"></a>

## base::HangWatcher::GetTimeSinceLastCriticalMemoryPressureCrashKey

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 270 · prototype

```
debug::ScopedCrashKeyString base::HangWatcher::GetTimeSinceLastCriticalMemoryPressureCrashKey()
```

Комментарий исходника

```
Returns a ScopedCrashKeyString that sets the crash key with the time since
last critical memory pressure signal.
```

<a id="sym-1998720"></a>

## base::HangWatcher::RecordHang

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 275 · prototype

```
NOINLINE void base::HangWatcher::RecordHang()
```

Комментарий исходника

```
Invoke base::debug::DumpWithoutCrashing() insuring that the stack frame
right under it in the trace belongs to HangWatcher for easier attribution.
```

<a id="sym-1998721"></a>

## base::HangWatcher::WatchStateSnapShot::WatchStateSnapShot

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 289 · prototype

```
base::HangWatcher::WatchStateSnapShot::WatchStateSnapShot()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998722"></a>

## base::HangWatcher::WatchStateSnapShot::WatchStateSnapShot

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 290 · prototype

```
base::HangWatcher::WatchStateSnapShot::WatchStateSnapShot(const WatchStateSnapShot & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998723"></a>

## base::HangWatcher::WatchStateSnapShot::~WatchStateSnapShot

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 291 · prototype

```
base::HangWatcher::WatchStateSnapShot::~WatchStateSnapShot()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998724"></a>

## base::HangWatcher::WatchStateSnapShot::Init

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 306 · prototype

```
void base::HangWatcher::WatchStateSnapShot::Init(const HangWatchStates & watch_states,base::TimeTicks deadline_ignore_threshold)
```

Комментарий исходника

```
Initialize the snapshot from provided data. |snapshot_time| can be
different than now() to be coherent with other operations recently done
on |watch_states|. |hung_watch_state_copies_| can be empty after
initialization for a number of reasons:
1. If any deadline in |watch_states| is before
|deadline_ignore_threshold|.
2. If some of the hung threads could not be marked as blocking on
capture.
3. If none of the hung threads are of a type configured to trigger a
crash dump.

This function cannot be called more than once without an associated call
to Clear().
```

<a id="sym-1998725"></a>

## base::HangWatcher::WatchStateSnapShot::Clear

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 310 · prototype

```
void base::HangWatcher::WatchStateSnapShot::Clear()
```

Комментарий исходника

```
Reset the snapshot object to be reused. Can only be called after Init().
```

<a id="sym-1998726"></a>

## base::HangWatcher::WatchStateSnapShot::PrepareHungThreadListCrashKey

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 316 · prototype

```
std::string base::HangWatcher::WatchStateSnapShot::PrepareHungThreadListCrashKey() const
```

Комментарий исходника

```
Returns a string that contains the ids of the hung threads separated by a
'|'. The size of the string is capped at debug::CrashKeySize::Size256. If
no threads are hung returns an empty string. Can only be invoked if
IsActionable(). Can only be called after Init().
```

<a id="sym-1998727"></a>

## base::HangWatcher::WatchStateSnapShot::GetHighestDeadline

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 320 · prototype

```
base::TimeTicks base::HangWatcher::WatchStateSnapShot::GetHighestDeadline() const
```

Комментарий исходника

```
Return the highest deadline included in this snapshot. Can only be called
if IsActionable(). Can only be called after Init().
```

<a id="sym-1998728"></a>

## base::HangWatcher::WatchStateSnapShot::IsActionable

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 324 · prototype

```
bool base::HangWatcher::WatchStateSnapShot::IsActionable() const
```

Комментарий исходника

```
Returns true if the snapshot can be used to record an actionable hang
report and false if not. Can only be called after Init().
```

<a id="sym-1998729"></a>

## base::HangWatcher::GrabWatchStateSnapshotForTesting

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 335 · prototype

```
WatchStateSnapShot base::HangWatcher::GrabWatchStateSnapshotForTesting() const
```

Комментарий исходника

```
Return a watch state snapshot taken Now() to be inspected in tests.
NO_THREAD_SAFETY_ANALYSIS is needed because the analyzer can't figure out
that calls to this function done from |on_hang_closure_| are properly
locked.
```

<a id="sym-1998730"></a>

## base::HangWatcher::Monitor

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 340 · prototype

```
void base::HangWatcher::Monitor()
```

Комментарий исходника

```
Inspects the state of all registered threads to check if they are hung and
invokes the appropriate closure if so.
```

<a id="sym-1998731"></a>

## base::HangWatcher::DoDumpWithoutCrashing

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 344 · prototype

```
void base::HangWatcher::DoDumpWithoutCrashing(const WatchStateSnapShot & watch_state_snapshot)
```

Комментарий исходника

```
Record the hang crash dump and perform the necessary housekeeping before
and after.
```

<a id="sym-1998732"></a>

## base::HangWatcher::Stop

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 348 · prototype

```
void base::HangWatcher::Stop()
```

Комментарий исходника

```
Stop all monitoring and join the HangWatcher thread.
```

<a id="sym-1998733"></a>

## base::HangWatcher::Wait

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 351 · prototype

```
void base::HangWatcher::Wait()
```

Комментарий исходника

```
Wait until it's time to monitor.
```

<a id="sym-1998734"></a>

## base::HangWatcher::Run

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 355 · prototype

```
void base::HangWatcher::Run()
```

Комментарий исходника

```
Run the loop that periodically monitors the registered thread at a
set time interval.
```

<a id="sym-1998735"></a>

## base::HangWatcher::IsWatchListEmpty

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 363 · prototype

```
bool base::HangWatcher::IsWatchListEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998736"></a>

## base::HangWatcher::UnregisterThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 367 · prototype

```
void base::HangWatcher::UnregisterThread()
```

Комментарий исходника

```
Stops hang watching on the calling thread by removing the entry from the
watch list.
```

<a id="sym-1998737"></a>

## base::HangWatcher::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 372 · prototype

```
std::vector<std::unique_ptr<internal::HangWatchState>> watch_states_ base::HangWatcher::GUARDED_BY(watch_state_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1998738"></a>

## base::HangWatcher::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 377 · prototype

```
WatchStateSnapShot watch_state_snapshot_ base::HangWatcher::GUARDED_BY_CONTEXT(hang_watcher_thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-610)

<a id="sym-1998739"></a>

## base::HangWatcher::ACQUIRED_AFTER

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 385 · prototype

```
base::Lock capture_lock_ base::HangWatcher::ACQUIRED_AFTER(watch_state_lock_)
```

[Одноимённые определения макроса](macros.md#macro-15)

<a id="sym-1998740"></a>

## base::HangWatcher::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 403 · prototype

```
base::HangWatcher::FRIEND_TEST_ALL_PREFIXES(HangWatcherTest,NestedScopes)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1998741"></a>

## base::HangWatcher::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 404 · prototype

```
base::HangWatcher::FRIEND_TEST_ALL_PREFIXES(HangWatcherSnapshotTest,HungThreadIDs)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1998742"></a>

## base::HangWatcher::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 405 · prototype

```
base::HangWatcher::FRIEND_TEST_ALL_PREFIXES(HangWatcherSnapshotTest,NonActionableReport)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1998743"></a>

## base::internal::HangWatchDeadline::HangWatchDeadline

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 436 · prototype

```
base::internal::HangWatchDeadline::HangWatchDeadline()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998744"></a>

## base::internal::HangWatchDeadline::~HangWatchDeadline

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 437 · prototype

```
base::internal::HangWatchDeadline::~HangWatchDeadline()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998745"></a>

## base::internal::HangWatchDeadline::HangWatchDeadline

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 441 · prototype

```
base::internal::HangWatchDeadline::HangWatchDeadline(const HangWatchDeadline &)
```

Явное объявление · строки 441–441

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998746"></a>

## base::internal::HangWatchDeadline::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 442 · prototype

```
HangWatchDeadline & base::internal::HangWatchDeadline::operator =(const HangWatchDeadline &)
```

Явное объявление · строки 442–442

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998747"></a>

## base::internal::HangWatchDeadline::GetDeadline

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 447 · prototype

```
TimeTicks base::internal::HangWatchDeadline::GetDeadline() const
```

Комментарий исходника

```
Returns the underlying TimeTicks deadline. WARNING: The deadline and flags
can change concurrently. To inspect both, use GetFlagsAndDeadline() to get
a coherent race-free view of the state.
```

<a id="sym-1998748"></a>

## base::internal::HangWatchDeadline::GetFlagsAndDeadline

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 452 · prototype

```
std::pair<uint64_t,TimeTicks> base::internal::HangWatchDeadline::GetFlagsAndDeadline() const
```

Комментарий исходника

```
Returns a mask containing the flags and the deadline as a pair. Use to
inspect the flags and deadline and then optionally call
SetShouldBlockOnHang() .
```

<a id="sym-1998749"></a>

## base::internal::HangWatchDeadline::IsFlagSet

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 457 · prototype

```
bool base::internal::HangWatchDeadline::IsFlagSet(Flag flag) const
```

Комментарий исходника

```
Returns true if the flag is set and false if not. WARNING: The deadline and
flags can change concurrently. To inspect both, use GetFlagsAndDeadline()
to get a coherent race-free view of the state.
```

<a id="sym-1998750"></a>

## base::internal::HangWatchDeadline::IsFlagSet

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 463 · prototype

```
bool base::internal::HangWatchDeadline::IsFlagSet(Flag flag,uint64_t flags)
```

Комментарий исходника

```
Returns true if a flag is set in |flags| and false if not. Use to inspect
the flags mask returned by GetFlagsAndDeadline(). WARNING: The deadline and
flags can change concurrently. If you need to inspect both you need to use
GetFlagsAndDeadline() to get a coherent race-free view of the state.
```

<a id="sym-1998751"></a>

## base::internal::HangWatchDeadline::SetDeadline

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 467 · prototype

```
void base::internal::HangWatchDeadline::SetDeadline(TimeTicks new_value)
```

Комментарий исходника

```
Replace the deadline value. |new_value| needs to be within [0,
Max()]. This function can never fail.
```

<a id="sym-1998752"></a>

## base::internal::HangWatchDeadline::SetShouldBlockOnHang

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 472 · prototype

```
bool base::internal::HangWatchDeadline::SetShouldBlockOnHang(uint64_t old_flags,TimeTicks old_deadline)
```

Комментарий исходника

```
Sets the kShouldBlockOnHang flag and returns true if current flags and
deadline are still equal to |old_flags| and  |old_deadline|. Otherwise does
not set the flag and returns false.
```

<a id="sym-1998753"></a>

## base::internal::HangWatchDeadline::SetIgnoreCurrentWatchHangsInScope

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 475 · prototype

```
void base::internal::HangWatchDeadline::SetIgnoreCurrentWatchHangsInScope()
```

Комментарий исходника

```
Sets the kIgnoreCurrentWatchHangsInScope flag.
```

<a id="sym-1998754"></a>

## base::internal::HangWatchDeadline::UnsetIgnoreCurrentWatchHangsInScope

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 478 · prototype

```
void base::internal::HangWatchDeadline::UnsetIgnoreCurrentWatchHangsInScope()
```

Комментарий исходника

```
Clears the kIgnoreCurrentWatchHangsInScope flag.
```

<a id="sym-1998755"></a>

## base::internal::HangWatchDeadline::SetSwitchBitsClosureForTesting

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 485 · prototype

```
void base::internal::HangWatchDeadline::SetSwitchBitsClosureForTesting(RepeatingCallback<uint64_t (void)> closure)
```

Комментарий исходника

```
Use to simulate the value of |bits_| changing between the calling a
Set* function and the moment of atomically switching the values. The
callback should return a value containing the desired flags and deadline
bits. The flags that are already set will be preserved upon applying. Use
only for testing.
```

<a id="sym-1998756"></a>

## base::internal::HangWatchDeadline::ResetSwitchBitsClosureForTesting

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 490 · prototype

```
void base::internal::HangWatchDeadline::ResetSwitchBitsClosureForTesting()
```

Комментарий исходника

```
Remove the deadline modification callback for when testing is done. Use
only for testing.
```

<a id="sym-1998757"></a>

## base::internal::HangWatchDeadline::SwitchBitsForTesting

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 503 · prototype

```
uint64_t base::internal::HangWatchDeadline::SwitchBitsForTesting()
```

Комментарий исходника

```
Replace the bits with the ones provided through the callback. Preserves the
flags that were already set. Returns the switched in bits. Only call if
|switch_bits_callback_for_testing_| is installed.
```

<a id="sym-1998758"></a>

## base::internal::HangWatchDeadline::SetPersistentFlag

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 506 · prototype

```
void base::internal::HangWatchDeadline::SetPersistentFlag(Flag flag)
```

Комментарий исходника

```
Atomically sets persitent flag |flag|. Cannot fail.
```

<a id="sym-1998759"></a>

## base::internal::HangWatchDeadline::ClearPersistentFlag

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 509 · prototype

```
void base::internal::HangWatchDeadline::ClearPersistentFlag(Flag flag)
```

Комментарий исходника

```
Atomically clears persitent flag |flag|. Cannot fail.
```

<a id="sym-1998760"></a>

## base::internal::HangWatchDeadline::DeadlineFromBits

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 513 · prototype

```
TimeTicks base::internal::HangWatchDeadline::DeadlineFromBits(uint64_t bits)
```

Комментарий исходника

```
Converts bits to TimeTicks with some sanity checks. Use to return the
deadline outside of this class.
```

<a id="sym-1998761"></a>

## base::internal::HangWatchDeadline::Max

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 516 · prototype

```
TimeTicks base::internal::HangWatchDeadline::Max()
```

Комментарий исходника

```
Returns the largest representable deadline.
```

<a id="sym-1998762"></a>

## base::internal::HangWatchDeadline::ExtractFlags

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 519 · prototype

```
uint64_t base::internal::HangWatchDeadline::ExtractFlags(uint64_t bits)
```

Комментарий исходника

```
Extract the flag bits from |bits|.
```

<a id="sym-1998763"></a>

## base::internal::HangWatchDeadline::ExtractDeadline

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 522 · prototype

```
uint64_t base::internal::HangWatchDeadline::ExtractDeadline(uint64_t bits)
```

Комментарий исходника

```
Extract the deadline bits from |bits|.
```

<a id="sym-1998764"></a>

## base::internal::HangWatchDeadline::THREAD_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 552 · prototype

```
base::internal::HangWatchDeadline::THREAD_CHECKER(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1873)

<a id="sym-1998765"></a>

## base::internal::HangWatchDeadline::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 554 · prototype

```
base::internal::HangWatchDeadline::FRIEND_TEST_ALL_PREFIXES(HangWatchDeadlineTest,BitsPreservedThroughExtract)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1998766"></a>

## base::internal::HangWatchState::HangWatchState

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 567 · prototype

```
base::internal::HangWatchState::HangWatchState(HangWatcher::ThreadType thread_type)
```

Комментарий исходника

```
|thread_type| is the type of thread the watch state will
be associated with. It's the responsibility of the creating
code to choose the correct type.
```

<a id="sym-1998767"></a>

## base::internal::HangWatchState::~HangWatchState

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 568 · prototype

```
base::internal::HangWatchState::~HangWatchState()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998768"></a>

## base::internal::HangWatchState::HangWatchState

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 570 · prototype

```
base::internal::HangWatchState::HangWatchState(const HangWatchState &)
```

Явное объявление · строки 570–570

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998769"></a>

## base::internal::HangWatchState::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 571 · prototype

```
HangWatchState & base::internal::HangWatchState::operator =(const HangWatchState &)
```

Явное объявление · строки 571–571

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998770"></a>

## base::internal::HangWatchState::CreateHangWatchStateForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 575 · prototype

```
std::unique_ptr<HangWatchState> base::internal::HangWatchState::CreateHangWatchStateForCurrentThread(HangWatcher::ThreadType thread_type)
```

Комментарий исходника

```
Allocates a new state object bound to the calling thread and returns an
owning pointer to it.
```

<a id="sym-1998771"></a>

## base::internal::HangWatchState::GetHangWatchStateForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 582 · prototype

```
ThreadLocalPointer<HangWatchState> * base::internal::HangWatchState::GetHangWatchStateForCurrentThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998772"></a>

## base::internal::HangWatchState::GetDeadline

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 589 · prototype

```
TimeTicks base::internal::HangWatchState::GetDeadline() const
```

Комментарий исходника

```
Returns the current deadline. Use this function if you need to
store the value. To test if the deadline has expired use IsOverDeadline().
WARNING: The deadline and flags can change concurrently. If you need to
inspect both you need to use GetFlagsAndDeadline() to get a coherent
race-free view of the state.
```

<a id="sym-1998773"></a>

## base::internal::HangWatchState::GetFlagsAndDeadline

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 594 · prototype

```
std::pair<uint64_t,TimeTicks> base::internal::HangWatchState::GetFlagsAndDeadline() const
```

Комментарий исходника

```
Returns a mask containing the hang watching flags and the value as a pair.
Use to inspect the flags and deadline and optionally call
SetShouldBlockOnHang(flags, deadline).
```

<a id="sym-1998774"></a>

## base::internal::HangWatchState::SetDeadline

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 597 · prototype

```
void base::internal::HangWatchState::SetDeadline(TimeTicks deadline)
```

Комментарий исходника

```
Sets the deadline to a new value.
```

<a id="sym-1998775"></a>

## base::internal::HangWatchState::SetIgnoreCurrentWatchHangsInScope

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 601 · prototype

```
void base::internal::HangWatchState::SetIgnoreCurrentWatchHangsInScope()
```

Комментарий исходника

```
Mark this thread as ignored for hang watching. This means existing
WatchHangsInScope will not trigger hangs.
```

<a id="sym-1998776"></a>

## base::internal::HangWatchState::UnsetIgnoreCurrentWatchHangsInScope

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 605 · prototype

```
void base::internal::HangWatchState::UnsetIgnoreCurrentWatchHangsInScope()
```

Комментарий исходника

```
Reactivate hang watching on this thread. Should be called when all
WatchHangsInScope instances that were ignored have completed.
```

<a id="sym-1998777"></a>

## base::internal::HangWatchState::SetShouldBlockOnHang

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 609 · prototype

```
bool base::internal::HangWatchState::SetShouldBlockOnHang(uint64_t old_flags,TimeTicks old_deadline)
```

Комментарий исходника

```
Mark the current state as having to block in its destruction until hang
capture completes.
```

<a id="sym-1998778"></a>

## base::internal::HangWatchState::IsFlagSet

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 614 · prototype

```
bool base::internal::HangWatchState::IsFlagSet(HangWatchDeadline::Flag flag)
```

Комментарий исходника

```
Returns true if |flag| is set and false if not. WARNING: The deadline and
flags can change concurrently. If you need to inspect both you need to use
GetFlagsAndDeadline() to get a coherent race-free view of the state.
```

<a id="sym-1998779"></a>

## base::internal::HangWatchState::IsOverDeadline

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 617 · prototype

```
bool base::internal::HangWatchState::IsOverDeadline() const
```

Комментарий исходника

```
Tests whether the associated thread's execution has gone over the deadline.
```

<a id="sym-1998780"></a>

## base::internal::HangWatchState::SetCurrentWatchHangsInScope

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 622 · prototype

```
void base::internal::HangWatchState::SetCurrentWatchHangsInScope(WatchHangsInScope * scope)
```

Комментарий исходника

```
Saves the supplied WatchHangsInScope as the currently active
WatchHangsInScope.
```

<a id="sym-1998781"></a>

## base::internal::HangWatchState::GetCurrentWatchHangsInScope

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 625 · prototype

```
WatchHangsInScope * base::internal::HangWatchState::GetCurrentWatchHangsInScope()
```

Комментарий исходника

```
Retrieve the currently active scope.
```

<a id="sym-1998782"></a>

## base::internal::HangWatchState::GetThreadID

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 628 · prototype

```
PlatformThreadId base::internal::HangWatchState::GetThreadID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1998783"></a>

## base::internal::HangWatchState::GetHangWatchDeadlineForTesting

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 631 · prototype

```
HangWatchDeadline * base::internal::HangWatchState::GetHangWatchDeadlineForTesting()
```

Комментарий исходника

```
Retrieve the current hang watch deadline directly. For testing only.
```

<a id="sym-1998784"></a>

## base::internal::HangWatchState::nesting_level

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 634 · function

```
int base::internal::HangWatchState::nesting_level()
```

AST · строки 634–634

```
634 Возвращает nesting_level_
```

<a id="sym-1998785"></a>

## base::internal::HangWatchState::IncrementNestingLevel

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 637 · prototype

```
void base::internal::HangWatchState::IncrementNestingLevel()
```

Комментарий исходника

```
Increase the nesting level by 1;
```

<a id="sym-1998786"></a>

## base::internal::HangWatchState::DecrementNestingLevel

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 640 · prototype

```
void base::internal::HangWatchState::DecrementNestingLevel()
```

Комментарий исходника

```
Reduce the nesting level by 1;
```

<a id="sym-1998787"></a>

## base::internal::HangWatchState::thread_type

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 643 · function

```
HangWatcher::ThreadType base::internal::HangWatchState::thread_type() const
```

AST · строки 643–643

```
643 Возвращает thread_type_
```

<a id="sym-1998788"></a>

## base::internal::HangWatchState::THREAD_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/threading/hang_watcher.h, строка 648 · prototype

```
base::internal::HangWatchState::THREAD_CHECKER(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1873)

Комментарий исходника

```
The thread that creates the instance should be the class that updates
the deadline.
```

<a id="sym-1998789"></a>

## base::PlatformThreadHandle::PlatformThreadHandle

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 56 · function

```
base::PlatformThreadHandle::PlatformThreadHandle()
```

AST · строки 56–56

```
56 Инициализирует — : handle_(0)
56 Пустое тело функции.
```

<a id="sym-1998790"></a>

## base::PlatformThreadHandle::PlatformThreadHandle

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 58 · function

```
base::PlatformThreadHandle::PlatformThreadHandle(Handle handle)
```

AST · строки 58–58

```
58 Инициализирует — : handle_(handle)
58 Пустое тело функции.
```

<a id="sym-1998791"></a>

## base::PlatformThreadHandle::is_equal

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 60 · function

```
bool base::PlatformThreadHandle::is_equal(const PlatformThreadHandle & other) const
```

Результат определяет оператор == для левого операнда handle_ и правого операнда other.handle_.

AST · строки 60–62

```
61 Возвращает handle_ == other.handle_
```

<a id="sym-1998792"></a>

## base::PlatformThreadHandle::is_null

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 64 · function

```
bool base::PlatformThreadHandle::is_null() const
```

Возвращает результат применения оператора ! к handle_.

AST · строки 64–66

```
65 Возвращает !handle_
```

<a id="sym-1998793"></a>

## base::PlatformThreadHandle::platform_handle

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 68 · function

```
Handle base::PlatformThreadHandle::platform_handle() const
```

AST · строки 68–70

```
69 Возвращает handle_
```

<a id="sym-1998794"></a>

## base::PlatformThread::Delegate::GetRealtimePeriod

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 140 · prototype

```
TimeDelta base::PlatformThread::Delegate::GetRealtimePeriod()
```

Комментарий исходника

```
The interval at which the thread expects to have work to do. Zero if
unknown. (Example: audio buffer duration for real-time audio.) Is used to
optimize the thread real-time behavior. Is called on the newly created
thread before ThreadMain().
```

<a id="sym-1998795"></a>

## base::PlatformThread::Delegate::ThreadMain

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 143 · prototype

```
void base::PlatformThread::Delegate::ThreadMain()
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1998796"></a>

## base::PlatformThread::Delegate::~Delegate

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 146 · prototype

```
base::PlatformThread::Delegate::~Delegate()
```

Явное объявление · строки 146–146

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1998797"></a>

## base::PlatformThread::PlatformThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 149 · prototype

```
base::PlatformThread::PlatformThread()
```

Явное объявление · строки 149–149

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998798"></a>

## base::PlatformThread::PlatformThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 150 · prototype

```
base::PlatformThread::PlatformThread(const PlatformThread &)
```

Явное объявление · строки 150–150

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998799"></a>

## base::PlatformThread::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 151 · prototype

```
PlatformThread & base::PlatformThread::operator =(const PlatformThread &)
```

Явное объявление · строки 151–151

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998800"></a>

## base::PlatformThread::CurrentId

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 154 · prototype

```
PlatformThreadId base::PlatformThread::CurrentId()
```

Комментарий исходника

```
Gets the current thread id, which may be useful for logging purposes.
```

<a id="sym-1998801"></a>

## base::PlatformThread::CurrentRef

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 158 · prototype

```
PlatformThreadRef base::PlatformThread::CurrentRef()
```

Комментарий исходника

```
Gets the current thread reference, which can be used to check if
we're on the right thread quickly.
```

<a id="sym-1998802"></a>

## base::PlatformThread::CurrentHandle

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 164 · prototype

```
PlatformThreadHandle base::PlatformThread::CurrentHandle()
```

Комментарий исходника

```
Get the handle representing the current thread. On Windows, this is a
pseudo handle constant which will always represent the thread using it and
hence should not be shared with other threads nor be used to differentiate
the current thread from another.
```

<a id="sym-1998803"></a>

## base::PlatformThread::YieldCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 173 · prototype

```
void base::PlatformThread::YieldCurrentThread()
```

Комментарий исходника

```
Yield the current thread so another thread can be scheduled.

Note: this is likely not the right call to make in most situations. If this
is part of a spin loop, consider base::Lock, which likely has better tail
latency. Yielding the thread has different effects depending on the
platform, system load, etc., and can result in yielding the CPU for less
than 1us, or many tens of ms.
```

<a id="sym-1998804"></a>

## base::PlatformThread::Sleep

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 180 · prototype

```
void base::PlatformThread::Sleep(base::TimeDelta duration)
```

Комментарий исходника

```
Sleeps for the specified duration (real-time; ignores time overrides).
Note: The sleep duration may be in base::Time or base::TimeTicks, depending
on platform. If you're looking to use this in unit tests testing delayed
tasks, this will be unreliable - instead, use
base::test::TaskEnvironment with MOCK_TIME mode.
```

<a id="sym-1998805"></a>

## base::PlatformThread::SetName

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 184 · prototype

```
void base::PlatformThread::SetName(const std::string & name)
```

Комментарий исходника

```
Sets the thread name visible to debuggers/tools. This will try to
initialize the context for current thread unless it's a WorkerThread.
```

<a id="sym-1998806"></a>

## base::PlatformThread::GetName

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 187 · prototype

```
const char * base::PlatformThread::GetName()
```

Комментарий исходника

```
Gets the thread name, if previously set by SetName.
```

<a id="sym-1998807"></a>

## base::PlatformThread::Create

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 197 · function

```
bool base::PlatformThread::Create(size_t stack_size,Delegate * delegate,PlatformThreadHandle * thread_handle)
```

Возвращает результат CreateWithType с аргументами stack_size, delegate, thread_handle, ThreadType::kDefault. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–202

```
200 Возвращает CreateWithType(stack_size, delegate, thread_handle, ThreadType::kDefault)
```

<a id="sym-1998808"></a>

## base::PlatformThread::CreateWithType

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 209 · prototype

```
bool base::PlatformThread::CreateWithType(size_t stack_size,Delegate * delegate,PlatformThreadHandle * thread_handle,ThreadType thread_type,MessagePumpType pump_type_hint=MessagePumpType::DEFAULT)
```

Комментарий исходника

```
CreateWithType() does the same thing as Create() except the priority and
possibly the QoS of the thread is set based on `thread_type`.
`pump_type_hint` must be provided if the thread will be using a
MessagePumpForUI or MessagePumpForIO as this affects the application of
`thread_type`.
```

<a id="sym-1998809"></a>

## base::PlatformThread::CreateNonJoinable

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 219 · prototype

```
bool base::PlatformThread::CreateNonJoinable(size_t stack_size,Delegate * delegate)
```

Комментарий исходника

```
CreateNonJoinable() does the same thing as Create() except the thread
cannot be Join()'d.  Therefore, it also does not output a
PlatformThreadHandle.
```

<a id="sym-1998810"></a>

## base::PlatformThread::CreateNonJoinableWithType

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 225 · prototype

```
bool base::PlatformThread::CreateNonJoinableWithType(size_t stack_size,Delegate * delegate,ThreadType thread_type,MessagePumpType pump_type_hint=MessagePumpType::DEFAULT)
```

Комментарий исходника

```
CreateNonJoinableWithType() does the same thing as CreateNonJoinable()
except the type of the thread is set based on `type`. `pump_type_hint` must
be provided if the thread will be using a MessagePumpForUI or
MessagePumpForIO as this affects the application of `thread_type`.
```

<a id="sym-1998811"></a>

## base::PlatformThread::Join

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 234 · prototype

```
void base::PlatformThread::Join(PlatformThreadHandle thread_handle)
```

Комментарий исходника

```
Joins with a thread created via the Create function.  This function blocks
the caller until the designated thread exits.  This will invalidate
`thread_handle`.
```

<a id="sym-1998812"></a>

## base::PlatformThread::Detach

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 238 · prototype

```
void base::PlatformThread::Detach(PlatformThreadHandle thread_handle)
```

Комментарий исходника

```
Detaches and releases the thread handle. The thread is no longer joinable
and `thread_handle` is invalidated after this call.
```

<a id="sym-1998813"></a>

## base::PlatformThread::CanChangeThreadType

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 242 · prototype

```
bool base::PlatformThread::CanChangeThreadType(ThreadType from,ThreadType to)
```

Комментарий исходника

```
Returns true if SetCurrentThreadType() should be able to change the type
of a thread in current process from `from` to `to`.
```

<a id="sym-1998814"></a>

## base::PlatformThread::SetCurrentThreadType

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 247 · prototype

```
void base::PlatformThread::SetCurrentThreadType(ThreadType thread_type)
```

Комментарий исходника

```
Declares the type of work running on the current thread. This will affect
things like thread priority and thread QoS (Quality of Service) to the best
of the current platform's abilities.
```

<a id="sym-1998815"></a>

## base::PlatformThread::GetCurrentThreadType

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 251 · prototype

```
ThreadType base::PlatformThread::GetCurrentThreadType()
```

Комментарий исходника

```
Get the last `thread_type` set by SetCurrentThreadType, no matter if the
underlying priority successfully changed or not.
```

<a id="sym-1998816"></a>

## base::PlatformThread::GetRealtimePeriod

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 254 · prototype

```
TimeDelta base::PlatformThread::GetRealtimePeriod(Delegate * delegate)
```

Комментарий исходника

```
Returns a realtime period provided by `delegate`.
```

<a id="sym-1998817"></a>

## base::PlatformThread::SetThreadType

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 266 · prototype

```
void base::PlatformThread::SetThreadType(PlatformThreadId process_id,PlatformThreadId thread_id,ThreadType thread_type)
```

Комментарий исходника

```
Toggles a specific thread's type at runtime. This can be used to
change the priority of a thread in a different process and will fail
if the calling process does not have proper permissions. The
SetCurrentThreadType() function above is preferred in favor of
security but on platforms where sandboxed processes are not allowed to
change priority this function exists to allow a non-sandboxed process
to change the priority of sandboxed threads for improved performance.
Warning: Don't use this for a main thread because that will change the
whole thread group's (i.e. process) priority.
```

<a id="sym-1998818"></a>

## base::PlatformThread::InitFeaturesPostFieldTrial

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 276 · prototype

```
void base::PlatformThread::InitFeaturesPostFieldTrial()
```

Комментарий исходника

```
Signals that the feature list has been initialized which allows to check
the feature's value now and initialize state. This prevents race
conditions where the feature is being checked while it is being
initialized, which can cause a crash.
```

<a id="sym-1998819"></a>

## base::PlatformThread::GetDefaultThreadStackSize

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 281 · prototype

```
size_t base::PlatformThread::GetDefaultThreadStackSize()
```

Комментарий исходника

```
Returns the default thread stack size set by chrome. If we do not
explicitly set default size then returns 0.
```

<a id="sym-1998820"></a>

## base::PlatformThread::SetCurrentThreadRealtimePeriodValue

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 285 · prototype

```
void base::PlatformThread::SetCurrentThreadRealtimePeriodValue(TimeDelta realtime_period)
```

Комментарий исходника

```
Stores the period value in TLS.
```

<a id="sym-1998821"></a>

## base::PlatformThread::GetCurrentThreadPriorityForTest

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 288 · prototype

```
ThreadPriorityForTest base::PlatformThread::GetCurrentThreadPriorityForTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998822"></a>

## base::internal::SetCurrentThreadType

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 293 · prototype

```
void base::internal::SetCurrentThreadType(ThreadType thread_type,MessagePumpType pump_type_hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998823"></a>

## base::internal::SetCurrentThreadTypeImpl

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread.h, строка 296 · prototype

```
void base::internal::SetCurrentThreadTypeImpl(ThreadType thread_type,MessagePumpType pump_type_hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998824"></a>

## base::internal::ThreadTypeToNiceValue

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread_internal_posix.h, строка 40 · prototype

```
int base::internal::ThreadTypeToNiceValue(ThreadType thread_type)
```

Комментарий исходника

```
Returns the nice value matching |priority| based on the platform-specific
implementation of kThreadTypeToNiceValueMap.
```

<a id="sym-1998825"></a>

## base::internal::CanSetThreadTypeToRealtimeAudio

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread_internal_posix.h, строка 44 · prototype

```
bool base::internal::CanSetThreadTypeToRealtimeAudio()
```

Комментарий исходника

```
Returns whether SetCurrentThreadTypeForPlatform can set a thread as
kRealtimeAudio.
```

<a id="sym-1998826"></a>

## base::internal::SetCurrentThreadTypeForPlatform

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread_internal_posix.h, строка 50 · prototype

```
bool base::internal::SetCurrentThreadTypeForPlatform(ThreadType thread_type,MessagePumpType pump_type_hint)
```

Комментарий исходника

```
Allows platform specific tweaks to the generic POSIX solution for
SetCurrentThreadType(). Returns true if the platform-specific
implementation handled this |thread_type| change, false if the generic
implementation should instead proceed.
```

<a id="sym-1998827"></a>

## base::internal::InvalidateTidCache

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread_internal_posix.h, строка 59 · prototype

```
BASE_EXPORT void base::internal::InvalidateTidCache()
```

Комментарий исходника

```
Current thread id is cached in thread local storage for performance reasons.
In some rare cases it's important to invalidate that cache explicitly (e.g.
after going through clone() syscall which does not call pthread_atfork()
handlers).
This can only be called when the process is single-threaded.
```

<a id="sym-1998828"></a>

## base::internal::NiceValueToThreadPriorityForTest

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread_internal_posix.h, строка 64 · prototype

```
ThreadPriorityForTest base::internal::NiceValueToThreadPriorityForTest(int nice_value)
```

Комментарий исходника

```
Returns the ThreadPrioirtyForTest matching |nice_value| based on the
platform-specific implementation of kThreadPriorityToNiceValueMapForTest.
```

<a id="sym-1998829"></a>

## base::internal::GetCurrentThreadPriorityForPlatformForTest

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread_internal_posix.h, строка 67 · prototype

```
absl::optional<ThreadPriorityForTest> base::internal::GetCurrentThreadPriorityForPlatformForTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998830"></a>

## base::internal::GetCurrentThreadNiceValue

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread_internal_posix.h, строка 69 · prototype

```
int base::internal::GetCurrentThreadNiceValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998831"></a>

## base::PlatformThreadRef::PlatformThreadRef

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread_ref.h, строка 42 · prototype

```
base::PlatformThreadRef::PlatformThreadRef()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1998832"></a>

## base::PlatformThreadRef::PlatformThreadRef

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread_ref.h, строка 43 · function

```
base::PlatformThreadRef::PlatformThreadRef(RefType id)
```

AST · строки 43–43

```
43 Инициализирует — : id_(id)
43 Пустое тело функции.
```

<a id="sym-1998833"></a>

## base::PlatformThreadRef::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread_ref.h, строка 45 · function

```
bool base::PlatformThreadRef::operator ==(PlatformThreadRef other) const
```

Результат определяет оператор == для левого операнда id_ и правого операнда other.id_.

AST · строки 45–45

```
45 Возвращает id_ == other.id_
```

<a id="sym-1998834"></a>

## base::PlatformThreadRef::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread_ref.h, строка 46 · function

```
bool base::PlatformThreadRef::operator !=(PlatformThreadRef other) const
```

Результат определяет оператор != для левого операнда id_ и правого операнда other.id_.

AST · строки 46–46

```
46 Возвращает id_ != other.id_
```

<a id="sym-1998835"></a>

## base::PlatformThreadRef::is_null

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread_ref.h, строка 48 · function

```
bool base::PlatformThreadRef::is_null() const
```

Результат определяет оператор == для левого операнда id_ и правого операнда 0.

AST · строки 48–48

```
48 Возвращает id_ == 0
```

<a id="sym-1998836"></a>

## base::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread_ref.h, строка 57 · prototype

```
BASE_EXPORT std::ostream & base::operator <<(std::ostream & os,const PlatformThreadRef & ref)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998837"></a>

## base::internal::AssertMemoryPriority

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread_win.h, строка 20 · prototype

```
BASE_EXPORT void base::internal::AssertMemoryPriority(HANDLE thread,int memory_priority)
```

Комментарий исходника

```
Assert that the memory priority of |thread| is |memory_priority|. No-op on
Windows 7 because ::GetThreadInformation() is not available. Exposed for unit
tests.
```

<a id="sym-1998838"></a>

## base::InitializePlatformThreadFeatures

Source/ThirdParty/WebRTC/5414/Include/base/threading/platform_thread_win.h, строка 24 · prototype

```
BASE_EXPORT void base::InitializePlatformThreadFeatures()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998839"></a>

## base::internal::PostTaskAndReplyImpl::~PostTaskAndReplyImpl

Source/ThirdParty/WebRTC/5414/Include/base/threading/post_task_and_reply_impl.h, строка 25 · prototype

```
base::internal::PostTaskAndReplyImpl::~PostTaskAndReplyImpl()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1998840"></a>

## base::internal::PostTaskAndReplyImpl::PostTaskAndReply

Source/ThirdParty/WebRTC/5414/Include/base/threading/post_task_and_reply_impl.h, строка 36 · prototype

```
bool base::internal::PostTaskAndReplyImpl::PostTaskAndReply(const Location & from_here,OnceClosure task,OnceClosure reply)
```

Комментарий исходника

```
Posts |task| by calling PostTask(). On completion, posts |reply| to the
origin sequence. Can only be called when
SequencedTaskRunnerHandle::IsSet(). Each callback is deleted synchronously
after running, or scheduled for asynchronous deletion on the origin
sequence if it can't run (e.g. if a TaskRunner skips it on shutdown). See
SequencedTaskRunner::DeleteSoon() for when objects scheduled for
asynchronous deletion can be leaked. Note: All //base task posting APIs
require callbacks to support deletion on the posting sequence if they can't
be scheduled.
```

<a id="sym-1998841"></a>

## base::internal::PostTaskAndReplyImpl::PostTask

Source/ThirdParty/WebRTC/5414/Include/base/threading/post_task_and_reply_impl.h, строка 41 · prototype

```
bool base::internal::PostTaskAndReplyImpl::PostTask(const Location & from_here,OnceClosure task)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1998842"></a>

## base::ScopedBlockingCall::ScopedBlockingCall

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call.h, строка 95 · prototype

```
base::ScopedBlockingCall::ScopedBlockingCall(const Location & from_here,BlockingType blocking_type)
```

Вхождение вызова · строки 95–95

```
95 В теле другой функции вызывается ScopedBlockingCall(const Location& from_here, BlockingType blocking_type). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1998843"></a>

## base::ScopedBlockingCall::~ScopedBlockingCall

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call.h, строка 96 · prototype

```
base::ScopedBlockingCall::~ScopedBlockingCall()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998844"></a>

## base::internal::ScopedBlockingCallWithBaseSyncPrimitives::ScopedBlockingCallWithBaseSyncPrimitives

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call.h, строка 110 · prototype

```
base::internal::ScopedBlockingCallWithBaseSyncPrimitives::ScopedBlockingCallWithBaseSyncPrimitives(const Location & from_here,BlockingType blocking_type)
```

Вхождение вызова · строки 110–111

```
110 В теле другой функции вызывается ScopedBlockingCallWithBaseSyncPrimitives(const Location& from_here, BlockingType blocking_type). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1998845"></a>

## base::internal::ScopedBlockingCallWithBaseSyncPrimitives::~ScopedBlockingCallWithBaseSyncPrimitives

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call.h, строка 112 · prototype

```
base::internal::ScopedBlockingCallWithBaseSyncPrimitives::~ScopedBlockingCallWithBaseSyncPrimitives()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998846"></a>

## base::EnableIOJankMonitoringForProcess

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call.h, строка 131 · prototype

```
void BASE_EXPORT base::EnableIOJankMonitoringForProcess(IOJankReportingCallback reporting_callback,OnlyObservedThreadsForTest only_observed_threads=OnlyObservedThreadsForTest (false))
```

Комментарий исходника

```
Enables IO jank monitoring and reporting for this process. Should be called
at most once per process and only if
base::TimeTicks::IsConsistentAcrossProcesses() (the algorithm is unsafe
otherwise). |reporting_callback| will be invoked each time a monitoring
window completes, see internal::~IOJankMonitoringWindow() for details
(must be thread-safe). |only_observed_threads| can be set to true to have
the IOJank implementation ignore ScopedBlockingCalls on threads without a
BlockingObserver in tests that need to deterministically observe
ScopedBlockingCall side-effects.
```

<a id="sym-1998847"></a>

## base::EnableIOJankMonitoringForProcess

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 26 · prototype

```
void BASE_EXPORT base::EnableIOJankMonitoringForProcess(IOJankReportingCallback,OnlyObservedThreadsForTest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998848"></a>

## base::internal::BlockingObserver::~BlockingObserver

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 37 · prototype

```
base::internal::BlockingObserver::~BlockingObserver()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1998849"></a>

## base::internal::BlockingObserver::BlockingStarted

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 41 · prototype

```
void base::internal::BlockingObserver::BlockingStarted(BlockingType blocking_type)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1998850"></a>

## base::internal::BlockingObserver::BlockingTypeUpgraded

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 46 · prototype

```
void base::internal::BlockingObserver::BlockingTypeUpgraded()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1998851"></a>

## base::internal::BlockingObserver::BlockingEnded

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 50 · prototype

```
void base::internal::BlockingObserver::BlockingEnded()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1998852"></a>

## base::internal::SetBlockingObserverForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 55 · prototype

```
BASE_EXPORT void base::internal::SetBlockingObserverForCurrentThread(BlockingObserver * blocking_observer)
```

Комментарий исходника

```
Registers |blocking_observer| on the current thread. It is invalid to call
this on a thread where there is an active ScopedBlockingCall.
```

<a id="sym-1998853"></a>

## base::internal::ClearBlockingObserverForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 58 · prototype

```
BASE_EXPORT void base::internal::ClearBlockingObserverForCurrentThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998854"></a>

## base::internal::IOJankMonitoringWindow::IOJankMonitoringWindow

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 67 · prototype

```
base::internal::IOJankMonitoringWindow::IOJankMonitoringWindow(TimeTicks start_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998855"></a>

## base::internal::IOJankMonitoringWindow::IOJankMonitoringWindow

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 69 · prototype

```
base::internal::IOJankMonitoringWindow::IOJankMonitoringWindow(const IOJankMonitoringWindow &)
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998856"></a>

## base::internal::IOJankMonitoringWindow::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 70 · prototype

```
IOJankMonitoringWindow & base::internal::IOJankMonitoringWindow::operator =(const IOJankMonitoringWindow &)
```

Явное объявление · строки 70–70

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998857"></a>

## base::internal::IOJankMonitoringWindow::CancelMonitoringForTesting

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 73 · prototype

```
void base::internal::IOJankMonitoringWindow::CancelMonitoringForTesting()
```

Комментарий исходника

```
Cancels monitoring and clears this class' static state.
```

<a id="sym-1998858"></a>

## base::internal::IOJankMonitoringWindow::ScopedMonitoredCall::ScopedMonitoredCall

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 80 · prototype

```
base::internal::IOJankMonitoringWindow::ScopedMonitoredCall::ScopedMonitoredCall()
```

Комментарий исходника

```
Stores a ref to the current IOJankMonitoringWindow if monitoring is
active, keeping it alive at least until the monitored call completes or
Cancel() is invoked.
```

<a id="sym-1998859"></a>

## base::internal::IOJankMonitoringWindow::ScopedMonitoredCall::~ScopedMonitoredCall

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 83 · prototype

```
base::internal::IOJankMonitoringWindow::ScopedMonitoredCall::~ScopedMonitoredCall()
```

Комментарий исходника

```
Reports to |assigned_jank_window_| if it's non-null.
```

<a id="sym-1998860"></a>

## base::internal::IOJankMonitoringWindow::ScopedMonitoredCall::ScopedMonitoredCall

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 85 · prototype

```
base::internal::IOJankMonitoringWindow::ScopedMonitoredCall::ScopedMonitoredCall(const ScopedMonitoredCall &)
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998861"></a>

## base::internal::IOJankMonitoringWindow::ScopedMonitoredCall::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 86 · prototype

```
ScopedMonitoredCall & base::internal::IOJankMonitoringWindow::ScopedMonitoredCall::operator =(const ScopedMonitoredCall &)
```

Явное объявление · строки 86–86

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998862"></a>

## base::internal::IOJankMonitoringWindow::ScopedMonitoredCall::Cancel

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 89 · prototype

```
void base::internal::IOJankMonitoringWindow::ScopedMonitoredCall::Cancel()
```

Комментарий исходника

```
Cancels monitoring of this call.
```

<a id="sym-1998863"></a>

## base::internal::IOJankMonitoringWindow::MonitorNextJankWindowIfNecessary

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 127 · prototype

```
scoped_refptr<IOJankMonitoringWindow> base::internal::IOJankMonitoringWindow::MonitorNextJankWindowIfNecessary(TimeTicks recent_now)
```

Комментарий исходника

```
No-op if reporting_callback_storage() is null (i.e. unless
EnableIOJankMonitoringForProcess() was called).
When reporting_callback_storage() is non-null : Ensures that there's an
active IOJankMonitoringWindow for Now(), connects it via |next_| to the
previous IOJankMonitoringWindow to let ScopedMonitoredCalls that span
multiple windows report to each window they cover. In the event that Now()
is farther ahead than expected (> 10s), the previous window is |canceled_|
as it was likely interrupted by a system sleep and a new
IOJankMonitoringWindow chain is started from Now(). In all cases, returns a
live reference to the current (old or new) IOJankMonitoringWindow as a
helper so callers that need it don't need to re-acquire
current_jank_window_lock() after calling this.
|recent_now| is a recent sampling of TimeTicks::Now(), avoids
double-sampling Now() from most callers.
```

<a id="sym-1998864"></a>

## base::internal::IOJankMonitoringWindow::~IOJankMonitoringWindow

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 135 · prototype

```
base::internal::IOJankMonitoringWindow::~IOJankMonitoringWindow()
```

Комментарий исходника

```
An IOJankMonitoringWindow is destroyed when all refs to it are gone, i.e.:
1) The window it covers has elapsed and MonitorNextJankWindowIfNecessary()
has replaced it.
2) All pending ScopedMonitoredCall's in their range have completed
(including the ones that transitively have it in their |next_| chain).
```

<a id="sym-1998865"></a>

## base::internal::IOJankMonitoringWindow::OnBlockingCallCompleted

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 138 · prototype

```
void base::internal::IOJankMonitoringWindow::OnBlockingCallCompleted(TimeTicks call_start,TimeTicks call_end)
```

Комментарий исходника

```
Called from ~ScopedMonitoredCall().
```

<a id="sym-1998866"></a>

## base::internal::IOJankMonitoringWindow::AddJank

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 144 · prototype

```
void base::internal::IOJankMonitoringWindow::AddJank(int local_jank_start_index,int num_janky_intervals)
```

Комментарий исходника

```
Helper for OnBlockingCallCompleted(). Records |num_janky_intervals|
starting at |local_jank_start_index|. Having this logic separately helps
sane management of |intervals_lock_| when recursive calls through |next_|
pointers are necessary.
```

<a id="sym-1998867"></a>

## base::internal::IOJankMonitoringWindow::current_jank_window_lock

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 146 · prototype

```
Lock & base::internal::IOJankMonitoringWindow::current_jank_window_lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998868"></a>

## base::internal::IOJankMonitoringWindow::current_jank_window_storage

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 147 · prototype

```
scoped_refptr<IOJankMonitoringWindow> & base::internal::IOJankMonitoringWindow::current_jank_window_storage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998869"></a>

## base::internal::IOJankMonitoringWindow::reporting_callback_storage

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 152 · prototype

```
IOJankReportingCallback & base::internal::IOJankMonitoringWindow::reporting_callback_storage()
```

Комментарий исходника

```
Storage for callback used to report monitoring results.
NullCallback if monitoring was not enabled for this process.
```

<a id="sym-1998870"></a>

## base::internal::IOJankMonitoringWindow::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 156 · prototype

```
size_t intervals_jank_count_[kNumIntervals] base::internal::IOJankMonitoringWindow::GUARDED_BY(intervals_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1998871"></a>

## base::internal::UncheckedScopedBlockingCall::UncheckedScopedBlockingCall

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 179 · prototype

```
base::internal::UncheckedScopedBlockingCall::UncheckedScopedBlockingCall(const Location & from_here,BlockingType blocking_type,BlockingCallType blocking_call_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998872"></a>

## base::internal::UncheckedScopedBlockingCall::UncheckedScopedBlockingCall

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 183 · prototype

```
base::internal::UncheckedScopedBlockingCall::UncheckedScopedBlockingCall(const UncheckedScopedBlockingCall &)
```

Явное объявление · строки 183–183

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998873"></a>

## base::internal::UncheckedScopedBlockingCall::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 184 · prototype

```
UncheckedScopedBlockingCall & base::internal::UncheckedScopedBlockingCall::operator =(const UncheckedScopedBlockingCall &)
```

Явное объявление · строки 184–184

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998874"></a>

## base::internal::UncheckedScopedBlockingCall::~UncheckedScopedBlockingCall

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_blocking_call_internal.h, строка 187 · prototype

```
base::internal::UncheckedScopedBlockingCall::~UncheckedScopedBlockingCall()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998875"></a>

## base::ScopedBoostPriority::ScopedBoostPriority

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_thread_priority.h, строка 70 · prototype

```
base::ScopedBoostPriority::ScopedBoostPriority(ThreadType target_thread_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998876"></a>

## base::ScopedBoostPriority::~ScopedBoostPriority

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_thread_priority.h, строка 71 · prototype

```
base::ScopedBoostPriority::~ScopedBoostPriority()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998877"></a>

## base::ScopedBoostPriority::ScopedBoostPriority

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_thread_priority.h, строка 73 · prototype

```
base::ScopedBoostPriority::ScopedBoostPriority(const ScopedBoostPriority &)
```

Явное объявление · строки 73–73

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998878"></a>

## base::ScopedBoostPriority::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_thread_priority.h, строка 74 · prototype

```
ScopedBoostPriority & base::ScopedBoostPriority::operator =(const ScopedBoostPriority &)
```

Явное объявление · строки 74–74

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998879"></a>

## base::internal::ScopedMayLoadLibraryAtBackgroundPriority::ScopedMayLoadLibraryAtBackgroundPriority

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_thread_priority.h, строка 86 · prototype

```
base::internal::ScopedMayLoadLibraryAtBackgroundPriority::ScopedMayLoadLibraryAtBackgroundPriority(const Location & from_here,std::atomic_bool * already_loaded)
```

Комментарий исходника

```
Boosts thread priority to NORMAL within its scope if |already_loaded| is
nullptr or set to false.
```

<a id="sym-1998880"></a>

## base::internal::ScopedMayLoadLibraryAtBackgroundPriority::ScopedMayLoadLibraryAtBackgroundPriority

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_thread_priority.h, строка 90 · prototype

```
base::internal::ScopedMayLoadLibraryAtBackgroundPriority::ScopedMayLoadLibraryAtBackgroundPriority(const ScopedMayLoadLibraryAtBackgroundPriority &)
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998881"></a>

## base::internal::ScopedMayLoadLibraryAtBackgroundPriority::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_thread_priority.h, строка 92 · prototype

```
ScopedMayLoadLibraryAtBackgroundPriority & base::internal::ScopedMayLoadLibraryAtBackgroundPriority::operator =(const ScopedMayLoadLibraryAtBackgroundPriority &)
```

Явное объявление · строки 92–92

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998882"></a>

## base::internal::ScopedMayLoadLibraryAtBackgroundPriority::~ScopedMayLoadLibraryAtBackgroundPriority

Source/ThirdParty/WebRTC/5414/Include/base/threading/scoped_thread_priority.h, строка 95 · prototype

```
base::internal::ScopedMayLoadLibraryAtBackgroundPriority::~ScopedMayLoadLibraryAtBackgroundPriority()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998883"></a>

## base::internal::DefaultCrossThreadBindTraits::BindOnce

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 37 · function

```
auto base::internal::DefaultCrossThreadBindTraits::BindOnce(Functor && functor,Args &&...args)
```

AST · строки 37–40

```
38 Возвращает base::BindOnce(std::forward<Functor>(functor), std::forward<Args>(args)...)
```

<a id="sym-1998884"></a>

## base::internal::DefaultCrossThreadBindTraits::Unretained

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 43 · function

```
auto base::internal::DefaultCrossThreadBindTraits::Unretained(T ptr)
```

Возвращает результат base::Unretained с аргументами ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–45

```
44 Возвращает base::Unretained(ptr)
```

<a id="sym-1998885"></a>

## base::internal::DefaultCrossThreadBindTraits::PostTask

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 48 · function

```
bool base::internal::DefaultCrossThreadBindTraits::PostTask(SequencedTaskRunner & task_runner,const Location & location,CrossThreadTask<Signature> && task)
```

AST · строки 48–52

```
51 Возвращает task_runner.PostTask(location, std::move(task))
```

<a id="sym-1998886"></a>

## base::internal::DefaultCrossThreadBindTraits::PostTaskAndReply

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 54 · function

```
bool base::internal::DefaultCrossThreadBindTraits::PostTaskAndReply(SequencedTaskRunner & task_runner,const Location & location,OnceClosure && task,OnceClosure && reply)
```

AST · строки 54–60

```
58 Возвращает task_runner.PostTaskAndReply(location, std::move(task), std::move(reply))
```

<a id="sym-1998887"></a>

## base::internal::DefaultCrossThreadBindTraits::PostTaskAndReplyWithResult

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 63 · function

```
bool base::internal::DefaultCrossThreadBindTraits::PostTaskAndReplyWithResult(SequencedTaskRunner & task_runner,const Location & location,OnceCallback<TaskReturnType ()> && task,OnceCallback<void (ReplyArgType)> && reply)
```

AST · строки 63–70

```
68 Возвращает task_runner.PostTaskAndReplyWithResult(location, std::move(task), std::move(reply))
```

<a id="sym-1998888"></a>

## base::SequenceBound::SequenceBound

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 149 · prototype

```
base::SequenceBound::SequenceBound()
```

Явное объявление · строки 149–149

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1998889"></a>

## base::SequenceBound::SequenceBound

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 158 · function

```
base::SequenceBound::SequenceBound(scoped_refptr<SequencedTaskRunner> task_runner,Args &&...args)
```

AST · строки 158–162

```
160 Инициализирует — : impl_task_runner_(std::move(task_runner))
161 Вызывает AsyncConstruct(std::forward<Args>(args)...)
```

<a id="sym-1998890"></a>

## base::SequenceBound::~SequenceBound

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 165 · function

```
base::SequenceBound::~SequenceBound()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 165–165

```
165 Вызывает Reset()
```

<a id="sym-1998891"></a>

## base::SequenceBound::SequenceBound

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 169 · prototype

```
base::SequenceBound::SequenceBound(const SequenceBound &)
```

Явное объявление · строки 169–169

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998892"></a>

## base::SequenceBound::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 170 · prototype

```
SequenceBound & base::SequenceBound::operator =(const SequenceBound &)
```

Явное объявление · строки 170–170

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998893"></a>

## base::SequenceBound::SequenceBound

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 173 · function

```
base::SequenceBound::SequenceBound(SequenceBound && other)
```

Передаёт управление MoveRecordFrom с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 173–173

```
173 Вызывает MoveRecordFrom(other)
```

<a id="sym-1998894"></a>

## base::SequenceBound::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 175 · function

```
SequenceBound & base::SequenceBound::operator =(SequenceBound && other)
```

Границы Ctags · строки 175–179

```
176 Вызывает Reset()
177 Вызывает MoveRecordFrom(other)
178 Возвращает *this
```

<a id="sym-1998895"></a>

## base::SequenceBound::SequenceBound

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 185 · function

```
base::SequenceBound::SequenceBound(SequenceBound<From,CrossThreadBindTraits> && other)
```

Передаёт управление MoveRecordFrom с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 185–187

```
186 Вызывает MoveRecordFrom(other)
```

<a id="sym-1998896"></a>

## base::SequenceBound::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 190 · function

```
SequenceBound & base::SequenceBound::operator =(SequenceBound<From,CrossThreadBindTraits> && other)
```

Границы Ctags · строки 190–194

```
191 Вызывает Reset()
192 Вызывает MoveRecordFrom(other)
193 Возвращает *this
```

<a id="sym-1998897"></a>

## base::SequenceBound::emplace

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 204 · function

```
SequenceBound & base::SequenceBound::emplace(scoped_refptr<SequencedTaskRunner> task_runner,Args &&...args)
```

Границы Ctags · строки 204–210

```
206 Вызывает Reset()
207 Записывает в impl_task_runner_ значение std::move(task_runner)
208 Вызывает AsyncConstruct(std::forward<Args>(args)...)
209 Возвращает *this
```

<a id="sym-1998898"></a>

## base::SequenceBound::AsyncCall

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 252 · function

```
auto base::SequenceBound::AsyncCall(R (C::* method)(Args...),const Location & location=Location::Current ()) const
```

AST с фрагментами · строки 252–256

```
254 Возвращает AsyncCallBuilder<R (C::*)(Args...), R, std::tuple<Args...>>( this, &location, method)
```

<a id="sym-1998899"></a>

## base::SequenceBound::AsyncCall

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 262 · function

```
auto base::SequenceBound::AsyncCall(R (C::* method)(Args...)const,const Location & location=Location::Current ()) const
```

AST с фрагментами · строки 262–266

```
264 Возвращает AsyncCallBuilder<R (C::*)(Args...) const, R, std::tuple<Args...>>( this, &location, method)
```

<a id="sym-1998900"></a>

## base::SequenceBound::AsyncCall

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 272 · function

```
auto base::SequenceBound::AsyncCall(internal::IgnoreResultHelper<R (C::*)(Args...)const> method,const Location & location=Location::Current ()) const
```

AST с фрагментами · строки 272–277

```
274 Возвращает AsyncCallBuilder< internal::IgnoreResultHelper<R (C::*)(Args...) const>, void, std::tuple<Args...>>(this, &location, method)
```

<a id="sym-1998901"></a>

## base::SequenceBound::AsyncCall

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 283 · function

```
auto base::SequenceBound::AsyncCall(internal::IgnoreResultHelper<R (C::*)(Args...)> method,const Location & location=Location::Current ()) const
```

AST с фрагментами · строки 283–287

```
285 Возвращает AsyncCallBuilder<internal::IgnoreResultHelper<R (C::*)(Args...)>, void, std::tuple<Args...>>(this, &location, method)
```

<a id="sym-1998902"></a>

## base::SequenceBound::PostTaskWithThisObject

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 297 · function

```
void base::SequenceBound::PostTaskWithThisObject(ConstPostTaskCallback callback,const Location & location=Location::Current ()) const
```

AST · строки 297–308

```
300 Вызывает DCHECK(!is_null())
305 Вызывает CrossThreadBindTraits::PostTask( *impl_task_runner_, location, CrossThreadBindTraits::BindOnce(std::move(callback), std::cref(*t_)))
```

<a id="sym-1998903"></a>

## base::SequenceBound::PostTaskWithThisObject

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 313 · function

```
void base::SequenceBound::PostTaskWithThisObject(PostTaskCallback callback,const Location & location=Location::Current ()) const
```

AST · строки 313–321

```
316 Вызывает DCHECK(!is_null())
317 Вызывает CrossThreadBindTraits::PostTask( *impl_task_runner_, location, CrossThreadBindTraits::BindOnce(std::move(callback), CrossThreadBindTraits::Unretained(t_)))
```

<a id="sym-1998904"></a>

## base::SequenceBound::FlushPostedTasksForTesting

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 323 · function

```
void base::SequenceBound::FlushPostedTasksForTesting() const
```

AST · строки 323–329

```
324 Вызывает DCHECK(!is_null())
325 Объявляет — RunLoop run_loop;
326 Вызывает CrossThreadBindTraits::PostTask(*impl_task_runner_, FROM_HERE, OnceClosure(run_loop.QuitClosure()))
328 Вызывает run_loop.Run()
```

<a id="sym-1998905"></a>

## base::SequenceBound::Reset

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 336 · function

```
void base::SequenceBound::Reset()
```

AST · строки 336–349

```
337 Если (is_null())
338   Завершает вызов без значения
340 Вызывает CrossThreadBindTraits::PostTask( *impl_task_runner_, FROM_HERE, CrossThreadBindTraits::BindOnce( &DeleteOwnerRecord, CrossThreadBindTraits::Unretained(t_), CrossThreadBindTraits::Unretained(storage_)))
346 Записывает в impl_task_runner_ значение nullptr
347 Записывает в t_ значение nullptr
348 Записывает в storage_ значение nullptr
```

<a id="sym-1998906"></a>

## base::SequenceBound::SynchronouslyResetForTest

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 354 · function

```
void base::SequenceBound::SynchronouslyResetForTest()
```

AST · строки 354–370

```
355 Если (is_null())
356   Завершает вызов без значения
358 Объявляет — RunLoop run_loop;
359 Вызывает CrossThreadBindTraits::PostTask( *impl_task_runner_, FROM_HERE, CrossThreadBindTraits::BindOnce( [](T* t, void* storage) { DeleteOwnerRecord(t, storage); }, t_, storage_) .Then(run_loop.QuitClosure()))
365 Вызывает run_loop.Run()
367 Записывает в impl_task_runner_ значение nullptr
368 Записывает в t_ значение nullptr
369 Записывает в storage_ значение nullptr
```

<a id="sym-1998907"></a>

## base::SequenceBound::SynchronouslyResetForTest::__anone3fab0ba0102

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 362 · function

```
base::SequenceBound::SynchronouslyResetForTest::__anone3fab0ba0102(T* t, void* storage)
```

Лямбда AST · строки 362–362

```
362 Захват лямбды — []
362 Вызывает DeleteOwnerRecord(t, storage)
```

<a id="sym-1998908"></a>

## base::SequenceBound::is_null

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 384 · function

```
bool base::SequenceBound::is_null() const
```

Возвращает результат применения оператора ! к t_.

AST · строки 384–384

```
384 Возвращает !t_
```

<a id="sym-1998909"></a>

## base::SequenceBound::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 387 · function

```
base::SequenceBound::operator bool() const
```

Границы Ctags · строки 387–387

```
387 Возвращает !is_null()
```

<a id="sym-1998910"></a>

## base::SequenceBound::AsyncConstruct

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 412 · function

```
NO_SANITIZE ("cfi-unrelated-cast")void base::SequenceBound::AsyncConstruct(Args &&...args)
```

AST · строки 412–426

```
413 Вызывает DCHECK(!t_)
416 Записывает в storage_ значение AlignedAlloc( sizeof(T), sizeof(void*) > alignof(T) ? sizeof(void*) : alignof(T))
418 Записывает в t_ значение reinterpret_cast<T*>(storage_)
421 Вызывает CrossThreadBindTraits::PostTask( *impl_task_runner_, FROM_HERE, CrossThreadBindTraits::BindOnce(&ConstructOwnerRecord<Args...>, CrossThreadBindTraits::Unretained(t_), std::forward<Args>(args)...))
```

<a id="sym-1998911"></a>

## base::SequenceBound::AsyncCallBuilderBase::AsyncCallBuilderBase

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 461 · function

```
base::SequenceBound::AsyncCallBuilderBase::AsyncCallBuilderBase(const SequenceBound * sequence_bound,const Location * location,MethodRef method)
```

AST · строки 461–470

```
464 Инициализирует — : sequence_bound_(sequence_bound), location_(location), method_(method)
468 Вызывает DCHECK(sequence_bound_)
469 Вызывает DCHECK(sequence_bound_->t_)
```

<a id="sym-1998912"></a>

## base::SequenceBound::AsyncCallBuilderBase::AsyncCallBuilderBase

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 472 · prototype

```
base::SequenceBound::AsyncCallBuilderBase::AsyncCallBuilderBase(AsyncCallBuilderBase &&)
```

Явное объявление · строки 472–472

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1998913"></a>

## base::SequenceBound::AsyncCallBuilderBase::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 473 · prototype

```
AsyncCallBuilderBase & base::SequenceBound::AsyncCallBuilderBase::operator =(AsyncCallBuilderBase &&)
```

Явное объявление · строки 473–473

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1998914"></a>

## base::SequenceBound::AsyncCallBuilderImpl::~AsyncCallBuilderImpl

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 586 · function

```
base::SequenceBound::AsyncCallBuilderImpl::~AsyncCallBuilderImpl()
```

Передаёт управление CHECK с аргументами !this->sequence_bound_. Сам вызов записан как отдельная инструкция.

AST · строки 586–590

```
589 Вызывает CHECK(!this->sequence_bound_)
```

<a id="sym-1998915"></a>

## base::SequenceBound::AsyncCallBuilderImpl::WithArgs

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 593 · function

```
auto base::SequenceBound::AsyncCallBuilderImpl::WithArgs(BoundArgs &&...bound_args)
```

AST · строки 593–602

```
594 Объявляет — const SequenceBound* const sequence_bound = std::exchange(this->sequence_bound_, nullptr);
596 Возвращает AsyncCallWithBoundArgsBuilder<ReturnType>( sequence_bound, this->location_, CrossThreadBindTraits::BindOnce( this->method_, CrossThreadBindTraits::Unretained(sequence_bound->t_), std::forward<BoundArgs>(bound_args)...))
```

<a id="sym-1998916"></a>

## base::SequenceBound::AsyncCallBuilderImpl::AsyncCallBuilderImpl

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 607 · prototype

```
base::SequenceBound::AsyncCallBuilderImpl::AsyncCallBuilderImpl(AsyncCallBuilderImpl &&)
```

Явное объявление · строки 607–607

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1998917"></a>

## base::SequenceBound::AsyncCallBuilderImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 608 · prototype

```
AsyncCallBuilderImpl & base::SequenceBound::AsyncCallBuilderImpl::operator =(AsyncCallBuilderImpl &&)
```

Явное объявление · строки 608–608

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1998918"></a>

## base::SequenceBound::AsyncCallWithBoundArgsBuilderBase::AsyncCallWithBoundArgsBuilderBase

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 626 · function

```
base::SequenceBound::AsyncCallWithBoundArgsBuilderBase::AsyncCallWithBoundArgsBuilderBase(const SequenceBound * sequence_bound,const Location * location,CrossThreadTask<ReturnType ()> callback)
```

AST · строки 626–634

```
629 Инициализирует — : sequence_bound_(sequence_bound), location_(location), callback_(std::move(callback))
632 Вызывает DCHECK(sequence_bound_)
633 Вызывает DCHECK(sequence_bound_->t_)
```

<a id="sym-1998919"></a>

## base::SequenceBound::AsyncCallWithBoundArgsBuilderBase::AsyncCallWithBoundArgsBuilderBase

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 640 · prototype

```
base::SequenceBound::AsyncCallWithBoundArgsBuilderBase::AsyncCallWithBoundArgsBuilderBase(AsyncCallWithBoundArgsBuilderBase &&)
```

Явное объявление · строки 640–640

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1998920"></a>

## base::SequenceBound::AsyncCallWithBoundArgsBuilderBase::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 642 · prototype

```
AsyncCallWithBoundArgsBuilderBase & base::SequenceBound::AsyncCallWithBoundArgsBuilderBase::operator =(AsyncCallWithBoundArgsBuilderBase &&)
```

Явное объявление · строки 642–642

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1998921"></a>

## base::SequenceBound::AsyncCallWithBoundArgsBuilderDefault::~AsyncCallWithBoundArgsBuilderDefault

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 656 · function

```
base::SequenceBound::AsyncCallWithBoundArgsBuilderDefault::~AsyncCallWithBoundArgsBuilderDefault()
```

Передаёт управление CHECK с аргументами !this->sequence_bound_. Сам вызов записан как отдельная инструкция.

AST · строки 656–660

```
659 Вызывает CHECK(!this->sequence_bound_)
```

<a id="sym-1998922"></a>

## base::SequenceBound::AsyncCallWithBoundArgsBuilderDefault::Then

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 665 · function

```
void base::SequenceBound::AsyncCallWithBoundArgsBuilderDefault::Then(CallbackType<void (ThenArg)> then_callback)
```

AST · строки 665–670

```
666 Вызывает this->sequence_bound_->PostTaskAndThenHelper(*this->location_, std::move(this->callback_), std::move(then_callback))
669 Записывает в this->sequence_bound_ значение nullptr
```

<a id="sym-1998923"></a>

## base::SequenceBound::AsyncCallWithBoundArgsBuilderDefault::AsyncCallWithBoundArgsBuilderDefault

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 679 · prototype

```
base::SequenceBound::AsyncCallWithBoundArgsBuilderDefault::AsyncCallWithBoundArgsBuilderDefault(AsyncCallWithBoundArgsBuilderDefault &&)
```

Явное объявление · строки 679–679

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1998924"></a>

## base::SequenceBound::AsyncCallWithBoundArgsBuilderDefault::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 681 · prototype

```
AsyncCallWithBoundArgsBuilderDefault & base::SequenceBound::AsyncCallWithBoundArgsBuilderDefault::operator =(AsyncCallWithBoundArgsBuilderDefault &&)
```

Явное объявление · строки 681–681

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1998925"></a>

## base::SequenceBound::AsyncCallWithBoundArgsBuilderVoid::~AsyncCallWithBoundArgsBuilderVoid

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 693 · function

```
base::SequenceBound::AsyncCallWithBoundArgsBuilderVoid::~AsyncCallWithBoundArgsBuilderVoid()
```

AST · строки 693–699

```
694 Если (this->sequence_bound_)
695   Вызывает CrossThreadBindTraits::PostTask( *this->sequence_bound_->impl_task_runner_, *this->location_, std::move(this->callback_))
```

<a id="sym-1998926"></a>

## base::SequenceBound::AsyncCallWithBoundArgsBuilderVoid::Then

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 701 · function

```
void base::SequenceBound::AsyncCallWithBoundArgsBuilderVoid::Then(CrossThreadTask<void ()> then_callback)
```

AST · строки 701–706

```
702 Вызывает this->sequence_bound_->PostTaskAndThenHelper(*this->location_, std::move(this->callback_), std::move(then_callback))
705 Записывает в this->sequence_bound_ значение nullptr
```

<a id="sym-1998927"></a>

## base::SequenceBound::AsyncCallWithBoundArgsBuilderVoid::AsyncCallWithBoundArgsBuilderVoid

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 711 · prototype

```
base::SequenceBound::AsyncCallWithBoundArgsBuilderVoid::AsyncCallWithBoundArgsBuilderVoid(AsyncCallWithBoundArgsBuilderVoid &&)
```

Явное объявление · строки 711–711

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1998928"></a>

## base::SequenceBound::AsyncCallWithBoundArgsBuilderVoid::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 713 · prototype

```
AsyncCallWithBoundArgsBuilderVoid & base::SequenceBound::AsyncCallWithBoundArgsBuilderVoid::operator =(AsyncCallWithBoundArgsBuilderVoid &&)
```

Явное объявление · строки 713–713

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1998929"></a>

## base::SequenceBound::PostTaskAndThenHelper

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 723 · function

```
void base::SequenceBound::PostTaskAndThenHelper(const Location & location,CrossThreadTask<void ()> callback,CrossThreadTask<void ()> then_callback) const
```

AST · строки 723–729

```
726 Вызывает CrossThreadBindTraits::PostTaskAndReply(*impl_task_runner_, location, std::move(callback), std::move(then_callback))
```

<a id="sym-1998930"></a>

## base::SequenceBound::PostTaskAndThenHelper

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 736 · function

```
void base::SequenceBound::PostTaskAndThenHelper(const Location & location,CrossThreadTask<ReturnType ()> callback,CallbackType<void (ThenArg)> then_callback) const
```

AST · строки 736–744

```
739 Объявляет — CrossThreadTask<void(ThenArg)>&& once_then_callback = std::move(then_callback);
741 Вызывает CrossThreadBindTraits::PostTaskAndReplyWithResult( *impl_task_runner_, location, std::move(callback), std::move(once_then_callback))
```

<a id="sym-1998931"></a>

## base::SequenceBound::MoveRecordFrom

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 754 · function

```
void NO_SANITIZE ("cfi-unrelated-cast") base::SequenceBound::MoveRecordFrom(From && other)
```

AST · строки 754–764

```
757 Записывает в impl_task_runner_ значение std::move(other.impl_task_runner_)
762 Записывает в t_ значение std::exchange(other.t_, nullptr)
763 Записывает в storage_ значение std::exchange(other.storage_, nullptr)
```

<a id="sym-1998932"></a>

## base::SequenceBound::ConstructOwnerRecord

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 780 · function

```
void base::SequenceBound::ConstructOwnerRecord(T * t,std::decay_t<Args> &&...args)
```

AST · строки 780–782

```
781 Операция — new (t) T(std::move(args)...)
```

<a id="sym-1998933"></a>

## base::SequenceBound::DeleteOwnerRecord

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_bound.h, строка 784 · function

```
void base::SequenceBound::DeleteOwnerRecord(T * t,void * storage)
```

AST · строки 784–787

```
785 Вызывает t->~T()
786 Вызывает AlignedFree(storage)
```

<a id="sym-1998934"></a>

## base::internal::SequenceLocalStorageMap::SequenceLocalStorageMap

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_map.h, строка 26 · prototype

```
base::internal::SequenceLocalStorageMap::SequenceLocalStorageMap()
```

Вхождение вызова · строки 26–26

```
26 В теле другой функции вызывается SequenceLocalStorageMap(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1998935"></a>

## base::internal::SequenceLocalStorageMap::SequenceLocalStorageMap

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_map.h, строка 28 · prototype

```
base::internal::SequenceLocalStorageMap::SequenceLocalStorageMap(const SequenceLocalStorageMap &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998936"></a>

## base::internal::SequenceLocalStorageMap::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_map.h, строка 29 · prototype

```
SequenceLocalStorageMap & base::internal::SequenceLocalStorageMap::operator =(const SequenceLocalStorageMap &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998937"></a>

## base::internal::SequenceLocalStorageMap::~SequenceLocalStorageMap

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_map.h, строка 31 · prototype

```
base::internal::SequenceLocalStorageMap::~SequenceLocalStorageMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998938"></a>

## base::internal::SequenceLocalStorageMap::GetForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_map.h, строка 36 · prototype

```
SequenceLocalStorageMap & base::internal::SequenceLocalStorageMap::GetForCurrentThread()
```

Комментарий исходника

```
Returns the SequenceLocalStorage bound to the current thread. It is invalid
to call this outside the scope of a
ScopedSetSequenceLocalStorageForCurrentThread.
```

<a id="sym-1998939"></a>

## base::internal::SequenceLocalStorageMap::IsSetForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_map.h, строка 41 · prototype

```
bool base::internal::SequenceLocalStorageMap::IsSetForCurrentThread()
```

Комментарий исходника

```
Indicates whether the current thread has a SequenceLocalStorageMap
available and thus whether it can safely call GetForCurrentThread and
dereference SequenceLocalStorageSlots.
```

<a id="sym-1998940"></a>

## base::internal::SequenceLocalStorageMap::ValueDestructorPair::ValueDestructorPair

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_map.h, строка 49 · prototype

```
base::internal::SequenceLocalStorageMap::ValueDestructorPair::ValueDestructorPair(void * value,DestructorFunc * destructor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998941"></a>

## base::internal::SequenceLocalStorageMap::ValueDestructorPair::ValueDestructorPair

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_map.h, строка 51 · prototype

```
base::internal::SequenceLocalStorageMap::ValueDestructorPair::ValueDestructorPair(const ValueDestructorPair &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998942"></a>

## base::internal::SequenceLocalStorageMap::ValueDestructorPair::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_map.h, строка 52 · prototype

```
ValueDestructorPair & base::internal::SequenceLocalStorageMap::ValueDestructorPair::operator =(const ValueDestructorPair &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998943"></a>

## base::internal::SequenceLocalStorageMap::ValueDestructorPair::~ValueDestructorPair

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_map.h, строка 54 · prototype

```
base::internal::SequenceLocalStorageMap::ValueDestructorPair::~ValueDestructorPair()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998944"></a>

## base::internal::SequenceLocalStorageMap::ValueDestructorPair::ValueDestructorPair

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_map.h, строка 56 · prototype

```
base::internal::SequenceLocalStorageMap::ValueDestructorPair::ValueDestructorPair(ValueDestructorPair && value_destructor_pair)
```

Вхождение вызова · строки 56–56

```
56 В теле другой функции вызывается ValueDestructorPair(ValueDestructorPair&& value_destructor_pair). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1998945"></a>

## base::internal::SequenceLocalStorageMap::ValueDestructorPair::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_map.h, строка 58 · prototype

```
ValueDestructorPair & base::internal::SequenceLocalStorageMap::ValueDestructorPair::operator =(ValueDestructorPair && value_destructor_pair)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998946"></a>

## base::internal::SequenceLocalStorageMap::ValueDestructorPair::value

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_map.h, строка 60 · function

```
void * base::internal::SequenceLocalStorageMap::ValueDestructorPair::value() const
```

AST · строки 60–60

```
60 Возвращает value_
```

<a id="sym-1998947"></a>

## base::internal::SequenceLocalStorageMap::Get

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_map.h, строка 70 · prototype

```
void * base::internal::SequenceLocalStorageMap::Get(int slot_id)
```

Комментарий исходника

```
Returns the value stored in |slot_id| or nullptr if no value was stored.
```

<a id="sym-1998948"></a>

## base::internal::SequenceLocalStorageMap::Set

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_map.h, строка 74 · prototype

```
void base::internal::SequenceLocalStorageMap::Set(int slot_id,ValueDestructorPair value_destructor_pair)
```

Комментарий исходника

```
Stores |value_destructor_pair| in |slot_id|. Overwrites and destroys any
previously stored value.
```

<a id="sym-1998949"></a>

## base::internal::ScopedSetSequenceLocalStorageMapForCurrentThread::ScopedSetSequenceLocalStorageMapForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_map.h, строка 90 · prototype

```
base::internal::ScopedSetSequenceLocalStorageMapForCurrentThread::ScopedSetSequenceLocalStorageMapForCurrentThread(SequenceLocalStorageMap * sequence_local_storage)
```

Вхождение вызова · строки 90–91

```
90 В теле другой функции вызывается ScopedSetSequenceLocalStorageMapForCurrentThread( SequenceLocalStorageMap* sequence_local_storage). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1998950"></a>

## base::internal::ScopedSetSequenceLocalStorageMapForCurrentThread::ScopedSetSequenceLocalStorageMapForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_map.h, строка 93 · prototype

```
base::internal::ScopedSetSequenceLocalStorageMapForCurrentThread::ScopedSetSequenceLocalStorageMapForCurrentThread(const ScopedSetSequenceLocalStorageMapForCurrentThread &)
```

Явное объявление · строки 93–93

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998951"></a>

## base::internal::ScopedSetSequenceLocalStorageMapForCurrentThread::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_map.h, строка 95 · prototype

```
ScopedSetSequenceLocalStorageMapForCurrentThread & base::internal::ScopedSetSequenceLocalStorageMapForCurrentThread::operator =(const ScopedSetSequenceLocalStorageMapForCurrentThread &)
```

Явное объявление · строки 95–95

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998952"></a>

## base::internal::ScopedSetSequenceLocalStorageMapForCurrentThread::~ScopedSetSequenceLocalStorageMapForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_map.h, строка 98 · prototype

```
base::internal::ScopedSetSequenceLocalStorageMapForCurrentThread::~ScopedSetSequenceLocalStorageMapForCurrentThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998953"></a>

## base::internal::GetNextSequenceLocalStorageSlotNumber

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_slot.h, строка 18 · prototype

```
BASE_EXPORT int base::internal::GetNextSequenceLocalStorageSlotNumber()
```

Реализация для этой записи пока не установлена.

<a id="sym-1998954"></a>

## base::SequenceLocalStorageSlot::SequenceLocalStorageSlot

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_slot.h, строка 56 · function

```
base::SequenceLocalStorageSlot::SequenceLocalStorageSlot()
```

AST · строки 56–57

```
57 Инициализирует — : slot_id_(internal::GetNextSequenceLocalStorageSlotNumber())
57 Пустое тело функции.
```

<a id="sym-1998955"></a>

## base::SequenceLocalStorageSlot::SequenceLocalStorageSlot

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_slot.h, строка 59 · prototype

```
base::SequenceLocalStorageSlot::SequenceLocalStorageSlot(const SequenceLocalStorageSlot &)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998956"></a>

## base::SequenceLocalStorageSlot::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_slot.h, строка 60 · prototype

```
SequenceLocalStorageSlot & base::SequenceLocalStorageSlot::operator =(const SequenceLocalStorageSlot &)
```

Явное объявление · строки 60–60

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998957"></a>

## base::SequenceLocalStorageSlot::~SequenceLocalStorageSlot

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_slot.h, строка 62 · prototype

```
base::SequenceLocalStorageSlot::~SequenceLocalStorageSlot()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1998958"></a>

## base::SequenceLocalStorageSlot::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_slot.h, строка 64 · function

```
base::SequenceLocalStorageSlot::operator bool() const
```

Границы Ctags · строки 64–64

```
64 Возвращает GetValuePointer() != nullptr
```

<a id="sym-1998959"></a>

## base::SequenceLocalStorageSlot::GetOrCreateValue

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_slot.h, строка 68 · function

```
T & base::SequenceLocalStorageSlot::GetOrCreateValue()
```

Границы Ctags · строки 68–73

```
69 Объявляет — T* ptr = GetValuePointer();
70 Если (!ptr)
71   Записывает в ptr значение emplace()
72 Возвращает *ptr
```

<a id="sym-1998960"></a>

## base::SequenceLocalStorageSlot::GetValuePointer

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_slot.h, строка 77 · function

```
T * base::SequenceLocalStorageSlot::GetValuePointer()
```

AST · строки 77–81

```
78 Объявляет — void* ptr = internal::SequenceLocalStorageMap::GetForCurrentThread().Get(slot_id_);
80 Возвращает static_cast<T*>(ptr)
```

<a id="sym-1998961"></a>

## base::SequenceLocalStorageSlot::GetValuePointer

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_slot.h, строка 82 · function

```
const T * base::SequenceLocalStorageSlot::GetValuePointer() const
```

AST · строки 82–84

```
83 Возвращает const_cast<SequenceLocalStorageSlot*>(this)->GetValuePointer()
```

<a id="sym-1998962"></a>

## base::SequenceLocalStorageSlot::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_slot.h, строка 86 · function

```
T * base::SequenceLocalStorageSlot::operator ->()
```

Возвращает результат GetValuePointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает GetValuePointer()
```

<a id="sym-1998963"></a>

## base::SequenceLocalStorageSlot::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_slot.h, строка 87 · function

```
const T * base::SequenceLocalStorageSlot::operator ->() const
```

Возвращает результат GetValuePointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает GetValuePointer()
```

<a id="sym-1998964"></a>

## base::SequenceLocalStorageSlot::operator *

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_slot.h, строка 89 · function

```
T & base::SequenceLocalStorageSlot::operator *()
```

Границы Ctags · строки 89–89

```
89 Возвращает *GetValuePointer()
```

<a id="sym-1998965"></a>

## base::SequenceLocalStorageSlot::operator *

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_slot.h, строка 90 · function

```
const T & base::SequenceLocalStorageSlot::operator *() const
```

Границы Ctags · строки 90–90

```
90 Возвращает *GetValuePointer()
```

<a id="sym-1998966"></a>

## base::SequenceLocalStorageSlot::reset

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_slot.h, строка 92 · function

```
void base::SequenceLocalStorageSlot::reset()
```

Передаёт управление Adopt с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 92–92

```
92 Вызывает Adopt(nullptr)
```

<a id="sym-1998967"></a>

## base::SequenceLocalStorageSlot::emplace

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_slot.h, строка 97 · function

```
T * base::SequenceLocalStorageSlot::emplace(Args &&...args)
```

AST · строки 97–101

```
98 Объявляет — T* value_ptr = new T(std::forward<Args>(args)...);
99 Вызывает Adopt(value_ptr)
100 Возвращает value_ptr
```

<a id="sym-1998968"></a>

## base::SequenceLocalStorageSlot::Adopt

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_slot.h, строка 105 · function

```
void base::SequenceLocalStorageSlot::Adopt(T * value_ptr)
```

AST · строки 105–121

```
113 Объявляет — internal::SequenceLocalStorageMap::ValueDestructorPair::DestructorFunc* destructor = [](void* ptr) { Deleter()(static_cast<T*>(ptr)); };
116 Объявляет — internal::SequenceLocalStorageMap::ValueDestructorPair value_destructor_pair(value_ptr, destructor);
119 Вызывает internal::SequenceLocalStorageMap::GetForCurrentThread().Set( slot_id_, std::move(value_destructor_pair))
```

<a id="sym-1998969"></a>

## base::SequenceLocalStorageSlot::Adopt::__anon086c11a20102

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequence_local_storage_slot.h, строка 114 · function

```
base::SequenceLocalStorageSlot::Adopt::__anon086c11a20102(void* ptr)
```

Лямбда AST · строки 114–114

```
114 Захват лямбды — []
114 Вызывает Deleter()(static_cast<T*>(ptr))
```

<a id="sym-1998970"></a>

## base::SequencedTaskRunnerHandle::Get

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequenced_task_runner_handle.h, строка 23 · prototype

```
const scoped_refptr<SequencedTaskRunner> & base::SequencedTaskRunnerHandle::Get()
```

Комментарий исходника

```
DEPRECATED: Use SequencedTaskRunner::GetCurrentDefault() instead.
Returns a SequencedTaskRunner which guarantees that posted tasks will only
run after the current task is finished and will satisfy a SequenceChecker.
It should only be called if IsSet() returns true (see the comment there for
the requirements).
```

<a id="sym-1998971"></a>

## base::SequencedTaskRunnerHandle::IsSet

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequenced_task_runner_handle.h, строка 31 · prototype

```
bool base::SequencedTaskRunnerHandle::IsSet()
```

Комментарий исходника

```
DEPRECATED: Use SequencedTaskRunner::HasCurrentDefault() instead.
Returns true if one of the following conditions is fulfilled:
a) A SequencedTaskRunner has been assigned to the current thread by
instantiating a SequencedTaskRunnerHandle.
b) The current thread has a ThreadTaskRunnerHandle (which includes any
thread that has a MessageLoop associated with it).
```

<a id="sym-1998972"></a>

## base::SequencedTaskRunnerHandle::SequencedTaskRunnerHandle

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequenced_task_runner_handle.h, строка 33 · function

```
base::SequencedTaskRunnerHandle::SequencedTaskRunnerHandle(scoped_refptr<SequencedTaskRunner> task_runner)
```

AST · строки 33–35

```
35 Инициализирует — : contained_current_default_(std::move(task_runner))
35 Пустое тело функции.
```

<a id="sym-1998973"></a>

## base::SequencedTaskRunnerHandle::SequencedTaskRunnerHandle

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequenced_task_runner_handle.h, строка 37 · prototype

```
base::SequencedTaskRunnerHandle::SequencedTaskRunnerHandle(const SequencedTaskRunnerHandle &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998974"></a>

## base::SequencedTaskRunnerHandle::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequenced_task_runner_handle.h, строка 38 · prototype

```
SequencedTaskRunnerHandle & base::SequencedTaskRunnerHandle::operator =(const SequencedTaskRunnerHandle &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998975"></a>

## base::SequencedTaskRunnerHandle::~SequencedTaskRunnerHandle

Source/ThirdParty/WebRTC/5414/Include/base/threading/sequenced_task_runner_handle.h, строка 41 · prototype

```
base::SequencedTaskRunnerHandle::~SequencedTaskRunnerHandle()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1998976"></a>

## base::SimpleThread::Options::Options

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 66 · prototype

```
base::SimpleThread::Options::Options()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1998977"></a>

## base::SimpleThread::Options::Options

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 67 · function

```
base::SimpleThread::Options::Options(ThreadType thread_type)
```

AST · строки 67–67

```
67 Инициализирует — : thread_type(thread_type)
67 Пустое тело функции.
```

<a id="sym-1998978"></a>

## base::SimpleThread::Options::~Options

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 68 · prototype

```
base::SimpleThread::Options::~Options()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1998979"></a>

## base::SimpleThread::Options::Options

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 71 · prototype

```
base::SimpleThread::Options::Options(const Options & other)
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1998980"></a>

## base::SimpleThread::Options::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 72 · prototype

```
Options & base::SimpleThread::Options::operator =(const Options & other)
```

Явное объявление · строки 72–72

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1998981"></a>

## base::SimpleThread::SimpleThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 90 · prototype

```
base::SimpleThread::SimpleThread(const std::string & name)
```

Комментарий исходника

```
Creates a SimpleThread. |options| should be used to manage any specific
configuration involving the thread creation and management.
Every thread has a name, which is a display string to identify the thread.
The thread will not be created until Start() is called.
```

<a id="sym-1998982"></a>

## base::SimpleThread::SimpleThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 91 · prototype

```
base::SimpleThread::SimpleThread(const std::string & name,const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1998983"></a>

## base::SimpleThread::SimpleThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 93 · prototype

```
base::SimpleThread::SimpleThread(const SimpleThread &)
```

Явное объявление · строки 93–93

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1998984"></a>

## base::SimpleThread::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 94 · prototype

```
SimpleThread & base::SimpleThread::operator =(const SimpleThread &)
```

Явное объявление · строки 94–94

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1998985"></a>

## base::SimpleThread::Start

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 100 · prototype

```
void base::SimpleThread::Start()
```

Комментарий исходника

```
Starts the thread and returns only after the thread has started and
initialized (i.e. ThreadMain() has been called).
```

<a id="sym-1998986"></a>

## base::SimpleThread::Join

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 104 · prototype

```
void base::SimpleThread::Join()
```

Комментарий исходника

```
Joins the thread. If StartAsync() was used to start the thread, then this
first waits for the thread to start cleanly, then it joins.
```

<a id="sym-1998987"></a>

## base::SimpleThread::StartAsync

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 109 · prototype

```
void base::SimpleThread::StartAsync()
```

Комментарий исходника

```
Starts the thread, but returns immediately, without waiting for the thread
to have initialized first (i.e. this does not wait for ThreadMain() to have
been run first).
```

<a id="sym-1998988"></a>

## base::SimpleThread::Run

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 112 · prototype

```
void base::SimpleThread::Run()
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1998989"></a>

## base::SimpleThread::tid

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 118 · prototype

```
PlatformThreadId base::SimpleThread::tid()
```

Комментарий исходника

```
Returns the thread id, only valid after the thread has started. If the
thread was started using Start(), then this will be valid after the call to
Start(). If StartAsync() was used to start the thread, then this must not
be called before HasBeenStarted() returns True.
```

<a id="sym-1998990"></a>

## base::SimpleThread::HasBeenStarted

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 124 · prototype

```
bool base::SimpleThread::HasBeenStarted()
```

Комментарий исходника

```
Returns True if the thread has been started and initialized (i.e. if
ThreadMain() has run). If the thread was started with StartAsync(), but it
hasn't been initialized yet (i.e. ThreadMain() has not run), then this will
return False.
```

<a id="sym-1998991"></a>

## base::SimpleThread::HasBeenJoined

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 127 · function

```
bool base::SimpleThread::HasBeenJoined() const
```

AST · строки 127–127

```
127 Возвращает joined_
```

<a id="sym-1998992"></a>

## base::SimpleThread::HasStartBeenAttempted

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 130 · function

```
bool base::SimpleThread::HasStartBeenAttempted()
```

AST · строки 130–130

```
130 Возвращает start_called_
```

<a id="sym-1998993"></a>

## base::SimpleThread::ThreadMain

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 133 · prototype

```
void base::SimpleThread::ThreadMain()
```

Комментарий исходника

```
Overridden from PlatformThread::Delegate:
```

<a id="sym-1998994"></a>

## base::SimpleThread::BeforeStart

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 138 · function

```
void base::SimpleThread::BeforeStart()
```

AST · строки 138–138

```
138 Пустое тело функции.
```

<a id="sym-1998995"></a>

## base::SimpleThread::BeforeRun

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 142 · function

```
void base::SimpleThread::BeforeRun()
```

AST · строки 142–142

```
142 Пустое тело функции.
```

<a id="sym-1998996"></a>

## base::SimpleThread::BeforeJoin

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 146 · function

```
void base::SimpleThread::BeforeJoin()
```

AST · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-1998997"></a>

## base::DelegateSimpleThread::Delegate::~Delegate

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 167 · prototype

```
base::DelegateSimpleThread::Delegate::~Delegate()
```

Явное объявление · строки 167–167

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1998998"></a>

## base::DelegateSimpleThread::Delegate::Run

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 168 · prototype

```
void base::DelegateSimpleThread::Delegate::Run()
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1998999"></a>

## base::DelegateSimpleThread::DelegateSimpleThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 171 · prototype

```
base::DelegateSimpleThread::DelegateSimpleThread(Delegate * delegate,const std::string & name_prefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999000"></a>

## base::DelegateSimpleThread::DelegateSimpleThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 173 · prototype

```
base::DelegateSimpleThread::DelegateSimpleThread(Delegate * delegate,const std::string & name_prefix,const Options & options)
```

Реализация для этой записи пока не установлена.

